# Dicta

Local, private push-to-talk dictation for **macOS Apple Silicon**.

Everything runs on your Mac: native CoreAudio capture, Spanish and English transcription with **TinyASR** (or multilingual **whisper.cpp + Metal**), mutually exclusive text cleanup (**0 MB rules-only**, **in-app Metal GGUF**, or **your own local/LAN LLM server**), target-anchored pasting, and zero audio ever written to disk or sent to the cloud.

---

## Install (Homebrew — Recommended)

```bash
brew install --cask dotfn/tap/dicta
```

To update later:

```bash
brew upgrade --cask dicta
```

> **Requirements:** macOS 14 (Sonoma) or newer on **Apple Silicon** (`arm64`, M1–M4).
>
> **Note on signing:** Dicta is open source and distributed with an ad-hoc signature (no paid Apple Developer account). Installing via Homebrew automatically removes macOS quarantine (`xattr -dr com.apple.quarantine`) so Dicta opens without Gatekeeper blocks. After an ad-hoc upgrade, macOS may occasionally ask you to re-toggle **Accessibility** once.

You can also download `Dicta_<version>_aarch64.dmg` directly from [GitHub Releases](https://github.com/dotfn/Dicta/releases). Direct `.dmg` installs include built-in signed updates (`tauri-plugin-updater`); Homebrew installs automatically defer upgrades to `brew upgrade --cask dicta` so Brew stays in sync.

---

## Highlights

- **Global push-to-talk or toggle:** Hold `Fn / Globe` (or Right Option, Left Option, Right Command, Right Control) in any macOS app. Press `Esc` anytime to cancel; shortcut chords (`⌥+←`, `⌘+C`, `Fn+Backspace`) are automatically filtered out.
- **TinyASR by default:** a ~38 MB speech model for Spanish and English that runs on the CPU, with the fastest transcription and the lowest memory use. It is the default because it is fast and light; it makes more mistakes than Whisper. New installs download it during setup.
- **Whisper as an alternative:** slower and heavier, but makes fewer mistakes, above all with technical terms. Persistent Metal `WhisperState` that always encodes the full 30 s window. Shortening it was faster but made the model repeat whole sentences. About 1.5 s per dictation on Apple M4 for `large-v3-turbo-q5_0`.
- **Mutually exclusive cleanup engines (zero duplicate RAM):**
  - **Rules-only (default on new installs):** `< 1 ms`, `0 MB` extra RAM. Removes fillers and words repeated by accident ("quiero que que el botón"), and keeps deliberate repeats ("muy muy", "no, no").
  - **In-app Metal GGUF:** Rewrites the text with a model, which takes longer and can change the meaning. Download Qwen2.5 (`0.5B`, `1.5B` recommended, `3B`) or pick any custom `.gguf` on disk (auto-detects ChatML / Llama 3 / Gemma / Mistral / Phi templates) with KV-cache prefix caching.
  - **Local or LAN Server (BYOM):** Connect Ollama, LM Studio, `llama-server`, or MLX-LM (localhost or LAN IP, optional Bearer API key). Switching immediately unloads the in-app GGUF from RAM.
- **Drift guard & punctuation polish:** When a model rewrites the text, a guard rejects results that lose too many words or change a number. Small changes can still get through. It also balances ES/EN punctuation (`¿...?`, `¡...!`).
- **Target-anchor pasting:** Snapshots your active app, window, and tab when you start dictating. If you switch to another window or tab just to read while dictating, Dicta returns to your original input — or holds the text safely in the clipboard and auto-pastes as soon as you switch back.
- **100 % local & private:** Audio lives strictly in RAM during recording and is freed right after transcription. History (last 20 dictations) lives in RAM for the current session only.

---

## Architecture

```text
┌──────────────────────┐   ┌─────────────────────────┐   ┌────────────────────────────────┐   ┌─────────────────────────────┐
│ 1. Capture (cpal)    │ ▶ │ 2. STT (1 active engine)│ ▶ │ 3. Cleanup (1 active engine)   │ ▶ │ 4. Target-Anchor Inject     │
│ CoreAudio → 16 kHz   │   │ • TinyASR (CPU, default)│   │ • In-app Metal GGUF (KV cache) │   │ Preserves original app/tab  │
│ High-pass + adaptive │   │ • Whisper (Metal GPU)   │   │ • External OpenAI-compat LAN   │   │ Smart spacing & casing      │
│ RNNoise + sinc DSP   │   │ ES / EN / Auto          │   │ • Deterministic rules (< 1 ms) │   │ + Return auto-paste watcher │
└──────────────────────┘   └─────────────────────────┘   └────────────────────────────────┘   └─────────────────────────────┘
```

More details in [ARCHITECTURE.md](./ARCHITECTURE.md).

---

## Models & Licensing

Model weights are **not** bundled in this repository or `.dmg` — you download them directly inside Dicta to `~/Library/Application Support/ai.dotfn.dicta/models/`:

| Model | Type | Size | License |
| --- | --- | ---: | --- |
| TinyASR (ES/EN) *(default)* | STT (CPU) | ~38 MB | Apache-2.0 (includes Silero VAD, MIT) |
| Whisper Base | STT (GGML) | ~148 MB | MIT |
| Whisper Small | STT (GGML) | ~488 MB | MIT |
| Whisper Large v3 Turbo Q5 | STT (GGML) | ~574 MB | MIT |
| Qwen2.5 0.5B Instruct Q4_K_M | Cleanup (GGUF) | ~380 MB | Apache-2.0 |
| Qwen2.5 1.5B Instruct Q4_K_M *(recommended)* | Cleanup (GGUF) | ~941 MB | Apache-2.0 |
| Qwen2.5 3B Instruct Q4_K_M | Cleanup (GGUF) | ~1.8 GB | Qwen Research (non-commercial) |

You can also pick any local `.bin` Whisper model or `.gguf` cleanup model from disk.

TinyASR recognizes one language at a time. With the dictation language on Auto, a small detector picks Spanish or English before transcribing. Speech that comes out empty, or doesn't clearly sound like the main language, is tried again in the other one, so a sentence in English inside a Spanish dictation is usually kept. Switching languages in the middle of a sentence is less reliable.

It also fixes common technical terms it writes by ear (Qwen heard as "Queen", merge as "merch"), only when the words around them are technical. Turn it off in Settings → Cleanup → Fix technical terms.

### Third-party notices

The app bundle carries these notices and the tinyasr license in `Contents/Resources/licenses`.

- **[tinyasr](https://github.com/dkaraush/tinyasr)** (library, and the [recognition and language detection models](https://huggingface.co/TelegramMessenger/TinyASR)): Apache License 2.0. The source is vendored in [`src-tauri/vendor/tinyasr`](./src-tauri/vendor/tinyasr) with its [license](./src-tauri/vendor/tinyasr/LICENSE).
- The TinyASR models were trained primarily on **[YODAS v3](https://huggingface.co/datasets/espnet/yodas3)** (ESPnet), licensed under [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/). See the dataset card for per-source attribution.
- **[Silero VAD](https://github.com/snakers4/silero-vad)** (voice detection model used by TinyASR): MIT License, Copyright (c) 2020-present Silero Team.

---

## Building from Source

Requirements: **macOS 14+ (Apple Silicon)**, Xcode Command Line Tools, Rust stable, CMake (`brew install cmake`), Node.js 22+, and `pnpm`.

```bash
# Install frontend dependencies
pnpm install

# Run in development mode
pnpm tauri:dev

# Run Rust unit tests
cd src-tauri && cargo test --lib

# Build & sign locally (preserves Accessibility across rebuilds if a Keychain cert exists)
pnpm build:signed
```

---

## License & Credits

Dicta is licensed under the **[Apache License 2.0](./LICENSE)**.

Created by **Nicolás Jiménez** ([dotfn.dev](https://dotfn.dev) · [GitHub](https://github.com/dotfn) · [LinkedIn](https://www.linkedin.com/in/dotfn) · [X](https://x.com/dotfn_)).
