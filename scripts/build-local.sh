#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP_PATH="$ROOT_DIR/src-tauri/target/release/bundle/macos/Dicta.app"
ENTITLEMENTS_PATH="$ROOT_DIR/src-tauri/Entitlements.plist"

detect_signing_identity() {
  if [[ -n "${APPLE_SIGNING_IDENTITY:-}" ]]; then
    printf '%s\n' "$APPLE_SIGNING_IDENTITY"
    return 0
  fi

  local identities
  identities="$(security find-identity -v -p codesigning 2>/dev/null || true)"

  local pattern match
  for pattern in \
    "Developer ID Application:" \
    "Dicta Local Dev" \
    "dicta Local Dev" \
    "Apple Development:"
  do
    match="$(printf '%s\n' "$identities" | grep -F "$pattern" | head -n 1 | sed -E 's/.*"([^"]+)".*/\1/' || true)"
    if [[ -n "$match" ]]; then
      printf '%s\n' "$match"
      return 0
    fi
  done

  return 1
}

cd "$ROOT_DIR"

SIGNING_IDENTITY=""
if SIGNING_IDENTITY="$(detect_signing_identity)"; then
  echo "[Dicta] Firma estable detectada: $SIGNING_IDENTITY"
else
  echo "[Dicta] Aviso: no se encontró ninguna identidad válida en el Llavero (Developer ID Application / Dicta Local Dev / Apple Development)." >&2
  echo "[Dicta] Se compilará con firma ad-hoc; macOS podría pedir re-autorizar Accesibilidad en cada rebuild." >&2
fi

# Build .app first without forcing online TSA timestamping during Tauri's bundle step;
# we apply the stable local signature directly below with entitlements and clean xattrs.
env -u APPLE_SIGNING_IDENTITY pnpm tauri build --bundles app

if [[ ! -d "$APP_PATH" ]]; then
  echo "[Dicta] Error: no se encontró el bundle compilado en $APP_PATH" >&2
  exit 1
fi

# Tauri only signs the bundle when a signing identity is configured; without one the
# binary keeps the linker's ad-hoc signature, which has no sealed resources and fails
# `codesign --verify --strict`. Apply an explicit signature in both cases: stable cert
# locally, ad-hoc fallback for CI / machines without a Keychain identity.
xattr -cr "$APP_PATH"
SIGN_ARGS=(
  --force
  --deep
  --options runtime
  --timestamp=none
  --entitlements "$ENTITLEMENTS_PATH"
)

if [[ -n "$SIGNING_IDENTITY" ]]; then
  codesign "${SIGN_ARGS[@]}" --sign "$SIGNING_IDENTITY" "$APP_PATH"
else
  codesign "${SIGN_ARGS[@]}" --sign - "$APP_PATH"
fi

echo "[Dicta] Verificando firma del bundle..."
codesign --verify --deep --strict --verbose=2 "$APP_PATH"
codesign -dr - "$APP_PATH"
echo "[Dicta] Bundle listo: $APP_PATH"
