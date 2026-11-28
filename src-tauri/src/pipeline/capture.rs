use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream, StreamConfig};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

pub const TARGET_SAMPLE_RATE: u32 = 16_000;

pub struct CapturedAudio {
    pub samples_16k: Vec<f32>,
    pub duration_ms: u64,
    pub input_device_name: String,
}

struct ActiveCapture {
    _stream: Stream,
    samples: Arc<Mutex<Vec<f32>>>,
    source_sample_rate: u32,
    channels: usize,
    started_at: Instant,
    device_name: String,
}

/// Manages microphone recording via `cpal` on a dedicated non-Send guard.
/// Because `cpal::Stream` is `!Send` on some platforms, we keep the active stream
/// owned by a dedicated capture thread and communicate via channels.
pub struct AudioCapturer {
    tx: std::sync::mpsc::Sender<CaptureCommand>,
    level: Arc<AtomicU32>,
}

enum CaptureCommand {
    Start(std::sync::mpsc::Sender<Result<String, String>>),
    Stop(std::sync::mpsc::Sender<Result<CapturedAudio, String>>),
    Cancel,
}

impl Default for AudioCapturer {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioCapturer {
    pub fn new() -> Self {
        let (tx, rx) = std::sync::mpsc::channel::<CaptureCommand>();
        let level = Arc::new(AtomicU32::new(0.0f32.to_bits()));
        let level_thread = Arc::clone(&level);

        std::thread::Builder::new()
            .name("dicta-audio-capture".to_string())
            .spawn(move || {
                let mut active: Option<ActiveCapture> = None;

                while let Ok(cmd) = rx.recv() {
                    match cmd {
                        CaptureCommand::Start(reply) => {
                            // Drop any stale capture first
                            active = None;
                            level_thread.store(0.0f32.to_bits(), Ordering::Relaxed);
                            match start_stream(Arc::clone(&level_thread)) {
                                Ok(cap) => {
                                    let name = cap.device_name.clone();
                                    active = Some(cap);
                                    let _ = reply.send(Ok(name));
                                }
                                Err(e) => {
                                    let _ = reply.send(Err(e));
                                }
                            }
                        }
                        CaptureCommand::Stop(reply) => {
                            level_thread.store(0.0f32.to_bits(), Ordering::Relaxed);
                            let res = if let Some(cap) = active.take() {
                                let duration_ms = cap.started_at.elapsed().as_millis() as u64;
                                drop(cap._stream);
                                let raw = cap
                                    .samples
                                    .lock()
                                    .map(|g| g.clone())
                                    .unwrap_or_default();
                                let mono = downmix_to_mono(&raw, cap.channels);
                                let samples_16k =
                                    resample_linear(&mono, cap.source_sample_rate, TARGET_SAMPLE_RATE);
                                Ok(CapturedAudio {
                                    samples_16k,
                                    duration_ms,
                                    input_device_name: cap.device_name,
                                })
                            } else {
                                Err("No había una grabación activa".to_string())
                            };
                            let _ = reply.send(res);
                        }
                        CaptureCommand::Cancel => {
                            active = None;
                            level_thread.store(0.0f32.to_bits(), Ordering::Relaxed);
                        }
                    }
                }
            })
            .expect("failed to spawn audio capture thread");

        Self { tx, level }
    }

    pub fn current_level(&self) -> f32 {
        f32::from_bits(self.level.load(Ordering::Relaxed))
    }

    pub fn start(&self) -> Result<String, String> {
        let (reply_tx, reply_rx) = std::sync::mpsc::channel();
        self.tx
            .send(CaptureCommand::Start(reply_tx))
            .map_err(|_| "El hilo de captura de audio no respondió".to_string())?;
        reply_rx
            .recv()
            .map_err(|_| "Sin respuesta al iniciar el micrófono".to_string())?
    }

    pub fn stop(&self) -> Result<CapturedAudio, String> {
        let (reply_tx, reply_rx) = std::sync::mpsc::channel();
        self.tx
            .send(CaptureCommand::Stop(reply_tx))
            .map_err(|_| "El hilo de captura de audio no respondió".to_string())?;
        reply_rx
            .recv()
            .map_err(|_| "Sin respuesta al detener el micrófono".to_string())?
    }

    pub fn cancel(&self) {
        let _ = self.tx.send(CaptureCommand::Cancel);
    }
}

fn start_stream(level: Arc<AtomicU32>) -> Result<ActiveCapture, String> {
    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .ok_or_else(|| "No se encontró ningún micrófono disponible".to_string())?;

    let device_name = device
        .name()
        .unwrap_or_else(|_| "Micrófono predeterminado".to_string());

    let supported_config = device
        .default_input_config()
        .map_err(|e| format!("No se pudo leer la configuración del micrófono: {e}"))?;

    let sample_format = supported_config.sample_format();
    let config: StreamConfig = supported_config.into();
    let channels = config.channels.max(1) as usize;
    let source_sample_rate = config.sample_rate.0;

    let samples: Arc<Mutex<Vec<f32>>> = Arc::new(Mutex::new(Vec::with_capacity(
        source_sample_rate as usize * 15,
    )));
    let samples_cb = Arc::clone(&samples);
    let level_cb = Arc::clone(&level);

    let err_fn = |err| {
        log::error!("cpal input stream error: {err}");
    };

    let stream = match sample_format {
        SampleFormat::F32 => device.build_input_stream(
            &config,
            move |data: &[f32], _| {
                push_samples(data, &samples_cb, &level_cb);
            },
            err_fn,
            None,
        ),
        SampleFormat::I16 => device.build_input_stream(
            &config,
            move |data: &[i16], _| {
                let converted: Vec<f32> = data.iter().map(|&s| s as f32 / i16::MAX as f32).collect();
                push_samples(&converted, &samples_cb, &level_cb);
            },
            err_fn,
            None,
        ),
        SampleFormat::U16 => device.build_input_stream(
            &config,
            move |data: &[u16], _| {
                let converted: Vec<f32> = data
                    .iter()
                    .map(|&s| (s as f32 / u16::MAX as f32) * 2.0 - 1.0)
                    .collect();
                push_samples(&converted, &samples_cb, &level_cb);
            },
            err_fn,
            None,
        ),
        other => {
            return Err(format!("Formato de audio no soportado: {other:?}"));
        }
    }
    .map_err(|e| format!("No se pudo abrir el micrófono ({device_name}): {e}"))?;

    stream
        .play()
        .map_err(|e| format!("No se pudo iniciar la grabación: {e}"))?;

    Ok(ActiveCapture {
        _stream: stream,
        samples,
        source_sample_rate,
        channels,
        started_at: Instant::now(),
        device_name,
    })
}

fn push_samples(chunk: &[f32], samples: &Arc<Mutex<Vec<f32>>>, level: &Arc<AtomicU32>) {
    if chunk.is_empty() {
        return;
    }
    let sum_sq: f32 = chunk.iter().map(|s| s * s).sum();
    let rms = (sum_sq / chunk.len() as f32).sqrt();
    // Map typical speech RMS (0.005..0.22) smoothly into 0.0..1.0 for HUD meters
    let normalized = ((rms * 6.5).powf(0.75)).clamp(0.0, 1.0);
    level.store(normalized.to_bits(), Ordering::Relaxed);

    if let Ok(mut guard) = samples.lock() {
        guard.extend_from_slice(chunk);
    }
}

pub fn downmix_to_mono(interleaved: &[f32], channels: usize) -> Vec<f32> {
    if channels <= 1 {
        return interleaved.to_vec();
    }
    let frames = interleaved.len() / channels;
    let mut mono = Vec::with_capacity(frames);
    let inv = 1.0 / channels as f32;
    for frame in interleaved.chunks_exact(channels) {
        let sum: f32 = frame.iter().sum();
        mono.push(sum * inv);
    }
    mono
}

pub fn resample_linear(input: &[f32], from_rate: u32, to_rate: u32) -> Vec<f32> {
    if input.is_empty() || from_rate == 0 || to_rate == 0 {
        return Vec::new();
    }
    if from_rate == to_rate {
        return input.to_vec();
    }
    let ratio = from_rate as f64 / to_rate as f64;
    let out_len = ((input.len() as f64) / ratio).floor() as usize;
    let mut output = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let src_pos = i as f64 * ratio;
        let idx = src_pos.floor() as usize;
        let frac = (src_pos - idx as f64) as f32;
        let a = input[idx];
        let b = input.get(idx + 1).copied().unwrap_or(a);
        output.push(a + (b - a) * frac);
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn downmixes_stereo_to_mono() {
        let stereo = vec![0.2, 0.6, -0.4, 0.4];
        let mono = downmix_to_mono(&stereo, 2);
        assert_eq!(mono.len(), 2);
        assert!((mono[0] - 0.4).abs() < 1e-6);
        assert!((mono[1] - 0.0).abs() < 1e-6);
    }

    #[test]
    fn resamples_48k_to_16k() {
        let input: Vec<f32> = (0..480).map(|i| (i as f32) / 480.0).collect();
        let out = resample_linear(&input, 48_000, 16_000);
        assert_eq!(out.len(), 160);
        assert!((out[0] - 0.0).abs() < 1e-6);
        assert!((out[80] - 0.5).abs() < 0.01);
    }
}
