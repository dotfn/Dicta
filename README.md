# dicta

Dictado local *push-to-talk* para macOS Apple Silicon, inspirado en Wispr Flow.  
Todo corre en tu Mac: captura de audio nativa, transcripción multilingüe con **whisper.cpp + Metal**, limpieza opcional con **Ollama** (con fallback local determinista para ES/EN) e inserción directa en el cursor restaurando tu portapapeles.

---

## Características (MVP Fase 0 + 1)

- **Push-to-talk global**: mantén pulsado **Option derecha (`⌥ Der`)** en cualquier aplicación de macOS (o cambia a `⌥ Izq`, `⌘ Der`, `⌃ Der`, `fn`, o modo **Alternar**).
- **Barra de menú + HUD flotante**: cápsula flotante siempre visible sobre cualquier app/escritorio, *click-through* y sin robar foco, con feedback claro por estado (`reposo`, `grabando` con medidor acústico en vivo, `transcribiendo`, `puliendo`, `listo`, `error`).
- **Multilingüe desde el día 1**: detección automática (`Auto`) o selección explícita de **Español** e **English** usando modelos GGML multilingües acelerados por GPU **Metal**.
- **Limpieza inteligente tipo Wispr (opcional con Ollama)**:
  - Intensidades configurables: **Ninguna**, **Suave** (muletillas + puntuación) y **Media** (muletillas + autocorrecciones como *"a las dos… mejor a las tres"* → *"a las tres"*).
  - **Guardia anti-deriva**: nunca inventa hechos ni responde preguntas del dictado; si la salida del LLM se desvía del texto original, **dicta** pega el original automáticamente.
  - **Funciona sin Ollama**: si Ollama no está corriendo, aplica limpieza determinista instantánea para ES/EN y muestra un aviso claro en Ajustes sin bloquear el dictado.
- **Inserción limpia en el cursor**: copia temporalmente el texto, envía `⌘V` a la aplicación activa y restaura el portapapeles previo.
- **Guía de primer arranque (onboarding)**: checklist interactivo de permisos de macOS, descarga de modelos Whisper con barra de progreso y campo de prueba en vivo.

---

## Arquitectura

```text
┌───────────────────┐     ┌──────────────────────────┐     ┌─────────────────────────┐     ┌──────────────────────────┐
│ 1. Capture (cpal) │ ──▶ │ 2. STT (whisper-rs Metal)│ ──▶ │ 3. Cleanup              │ ──▶ │ 4. Inject (CGEvent ⌘V)   │
│ CoreAudio → 16kHz │     │ GGML cacheado en GPU     │     │ Ollama (si activo)      │     │ Pega en la app activa    │
│ mono f32 + RMS    │     │ Auto / ES / EN           │     │ + guardia anti-deriva   │     │ y restaura portapapeles  │
└───────────────────┘     └──────────────────────────┘     │ o fallback local ES/EN  │     └──────────────────────────┘
         ▲                                                 └─────────────────────────┘
         │                                                              │
  CGEventTap (⌥ Der)                                          Eventos Tauri → HUD flotante
```

Más detalle en [ARCHITECTURE.md](./ARCHITECTURE.md).

---

## Decisión técnica: Metal Whisper nativo vs. runonweb.ai

Antes de construir **dicta** se evaluó `runonweb.ai`:

- **Lo que tomamos de inspiración**: su ergonomía de módulos separados (`SpeechToText` + `TranscriptCleaner`), los estados claros de pipeline y las opciones de limpieza incremental.
- **Por qué NO es el motor principal en macOS**:
  1. Sus modelos ligeros actuales (Polish / S1-mini) están centrados en inglés, mientras **dicta** exige español + inglés desde el día 1.
  2. Dentro de `WKWebView` en macOS, el runtime web suele degradar a WASM en CPU (notablemente más lento que GPU nativa).
- **Camino elegido**: `whisper.cpp` nativo vía `whisper-rs` compilado con la feature **`metal`**, manteniendo el contexto cargado en memoria para latencias bajas y soporte multilingüe completo sin salir del equipo. La separación modular (`capture → stt → cleanup → inject`) deja abierta la puerta a añadir un backend web/EN opcional en el futuro si hiciera falta.

---

## Requisitos para compilar

- **macOS Apple Silicon (arm64)**, macOS 14+
- **Xcode Command Line Tools** (`xcode-select --install`)
- **Rust** (stable) + **CMake** (`brew install cmake`)
- **Node.js 20+** y **pnpm**

```bash
# Instalar dependencias frontend
pnpm install

# Ejecutar en modo desarrollo
pnpm tauri:dev

# Compilar bundle local con firma estable (recomendado en desarrollo macOS)
pnpm build:signed   # alias: pnpm build:local

# Compilar bundle distribuible (.app y .dmg)
pnpm tauri:build

# En terminales sin permiso de Automatización sobre Finder (CI / SSH / agentes):
CI=true pnpm tauri:build
```

### Firma local estable (conservar permiso de Accesibilidad entre rebuilds)

Cuando se compila sin certificado, macOS firma el bundle en modo *ad-hoc* y ata el *Designated Requirement* al `cdhash` del binario: cada rebuild cambia el hash y macOS invalida el permiso de Accesibilidad.

`pnpm build:signed` (alias `pnpm build:local`) ejecuta [`scripts/build-local.sh`](./scripts/build-local.sh), que:
1. Usa `APPLE_SIGNING_IDENTITY` si está definida en el entorno, o autodetecta dinámicamente una identidad válida en tu Llavero (`Developer ID Application` → `dicta Local Dev` → `Apple Development`).
2. Compila `dicta.app`, limpia atributos extendidos (`xattr -cr`) y firma el bundle con `src-tauri/Entitlements.plist` (`audio-input` + `apple-events`) y `--options runtime --timestamp=none`, fijando el *Designated Requirement* al certificado + `ai.dotfn.dicta` (sin `cdhash`).
3. Verifica la firma con `codesign --verify --deep --strict` y `codesign -dr -`.

Para comprobarlo a mano después de compilar:

```bash
APP=src-tauri/target/release/bundle/macos/dicta.app
codesign -dv --verbose=4 "$APP"
codesign -d -r- "$APP"
spctl -a -vv "$APP"
```

El *Designated Requirement* debe incluir `identifier "ai.dotfn.dicta"` y el CN del certificado, y **no** `cdhash`. Eso es lo que conserva la autorización de Accesibilidad entre rebuilds.

Al pasar por primera vez de una compilación ad-hoc a una firmada con certificado estable, macOS pedirá re-autorizar Accesibilidad **una sola vez**; a partir de ahí el permiso se conserva entre rebuilds locales. Si no hay ningún certificado instalado en el Llavero, el script avisa y cae a firma ad-hoc sin fallar.

> [!IMPORTANT]
> Esta firma es **solo para desarrollo local**. Con un certificado `Apple Development` (o uno autofirmado), Gatekeeper rechaza el bundle en otros Macs (`spctl -a -vv` → `rejected`). Para distribuir sigue haciendo falta `Developer ID Application` + notarización (ver *Notas de distribución*).

Los artefactos generados quedan en:

- `src-tauri/target/release/bundle/macos/dicta.app`
- `src-tauri/target/release/bundle/dmg/dicta_0.1.0_aarch64.dmg` (~6.7 MB sin modelos)

### Latencias medidas (Apple M4 · `ggml-base.bin` Metal)

| Etapa | Latencia medida | Notas |
| --- | ---: | --- |
| Metal STT (frío, shader cacheado) | ~540 ms | Primera compilación de shaders Metal ~5.5 s una sola vez |
| Metal STT (caliente, `WhisperContext` en RAM) | **~195–210 ms** | Clip de ~4 s con detección automática de idioma |
| Limpieza determinista local ES/EN (sin Ollama) | **< 1 ms** | Sin red ni LLM cargado |
| Limpieza Ollama (`qwen2.5:7b` caliente) | ~710–850 ms | Con `qwen2.5:3b` baja aprox. a la mitad |
| Inyección al cursor (`⌘V` + restauración) | ~185 ms | Incluye pausa de 140 ms para restaurar el portapapeles previo |

### Tests unitarios (Rust)

```bash
cd src-tauri && cargo test
```

---

## Permisos de macOS

Para que el flujo *push-to-talk* funcione en cualquier aplicación, macOS requiere dos permisos (guiados en el primer arranque de **dicta**):

1. **Micrófono** (*Ajustes del Sistema → Privacidad y seguridad → Micrófono*): captura tu voz localmente.
2. **Accesibilidad** (*Ajustes del Sistema → Privacidad y seguridad → Accesibilidad*): permite escuchar la tecla global (`Option ⌥ derecha`) en segundo plano y enviar `⌘V` para pegar el texto en la aplicación activa.

> Si Accesibilidad aún no está habilitado, **dicta** igual funciona desde el botón lateral *"Mantén para dictar"* y copia el resultado al portapapeles para pegar manualmente con `⌘V`.

---

## Modelos Whisper (GGML multilingües)

Puedes descargar cualquiera de estos modelos directamente desde la app (Onboarding o *Ajustes → Motor STT*) o elegir un archivo `.bin` propio:

| Modelo | Archivo | Tamaño aprox. | Uso recomendado |
| --- | --- | ---: | --- |
| **Whisper Base** | `ggml-base.bin` | ~148 MB | Pruebas rápidas y mínimo consumo de RAM |
| **Whisper Small** *(recomendado)* | `ggml-small.bin` | ~488 MB | Mejor equilibrio velocidad/precisión para ES + EN |
| **Whisper Large v3 Turbo Q5** | `ggml-large-v3-turbo-q5_0.bin` | ~574 MB | Máxima precisión en acentos, términos técnicos y Spanglish |

Los modelos descargados se almacenan en:
`~/Library/Application Support/ai.dotfn.dicta/models/`

---

## Limpieza opcional con Ollama

**dicta** no exige tener un LLM corriendo ni mantiene modelos pesados cargados por su cuenta. Si ya usas [Ollama](https://ollama.com):

```bash
ollama pull qwen2.5:3b
ollama serve
```

Al detectar `http://127.0.0.1:11434`, **dicta** selecciona automáticamente el modelo configurado (o el mejor modelo ligero disponible como `qwen2.5:3b` / `qwen2.5:7b`) y aplica limpieza con `temperature: 0` y guardia anti-deriva.  
Si Ollama está apagado, **dicta** cae de forma silenciosa y en <1 ms al limpiador determinista local de muletillas ES/EN.

---

## Notas de distribución (firma y notarización)

El `.app` y `.dmg` construidos con `pnpm tauri:build` funcionan en otro Mac Apple Silicon, pero en este MVP no están firmados con certificado *Developer ID Application* ni notarizados por Apple.

Para distribuir fuera de equipos de desarrollo (sin advertencia de Gatekeeper):
1. Configurar `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD` (app-specific) y `APPLE_TEAM_ID`.
2. Habilitar Hardened Runtime + entitlements de audio/eventos en `src-tauri/tauri.conf.json`.
3. Ejecutar `pnpm tauri:build` para firmar y notarizar automáticamente.
