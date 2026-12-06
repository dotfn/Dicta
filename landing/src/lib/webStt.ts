"use client";

import type { ProgressInfo } from "runonweb/core";
import { TARGET_SAMPLE_RATE } from "@/lib/pipeline/capture";
import {
  dictationLanguageToWhisperCode,
  prepareSamplesForWhisper,
  sanitizeTranscript,
  stripWhisperArtifacts,
  type DictationLanguage,
} from "@/lib/pipeline/sttSanitize";

export type WebWhisperModelId = "base" | "small" | "turbo";

export interface WebWhisperModelSpec {
  id: WebWhisperModelId;
  repo: string;
  label: string;
  sizeHint: string;
}

export const WEB_WHISPER_MODELS: Record<WebWhisperModelId, WebWhisperModelSpec> = {
  base: {
    id: "base",
    repo: "onnx-community/whisper-base",
    label: "Whisper Base",
    sizeHint: "~145 MB",
  },
  small: {
    id: "small",
    repo: "onnx-community/whisper-small",
    label: "Whisper Small",
    sizeHint: "~250–400 MB",
  },
  turbo: {
    id: "turbo",
    repo: "onnx-community/whisper-large-v3-turbo",
    label: "Large v3 Turbo",
    sizeHint: "~560 MB",
  },
};

export const DEFAULT_WEB_MODEL: WebWhisperModelId = "small";

export type WebSttErrorKind = "download" | "transcribe";

export class WebSttError extends Error {
  readonly kind: WebSttErrorKind;

  constructor(kind: WebSttErrorKind, message: string, options?: { cause?: unknown }) {
    super(message, options);
    this.name = "WebSttError";
    this.kind = kind;
  }
}

export interface WebSttProgress {
  modelId: WebWhisperModelId;
  status: string;
  progress: number;
  file?: string;
}

type RawChunk = { text: string; timestamp: [number, number | null] };
type RawResult = { text: string; chunks?: RawChunk[] };

type ASRPipeline = {
  (audio: Float32Array, options?: Record<string, unknown>): Promise<RawResult | RawResult[]>;
  tokenizer?: unknown;
  dispose?: () => Promise<void>;
};

/**
 * Decode recorded audio and resample cleanly to 16 kHz mono using OfflineAudioContext
 * (browser native polyphase anti-aliasing resampler instead of linear interpolation).
 * Returns un-boosted 16 kHz PCM so dicta's exact speech-energy gate can evaluate
 * true microphone levels before gain normalization or Whisper inference.
 */
export async function decodeBlobToPcm16k(blob: Blob): Promise<Float32Array> {
  const arrayBuffer = await blob.arrayBuffer();
  const AudioCtx =
    window.AudioContext ||
    (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;

  const decodeCtx = new AudioCtx();
  let decoded: AudioBuffer;
  try {
    decoded = await decodeCtx.decodeAudioData(arrayBuffer.slice(0));
  } finally {
    await decodeCtx.close().catch(() => {});
  }

  // High-quality anti-aliased resampling + mono downmix via OfflineAudioContext
  const targetLength = Math.max(1, Math.ceil(decoded.duration * TARGET_SAMPLE_RATE));
  const offline = new OfflineAudioContext(1, targetLength, TARGET_SAMPLE_RATE);
  const src = offline.createBufferSource();
  src.buffer = decoded;
  src.connect(offline.destination);
  src.start(0);
  const rendered = await offline.startRendering();
  return new Float32Array(rendered.getChannelData(0));
}

/**
 * Trims dead leading/trailing silence, gently normalizes soft speech peaks,
 * and applies dicta's 1.1 s trailing silence padding for short clips.
 */
function prepareValidatedPcmForWhisper(pcm: Float32Array): Float32Array | null {
  // Trim leading/trailing near-silence while keeping 180 ms natural padding
  const threshold = 0.008;
  const padSamples = Math.round(TARGET_SAMPLE_RATE * 0.18);
  let first = 0;
  let last = pcm.length - 1;
  while (first < pcm.length && Math.abs(pcm[first]!) < threshold) first++;
  while (last > first && Math.abs(pcm[last]!) < threshold) last--;

  const start = first < last ? Math.max(0, first - padSamples) : 0;
  const end = first < last ? Math.min(pcm.length, last + padSamples) : pcm.length;
  const trimmed = pcm.slice(start, end);

  // Gently normalize soft microphone captures to ~-1.5 dBFS without clipping
  let peak = 0;
  for (let i = 0; i < trimmed.length; i++) {
    const a = Math.abs(trimmed[i]!);
    if (a > peak) peak = a;
  }
  if (peak > 0.01 && peak < 0.72) {
    const gain = Math.min(4.5, 0.84 / peak);
    for (let i = 0; i < trimmed.length; i++) {
      trimmed[i] = Math.max(-1, Math.min(1, trimmed[i]! * gain));
    }
  }

  return prepareSamplesForWhisper(trimmed);
}

function selectDtype(
  modelId: WebWhisperModelId,
  device: "webgpu" | "wasm",
  hasF16: boolean,
): string | Record<string, string> {
  if (device === "wasm") {
    return modelId === "turbo" ? "q4" : "q8";
  }
  // WebGPU: keep encoder high precision (fp16) for crisp Spanish phonemes while quantizing decoder
  if (modelId === "base") {
    return hasF16 ? "fp16" : "q4";
  }
  if (modelId === "small") {
    return hasF16
      ? { encoder_model: "fp16", decoder_model_merged: "q4" }
      : { encoder_model: "q4", decoder_model_merged: "q4" };
  }
  // Large v3 Turbo
  return hasF16
    ? { encoder_model: "q4f16", decoder_model_merged: "q4f16" }
    : { encoder_model: "q4", decoder_model_merged: "q4" };
}

class BrowserWhisperEngine {
  private activeModelId: WebWhisperModelId = DEFAULT_WEB_MODEL;
  private loadedModelId: WebWhisperModelId | null = null;
  private pipe: ASRPipeline | null = null;
  private loadingPromise: Promise<ASRPipeline> | null = null;
  private resolvedDevice: "webgpu" | "wasm" | null = null;
  private listeners = new Set<(info: WebSttProgress) => void>();
  private lastProgress = 0;

  get modelId(): WebWhisperModelId {
    return this.activeModelId;
  }

  get isLoaded(): boolean {
    return (
      this.pipe !== null &&
      this.resolvedDevice !== null &&
      this.loadedModelId === this.activeModelId
    );
  }

  get device(): "webgpu" | "wasm" | null {
    return this.isLoaded ? this.resolvedDevice : null;
  }

  get progress(): number {
    return this.lastProgress;
  }

  setModel(nextId: WebWhisperModelId): void {
    if (nextId === this.activeModelId) return;
    this.activeModelId = nextId;
    if (this.loadedModelId !== nextId) {
      const oldPipe = this.pipe;
      this.pipe = null;
      this.loadedModelId = null;
      this.resolvedDevice = null;
      this.lastProgress = 0;
      void oldPipe?.dispose?.().catch(() => {});
    }
  }

  subscribe(listener: (info: WebSttProgress) => void): () => void {
    this.listeners.add(listener);
    return () => {
      this.listeners.delete(listener);
    };
  }

  private emit(info: WebSttProgress) {
    this.lastProgress = info.progress;
    for (const listener of this.listeners) {
      listener(info);
    }
  }

  private createProgressTracker(modelId: WebWhisperModelId) {
    const onnxFiles = new Map<string, { loaded: number; total: number }>();
    const metaFiles = new Map<string, { loaded: number; total: number }>();
    let finished = false;
    let highest = 2;

    const tracker = (info: ProgressInfo) => {
      if (finished) return;
      if (info.status === "transcribing") return;

      if (info.status === "ready") {
        highest = Math.max(highest, 99);
        this.emit({ modelId, status: "downloading", progress: highest, file: info.file });
        return;
      }

      const fileName = info.file ?? "";
      const isOnnx = fileName.endsWith(".onnx") || fileName.includes("/onnx/");
      const bucket = isOnnx ? onnxFiles : metaFiles;

      if (fileName) {
        const prev = bucket.get(fileName);
        if (typeof info.loaded === "number" && typeof info.total === "number" && info.total > 0) {
          bucket.set(fileName, { loaded: info.loaded, total: info.total });
        } else if (info.status === "done" && prev) {
          bucket.set(fileName, { loaded: prev.total, total: prev.total });
        }
      }

      if (onnxFiles.size > 0) {
        let loaded = 0;
        let total = 0;
        for (const entry of onnxFiles.values()) {
          loaded += entry.loaded;
          total += entry.total;
        }
        if (total > 0) {
          const pct = Math.min(99, 8 + Math.round((loaded / total) * 91));
          highest = onnxFiles.size === 1 ? Math.max(highest, pct) : pct;
          this.emit({
            modelId,
            status: "downloading",
            progress: Math.max(8, highest),
            file: info.file,
          });
          return;
        }
      }

      if (metaFiles.size > 0) {
        let loaded = 0;
        let total = 0;
        for (const entry of metaFiles.values()) {
          loaded += entry.loaded;
          total += entry.total;
        }
        if (total > 0) {
          const pct = Math.max(highest, Math.min(8, 2 + Math.round((loaded / total) * 6)));
          highest = pct;
          this.emit({ modelId, status: "downloading", progress: pct, file: info.file });
          return;
        }
      }

      if (info.status === "loading" || info.status === "initiate" || info.status === "download") {
        this.emit({ modelId, status: "loading", progress: highest, file: info.file });
      }
    };

    return {
      onProgress: tracker,
      markFinished: () => {
        finished = true;
      },
    };
  }

  async ensureLoaded(targetModelId?: WebWhisperModelId): Promise<ASRPipeline> {
    if (targetModelId) {
      this.setModel(targetModelId);
    }
    const modelId = this.activeModelId;
    if (this.pipe && this.resolvedDevice && this.loadedModelId === modelId) {
      return this.pipe;
    }
    if (this.loadingPromise) {
      return this.loadingPromise;
    }

    const spec = WEB_WHISPER_MODELS[modelId];

    this.loadingPromise = (async () => {
      const { onProgress, markFinished } = this.createProgressTracker(modelId);
      this.emit({ modelId, status: "loading", progress: 2 });

      const [core, transformers] = await Promise.all([
        import("runonweb/core"),
        import("@huggingface/transformers"),
      ]);

      const { resolveDevice, supportsShaderF16, toProgressInfo } = core;
      const { pipeline, env } = transformers;

      const wasm = env.backends?.onnx?.wasm;
      if (wasm && !globalThis.crossOriginIsolated) {
        wasm.numThreads = 1;
      }
      env.allowLocalModels = false;
      env.allowRemoteModels = true;

      const preferredDevice = await resolveDevice("auto");
      const hasF16 = preferredDevice === "webgpu" ? await supportsShaderF16() : false;

      const attempts: Array<{ device: "webgpu" | "wasm"; dtype: string | Record<string, string> }> =
        preferredDevice === "webgpu"
          ? [
              { device: "webgpu", dtype: selectDtype(modelId, "webgpu", hasF16) },
              { device: "wasm", dtype: selectDtype(modelId, "wasm", false) },
            ]
          : [{ device: "wasm", dtype: selectDtype(modelId, "wasm", false) }];

      let loadedPipe: ASRPipeline | null = null;
      let usedDevice: "webgpu" | "wasm" = "wasm";
      let lastErr: unknown;

      for (const attempt of attempts) {
        try {
          const p = await pipeline("automatic-speech-recognition" as never, spec.repo, {
            device: attempt.device as never,
            dtype: attempt.dtype as never,
            progress_callback: (data: Record<string, unknown>) => {
              onProgress(toProgressInfo(data));
            },
          });
          loadedPipe = p as unknown as ASRPipeline;
          usedDevice = attempt.device;
          break;
        } catch (err) {
          lastErr = err;
          console.warn(
            `[dicta/webStt] Failed loading ${spec.repo} on ${attempt.device}, trying fallback:`,
            err,
          );
        }
      }

      if (!loadedPipe) {
        const message =
          lastErr instanceof Error && lastErr.message
            ? lastErr.message
            : "Failed to download or initialize Whisper";
        throw new WebSttError("download", message, { cause: lastErr });
      }

      markFinished();
      this.pipe = loadedPipe;
      this.loadedModelId = modelId;
      this.resolvedDevice = usedDevice;
      this.emit({ modelId, status: "ready", progress: 100 });
      return loadedPipe;
    })();

    try {
      return await this.loadingPromise;
    } catch (err) {
      this.pipe = null;
      this.loadedModelId = null;
      this.resolvedDevice = null;
      this.lastProgress = 0;
      throw err;
    } finally {
      this.loadingPromise = null;
    }
  }

  async transcribePcm16k(
    rawPcm16k: Float32Array,
    options: {
      language?: DictationLanguage;
      modelId?: WebWhisperModelId;
      onPartial?: (partial: string) => void;
    } = {},
  ): Promise<{ text: string; device: "webgpu" | "wasm"; elapsedMs: number }> {
    const prepared = prepareValidatedPcmForWhisper(rawPcm16k);
    if (!prepared) {
      return {
        text: "",
        device: this.resolvedDevice ?? "wasm",
        elapsedMs: 0,
      };
    }

    const pipe = await this.ensureLoaded(options.modelId);
    const started = performance.now();

    try {
      const whisperLang = dictationLanguageToWhisperCode(options.language ?? "auto");

      let streamed = "";
      let streamer: unknown;
      if (options.onPartial && pipe.tokenizer) {
        const { WhisperTextStreamer } = await import("@huggingface/transformers");
        let acc = "";
        streamer = new WhisperTextStreamer(pipe.tokenizer as never, {
          skip_prompt: true,
          skip_special_tokens: true,
          callback_function: (piece: string) => {
            acc += piece;
            const next = sanitizeTranscript(acc);
            if (next) {
              streamed = next;
              options.onPartial?.(next);
            }
          },
        });
      }

      const callOptions: Record<string, unknown> = {
        task: "transcribe",
        chunk_length_s: 30,
        stride_length_s: 5,
        return_timestamps: false,
        force_full_sequences: false,
        ...(whisperLang ? { language: whisperLang } : {}),
        ...(streamer ? { streamer } : {}),
      };

      const raw = await pipe(prepared, callOptions);

      const items = Array.isArray(raw) ? raw : [raw];
      const parts = items
        .map((item) => stripWhisperArtifacts(item.text ?? ""))
        .filter(Boolean);
      const joined = parts.join(" ").replace(/\s+/g, " ").trim();
      const finalText = sanitizeTranscript(joined || streamed);

      const elapsedMs = Math.max(1, Math.round(performance.now() - started));
      return {
        text: finalText,
        device: this.resolvedDevice ?? "wasm",
        elapsedMs,
      };
    } catch (err) {
      console.error("[dicta/webStt] Whisper transcription failed:", err);
      const message =
        err instanceof Error && err.message
          ? err.message
          : "Failed to transcribe recorded audio";
      throw new WebSttError("transcribe", message, { cause: err });
    }
  }

  async transcribeBlob(
    blob: Blob,
    options: {
      language?: DictationLanguage;
      modelId?: WebWhisperModelId;
      onPartial?: (partial: string) => void;
    } = {},
  ): Promise<{ text: string; device: "webgpu" | "wasm"; elapsedMs: number }> {
    const pcm16k = await decodeBlobToPcm16k(blob);
    return this.transcribePcm16k(pcm16k, options);
  }
}

export const webWhisperEngine = new BrowserWhisperEngine();
