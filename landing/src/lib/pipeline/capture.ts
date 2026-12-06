/**
 * Faithful TypeScript port of src-tauri/src/pipeline/capture.rs.
 *
 * Implements dicta's exact windowed speech-energy gate (100 ms frames, 50% hop)
 * and live HUD acoustic level curve so silent taps, ambient room floor noise,
 * and brief key-release clicks are rejected before Whisper inference runs.
 */

export const TARGET_SAMPLE_RATE = 16_000;
export const MIN_RECORDING_DURATION_MS = 250;
/** 100 ms frame at 16 kHz used for windowed speech-energy detection. */
export const ENERGY_FRAME_SAMPLES = 1_600;
/**
 * Thresholds calibrated in dicta so ambient MacBook/USB mic floor
 * (~0.0002–0.003 RMS) and brief key-release clicks are rejected,
 * while soft normal speech passes reliably.
 */
export const SILENCE_FRAME_RMS_THRESHOLD = 0.0060;
export const SILENCE_PEAK_THRESHOLD = 0.018;

export interface AudioSpeechMetrics {
  durationMs: number;
  peak: number;
  maxFrameRms: number;
  overallRms: number;
}

export type SpeechGateDecision = "proceed" | "too_short" | "silence";

export interface SpeechGateEvaluation {
  decision: SpeechGateDecision;
  metrics: AudioSpeechMetrics;
}

export function analyzeSpeechEnergy(
  samples16k: Float32Array | readonly number[],
  durationMs: number,
): AudioSpeechMetrics {
  const len = samples16k.length;
  if (len === 0) {
    return {
      durationMs,
      peak: 0,
      maxFrameRms: 0,
      overallRms: 0,
    };
  }

  let peak = 0;
  let totalSq = 0;
  for (let i = 0; i < len; i++) {
    const s = samples16k[i]!;
    const a = Math.abs(s);
    if (a > peak) peak = a;
    totalSq += s * s;
  }
  const overallRms = Math.sqrt(totalSq / len);

  const frameLen = Math.min(ENERGY_FRAME_SAMPLES, len);
  const hop = Math.max(1, Math.floor(frameLen / 2));
  let maxFrameRms = 0;
  let start = 0;

  while (start < len) {
    const end = Math.min(start + frameLen, len);
    let sq = 0;
    for (let i = start; i < end; i++) {
      const x = samples16k[i]!;
      sq += x * x;
    }
    const rms = Math.sqrt(sq / (end - start));
    if (rms > maxFrameRms) {
      maxFrameRms = rms;
    }
    if (end === len) {
      break;
    }
    start += hop;
  }

  return {
    durationMs,
    peak,
    maxFrameRms,
    overallRms,
  };
}

/**
 * Gate executed before Whisper/cleanup to avoid burning STT cycles or flashing
 * "Transcribiendo" on accidental taps or silent recordings.
 */
export function evaluateSpeechGate(
  samples16k: Float32Array | readonly number[],
  durationMs: number,
): SpeechGateDecision {
  return evaluateSpeechGateWithMetrics(samples16k, durationMs).decision;
}

export function evaluateSpeechGateWithMetrics(
  samples16k: Float32Array | readonly number[],
  durationMs: number,
): SpeechGateEvaluation {
  const metrics = analyzeSpeechEnergy(samples16k, durationMs);
  if (durationMs < MIN_RECORDING_DURATION_MS) {
    return { decision: "too_short", metrics };
  }
  if (samples16k.length === 0) {
    return { decision: "silence", metrics };
  }
  if (
    metrics.maxFrameRms < SILENCE_FRAME_RMS_THRESHOLD ||
    metrics.peak < SILENCE_PEAK_THRESHOLD
  ) {
    return { decision: "silence", metrics };
  }
  return { decision: "proceed", metrics };
}

/**
 * Exact HUD acoustic meter curve from capture.rs:
 * maps typical speech RMS (0.005..0.22) smoothly into 0.0..1.0.
 */
export function computeHudAudioLevel(rms: number): number {
  if (!Number.isFinite(rms) || rms <= 0) return 0;
  const normalized = Math.pow(rms * 6.5, 0.75);
  return Math.min(1, Math.max(0, normalized));
}

export function downmixToMono(
  interleaved: Float32Array | readonly number[],
  channels: number,
): Float32Array {
  if (channels <= 1) {
    return Float32Array.from(interleaved);
  }
  const frames = Math.floor(interleaved.length / channels);
  const mono = new Float32Array(frames);
  const inv = 1 / channels;
  for (let f = 0; f < frames; f++) {
    let sum = 0;
    const base = f * channels;
    for (let c = 0; c < channels; c++) {
      sum += interleaved[base + c]!;
    }
    mono[f] = sum * inv;
  }
  return mono;
}

export function resampleLinear(
  input: Float32Array | readonly number[],
  fromRate: number,
  toRate: number,
): Float32Array {
  if (input.length === 0 || fromRate <= 0 || toRate <= 0) {
    return new Float32Array(0);
  }
  if (fromRate === toRate) {
    return Float32Array.from(input);
  }
  const ratio = fromRate / toRate;
  const outLen = Math.floor(input.length / ratio);
  const output = new Float32Array(outLen);
  for (let i = 0; i < outLen; i++) {
    const srcPos = i * ratio;
    const idx = Math.floor(srcPos);
    const frac = srcPos - idx;
    const a = input[idx]!;
    const b = idx + 1 < input.length ? input[idx + 1]! : a;
    output[i] = a + (b - a) * frac;
  }
  return output;
}
