# dicta — Marketing Landing

Standalone marketing site for **dicta** (local push-to-talk dictation for macOS Apple Silicon by [dotfn.dev](https://dotfn.dev)), built with Next.js App Router and TypeScript.

It is intentionally isolated from the Tauri desktop app at the repository root so changes to the marketing site never affect the desktop build.

## Live browser voice-to-text (`runonweb`)

The hero embeds a 3D interactive `dicta` workspace where visitors can dictate directly into an editable note using their real microphone:

- **STT engine**: [`runonweb`](https://runonweb.ai) (`runonweb/core`) + `@huggingface/transformers` running selectable multilingual Whisper models (`Base`, `Small` default, or `Large v3 Turbo`) locally in the browser over **WebGPU** (quantized `fp16`/`q4`/`q4f16`) with automatic **WASM** (`q8`/`q4`) fallback, fed by anti-aliased 16 kHz mono audio resampled via `OfflineAudioContext`.
- **Lazy download & caching**: Model weights are fetched from Hugging Face on demand (when the visitor holds `fn` / `⌥ Option` or clicks *Load Whisper now*) and cached in browser storage afterwards.
- **Live acoustic metering & full native pipeline port**:
  - `src/lib/pipeline/capture.ts` ports `capture.rs`'s windowed speech-energy gate (`100 ms` frames, `50%` hop, `< 250 ms` tap rejection, `0.0060` RMS / `0.018` peak silence thresholds) and exact HUD meter curve (`clamp((rms * 6.5)^0.75, 0, 1)`).
  - `src/lib/pipeline/sttSanitize.ts` ports `stt.rs`'s short-clip zero-padding (`< 1.1 s` → `17,600` samples), micro-tap rejection (`< 2,880` samples), inline noise tag stripping (`[BLANK_AUDIO]`, `(silencio)`, `[Música]`, `♪`), and subtitle hallucination filter, with `Auto` / `ES` / `EN` dictation language selection.
  - `src/lib/cleanup.ts` ports `cleanup.rs`'s token-aware `normalizeSentenceSpacing` (preserving URLs, domains like `dotfn.dev`, `tauri.conf.json`, `v1.2`, `U.S.A.`), conservative ES/EN `cleanDeterministic` (preserving meaningful `"este"`), Medium self-corrections, and the anti-hallucination `validateAgainstDrift` guard (`>= 55%` normalized token containment).
  - `src/lib/pipeline/inject.ts` ports `inject.rs`'s `shouldPrependSpace` smart cursor spacing for consecutive dictations, backed by in-session `DictationRecord` history and per-stage `STT` / `Cleanup` latency readouts.

## Development

```bash
cd landing
pnpm install
pnpm dev
```

Open [http://localhost:3000](http://localhost:3000). Use the top-right `ES` / `EN` toggle (or `?lang=es` / `?lang=en`) to switch locales.

## Production build

```bash
cd landing
pnpm typecheck
pnpm test
pnpm build
pnpm start
```

## Design system & audit

- Marketing design skill: [`.cursor/skills/dicta-landing-design/SKILL.md`](../.cursor/skills/dicta-landing-design/SKILL.md)
- Desktop app design skill: [`.claude/skills/dicta-design/SKILL.md`](../.claude/skills/dicta-design/SKILL.md)
- Audit configuration: [`dotfn-audit.json`](./dotfn-audit.json)

Run `dotfn-audit` against the production server:

```bash
cd landing
pnpm build
pnpm start &
node ~/.cursor/skills/dotfn-audit/scripts/audit.mjs \
  --url http://127.0.0.1:3000 \
  --routes "/?lang=es","/?lang=en" \
  --viewports 1440x900,390x844 \
  --config dotfn-audit.json
```

## CTA / waitlist behavior (honest pre-release state)

There is no signed and notarized public `.dmg` release yet, and `dotfn/dicta` is a private repository. Because of that:

- The site does **not** expose a fake download URL.
- The early-access form validates the email client-side and saves it locally in `localStorage` (`dicta-landing-waitlist`) as a stub, while clearly informing the visitor and offering a direct `mailto:dotfn.contact@gmail.com` link until a real waitlist endpoint or public `.dmg` release URL is wired in.
