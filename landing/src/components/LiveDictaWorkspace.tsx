"use client";

import { useCallback, useEffect, useRef, useState } from "react";
import { Check, Copy, Globe, Mic, RotateCcw, Sparkles } from "lucide-react";
import { HudCapsule, type HudLivePhase } from "@/components/HudCapsule";
import { SpatialStage } from "@/components/SpatialStage";
import { cleanTranscript, type CleanupLevel } from "@/lib/cleanup";
import { COPY, type Locale, type QuickUtterance } from "@/lib/i18n";
import {
  DEFAULT_WEB_MODEL,
  WEB_WHISPER_MODELS,
  WebSttError,
  webWhisperEngine,
  type WebWhisperModelId,
} from "@/lib/webStt";

type TriggerMode = "hold" | "toggle";
type IdleHudMode = "hidden" | "minimal_bar";

interface LiveDictaWorkspaceProps {
  locale: Locale;
}

const CLEANUP_LEVELS: CleanupLevel[] = ["off", "light", "medium"];
const WEB_MODEL_IDS: WebWhisperModelId[] = ["base", "small", "turbo"];

export function LiveDictaWorkspace({ locale }: LiveDictaWorkspaceProps) {
  const t = COPY[locale].workspace;

  const [note, setNote] = useState<string>(COPY[locale].workspace.initialNote);
  const [triggerMode, setTriggerMode] = useState<TriggerMode>("hold");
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

  const [partialText, setPartialText] = useState<string>("");
  const [lastRaw, setLastRaw] = useState<string | null>(null);
  const [lastLatencyMs, setLastLatencyMs] = useState<number | null>(null);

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

  // Keep initial sample note & resting HUD label synced with active locale before user edits
  const prevLocaleRef = useRef<Locale>(locale);
  useEffect(() => {
    const prevLocale = prevLocaleRef.current;
    if (prevLocale !== locale) {
      setNote((current) =>
        current === COPY[prevLocale].workspace.initialNote
          ? COPY[locale].workspace.initialNote
          : current,
      );
      if (!hasInteracted) {
        setHudLabel(COPY[locale].workspace.listening);
      }
      prevLocaleRef.current = locale;
    }
  }, [locale, hasInteracted]);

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
      if (!el) {
        return prev ? `${prev.trimEnd()} ${clean}` : clean;
      }
      const isFocused = document.activeElement === el;
      const rawStart = el.selectionStart ?? prev.length;
      const rawEnd = el.selectionEnd ?? prev.length;
      const start = !isFocused && rawStart === 0 && rawEnd === 0 ? prev.length : rawStart;
      const end = !isFocused && rawStart === 0 && rawEnd === 0 ? prev.length : rawEnd;
      const before = prev.slice(0, start);
      const after = prev.slice(end);
      const needsLeadSpace = before.length > 0 && !/[\s\n]$/.test(before);
      const needsTrailSpace = after.length > 0 && !/^[\s\n.,!?;:]/.test(after);
      const insertion = `${needsLeadSpace ? " " : ""}${clean}${needsTrailSpace ? " " : ""}`;
      const next = `${before}${insertion}${after}`;
      const nextCaret = before.length + insertion.length;
      window.requestAnimationFrame(() => {
        el.selectionStart = nextCaret;
        el.selectionEnd = nextCaret;
      });
      return next;
    });

    setPastedFlash(true);
    window.setTimeout(() => setPastedFlash(false), 650);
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

      // Live RMS audio metering for the 9-bar HUD waveform
      const AudioCtx =
        window.AudioContext ||
        (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
      const audioCtx = new AudioCtx();
      audioCtxRef.current = audioCtx;
      const source = audioCtx.createMediaStreamSource(stream);
      const analyser = audioCtx.createAnalyser();
      analyser.fftSize = 256;
      source.connect(analyser);
      const dataArray = new Uint8Array(analyser.fftSize);

      const updateMeter = () => {
        if (!isRecordingRef.current) return;
        analyser.getByteTimeDomainData(dataArray);
        let sumSq = 0;
        for (let i = 0; i < dataArray.length; i++) {
          const norm = (dataArray[i]! - 128) / 128;
          sumSq += norm * norm;
        }
        const rms = Math.sqrt(sumSq / dataArray.length);
        const scaled = Math.min(1, Math.max(0.16, rms * 5.2));
        setAudioLevel(scaled);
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

    const elapsedRecord = performance.now() - recordStartedAtRef.current;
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

    if (elapsedRecord < 320 || blob.size < 400) {
      setPhase("error");
      setHudLabel(t.noSpeech);
      scheduleReturnToIdle(2000);
      return;
    }

    isBusyRef.current = true;
    try {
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

      const { text: raw, elapsedMs } = await webWhisperEngine.transcribeBlob(
        blob,
        {
          language: locale,
          modelId: selectedModel,
          onPartial: (partial) => setPartialText(partial),
        },
      );

      setPartialText("");
      if (!raw) {
        setPhase("error");
        setHudLabel(t.noSpeech);
        scheduleReturnToIdle(2200);
        return;
      }

      const cleaned = cleanTranscript(raw, cleanupLevel);
      if (cleanupLevel !== "off" && cleaned !== raw) {
        setPhase("cleaning");
        setHudLabel(t.cleaning);
        await new Promise((r) => window.setTimeout(r, 180));
        setLastRaw(raw);
      } else {
        setLastRaw(null);
      }

      insertAtCursor(cleaned);
      setLastLatencyMs(elapsedMs);
      setPhase("done");
      setHudLabel(t.pastedMs(elapsedMs));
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
    insertAtCursor,
    locale,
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

  // Instant spoken-phrase playback so visitors can feel the exact HUD -> cleanup -> paste motion without mic permission
  const runSpokenPhrase = (utterance: QuickUtterance) => {
    if (isRecordingRef.current || isBusyRef.current) return;
    clearScheduled();
    setHasInteracted(true);
    isBusyRef.current = true;
    setKeyPressed(true);
    setPhase("recording");
    setHudLabel(t.listening);
    setAudioLevel(null);

    const t1 = window.setTimeout(() => {
      setKeyPressed(false);
      setPhase("transcribing");
      setHudLabel(t.transcribing);
      setPartialText(utterance.raw.slice(0, Math.floor(utterance.raw.length * 0.55)) + "…");
    }, 900);

    const t2 = window.setTimeout(() => {
      setPartialText("");
      if (cleanupLevel !== "off") {
        setPhase("cleaning");
        setHudLabel(t.cleaning);
      }
    }, 1500);

    const t3 = window.setTimeout(() => {
      const cleaned = cleanTranscript(utterance.raw, cleanupLevel);
      setLastRaw(cleanupLevel !== "off" && cleaned !== utterance.raw ? utterance.raw : null);
      insertAtCursor(cleaned);
      const latency = cleanupLevel === "off" ? 198 : 246;
      setLastLatencyMs(latency);
      setPhase("done");
      setHudLabel(t.pastedMs(latency));
      isBusyRef.current = false;
      scheduleReturnToIdle(3200);
    }, cleanupLevel === "off" ? 1560 : 1960);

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
                  src="/media/app-icon.png"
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
                  className="l-ws-mini-btn"
                  onClick={handleCopy}
                >
                  {copied ? (
                    <Check size={14} strokeWidth={2.4} aria-hidden="true" />
                  ) : (
                    <Copy size={14} strokeWidth={2} aria-hidden="true" />
                  )}
                  <span>{copied ? t.copied : t.copy}</span>
                </button>
                <button
                  type="button"
                  className="l-ws-mini-btn"
                  onClick={() => {
                    setNote("");
                    setLastRaw(null);
                    setLastLatencyMs(null);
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

              {partialText && (
                <p className="l-ws-partial" aria-live="polite">
                  {partialText}
                </p>
              )}

              {lastRaw && (
                <div className="l-ws-diff-bar">
                  <Sparkles size={14} strokeWidth={2} aria-hidden="true" />
                  <p className="l-ws-diff-bar__text">
                    <strong>{t.rawPrefix}</strong> {lastRaw}
                  </p>
                  {lastLatencyMs !== null && (
                    <span className="l-ws-latency">{lastLatencyMs} ms</span>
                  )}
                </div>
              )}
            </div>

            {/* Settings strip right inside the workspace */}
            <div className="l-ws-strip">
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
              <span>
                {triggerMode === "hold"
                  ? isActiveRecording
                    ? t.keyActionHolding
                    : t.keyActionHold
                  : isActiveRecording
                    ? t.keyActionToggleStop
                    : t.keyActionToggleStart}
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
                {item.label}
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
          {modelStatus !== "ready" && (
            <button
              type="button"
              className="l-ws-preload-btn"
              disabled={modelStatus === "loading"}
              onClick={handlePreloadModel}
            >
              {modelStatus === "loading"
                ? t.preloadingBtn(modelProgress)
                : modelStatus === "error"
                  ? t.retryLoadBtn
                  : t.preloadBtn}
            </button>
          )}
        </div>
      </div>
    </section>
  );
}
