"use client";

import type { ProgressInfo, SpeechToText } from "runonweb/stt";

export const WEB_WHISPER_MODEL = "onnx-community/whisper-tiny";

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
  status: string;
  progress: number;
  file?: string;
}

class BrowserWhisperEngine {
  private instance: SpeechToText | null = null;
  private loadingPromise: Promise<SpeechToText> | null = null;
  private resolvedDevice: "webgpu" | "wasm" | null = null;
  private listeners = new Set<(info: WebSttProgress) => void>();
  private lastProgress = 0;

  get isLoaded(): boolean {
    return this.instance !== null && this.resolvedDevice !== null;
  }

  get device(): "webgpu" | "wasm" | null {
    return this.resolvedDevice;
  }

  get progress(): number {
    return this.lastProgress;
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

  private createProgressTracker() {
    const onnxFiles = new Map<string, { loaded: number; total: number }>();
    const metaFiles = new Map<string, { loaded: number; total: number }>();
    let finished = false;
    let highest = 2;

    const tracker = (info: ProgressInfo) => {
      if (finished) return;
      if (info.status === "transcribing") return;

      if (info.status === "ready") {
        // Wait until ensureLoaded() sets resolvedDevice before emitting final "ready"
        highest = Math.max(highest, 99);
        this.emit({ status: "downloading", progress: highest, file: info.file });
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
          // Allow recalculation if a second ONNX file just registered, but keep smooth progress
          highest = onnxFiles.size === 1 ? Math.max(highest, pct) : pct;
          this.emit({ status: "downloading", progress: Math.max(8, highest), file: info.file });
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
          this.emit({ status: "downloading", progress: pct, file: info.file });
          return;
        }
      }

      if (info.status === "loading" || info.status === "initiate" || info.status === "download") {
        this.emit({ status: "loading", progress: highest, file: info.file });
      }
    };

    return {
      onProgress: tracker,
      markFinished: () => {
        finished = true;
      },
    };
  }

  private async loadWithDevice(
    SpeechToTextCtor: typeof SpeechToText,
    device: "auto" | "wasm",
    onProgress: (info: ProgressInfo) => void,
  ): Promise<SpeechToText> {
    const stt = new SpeechToTextCtor({
      model: WEB_WHISPER_MODEL,
      device,
      onProgress,
    });
    await stt.load();
    return stt;
  }

  async ensureLoaded(): Promise<SpeechToText> {
    if (this.instance && this.resolvedDevice) {
      return this.instance;
    }
    if (this.loadingPromise) {
      return this.loadingPromise;
    }

    this.loadingPromise = (async () => {
      const { onProgress, markFinished } = this.createProgressTracker();
      this.emit({ status: "loading", progress: 2 });

      const { SpeechToText: SpeechToTextCtor } = await import("runonweb/stt");
      let stt: SpeechToText;

      try {
        stt = await this.loadWithDevice(SpeechToTextCtor, "auto", onProgress);
      } catch (autoErr) {
        console.warn("[dicta/webStt] Auto device load failed, retrying with WASM:", autoErr);
        try {
          stt = await this.loadWithDevice(SpeechToTextCtor, "wasm", onProgress);
        } catch (wasmErr) {
          console.error("[dicta/webStt] Whisper model download/load failed:", wasmErr);
          const message =
            wasmErr instanceof Error && wasmErr.message
              ? wasmErr.message
              : "Failed to download or initialize Whisper";
          throw new WebSttError("download", message, { cause: wasmErr });
        }
      }

      markFinished();
      this.instance = stt;
      this.resolvedDevice = stt.device ?? "wasm";
      this.emit({ status: "ready", progress: 100 });
      return stt;
    })();

    try {
      return await this.loadingPromise;
    } catch (err) {
      this.instance = null;
      this.resolvedDevice = null;
      this.lastProgress = 0;
      throw err;
    } finally {
      this.loadingPromise = null;
    }
  }

  async transcribeBlob(
    blob: Blob,
    options: {
      language?: "es" | "en";
      onPartial?: (partial: string) => void;
    } = {},
  ): Promise<{ text: string; device: "webgpu" | "wasm"; elapsedMs: number }> {
    const stt = await this.ensureLoaded();
    const started = performance.now();

    try {
      const result = await stt.transcribe(blob, {
        language: options.language,
        task: "transcribe",
        onPartial: options.onPartial,
      });
      const elapsedMs = Math.max(1, Math.round(performance.now() - started));
      return {
        text: result.text.trim(),
        device: stt.device ?? this.resolvedDevice ?? "wasm",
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
}

export const webWhisperEngine = new BrowserWhisperEngine();
