use crate::config::ResolvedUiLanguage;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream, StreamConfig};
use nnnoiseless::DenoiseState;
use rubato::{
    Resampler, SincFixedIn, SincInterpolationParameters, SincInterpolationType, WindowFunction,
};
use std::f64::consts::PI;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const TARGET_SAMPLE_RATE: u32 = 16_000;
pub const MIN_RECORDING_DURATION_MS: u64 = 250;
/// Hard safety cap on a single continuous recording so a forgotten Toggle session
/// can never grow RAM unboundedly or time out Whisper.
pub const MAX_RECORDING_SECONDS: usize = 120;
/// 100ms frame at 16 kHz used for windowed speech-energy detection.
const ENERGY_FRAME_SAMPLES: usize = 1_600;
/// Thresholds calibrated so ambient MacBook/USB mic floor (~0.0002–0.003 RMS) and
/// brief key-release clicks are rejected, while soft normal speech passes reliably.
pub const SILENCE_FRAME_RMS_THRESHOLD: f32 = 0.0060;
pub const SILENCE_PEAK_THRESHOLD: f32 = 0.018;
/// Engage RNNoise only when the 15th-percentile background floor exceeds this RMS
/// (genuinely loud café, fan, street), leaving normal room/office microphones untouched
/// so soft Spanish consonants and word endings are never attenuated.
const ADAPTIVE_DENOISE_FLOOR_RMS: f32 = 0.012;
const CAPTURE_IPC_TIMEOUT: Duration = Duration::from_secs(4);

pub struct CapturedAudio {
    pub samples_16k: Vec<f32>,
    pub duration_ms: u64,
    pub input_device_name: String,
}

/// Raw interleaved PCM returned from the audio thread in < 1 ms so heavy DSP
/// (RNNoise, rubato resampling) never runs inside the audio IPC timeout window.
pub struct RawCapturedAudio {
    pub raw_samples: Vec<f32>,
    pub source_sample_rate: u32,
    pub channels: usize,
    pub duration_ms: u64,
    pub input_device_name: String,
    pub stream_errored: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudioSpeechMetrics {
    pub duration_ms: u64,
    pub peak: f32,
    pub max_frame_rms: f32,
    pub overall_rms: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeechGateDecision {
    Proceed,
    TooShort,
    Silence,
}

pub fn analyze_speech_energy(samples_16k: &[f32], duration_ms: u64) -> AudioSpeechMetrics {
    if samples_16k.is_empty() {
        return AudioSpeechMetrics {
            duration_ms,
            peak: 0.0,
            max_frame_rms: 0.0,
            overall_rms: 0.0,
        };
    }

    let mut peak = 0.0f32;
    let mut total_sq = 0.0f64;
    for &s in samples_16k {
        let a = s.abs();
        if a > peak {
            peak = a;
        }
        total_sq += f64::from(s) * f64::from(s);
    }
    let overall_rms = (total_sq / samples_16k.len() as f64).sqrt() as f32;

    let frame_len = ENERGY_FRAME_SAMPLES.min(samples_16k.len());
    let hop = (frame_len / 2).max(1);
    let mut max_frame_rms = 0.0f32;
    let mut start = 0;
    while start < samples_16k.len() {
        let end = (start + frame_len).min(samples_16k.len());
        let slice = &samples_16k[start..end];
        let sq: f64 = slice.iter().map(|&x| f64::from(x) * f64::from(x)).sum();
        let rms = (sq / slice.len() as f64).sqrt() as f32;
        if rms > max_frame_rms {
            max_frame_rms = rms;
        }
        if end == samples_16k.len() {
            break;
        }
        start += hop;
    }

    AudioSpeechMetrics {
        duration_ms,
        peak,
        max_frame_rms,
        overall_rms,
    }
}

/// Gate executed before Whisper/local LLM to avoid burning STT/LLM cycles or flashing
/// "Transcribiendo" on accidental taps or silent recordings.
pub fn evaluate_speech_gate(samples_16k: &[f32], duration_ms: u64) -> SpeechGateDecision {
    if duration_ms < MIN_RECORDING_DURATION_MS {
        return SpeechGateDecision::TooShort;
    }
    if samples_16k.is_empty() {
        return SpeechGateDecision::Silence;
    }
    let metrics = analyze_speech_energy(samples_16k, duration_ms);
    if metrics.max_frame_rms < SILENCE_FRAME_RMS_THRESHOLD || metrics.peak < SILENCE_PEAK_THRESHOLD
    {
        return SpeechGateDecision::Silence;
    }
    SpeechGateDecision::Proceed
}

struct ActiveCapture {
    _stream: Stream,
    samples: Arc<Mutex<Vec<f32>>>,
    stream_errored: Arc<AtomicBool>,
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
    stream_errored: Arc<AtomicBool>,
}

enum CaptureCommand {
    Start(ResolvedUiLanguage, std::sync::mpsc::Sender<Result<String, String>>),
    StopRaw(
        ResolvedUiLanguage,
        std::sync::mpsc::Sender<Result<RawCapturedAudio, String>>,
    ),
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
        let stream_errored = Arc::new(AtomicBool::new(false));
        let level_thread = Arc::clone(&level);
        let errored_thread = Arc::clone(&stream_errored);

        std::thread::Builder::new()
            .name("dicta-audio-capture".to_string())
            .spawn(move || {
                let mut active: Option<ActiveCapture> = None;

                while let Ok(cmd) = rx.recv() {
                    match cmd {
                        CaptureCommand::Start(lang, reply) => {
                            // Drop any stale capture first
                            active = None;
                            level_thread.store(0.0f32.to_bits(), Ordering::Relaxed);
                            errored_thread.store(false, Ordering::SeqCst);
                            match start_stream(
                                Arc::clone(&level_thread),
                                Arc::clone(&errored_thread),
                                lang,
                            ) {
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
                        CaptureCommand::StopRaw(lang, reply) => {
                            level_thread.store(0.0f32.to_bits(), Ordering::Relaxed);
                            let res = if let Some(cap) = active.take() {
                                let duration_ms = cap.started_at.elapsed().as_millis() as u64;
                                drop(cap._stream);
                                // Move buffer out with `std::mem::take` (zero clone, < 1 ms)
                                let raw_samples = cap
                                    .samples
                                    .lock()
                                    .map(|mut g| std::mem::take(&mut *g))
                                    .unwrap_or_default();
                                let errored = cap.stream_errored.load(Ordering::SeqCst);
                                Ok(RawCapturedAudio {
                                    raw_samples,
                                    source_sample_rate: cap.source_sample_rate,
                                    channels: cap.channels,
                                    duration_ms,
                                    input_device_name: cap.device_name,
                                    stream_errored: errored,
                                })
                            } else {
                                Err(match lang {
                                    ResolvedUiLanguage::En => "No active recording".to_string(),
                                    ResolvedUiLanguage::Es => {
                                        "No había una grabación activa".to_string()
                                    }
                                })
                            };
                            let _ = reply.send(res);
                        }
                        CaptureCommand::Cancel => {
                            active = None;
                            level_thread.store(0.0f32.to_bits(), Ordering::Relaxed);
                            errored_thread.store(false, Ordering::SeqCst);
                        }
                    }
                }
            })
            .expect("failed to spawn audio capture thread");

        Self {
            tx,
            level,
            stream_errored,
        }
    }

    pub fn current_level(&self) -> f32 {
        f32::from_bits(self.level.load(Ordering::Relaxed))
    }

    pub fn has_stream_error(&self) -> bool {
        self.stream_errored.load(Ordering::SeqCst)
    }

    pub fn start(&self, lang: ResolvedUiLanguage) -> Result<String, String> {
        let (reply_tx, reply_rx) = std::sync::mpsc::channel();
        self.tx
            .send(CaptureCommand::Start(lang, reply_tx))
            .map_err(|_| match lang {
                ResolvedUiLanguage::En => "Audio capture thread did not respond".to_string(),
                ResolvedUiLanguage::Es => "El hilo de captura de audio no respondió".to_string(),
            })?;
        reply_rx
            .recv_timeout(CAPTURE_IPC_TIMEOUT)
            .map_err(|_| match lang {
                ResolvedUiLanguage::En => "Timed out opening microphone".to_string(),
                ResolvedUiLanguage::Es => {
                    "Tiempo de espera agotado al abrir el micrófono".to_string()
                }
            })?
    }

    /// Stops recording and returns raw PCM in < 1 ms without running DSP on the audio thread.
    pub fn stop_raw(&self, lang: ResolvedUiLanguage) -> Result<RawCapturedAudio, String> {
        let (reply_tx, reply_rx) = std::sync::mpsc::channel();
        self.tx
            .send(CaptureCommand::StopRaw(lang, reply_tx))
            .map_err(|_| match lang {
                ResolvedUiLanguage::En => "Audio capture thread did not respond".to_string(),
                ResolvedUiLanguage::Es => "El hilo de captura de audio no respondió".to_string(),
            })?;
        reply_rx
            .recv_timeout(CAPTURE_IPC_TIMEOUT)
            .map_err(|_| match lang {
                ResolvedUiLanguage::En => "Timed out stopping microphone".to_string(),
                ResolvedUiLanguage::Es => {
                    "Tiempo de espera agotado al detener el micrófono".to_string()
                }
            })?
    }

    pub fn stop(&self, lang: ResolvedUiLanguage) -> Result<CapturedAudio, String> {
        let raw = self.stop_raw(lang)?;
        Ok(process_raw_capture(raw))
    }

    pub fn cancel(&self) {
        let _ = self.tx.send(CaptureCommand::Cancel);
    }
}

/// Runs the full DSP chain off the audio IPC thread with minimal allocations:
/// 1. Zero-copy mono pass (or downmix if multi-channel)
/// 2. In-place 80 Hz Butterworth high-pass filter
/// 3. Adaptive RNNoise (runs directly at 48 kHz; for noisy non-48 kHz mics like AirPods
///    16/24 kHz or USB 44.1 kHz, upsamples to 48 kHz ONLY when noise floor exceeds threshold)
/// 4. Anti-aliased windowed-sinc downsampling to 16 kHz
pub fn process_raw_capture(raw: RawCapturedAudio) -> CapturedAudio {
    let mut mono = if raw.channels <= 1 {
        raw.raw_samples
    } else {
        downmix_to_mono(&raw.raw_samples, raw.channels)
    };
    highpass_80hz_in_place(&mut mono, raw.source_sample_rate);

    let (denoised, effective_rate) = if raw.source_sample_rate == 48_000 {
        let (d, _) = denoise_adaptive_48k(&mono);
        (d, 48_000)
    } else if estimate_noise_floor_rms(&mono, raw.source_sample_rate) >= ADAPTIVE_DENOISE_FLOOR_RMS
    {
        // Noisy non-48 kHz mic (e.g. Bluetooth HFP 16/24 kHz or USB 44.1 kHz): upsample for RNNoise
        let up_48k = resample_anti_aliased(&mono, raw.source_sample_rate, 48_000);
        let (d, _) = denoise_adaptive_48k(&up_48k);
        (d, 48_000)
    } else {
        // Quiet mic: zero extra work
        (mono, raw.source_sample_rate)
    };

    let samples_16k = resample_anti_aliased(&denoised, effective_rate, TARGET_SAMPLE_RATE);
    CapturedAudio {
        samples_16k,
        duration_ms: raw.duration_ms,
        input_device_name: raw.input_device_name,
    }
}

fn start_stream(
    level: Arc<AtomicU32>,
    stream_errored: Arc<AtomicBool>,
    lang: ResolvedUiLanguage,
) -> Result<ActiveCapture, String> {
    let host = cpal::default_host();
    let device = host.default_input_device().ok_or_else(|| match lang {
        ResolvedUiLanguage::En => "No microphone available".to_string(),
        ResolvedUiLanguage::Es => "No se encontró ningún micrófono disponible".to_string(),
    })?;

    let device_name = device.name().unwrap_or_else(|_| match lang {
        ResolvedUiLanguage::En => "Default microphone".to_string(),
        ResolvedUiLanguage::Es => "Micrófono predeterminado".to_string(),
    });

    let supported_config = device.default_input_config().map_err(|e| match lang {
        ResolvedUiLanguage::En => format!("Could not read microphone config: {e}"),
        ResolvedUiLanguage::Es => format!("No se pudo leer la configuración del micrófono: {e}"),
    })?;

    let sample_format = supported_config.sample_format();
    let config: StreamConfig = supported_config.into();
    let channels = config.channels.max(1) as usize;
    let source_sample_rate = config.sample_rate.0;
    let max_samples = (source_sample_rate as usize)
        .saturating_mul(channels)
        .saturating_mul(MAX_RECORDING_SECONDS);

    let samples: Arc<Mutex<Vec<f32>>> = Arc::new(Mutex::new(Vec::with_capacity(
        source_sample_rate as usize * 15,
    )));
    let samples_cb = Arc::clone(&samples);
    let level_cb = Arc::clone(&level);
    let errored_cb = Arc::clone(&stream_errored);

    let err_fn = move |err| {
        log::error!("cpal input stream error: {err}");
        errored_cb.store(true, Ordering::SeqCst);
    };

    let stream = match sample_format {
        SampleFormat::F32 => device.build_input_stream(
            &config,
            move |data: &[f32], _| {
                push_samples(data, &samples_cb, &level_cb, max_samples);
            },
            err_fn,
            None,
        ),
        SampleFormat::I16 => device.build_input_stream(
            &config,
            move |data: &[i16], _| {
                let converted: Vec<f32> =
                    data.iter().map(|&s| s as f32 / i16::MAX as f32).collect();
                push_samples(&converted, &samples_cb, &level_cb, max_samples);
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
                push_samples(&converted, &samples_cb, &level_cb, max_samples);
            },
            err_fn,
            None,
        ),
        other => {
            return Err(match lang {
                ResolvedUiLanguage::En => format!("Unsupported audio format: {other:?}"),
                ResolvedUiLanguage::Es => format!("Formato de audio no soportado: {other:?}"),
            });
        }
    }
    .map_err(|e| match lang {
        ResolvedUiLanguage::En => format!("Could not open microphone ({device_name}): {e}"),
        ResolvedUiLanguage::Es => format!("No se pudo abrir el micrófono ({device_name}): {e}"),
    })?;

    stream.play().map_err(|e| match lang {
        ResolvedUiLanguage::En => format!("Could not start recording: {e}"),
        ResolvedUiLanguage::Es => format!("No se pudo iniciar la grabación: {e}"),
    })?;

    Ok(ActiveCapture {
        _stream: stream,
        samples,
        stream_errored,
        source_sample_rate,
        channels,
        started_at: Instant::now(),
        device_name,
    })
}

fn push_samples(
    chunk: &[f32],
    samples: &Arc<Mutex<Vec<f32>>>,
    level: &Arc<AtomicU32>,
    max_samples: usize,
) {
    if chunk.is_empty() {
        return;
    }
    let sum_sq: f32 = chunk.iter().map(|s| s * s).sum();
    let rms = (sum_sq / chunk.len() as f32).sqrt();
    // Map typical speech RMS (0.005..0.22) smoothly into 0.0..1.0 for HUD meters
    let normalized = ((rms * 6.5).powf(0.75)).clamp(0.0, 1.0);
    level.store(normalized.to_bits(), Ordering::Relaxed);

    if let Ok(mut guard) = samples.lock() {
        if guard.len() < max_samples {
            let remaining = max_samples - guard.len();
            let take = chunk.len().min(remaining);
            guard.extend_from_slice(&chunk[..take]);
        }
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

/// 2nd-order Butterworth high-pass filter at 80 Hz (in-place, zero extra allocation).
/// Removes DC offset, desk bumps, air-conditioning rumble, and low-frequency breath plosives.
pub fn highpass_80hz_in_place(samples: &mut [f32], sample_rate: u32) {
    if samples.is_empty() || sample_rate < 1_000 {
        return;
    }
    let fs = f64::from(sample_rate);
    let fc = 80.0_f64.min(fs * 0.25);
    let omega = 2.0 * PI * fc / fs;
    let cos_w = omega.cos();
    let alpha = omega.sin() / std::f64::consts::SQRT_2;

    let a0 = 1.0 + alpha;
    let b0 = ((1.0 + cos_w) * 0.5) / a0;
    let b1 = (-(1.0 + cos_w)) / a0;
    let b2 = ((1.0 + cos_w) * 0.5) / a0;
    let a1 = (-2.0 * cos_w) / a0;
    let a2 = (1.0 - alpha) / a0;

    let (mut x1, mut x2, mut y1, mut y2) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    for sample in samples.iter_mut() {
        let x0 = f64::from(*sample);
        let y0 = b0 * x0 + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2;
        x2 = x1;
        x1 = x0;
        y2 = y1;
        y1 = y0;
        *sample = y0.clamp(-1.0, 1.0) as f32;
    }
}

/// 2nd-order Butterworth high-pass filter at 80 Hz (allocating wrapper for tests/callers).
pub fn highpass_80hz(input: &[f32], sample_rate: u32) -> Vec<f32> {
    let mut out = input.to_vec();
    highpass_80hz_in_place(&mut out, sample_rate);
    out
}

/// Estimates the background noise floor using the 15th-percentile RMS across 100 ms frames.
pub fn estimate_noise_floor_rms(samples: &[f32], sample_rate: u32) -> f32 {
    if samples.is_empty() || sample_rate == 0 {
        return 0.0;
    }
    let frame_len = ((sample_rate as usize) / 10).max(160).min(samples.len());
    let mut rms_values = Vec::with_capacity((samples.len() / frame_len) + 1);
    for chunk in samples.chunks(frame_len) {
        if chunk.len() < frame_len / 2 && !rms_values.is_empty() {
            continue;
        }
        let sq: f64 = chunk.iter().map(|&s| f64::from(s) * f64::from(s)).sum();
        rms_values.push((sq / chunk.len() as f64).sqrt() as f32);
    }
    if rms_values.is_empty() {
        return 0.0;
    }
    rms_values.sort_by(|a, b| a.total_cmp(b));
    let idx = ((rms_values.len() - 1) * 15) / 100;
    rms_values[idx]
}

/// Adaptively runs RNNoise (`nnnoiseless`) at 48 kHz only when the background noise floor
/// is elevated (café, fan, street). Quiet microphones pass through untouched so crisp
/// voice harmonics are never over-processed.
pub fn denoise_adaptive_48k(samples_48k: &[f32]) -> (Vec<f32>, bool) {
    const FRAME_SIZE: usize = DenoiseState::FRAME_SIZE; // 480 samples = 10 ms at 48 kHz
    if samples_48k.len() < FRAME_SIZE * 2 {
        return (samples_48k.to_vec(), false);
    }
    let floor = estimate_noise_floor_rms(samples_48k, 48_000);
    if floor < ADAPTIVE_DENOISE_FLOOR_RMS {
        return (samples_48k.to_vec(), false);
    }

    let mut state = DenoiseState::new();
    let mut out = Vec::with_capacity(samples_48k.len());
    let mut in_frame = [0.0f32; FRAME_SIZE];
    let mut out_frame = [0.0f32; FRAME_SIZE];

    for chunk in samples_48k.chunks(FRAME_SIZE) {
        in_frame.fill(0.0);
        for (dst, &src) in in_frame.iter_mut().zip(chunk.iter()) {
            // RNNoise operates in signed 16-bit PCM scale [-32768, 32767]
            *dst = (src * 32_768.0).clamp(-32_768.0, 32_767.0);
        }
        state.process_frame(&mut out_frame, &in_frame);
        for &s in &out_frame[..chunk.len()] {
            out.push((s / 32_768.0).clamp(-1.0, 1.0));
        }
    }
    (out, true)
}

/// High-quality anti-aliased windowed-sinc resampling via `rubato`.
/// Eliminates high-frequency folding of sibilants (`s`, `ch`, `t`, `f`) and fan noise
/// when downsampling 48 kHz CoreAudio streams to 16 kHz for Whisper.
pub fn resample_anti_aliased(input: &[f32], from_rate: u32, to_rate: u32) -> Vec<f32> {
    if input.is_empty() || from_rate == 0 || to_rate == 0 {
        return Vec::new();
    }
    if from_rate == to_rate {
        return input.to_vec();
    }
    // Short synthetic buffers fall back cleanly to linear interpolation
    if input.len() < 256 {
        return resample_linear(input, from_rate, to_rate);
    }

    let params = SincInterpolationParameters {
        sinc_len: 64,
        f_cutoff: 0.95,
        interpolation: SincInterpolationType::Cubic,
        oversampling_factor: 128,
        window: WindowFunction::BlackmanHarris2,
    };
    let ratio = f64::from(to_rate) / f64::from(from_rate);
    let chunk_size = 1024usize.min(input.len());
    let Ok(mut resampler) = SincFixedIn::<f32>::new(ratio, 1.0, params, chunk_size, 1) else {
        return resample_linear(input, from_rate, to_rate);
    };

    let expected_len = ((input.len() as f64) * ratio).round() as usize;
    let mut output = Vec::with_capacity(expected_len + 64);
    let mut pos = 0usize;

    while pos + chunk_size <= input.len() {
        let wave_in = [&input[pos..pos + chunk_size]];
        match resampler.process(&wave_in, None) {
            Ok(wave_out) => output.extend_from_slice(&wave_out[0]),
            Err(_) => return resample_linear(input, from_rate, to_rate),
        }
        pos += chunk_size;
    }

    if pos < input.len() {
        let wave_in = [&input[pos..]];
        match resampler.process_partial(Some(&wave_in), None) {
            Ok(wave_out) => output.extend_from_slice(&wave_out[0]),
            Err(_) => return resample_linear(input, from_rate, to_rate),
        }
    }

    // Flush internal filter delay so the final spoken syllable is never clipped
    if let Ok(tail) = resampler.process_partial(None::<&[&[f32]]>, None) {
        output.extend_from_slice(&tail[0]);
    }

    // Trim the fixed symmetric sinc group-delay lead-in to preserve alignment and length
    let delay = resampler.output_delay();
    if delay > 0 && output.len() > delay {
        output.drain(..delay);
    }
    if output.len() > expected_len + 16 {
        output.truncate(expected_len);
    }
    output
}

/// Non-destructive preparation of gate-validated 16 kHz PCM for Whisper:
/// 1. Only trims dead leading/trailing ambient silence using a very gentle threshold
///    (`0.0018 RMS`) with generous 480 ms padding on both ends so soft initial/final
///    consonants and quiet syllables are NEVER clipped.
/// 2. Leaves ALL internal speech and pauses 100% untouched (zero splicing/chopping).
/// 3. Applies only conservative gain boost (<= 2.5x) on genuinely quiet captures
///    (`peak < 0.14`) so normal speech stays natural and distant background voices
///    are not amplified up to full volume.
pub fn prepare_speech_for_stt(samples_16k: &[f32]) -> Vec<f32> {
    if samples_16k.is_empty() {
        return Vec::new();
    }

    // 20 ms analysis frames at 16 kHz
    const FRAME: usize = 320;
    const END_MARGIN_FRAMES: usize = 24; // 480 ms generous lead/trail padding
    const SILENCE_TRIM_RMS: f32 = 0.0018; // ultra-conservative so soft words are never cut

    let frame_count = (samples_16k.len() + FRAME - 1) / FRAME;
    let mut frame_rms = Vec::with_capacity(frame_count);
    for f in 0..frame_count {
        let start = f * FRAME;
        let end = (start + FRAME).min(samples_16k.len());
        let slice = &samples_16k[start..end];
        let sq: f64 = slice.iter().map(|&s| f64::from(s) * f64::from(s)).sum();
        frame_rms.push((sq / slice.len() as f64).sqrt() as f32);
    }

    let first_active = frame_rms.iter().position(|&r| r >= SILENCE_TRIM_RMS);
    let last_active = frame_rms.iter().rposition(|&r| r >= SILENCE_TRIM_RMS);

    let (start_s, end_s) = match (first_active, last_active) {
        (Some(first), Some(last)) => (
            first.saturating_sub(END_MARGIN_FRAMES) * FRAME,
            ((last + 1 + END_MARGIN_FRAMES).min(frame_count) * FRAME).min(samples_16k.len()),
        ),
        _ => (0, samples_16k.len()),
    };

    let mut prepared = if start_s < end_s {
        samples_16k[start_s..end_s].to_vec()
    } else {
        samples_16k.to_vec()
    };

    // Conservative normalization: only gently lift genuinely quiet captures without
    // amplifying distant background speakers.
    let peak = prepared.iter().fold(0.0f32, |acc, &s| acc.max(s.abs()));
    if peak > 0.015 && peak < 0.14 {
        let gain = (0.38 / peak).min(2.5);
        for s in &mut prepared {
            let boosted = *s * gain;
            *s = if boosted.abs() > 0.92 {
                boosted.signum() * (0.92 + 0.08 * ((boosted.abs() - 0.92) / 0.08).tanh())
            } else {
                boosted
            };
        }
    }

    prepared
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

    #[test]
    fn speech_gate_rejects_short_tap() {
        let speech = vec![0.12f32; 3_200];
        assert_eq!(
            evaluate_speech_gate(&speech, 180),
            SpeechGateDecision::TooShort
        );
    }

    #[test]
    fn speech_gate_rejects_silence_and_room_noise_and_single_click() {
        // Pure digital silence for 1.5 seconds
        let silence = vec![0.0f32; 24_000];
        assert_eq!(
            evaluate_speech_gate(&silence, 1_500),
            SpeechGateDecision::Silence
        );

        // Typical quiet room mic noise floor (~0.002 amplitude)
        let ambient: Vec<f32> = (0..24_000)
            .map(|i| if i % 2 == 0 { 0.002 } else { -0.002 })
            .collect();
        assert_eq!(
            evaluate_speech_gate(&ambient, 1_500),
            SpeechGateDecision::Silence
        );

        // Single brief key-release click inside an otherwise silent recording
        let mut click = vec![0.0005f32; 24_000];
        for s in &mut click[22_000..22_006] {
            *s = 0.04;
        }
        assert_eq!(
            evaluate_speech_gate(&click, 1_500),
            SpeechGateDecision::Silence
        );
    }

    #[test]
    fn speech_gate_accepts_soft_speech_even_with_leading_silence() {
        // 1.2s silence followed by a 0.3s soft spoken word (~0.025 peak)
        let mut samples = vec![0.0005f32; 24_000];
        for (i, s) in samples[19_200..24_000].iter_mut().enumerate() {
            let phase = (i as f32) * 0.12;
            *s = phase.sin() * 0.028;
        }
        assert_eq!(
            evaluate_speech_gate(&samples, 1_500),
            SpeechGateDecision::Proceed
        );
    }

    #[test]
    fn highpass_removes_dc_offset_while_preserving_speech_band() {
        let fs = 48_000u32;
        // Constant DC offset + 1 kHz speech-band sine
        let input: Vec<f32> = (0..4_800)
            .map(|i| 0.35 + 0.25 * (2.0 * std::f32::consts::PI * 1000.0 * (i as f32) / fs as f32).sin())
            .collect();
        let out = highpass_80hz(&input, fs);
        // After filter settles (~50 ms), DC mean should be near zero while 1 kHz RMS stays high
        let tail = &out[2_400..];
        let mean: f32 = tail.iter().sum::<f32>() / tail.len() as f32;
        let rms = (tail.iter().map(|s| s * s).sum::<f32>() / tail.len() as f32).sqrt();
        assert!(mean.abs() < 0.02, "DC mean not removed: {mean}");
        assert!(rms > 0.14, "speech-band energy attenuated too much: {rms}");
    }

    #[test]
    fn anti_aliased_resampler_attenuates_above_nyquist_tones() {
        // 12 kHz tone at 48 kHz is above 16 kHz Nyquist (8 kHz) and would alias to 4 kHz with linear resampling
        let fs = 48_000u32;
        let high_tone: Vec<f32> = (0..9_600)
            .map(|i| 0.5 * (2.0 * std::f32::consts::PI * 12_000.0 * (i as f32) / fs as f32).sin())
            .collect();
        let downsampled = resample_anti_aliased(&high_tone, fs, TARGET_SAMPLE_RATE);
        assert!(downsampled.len() >= 3_100 && downsampled.len() <= 3_250);
        let mid = &downsampled[400..downsampled.len() - 400];
        let rms = (mid.iter().map(|s| s * s).sum::<f32>() / mid.len() as f32).sqrt();
        assert!(rms < 0.03, "expected anti-aliasing attenuation, got RMS {rms}");
    }

    #[test]
    fn adaptive_denoise_skips_quiet_mic_and_engages_on_noisy_floor() {
        let quiet = vec![0.0005f32; 9_600];
        let (_, ran_quiet) = denoise_adaptive_48k(&quiet);
        assert!(!ran_quiet);

        // Noisy 48 kHz floor (~0.02 RMS)
        let noisy: Vec<f32> = (0..9_600)
            .map(|i| if i % 2 == 0 { 0.02 } else { -0.02 })
            .collect();
        let (denoised, ran_noisy) = denoise_adaptive_48k(&noisy);
        assert!(ran_noisy);
        assert_eq!(denoised.len(), noisy.len());
    }

    #[test]
    fn prepare_speech_trims_dead_edges_without_chopping_internal_speech() {
        // 1.5s dead silence + 0.4s soft speech + 2.2s pause + 0.4s soft speech + 1.5s dead silence
        let mut audio = vec![0.0002f32; 96_000];
        for i in 0..6_400 {
            let tone = (i as f32 * 0.15).sin() * 0.08;
            audio[24_000 + i] = tone;
            audio[65_600 + i] = tone;
        }
        let prepared = prepare_speech_for_stt(&audio);
        // Should trim the outer dead silence while preserving 100% of internal audio untouched
        assert!(
            prepared.len() < 75_000 && prepared.len() >= 48_000,
            "expected gentle outer trim with intact internal audio, got {} samples",
            prepared.len()
        );
        // Soft 0.08 peak should be gently lifted (capped at 2.5x -> ~0.20) without amplifying background noise
        let peak = prepared.iter().fold(0.0f32, |acc, &s| acc.max(s.abs()));
        assert!(peak > 0.16 && peak <= 0.45, "unexpected normalized peak: {peak}");
    }

    #[test]
    fn prepare_speech_keeps_natural_short_pauses_intact() {
        // 0.3s speech + 0.7s natural thinking pause + 0.3s speech (no leading/trailing dead air)
        let mut audio = vec![0.0002f32; 20_800];
        for i in 0..4_800 {
            let tone = (i as f32 * 0.15).sin() * 0.2;
            audio[i] = tone;
            audio[16_000 + i] = tone;
        }
        let prepared = prepare_speech_for_stt(&audio);
        assert_eq!(
            prepared.len(),
            audio.len(),
            "natural 700ms pause must remain completely untouched"
        );
    }
}
