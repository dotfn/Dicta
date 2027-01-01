# Dicta Architecture

**Dicta** splits voice dictation into four modular Rust pipeline stages coordinated by a single reactive state machine that drives the floating HUD and settings window via Tauri 2 IPC events.

```text
Global Hotkey (CGEventTap + Wake Observer) / UI
                     │
                     ▼
  ┌─────────────────────────┐
  │ pipeline/capture        │  cpal CoreAudio → in-place 80 Hz HPF → adaptive RNNoise → rubato sinc 16 kHz
  └────────────┬────────────┘
               ▼
  ┌─────────────────────────┐
  │ pipeline/stt_engine     │  TinyASR (CPU, default on new installs) │ whisper-rs (whisper.cpp + Metal)
  └────────────┬────────────┘
               ▼
  ┌─────────────────────────┐
  │ pipeline/cleanup        │  Mutually exclusive: In-app Metal GGUF (KV prefix cache)
  │                         │  │ External OpenAI-compat LAN server │ Deterministic ES/EN rules (< 1 ms)
  │                         │  + recall/numeric drift guard + ES/EN punctuation polish
  └────────────┬────────────┘
               ▼
  ┌─────────────────────────┐
  │ pipeline/inject         │  Target-anchor restore (app/window/tab) + CGEvent ⌘V + return auto-paste
  └─────────────────────────┘
```

## Core Rust Modules (`src-tauri/src/`)

| File | Responsibility |
| --- | --- |
| `config.rs` | Persistent config at `~/Library/Application Support/ai.dotfn.dicta/config.json` (hotkey, trigger mode, language, STT & cleanup models, mutually exclusive `CleanupProvider`, custom glossary, learned replacements, target-anchor). Without a file, `new_install()` picks TinyASR and rules-only cleanup; `Default` only fills in fields missing from an existing file, so updates never switch anyone's engine. |
| `models.rs` | Whisper GGML, TinyASR & Qwen GGUF catalog, streaming downloads with progress, cancellation and a stall limit (each attempt writes its own `.part` files), pinned and checksum-verified multi-file downloads (TinyASR), and safe deletion with active-model reconciliation. |
| `hotkey.rs` | Native macOS `CGEventTap` (`kCGEventFlagsChanged` + `kCGEventKeyDown`) on a dedicated `CFRunLoop`. Supports `Fn / Globe` (`63`/`179`) and right/left modifiers, cancels shortcut chords in Hold mode, aborts active recording on `Esc`, and re-enables automatically on sleep/wake. |
| `macos/mod.rs` | Permission checks (`AXIsProcessTrusted`, `AVCaptureDevice`), System Settings deep links, floating HUD window styling (`NSStatusWindowLevel`, click-through), cursor context (`AXUIElement`), and `NSWorkspaceDidWakeNotification` observer. |
| `macos/target_anchor.rs` | Captures app/window/tab/element snapshot at recording start; restores original window or browser tab if the user switched away just to read, or enters clipboard-safe return-to-target auto-paste. |
| `pipeline/capture.rs` | Dedicated `cpal` thread with 120 s safety cap, zero-copy `stop_raw`, in-place 80 Hz Butterworth high-pass, adaptive `nnnoiseless` (RNNoise), `rubato` windowed-sinc resampling, and non-destructive edge prep. |
| `pipeline/stt.rs` | Warm Metal `WhisperContext` + persistent `WhisperState`, full 30 s encoder context (never shorten `audio_ctx`: it causes repeated sentences), deterministic greedy decode, and artifact/script filtering. |
| `pipeline/stt_engine.rs` | Picks Whisper or TinyASR from the selected model file and keeps only that engine in memory. |
| `pipeline/stt_tiny.rs` | TinyASR (vendored, CPU): warm model, high-priority thread, glossary as context, and `tinylid` ES/EN detection when the language is Auto. Prepends 0.5 s of silence (without it, speech that starts right away can come back empty) and decodes doubtful stretches again in the other language, keeping a sentence only if `tinylid` clearly hears that language. |
| `pipeline/tech_terms.rs` | Fixes technical terms TinyASR writes by ear. Each fix needs technical words nearby, more for real words such as "queen"; the user's own words are never touched. |
| `pipeline/local_llm.rs` | Dedicated worker thread owning `(LlamaBackend, LlamaModel, LlamaContext)` on Metal with KV-cache prefix reuse, auto-detected chat templates (ChatML, Llama 3, Gemma, Mistral, Phi-3/4), and instant `unload_any()` RAM release. |
| `pipeline/external_llm.rs` | Zero-polling OpenAI-compatible client (`/v1/chat/completions`, `/v1/models`, Ollama `/api/ps`) for Ollama, LM Studio, `llama-server`, MLX-LM, and LAN hosts (with optional Bearer API key). |
| `pipeline/cleanup.rs` | Smart Bypass, deterministic ES/EN cleanup, balanced ES/EN punctuation polisher, numeric invariance + word-recall drift guard, and cursor-aware casing/formatting. |
| `pipeline/repeats.rs` | Removes words and short groups repeated by accident, in every cleanup mode. Keeps the user's own words, emphasis, names, numbers, spelled letters and idioms such as "paso a paso a". |
| `pipeline/learning.rs` | Extracts single-word deterministic replacements when the user fixes a dictation in History. |
| `pipeline/inject.rs` | Safe clipboard placement, `CGEvent` `⌘V` synthesis, and payload-verified delayed auto-paste. |
| `updater.rs` | Install-channel detection (`Homebrew` vs `Direct` DMG vs `Dev`) and GitHub Releases check so Homebrew installs defer to `brew upgrade --cask dicta` while direct DMG installs use `tauri-plugin-updater`. |
| `lib.rs` | Pipeline orchestration, sequential Metal warmup, back-to-back queued dictation, menu bar tray, and Tauri IPC commands. |

## Windows & Frontend (`src/`)

- **`hud.html` → `src/hud-main.tsx` (`HudPill.tsx`)**: Borderless, transparent, click-through floating pill above all spaces.
- **`index.html` → `src/main.tsx` (`App.tsx` + `SettingsView.tsx`)**: Native macOS Tahoe settings window (General, Models, Cleanup, History, About). Closing hides the window while Dicta stays resident in the menu bar.
