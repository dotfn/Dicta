# dicta — Marketing Landing

Standalone marketing site for **dicta** (local push-to-talk dictation for macOS Apple Silicon by [dotfn.dev](https://dotfn.dev)), built with Next.js App Router and TypeScript.

It is intentionally isolated from the Tauri desktop app at the repository root so changes to the marketing site never affect the desktop build.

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
  --routes / \
  --viewports 1440x900,390x844 \
  --config dotfn-audit.json
```

## CTA / waitlist behavior (honest pre-release state)

There is no signed and notarized public `.dmg` release yet, and `dotfn/dicta` is a private repository. Because of that:

- The site does **not** expose a fake download URL.
- The early-access form validates the email client-side and saves it locally in `localStorage` (`dicta-landing-waitlist`) as a stub, while clearly informing the visitor and offering a direct `mailto:hola@dotfn.dev` link until a real waitlist endpoint or public `.dmg` release URL is wired in.
