"use client";

import type { ProgressInfo, SpeechToText } from "runonweb/stt";

export const WEB_WHISPER_MODEL = "onnx-community/whisper-tiny";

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

  get isLoaded(): boolean {
    return this.instance !== null && this.resolvedDevice !== null;
  }

  get device(): "webgpu" | "wasm" | null {
    return this.resolvedDevice;
  }

  subscribe(listener: (info: WebSttProgress) => void): () => void {
    this.listeners.add(listener);
    return () => {
      this.listeners.delete(listener);
    };
  }

  private emit(info: WebSttProgress) {
    for (const listener of this.listeners) {
      listener(info);
    }
  }

  async ensureLoaded(): Promise<SpeechToText> {
    if (this.instance && this.resolvedDevice) {
      return this.instance;
    }
    if (this.loadingPromise) {
      return this.loadingPromise;
    }

    this.loadingPromise = (async () => {
      this.emit({ status: "loading", progress: 2 });
      const { SpeechToText: SpeechToTextCtor } = await import("runonweb/stt");
      const stt = new SpeechToTextCtor({
        model: WEB_WHISPER_MODEL,
        device: "auto",
        onProgress: (info: ProgressInfo) => {
          const pct =
            typeof info.progress === "number"
              ? Math.max(0, Math.min(100, Math.round(info.progress)))
              : info.status === "ready" || info.status === "done"
                ? 100
                : 0;
          this.emit({
            status: info.status,
            progress: pct,
            file: info.file,
          });
        },
      });
      await stt.load();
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
  }
}

export const webWhisperEngine = new BrowserWhisperEngine();
