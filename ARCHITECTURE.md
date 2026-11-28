# Arquitectura de dicta

**dicta** separa el flujo de dictado en cuatro etapas puras e independientes en Rust, coordinadas por un único estado reactivo que informa al HUD y a la ventana de ajustes mediante eventos de Tauri 2.

```text
Hotkey (CGEventTap) / UI Button
            │
            ▼
  ┌───────────────────┐
  │ pipeline/capture  │  cpal CoreAudio → mono 16 kHz f32 + nivel RMS atómico (~28 fps al HUD)
  └─────────┬─────────┘
            ▼
  ┌───────────────────┐
  │ pipeline/stt      │  whisper-rs (whisper.cpp + Metal), WhisperContext cacheado en memoria
  └─────────┬─────────┘
            ▼
  ┌───────────────────┐
  │ pipeline/cleanup  │  Ollama /api/chat (temp=0) + guardia anti-deriva │ fallback determinista ES/EN
  └─────────┬─────────┘
            ▼
  ┌───────────────────┐
  │ pipeline/inject   │  arboard (backup portapapeles) → CGEvent ⌘V → restauración portapapeles
  └───────────────────┘
```

## Módulos principales (`src-tauri/src/`)

| Archivo | Responsabilidad |
| --- | --- |
| `config.rs` | Configuración persistente en `$APP_DATA/config.json` (atajo, modo hold/toggle, idioma, modelo Whisper, intensidad de limpieza, URL/modelo Ollama). |
| `models.rs` | Catálogo de modelos GGML multilingües, verificación local y descarga por streaming con progreso y cancelación atómica (`.part` → `.bin`). |
| `hotkey.rs` | Listener nativo macOS vía `CGEventTapCreate` (`kCGEventFlagsChanged`) en un `CFRunLoop` dedicado. Soporta teclas modificadoras individuales (`Option ⌥ derecha`, `Option ⌥ izquierda`, `Command ⌘ derecha`, `Control ⌃ derecha`, `fn`), re-habilitación automática tras timeout del sistema y re-armado dinámico al otorgar permisos. |
| `macos/mod.rs` | Comprobación/solicitud de permisos (`AXIsProcessTrusted`, `AVCaptureDevice.authorizationStatusForMediaType:`), apertura directa de paneles de *Ajustes del Sistema* y configuración de la ventana HUD (`NSStatusWindowLevel`, `CanJoinAllSpaces`, `FullScreenAuxiliary`, `setHidesOnDeactivate(false)`, `ignoresMouseEvents(true)`). |
| `pipeline/capture.rs` | Hilo dedicado para `cpal` (evita restricciones `!Send` de `cpal::Stream`), downmix a mono, resampleo lineal a 16 kHz y cálculo de RMS normalizado para animar el medidor acústico del HUD. |
| `pipeline/stt.rs` | Wrapper sobre `whisper-rs` con `use_gpu(true)` (Metal). Mantiene el `WhisperContext` caliente entre dictados (solo recarga si cambia el archivo de modelo), aplica padding a clips cortos (<1.1 s) y filtra artefactos conocidos (`[BLANK_AUDIO]`, `[MUSIC]`). |
| `pipeline/cleanup.rs` | Limpieza en dos capas: (1) limpiador determinista ES/EN para muletillas y tartamudeos inmediatos sin latencia; (2) cliente HTTP opcional a Ollama (`/api/chat` con `think: false` y `temperature: 0`). Incluye **guardia anti-deriva** que rechaza prefijos conversacionales, expansiones excesivas o baja fidelidad léxica frente al dictado original. |
| `pipeline/inject.rs` | Guarda el portapapeles actual, escribe el texto final, envía `⌘V` vía `CoreGraphics` (`kVK_ANSI_V` + `CGEventFlagCommand`), espera 140 ms para que la app receptora consuma el pegado y restaura el portapapeles original. Degrada a `CopiedOnly` si falta Accesibilidad o si el usuario desactiva pegado automático. |
| `lib.rs` | Orquesta el ciclo de vida del pipeline, barra de menú (`TrayIconBuilder`), comandos IPC de Tauri y buffer en memoria con historial + métricas por etapa. |

## Ventanas y Frontend (`src/`)

El frontend usa dos entradas Vite livianas para evitar parpadeos y mantener el HUD aislado:

- **`hud.html` → `src/hud-main.tsx` (`HudPill.tsx`)**: ventana transparente sin bordes, siempre arriba y *click-through*. Escucha `pipeline-state` y `audio-level`.
- **`index.html` → `src/main.tsx` (`App.tsx`)**: ventana de onboarding y ajustes (General, Motor STT, Limpieza con sandbox de prueba en vivo, e Historial con desglose de latencias). Al cerrarse se oculta en lugar de salir para mantener **dicta** activo en la barra de menú.

## Eventos IPC (Rust → Frontend)

- `pipeline-state`: fase actual (`idle`, `recording`, `transcribing`, `cleaning`, `done`, `error`), mensaje, preview, duración y fuente de limpieza.
- `audio-level`: flotante `0.0..1.0` emitido a ~28 Hz solo durante `recording`.
- `model-download-progress`: bytes descargados, total y porcentaje de descarga del modelo GGML.
- `dictation-recorded`: registro completo con texto original, texto final y métricas (`record_ms`, `stt_ms`, `cleanup_ms`, `inject_ms`, `total_ms`).
