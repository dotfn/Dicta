"use client";

import { useCallback, useEffect, useRef, useState } from "react";
import {
  Check,
  Copy,
  Download,
  Globe,
  History,
  Loader2,
  Mic,
  Play,
  RotateCcw,
  Sparkles,
} from "lucide-react";
import { HudCapsule, type HudLivePhase } from "@/components/HudCapsule";
import { SpatialStage } from "@/components/SpatialStage";
import {
  runCleanupPipeline,
  type CleanupLevel,
  type CleanupSource,
} from "@/lib/cleanup";
import { COPY, type Locale, type QuickUtterance } from "@/lib/i18n";
import {
  computeHudAudioLevel,
  evaluateSpeechGateWithMetrics,
  MIN_RECORDING_DURATION_MS,
} from "@/lib/pipeline/capture";
import { computeCursorInsertion } from "@/lib/pipeline/inject";
import {
  sanitizeTranscript,
  type DictationLanguage,
} from "@/lib/pipeline/sttSanitize";
import {
  decodeBlobToPcm16k,
  DEFAULT_WEB_MODEL,
  WEB_WHISPER_MODELS,
  WebSttError,
  webWhisperEngine,
  type WebWhisperModelId,
} from "@/lib/webStt";

type TriggerMode = "hold" | "toggle";
type IdleHudMode = "hidden" | "minimal_bar";

interface PipelineMetrics {
  recordMs: number;
  sttMs: number;
  cleanupMs: number;
  totalMs: number;
}

interface DictationRecord {
  id: string;
  timeLabel: string;
  rawText: string;
  finalText: string;
  cleanupSource: CleanupSource;
  metrics: PipelineMetrics;
}

interface LiveDictaWorkspaceProps {
  locale: Locale;
}

const CLEANUP_LEVELS: CleanupLevel[] = ["off", "light", "medium"];
const DICTATION_LANGS: DictationLanguage[] = ["auto", "es", "en"];
const WEB_MODEL_IDS: WebWhisperModelId[] = ["base", "small", "turbo"];
const MAX_HISTORY_RECORDS = 10;

function formatTimeLabel(locale: Locale): string {
  try {
    return new Intl.DateTimeFormat(locale === "es" ? "es-AR" : "en-US", {
      hour: "2-digit",
      minute: "2-digit",
      second: "2-digit",
      hour12: false,
    }).format(new Date());
  } catch {
    return "";
  }
}

export function LiveDictaWorkspace({ locale }: LiveDictaWorkspaceProps) {
  const t = COPY[locale].workspace;

  const [note, setNote] = useState<string>(COPY[locale].workspace.initialNote);
  const [triggerMode, setTriggerMode] = useState<TriggerMode>("hold");
  const [dictationLang, setDictationLang] = useState<DictationLanguage>(locale);
  const [langPinnedByUser, setLangPinnedByUser] = useState(false);
  const [cleanupLevel, setCleanupLevel] = useState<CleanupLevel>("medium");
  const [idleMode, setIdleMode] = useState<IdleHudMode>("minimal_bar");

  // Default to a live breathing HUD capsule until the user interacts so the iconic pill is immediately visible
  const [hasInteracted, setHasInteracted] = useState(false);
  const [phase, setPhase] = useState<HudLivePhase>("recording");
  const [hudLabel, setHudLabel] = useState<string>(COPY[locale].workspace.listening);
  const [audioLevel, setAudioLevel] = useState<number | null>(null);
  const [keyPressed, setKeyPressed] = useState(false);
  const [pastedFlash, setPastedFlash] = useState(false);
  const [editorFocused, setEditorFocused] = useState(false);
  const [copied, setCopied] = useState(false);
  const [copiedRecordId, setCopiedRecordId] = useState<string | null>(null);

  const [partialText, setPartialText] = useState<string>("");
  const [lastRecord, setLastRecord] = useState<DictationRecord | null>(null);
  const [history, setHistory] = useState<DictationRecord[]>([]);
  const [historyOpen, setHistoryOpen] = useState(false);

  const [selectedModel, setSelectedModel] = useState<WebWhisperModelId>(DEFAULT_WEB_MODEL);
  const [modelStatus, setModelStatus] = useState<"idle" | "loading" | "ready" | "error">("idle");
  const [modelProgress, setModelProgress] = useState<number>(0);
  const [modelDevice, setModelDevice] = useState<"webgpu" | "wasm" | null>(null);

  const textareaRef = useRef<HTMLTextAreaElement>(null);
  const mediaStreamRef = useRef<MediaStream | null>(null);
  const mediaRecorderRef = useRef<MediaRecorder | null>(null);
  const audioChunksRef = useRef<Blob[]>([]);
  const audioCtxRef = useRef<AudioContext | null>(null);
  const meterRafRef = useRef<number>(0);
  const recordStartedAtRef = useRef<number>(0);
  const isRecordingRef = useRef<boolean>(false);
  const captureCancelledRef = useRef<boolean>(false);
  const isBusyRef = useRef<boolean>(false);
  const resetTimerRef = useRef<number>(0);
  const scriptTimersRef = useRef<number[]>([]);
  const lastInjectionRef = useRef<{ text: string; atMs: number } | null>(null);

  // Keep initial sample note, dictation default & resting HUD label synced with active locale before user edits
  const prevLocaleRef = useRef<Locale>(locale);
  useEffect(() => {
    const prevLocale = prevLocaleRef.current;
    if (prevLocale !== locale) {
      setNote((current) =>
        current === COPY[prevLocale].workspace.initialNote
          ? COPY[locale].workspace.initialNote
          : current,
      );
      if (!langPinnedByUser) {
        setDictationLang(locale);
      }
      if (!hasInteracted) {
        setHudLabel(COPY[locale].workspace.listening);
      }
      prevLocaleRef.current = locale;
    }
  }, [locale, hasInteracted, langPinnedByUser]);

  useEffect(() => {
    const unsub = webWhisperEngine.subscribe((info) => {
      if (info.modelId !== webWhisperEngine.modelId) return;
      if (info.status === "ready") {
        setModelStatus("ready");
        setModelProgress(100);
        setModelDevice(webWhisperEngine.device);
      } else if (info.status === "loading" || info.status === "downloading" || info.status === "progress") {
        setModelStatus("loading");
        setModelProgress(info.progress);
      }
    });
    return unsub;
  }, []);

  const handleModelChange = (nextModel: WebWhisperModelId) => {
    if (nextModel === selectedModel || isRecordingRef.current || isBusyRef.current) return;
    setSelectedModel(nextModel);
    webWhisperEngine.setModel(nextModel);
    if (webWhisperEngine.isLoaded) {
      setModelStatus("ready");
      setModelProgress(100);
      setModelDevice(webWhisperEngine.device);
    } else {
      setModelStatus("idle");
      setModelProgress(0);
      setModelDevice(null);
    }
  };

  const clearScheduled = useCallback(() => {
    window.clearTimeout(resetTimerRef.current);
    for (const id of scriptTimersRef.current) {
      window.clearTimeout(id);
    }
    scriptTimersRef.current = [];
  }, []);

  const stopMeterAndStream = useCallback(() => {
    if (meterRafRef.current) {
      window.cancelAnimationFrame(meterRafRef.current);
      meterRafRef.current = 0;
    }
    if (audioCtxRef.current) {
      void audioCtxRef.current.close().catch(() => {});
      audioCtxRef.current = null;
    }
    if (mediaStreamRef.current) {
      for (const track of mediaStreamRef.current.getTracks()) {
        track.stop();
      }
      mediaStreamRef.current = null;
    }
    setAudioLevel(null);
  }, []);

  useEffect(() => {
    return () => {
      clearScheduled();
      stopMeterAndStream();
    };
  }, [clearScheduled, stopMeterAndStream]);

  const scheduleReturnToIdle = useCallback(
    (delayMs = 2600) => {
      window.clearTimeout(resetTimerRef.current);
      resetTimerRef.current = window.setTimeout(() => {
        if (!isRecordingRef.current && !isBusyRef.current) {
          setPhase(idleMode === "hidden" ? "hidden" : "minimal_bar");
          setHudLabel(t.ready);
        }
      }, delayMs);
    },
    [idleMode, t.ready],
  );

  // Reflect idleMode toggle immediately when resting after interaction
  useEffect(() => {
    if (hasInteracted && !isRecordingRef.current && !isBusyRef.current && (phase === "hidden" || phase === "minimal_bar")) {
      setPhase(idleMode === "hidden" ? "hidden" : "minimal_bar");
    }
  }, [idleMode, hasInteracted, phase]);

  const insertAtCursor = useCallback((textToInsert: string) => {
    const clean = textToInsert.trim();
    if (!clean) return;
    const el = textareaRef.current;

    setNote((prev) => {
      const isFocused = el ? document.activeElement === el : false;
      const rawStart = el?.selectionStart ?? prev.length;
      const rawEnd = el?.selectionEnd ?? prev.length;
      const start = !isFocused && rawStart === 0 && rawEnd === 0 ? prev.length : rawStart;
      const end = !isFocused && rawStart === 0 && rawEnd === 0 ? prev.length : rawEnd;

      const { nextText, nextCaret } = computeCursorInsertion(
        prev,
        start,
        end,
        clean,
        lastInjectionRef.current,
        Date.now(),
      );

      lastInjectionRef.current = { text: clean, atMs: Date.now() };

      if (el) {
        window.requestAnimationFrame(() => {
          el.selectionStart = nextCaret;
          el.selectionEnd = nextCaret;
        });
      }
      return nextText;
    });

    setPastedFlash(true);
    window.setTimeout(() => setPastedFlash(false), 650);
  }, []);

  const pushRecord = useCallback((record: DictationRecord) => {
    setLastRecord(record);
    setHistory((prev) => [record, ...prev].slice(0, MAX_HISTORY_RECORDS));
  }, []);

  const handlePreloadModel = async () => {
    if (modelStatus === "loading" || modelStatus === "ready") return;
    setHasInteracted(true);
    setModelStatus("loading");
    setPhase("loading");
    setHudLabel(t.loadingModel(2));
    try {
      await webWhisperEngine.ensureLoaded(selectedModel);
      setModelStatus("ready");
      setModelDevice(webWhisperEngine.device);
      setPhase(idleMode === "hidden" ? "hidden" : "minimal_bar");
      setHudLabel(t.ready);
    } catch {
      setModelStatus("error");
      setPhase("error");
      setHudLabel(t.modelError);
      scheduleReturnToIdle(3200);
    }
  };

  const startVoiceCapture = useCallback(async () => {
    if (isRecordingRef.current || isBusyRef.current) return;
    clearScheduled();
    setHasInteracted(true);
    setPartialText("");
    setKeyPressed(true);
    captureCancelledRef.current = false;

    if (
      typeof navigator === "undefined" ||
      !navigator.mediaDevices?.getUserMedia ||
      typeof MediaRecorder === "undefined"
    ) {
      setKeyPressed(false);
      setPhase("error");
      setHudLabel(t.micUnavailable);
      scheduleReturnToIdle(3200);
      return;
    }

    try {
      const stream = await navigator.mediaDevices.getUserMedia({
        audio: {
          echoCancellation: true,
          noiseSuppression: true,
          autoGainControl: true,
          channelCount: 1,
        },
      });
      if (captureCancelledRef.current) {
        for (const track of stream.getTracks()) {
          track.stop();
        }
        setKeyPressed(false);
        return;
      }
      mediaStreamRef.current = stream;

      // Start model download quietly in background if not yet cached
      if (!webWhisperEngine.isLoaded) {
        setModelStatus("loading");
        void webWhisperEngine.ensureLoaded(selectedModel).catch(() => {
          setModelStatus("error");
        });
      }

      // Live RMS audio metering using dicta's exact capture.rs curve: clamp((rms * 6.5)^0.75, 0, 1)
      const AudioCtx =
        window.AudioContext ||
        (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
      const audioCtx = new AudioCtx();
      audioCtxRef.current = audioCtx;
      const source = audioCtx.createMediaStreamSource(stream);
      const analyser = audioCtx.createAnalyser();
      analyser.fftSize = 256;
      source.connect(analyser);
      const dataArray = new Float32Array(analyser.fftSize);

      const updateMeter = () => {
        if (!isRecordingRef.current) return;
        analyser.getFloatTimeDomainData(dataArray);
        let sumSq = 0;
        for (let i = 0; i < dataArray.length; i++) {
          const s = dataArray[i]!;
          sumSq += s * s;
        }
        const rms = Math.sqrt(sumSq / dataArray.length);
        setAudioLevel(computeHudAudioLevel(rms));
        meterRafRef.current = window.requestAnimationFrame(updateMeter);
      };

      const preferredTypes = [
        "audio/webm;codecs=opus",
        "audio/webm",
        "audio/mp4",
      ];
      const mimeType = preferredTypes.find((mt) =>
        MediaRecorder.isTypeSupported(mt),
      );
      const recorder = mimeType
        ? new MediaRecorder(stream, { mimeType })
        : new MediaRecorder(stream);

      audioChunksRef.current = [];
      recorder.ondataavailable = (ev) => {
        if (ev.data && ev.data.size > 0) {
          audioChunksRef.current.push(ev.data);
        }
      };

      mediaRecorderRef.current = recorder;
      recordStartedAtRef.current = performance.now();
      isRecordingRef.current = true;
      setPhase("recording");
      setHudLabel(t.listening);
      recorder.start(100);
      meterRafRef.current = window.requestAnimationFrame(updateMeter);
    } catch (err) {
      setKeyPressed(false);
      isRecordingRef.current = false;
      stopMeterAndStream();
      setPhase("error");
      const errName = err instanceof DOMException ? err.name : "";
      setHudLabel(
        errName === "NotFoundError" || errName === "DevicesNotFoundError"
          ? t.micUnavailable
          : t.micDenied,
      );
      scheduleReturnToIdle(3200);
    }
  }, [clearScheduled, scheduleReturnToIdle, selectedModel, stopMeterAndStream, t.listening, t.micDenied, t.micUnavailable]);

  const stopVoiceCapture = useCallback(async () => {
    if (!isRecordingRef.current) {
      captureCancelledRef.current = true;
      setKeyPressed(false);
      return;
    }
    isRecordingRef.current = false;
    setKeyPressed(false);

    const recordMs = Math.round(performance.now() - recordStartedAtRef.current);
    const recorder = mediaRecorderRef.current;
    mediaRecorderRef.current = null;

    const blob = await new Promise<Blob>((resolve) => {
      if (!recorder || recorder.state === "inactive") {
        resolve(new Blob(audioChunksRef.current));
        return;
      }
      recorder.onstop = () => {
        resolve(
          new Blob(audioChunksRef.current, {
            type: recorder.mimeType || "audio/webm",
          }),
        );
      };
      recorder.stop();
    });

    stopMeterAndStream();

    // Fast path for accidental micro-taps (< 250 ms) matching capture.rs MIN_RECORDING_DURATION_MS
    if (recordMs < MIN_RECORDING_DURATION_MS || blob.size < 256) {
      setPhase("error");
      setHudLabel(t.tooShortGate);
      scheduleReturnToIdle(1800);
      return;
    }

    isBusyRef.current = true;
    const pipelineStart = performance.now();
    try {
      // Decode un-boosted 16 kHz PCM and evaluate dicta's windowed speech-energy gate
      // BEFORE loading/running Whisper so room noise & silent taps never burn inference.
      const rawPcm16k = await decodeBlobToPcm16k(blob);
      const gate = evaluateSpeechGateWithMetrics(rawPcm16k, recordMs);
      if (gate.decision === "too_short" || gate.decision === "silence") {
        setPhase("error");
        setHudLabel(gate.decision === "too_short" ? t.tooShortGate : t.silenceGate);
        scheduleReturnToIdle(2000);
        return;
      }

      if (!webWhisperEngine.isLoaded) {
        setModelStatus("loading");
        setPhase("loading");
        setHudLabel(t.loadingModel(Math.max(2, webWhisperEngine.progress)));
        await webWhisperEngine.ensureLoaded(selectedModel);
        setModelStatus("ready");
        setModelDevice(webWhisperEngine.device);
      }

      setPhase("transcribing");
      setHudLabel(t.transcribing);

      const { text: sanitizedStt, elapsedMs: sttMs } =
        await webWhisperEngine.transcribePcm16k(rawPcm16k, {
          language: dictationLang,
          modelId: selectedModel,
          onPartial: (partial) => setPartialText(partial),
        });

      setPartialText("");
      if (!sanitizedStt) {
        setPhase("error");
        setHudLabel(t.noSpeech);
        scheduleReturnToIdle(2200);
        return;
      }

      const cleanup = runCleanupPipeline(sanitizedStt, cleanupLevel);
      if (cleanupLevel !== "off" && cleanup.text !== sanitizedStt) {
        setPhase("cleaning");
        setHudLabel(t.cleaning);
        await new Promise((r) => window.setTimeout(r, 150));
      }

      if (!cleanup.text.trim()) {
        setPhase("error");
        setHudLabel(t.noSpeech);
        scheduleReturnToIdle(2000);
        return;
      }

      insertAtCursor(cleanup.text);
      const totalMs = Math.max(1, Math.round(performance.now() - pipelineStart));
      const processMs = sttMs + cleanup.elapsedMs;

      pushRecord({
        id: `${Date.now()}-${Math.random().toString(36).slice(2, 7)}`,
        timeLabel: formatTimeLabel(locale),
        rawText: sanitizedStt,
        finalText: cleanup.text,
        cleanupSource: cleanup.source,
        metrics: {
          recordMs,
          sttMs,
          cleanupMs: cleanup.elapsedMs,
          totalMs,
        },
      });

      setPhase("done");
      setHudLabel(t.pastedMs(processMs));
      scheduleReturnToIdle(3200);
    } catch (err) {
      setPartialText("");
      setPhase("error");
      const isDownloadError =
        !webWhisperEngine.isLoaded ||
        (err instanceof WebSttError && err.kind === "download");
      if (isDownloadError) {
        setModelStatus("error");
        setHudLabel(t.modelError);
      } else {
        setHudLabel(t.transcribeError);
      }
      scheduleReturnToIdle(3600);
    } finally {
      isBusyRef.current = false;
    }
  }, [
    cleanupLevel,
    dictationLang,
    insertAtCursor,
    locale,
    pushRecord,
    scheduleReturnToIdle,
    selectedModel,
    stopMeterAndStream,
    t,
  ]);

  // Keep loading HUD label synced with model download progress
  useEffect(() => {
    if (phase === "loading") {
      setHudLabel(t.loadingModel(modelProgress));
    }
  }, [modelProgress, phase, t]);

  // Tactile keyboard shortcut: hold Option/Alt (>180ms) to dictate without misfiring on Alt+key combos
  useEffect(() => {
    let holdIntentTimer = 0;

    const cancelIntent = () => {
      if (holdIntentTimer) {
        window.clearTimeout(holdIntentTimer);
        holdIntentTimer = 0;
      }
    };

    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== "Alt") {
        cancelIntent();
        return;
      }
      if (event.repeat || event.metaKey || event.ctrlKey || event.shiftKey) return;
      if (triggerMode === "hold") {
        cancelIntent();
        holdIntentTimer = window.setTimeout(() => {
          holdIntentTimer = 0;
          void startVoiceCapture();
        }, 180);
      }
    };
    const onKeyUp = (event: KeyboardEvent) => {
      if (event.key !== "Alt") return;
      cancelIntent();
      if (triggerMode === "hold" && isRecordingRef.current) {
        void stopVoiceCapture();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    window.addEventListener("keyup", onKeyUp);
    window.addEventListener("blur", cancelIntent);
    return () => {
      cancelIntent();
      window.removeEventListener("keydown", onKeyDown);
      window.removeEventListener("keyup", onKeyUp);
      window.removeEventListener("blur", cancelIntent);
    };
  }, [startVoiceCapture, stopVoiceCapture, triggerMode]);

  // Spoken-phrase playback running the real sanitizeTranscript -> runCleanupPipeline -> computeCursorInsertion stages
  const runSpokenPhrase = (utterance: QuickUtterance) => {
    if (isRecordingRef.current || isBusyRef.current) return;
    clearScheduled();
    setHasInteracted(true);
    isBusyRef.current = true;
    setKeyPressed(true);
    setPhase("recording");
    setHudLabel(t.listening);
    setAudioLevel(null);

    const sanitized = sanitizeTranscript(utterance.raw);

    const t1 = window.setTimeout(() => {
      setKeyPressed(false);
      setPhase("transcribing");
      setHudLabel(t.transcribing);
      setPartialText(sanitized.slice(0, Math.floor(sanitized.length * 0.55)) + "…");
    }, 820);

    const t2 = window.setTimeout(() => {
      setPartialText("");
      if (cleanupLevel !== "off") {
        setPhase("cleaning");
        setHudLabel(t.cleaning);
      }
    }, 1360);

    const t3 = window.setTimeout(() => {
      const cleanup = runCleanupPipeline(sanitized, cleanupLevel);
      insertAtCursor(cleanup.text);
      const sttMs = 198;
      const processMs = sttMs + cleanup.elapsedMs;

      pushRecord({
        id: `${Date.now()}-${Math.random().toString(36).slice(2, 7)}`,
        timeLabel: formatTimeLabel(locale),
        rawText: sanitized,
        finalText: cleanup.text,
        cleanupSource: cleanup.source,
        metrics: {
          recordMs: 820,
          sttMs,
          cleanupMs: cleanup.elapsedMs,
          totalMs: processMs,
        },
      });

      setPhase("done");
      setHudLabel(t.pastedMs(processMs));
      isBusyRef.current = false;
      scheduleReturnToIdle(3200);
    }, cleanupLevel === "off" ? 1420 : 1780);

    scriptTimersRef.current = [t1, t2, t3];
  };

  const handleCopy = async () => {
    if (!note.trim()) return;
    try {
      await navigator.clipboard.writeText(note);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1600);
    } catch {
      // Ignore clipboard rejection in restricted contexts
    }
  };

  const handleCopyRecord = async (record: DictationRecord) => {
    try {
      await navigator.clipboard.writeText(record.finalText);
      setCopiedRecordId(record.id);
      window.setTimeout(() => {
        setCopiedRecordId((curr) => (curr === record.id ? null : curr));
      }, 1400);
    } catch {
      // Ignore clipboard rejection in restricted contexts
    }
  };

  const isActiveRecording = phase === "recording" && hasInteracted;

  return (
    <section
      id="workspace"
      className="l-ws-wrap"
      aria-label={t.regionAria}
    >
      <SpatialStage className="l-ws-stage" maxTilt={2.6} paused={editorFocused}>
        <div className="l-ws-backdrop">
          <div className="l-spatial__glare" aria-hidden="true" />

          {/* Mid Z-plane: interactive macOS writing window */}
          <div className={`l-ws-window ${pastedFlash ? "is-pasted" : ""}`}>
            <div className="l-ws-toolbar">
              <div className="l-ws-toolbar__left">
                <img
                  src="/media/app-icon-88.webp"
                  srcSet="/media/app-icon-44.webp 1x, /media/app-icon-88.webp 2x"
                  alt=""
                  width={22}
                  height={22}
                  className="l-ws-toolbar__icon"
                />
                <span className="l-ws-toolbar__title">{t.docTitle}</span>
              </div>

              <div className="l-ws-toolbar__actions">
                <button
                  type="button"
                  className={`l-ws-mini-btn ${historyOpen ? "is-active" : ""}`}
                  aria-expanded={historyOpen}
                  disabled={history.length === 0}
                  onClick={() => setHistoryOpen((open) => !open)}
                >
                  <History size={14} strokeWidth={2} aria-hidden="true" />
                  <span className="l-ws-mono-num">{t.historyBtn(history.length)}</span>
                </button>
                <button
                  type="button"
                  className="l-ws-mini-btn"
                  onClick={handleCopy}
                >
                  {copied ? (
                    <Check size={14} strokeWidth={2.4} aria-hidden="true" />
                  ) : (
                    <Copy size={14} strokeWidth={2} aria-hidden="true" />
                  )}
                  <span className="l-label-stack">
                    <span className={copied ? "is-hidden" : ""} aria-hidden={copied || undefined}>
                      {t.copy}
                    </span>
                    <span className={copied ? "" : "is-hidden"} aria-hidden={!copied || undefined}>
                      {t.copied}
                    </span>
                  </span>
                </button>
                <button
                  type="button"
                  className="l-ws-mini-btn"
                  onClick={() => {
                    setNote("");
                    setLastRecord(null);
                    lastInjectionRef.current = null;
                    textareaRef.current?.focus();
                  }}
                >
                  <RotateCcw size={14} strokeWidth={2} aria-hidden="true" />
                  <span>{t.clear}</span>
                </button>
              </div>
            </div>

            <div className="l-ws-editor-body">
              <textarea
                ref={textareaRef}
                value={note}
                onChange={(e) => setNote(e.target.value)}
                onFocus={() => setEditorFocused(true)}
                onBlur={() => setEditorFocused(false)}
                placeholder={t.docPlaceholder}
                aria-label={t.docAria}
                rows={4}
                className="l-ws-textarea"
              />

              {/* Permanent fixed-height status slot prevents layout shift across partial / diff / idle states */}
              <div className="l-ws-status-slot" aria-live="polite">
                {partialText ? (
                  <div className="l-ws-diff-bar l-ws-diff-bar--partial">
                    <Sparkles size={14} strokeWidth={2} className="l-ws-diff-bar__icon" aria-hidden="true" />
                    <p className="l-ws-partial">{partialText}</p>
                  </div>
                ) : lastRecord ? (
                  <div className="l-ws-diff-bar">
                    <Sparkles size={14} strokeWidth={2} className="l-ws-diff-bar__icon" aria-hidden="true" />
                    <div className="l-ws-diff-bar__content">
                      <div className="l-ws-diff-bar__meta">
                        <span className={`l-ws-source-pill l-ws-source-pill--${lastRecord.cleanupSource}`}>
                          {t.cleanupSourceLabels[lastRecord.cleanupSource]}
                        </span>
                        <span className="l-ws-latency">
                          {t.stageTiming(lastRecord.metrics.sttMs, lastRecord.metrics.cleanupMs)}
                        </span>
                      </div>
                      <p className="l-ws-diff-bar__text">
                        {lastRecord.rawText !== lastRecord.finalText ? (
                          <>
                            <strong>{t.rawPrefix}</strong> {lastRecord.rawText}
                          </>
                        ) : (
                          t.unchangedNote
                        )}
                      </p>
                    </div>
                  </div>
                ) : (
                  <div className="l-ws-diff-bar l-ws-diff-bar--idle">
                    <Mic size={14} strokeWidth={2} className="l-ws-diff-bar__icon" aria-hidden="true" />
                    <p className="l-ws-diff-bar__text">{t.keyboardHint}</p>
                  </div>
                )}
              </div>

              {historyOpen && history.length > 0 && (
                <div className="l-ws-history" role="region" aria-label={t.historyTitle}>
                  <div className="l-ws-history__head">
                    <span className="l-ws-history__title">{t.historyTitle}</span>
                    <button
                      type="button"
                      className="l-ws-history__close"
                      onClick={() => setHistoryOpen(false)}
                    >
                      {t.historyClose}
                    </button>
                  </div>
                  <ul className="l-ws-history__list">
                    {history.map((rec) => (
                      <li key={rec.id} className="l-ws-history__item">
                        <div className="l-ws-history__row">
                          <div className="l-ws-history__meta">
                            {rec.timeLabel && (
                              <span className="l-ws-history__time">{rec.timeLabel}</span>
                            )}
                            <span className={`l-ws-source-pill l-ws-source-pill--${rec.cleanupSource}`}>
                              {t.cleanupSourceLabels[rec.cleanupSource]}
                            </span>
                            <span className="l-ws-latency">
                              {t.stageTiming(rec.metrics.sttMs, rec.metrics.cleanupMs)}
                            </span>
                          </div>
                          <button
                            type="button"
                            className="l-ws-mini-btn l-ws-history__copy"
                            onClick={() => void handleCopyRecord(rec)}
                          >
                            {copiedRecordId === rec.id ? (
                              <Check size={14} strokeWidth={2.4} aria-hidden="true" />
                            ) : (
                              <Copy size={14} strokeWidth={2} aria-hidden="true" />
                            )}
                            <span>{copiedRecordId === rec.id ? t.copied : t.copy}</span>
                          </button>
                        </div>
                        <p className="l-ws-history__final">{rec.finalText}</p>
                        {rec.rawText !== rec.finalText && (
                          <p className="l-ws-history__raw">
                            <strong>{t.rawPrefix}</strong> {rec.rawText}
                          </p>
                        )}
                      </li>
                    ))}
                  </ul>
                </div>
              )}
            </div>

            {/* Settings strip right inside the workspace (mirrors dicta General settings) */}
            <div className="l-ws-strip">
              <div
                className="l-ws-seg"
                role="group"
                aria-label={t.dictationLangAria}
              >
                {DICTATION_LANGS.map((lang) => (
                  <button
                    key={lang}
                    type="button"
                    aria-pressed={dictationLang === lang}
                    className="l-ws-seg__btn"
                    onClick={() => {
                      setLangPinnedByUser(true);
                      setDictationLang(lang);
                    }}
                  >
                    {t.dictationLangLabels[lang]}
                  </button>
                ))}
              </div>

              <div
                className="l-ws-seg"
                role="group"
                aria-label={t.cleanupAria}
              >
                {CLEANUP_LEVELS.map((lvl) => (
                  <button
                    key={lvl}
                    type="button"
                    aria-pressed={cleanupLevel === lvl}
                    className="l-ws-seg__btn"
                    onClick={() => setCleanupLevel(lvl)}
                  >
                    {t.cleanupLabels[lvl]}
                  </button>
                ))}
              </div>

              <div
                className="l-ws-seg"
                role="group"
                aria-label={t.idleHudAria}
              >
                <button
                  type="button"
                  aria-pressed={idleMode === "minimal_bar"}
                  className="l-ws-seg__btn"
                  onClick={() => {
                    setHasInteracted(true);
                    setIdleMode("minimal_bar");
                  }}
                >
                  {t.idleMinimal}
                </button>
                <button
                  type="button"
                  aria-pressed={idleMode === "hidden"}
                  className="l-ws-seg__btn"
                  onClick={() => {
                    setHasInteracted(true);
                    setIdleMode("hidden");
                  }}
                >
                  {t.idleHidden}
                </button>
              </div>
            </div>
          </div>

          {/* Foreground Z-plane: real dark floating HUD levitating above bottom edge */}
          <div className="l-ws-hud-float">
            <HudCapsule
              phase={phase}
              label={hudLabel}
              audioLevel={audioLevel}
              progress={modelProgress}
            />
          </div>
        </div>
      </SpatialStage>

      {/* Tactile 3D fn keycap + quick phrase strip + runonweb status */}
      <div className="l-ws-controls">
        <div className="l-ws-key-row">
          <button
            type="button"
            className={`l-fn-key ${keyPressed || isActiveRecording ? "is-pressed" : ""}`}
            onPointerDown={(event) => {
              if (triggerMode === "hold") {
                event.currentTarget.setPointerCapture?.(event.pointerId);
                void startVoiceCapture();
              }
            }}
            onPointerUp={() => {
              if (triggerMode === "hold") {
                void stopVoiceCapture();
              }
            }}
            onPointerCancel={() => {
              if (triggerMode === "hold") {
                void stopVoiceCapture();
              }
            }}
            onClick={() => {
              if (triggerMode === "toggle") {
                if (isRecordingRef.current) {
                  void stopVoiceCapture();
                } else {
                  void startVoiceCapture();
                }
              }
            }}
            onKeyDown={(event) => {
              if (event.key !== " " && event.key !== "Enter") return;
              if (event.repeat) return;
              event.preventDefault();
              if (triggerMode === "hold") {
                void startVoiceCapture();
              } else if (isRecordingRef.current) {
                void stopVoiceCapture();
              } else {
                void startVoiceCapture();
              }
            }}
            onKeyUp={(event) => {
              if (event.key !== " " && event.key !== "Enter") return;
              event.preventDefault();
              if (triggerMode === "hold" && isRecordingRef.current) {
                void stopVoiceCapture();
              }
            }}
          >
            <span className="l-fn-key__cap" aria-hidden="true">
              <span className="l-fn-key__fn">fn</span>
              <Globe size={13} strokeWidth={2} />
            </span>
            <span className="l-fn-key__text">
              <Mic size={16} strokeWidth={2.2} aria-hidden="true" />
              <span className="l-label-stack">
                <span
                  className={triggerMode === "hold" && !isActiveRecording ? "" : "is-hidden"}
                  aria-hidden={!(triggerMode === "hold" && !isActiveRecording) || undefined}
                >
                  {t.keyActionHold}
                </span>
                <span
                  className={triggerMode === "hold" && isActiveRecording ? "" : "is-hidden"}
                  aria-hidden={!(triggerMode === "hold" && isActiveRecording) || undefined}
                >
                  {t.keyActionHolding}
                </span>
                <span
                  className={triggerMode === "toggle" && !isActiveRecording ? "" : "is-hidden"}
                  aria-hidden={!(triggerMode === "toggle" && !isActiveRecording) || undefined}
                >
                  {t.keyActionToggleStart}
                </span>
                <span
                  className={triggerMode === "toggle" && isActiveRecording ? "" : "is-hidden"}
                  aria-hidden={!(triggerMode === "toggle" && isActiveRecording) || undefined}
                >
                  {t.keyActionToggleStop}
                </span>
              </span>
            </span>
          </button>

          <div
            className="l-segmented"
            role="group"
            aria-label={t.modeAria}
          >
            <button
              type="button"
              className="l-segmented__btn"
              aria-pressed={triggerMode === "hold"}
              onClick={() => setTriggerMode("hold")}
            >
              {t.holdMode}
            </button>
            <button
              type="button"
              className="l-segmented__btn"
              aria-pressed={triggerMode === "toggle"}
              onClick={() => setTriggerMode("toggle")}
            >
              {t.toggleMode}
            </button>
          </div>
        </div>

        <div className="l-ws-quick-row">
          <span className="l-ws-quick-label">{t.quickLabel}</span>
          <div className="l-ws-quick-pills">
            {t.utterances.map((item) => (
              <button
                key={item.id}
                type="button"
                className="l-ws-phrase-btn"
                onClick={() => runSpokenPhrase(item)}
              >
                <Play size={13} strokeWidth={2.2} aria-hidden="true" />
                <span>{item.label}</span>
              </button>
            ))}
          </div>
        </div>

        <div className="l-ws-engine-row">
          <div className="l-ws-engine-meta">
            <div
              className="l-ws-seg"
              role="group"
              aria-label={t.modelSelectAria}
            >
              {WEB_MODEL_IDS.map((id) => (
                <button
                  key={id}
                  type="button"
                  aria-pressed={selectedModel === id}
                  disabled={modelStatus === "loading"}
                  className="l-ws-seg__btn"
                  onClick={() => handleModelChange(id)}
                >
                  {id === "base" ? "Base" : id === "small" ? "Small" : "Turbo"}
                </button>
              ))}
            </div>

            <p
              className={`l-ws-engine-text ${modelStatus === "error" ? "l-ws-engine-text--error" : ""}`}
              role={modelStatus === "error" ? "alert" : undefined}
            >
              {modelStatus === "ready" && modelDevice
                ? t.engineNoteReady(WEB_WHISPER_MODELS[selectedModel].label, modelDevice)
                : modelStatus === "error"
                  ? t.modelError
                  : modelStatus === "loading"
                    ? t.modelDownloadHint
                    : t.engineNoteIdle(
                        WEB_WHISPER_MODELS[selectedModel].label,
                        WEB_WHISPER_MODELS[selectedModel].sizeHint,
                      )}
            </p>
          </div>
          <button
            type="button"
            className={`l-ws-preload-btn ${modelStatus === "ready" ? "is-ready" : ""}`}
            disabled={modelStatus === "loading" || modelStatus === "ready"}
            onClick={handlePreloadModel}
          >
            {modelStatus === "loading" ? (
              <Loader2 size={14} strokeWidth={2.2} className="l-spin" aria-hidden="true" />
            ) : modelStatus === "ready" ? (
              <Check size={14} strokeWidth={2.4} aria-hidden="true" />
            ) : modelStatus === "error" ? (
              <RotateCcw size={14} strokeWidth={2} aria-hidden="true" />
            ) : (
              <Download size={14} strokeWidth={2} aria-hidden="true" />
            )}
            <span className="l-ws-mono-num">
              {modelStatus === "loading"
                ? t.preloadingBtn(modelProgress)
                : modelStatus === "ready"
                  ? modelDevice === "webgpu"
                    ? "WebGPU"
                    : "WASM"
                  : modelStatus === "error"
                    ? t.retryLoadBtn
                    : t.preloadBtn}
            </span>
          </button>
        </div>
      </div>
    </section>
  );
}
