---
name: dicta-landing-design
description: Sistema de diseño de la landing page de marketing de dicta (`landing/`). Úsalo al crear o editar cualquier pantalla, sección o componente bajo `landing/`, al elegir colores, tipografía, espaciado, radios o animaciones en la web de marketing, y antes de dar por terminada cualquier vista. La skill de la app (`.claude/skills/dicta-design/SKILL.md`) gobierna el chrome nativo del producto; esta skill gobierna la web de marketing y prevalece sobre `dotfn-taste` cuando discrepan.
---

# dicta — diseño de la landing de marketing

Fuente de los valores: `landing/src/app/globals.css` (tokens `--l-*` y `--hud-*`), capturas reales del producto desde `src/` (`General`, `Modelos` y estados de `HudPill`) y la skill de la app de escritorio [`.claude/skills/dicta-design/SKILL.md`](../../../.claude/skills/dicta-design/SKILL.md). Si este documento y `landing/` discrepan y el código es correcto, actualizar este documento en el mismo cambio.

## 1. Superficies

La web de marketing vive en `landing/` (Next.js App Router + TypeScript, exportable estáticamente) y cubre una sola página editorial-técnica en **Español** e **English**:

1. **Barra superior mínima (`header`)**: fija con vidrio translúcido macOS Tahoe (`backdrop-filter: blur(20px) saturate(1.6)`), marca `dicta` con ícono real de la app a la izquierda, selector segmentado de idioma (`ES` / `EN`) y enlace discreto a `dotfn.dev` a la derecha.
2. **Primer viewport (`Hero`)**: domina la marca `dicta` (reconocible incluso sin navbar), un titular conciso, una línea de soporte concreta, un grupo único de CTA (acceso anticipado / aviso para macOS Apple Silicon, honesto mientras no haya DMG público) y un visual dominante del producto real: la ventana real de `dicta` en macOS junto a la cápsula oscura del HUD en vivo. Sin tiras de métricas, sin grillas de tarjetas, sin badges flotantes encima de la captura.
3. **Flujo push-to-talk (`Cómo funciona` / `How it works`)**: demostración interactiva de los estados reales del HUD (`Oculta` / `Barra mínima` / `Escuchando` / `Transcribiendo` / `Limpiando` / `Pegado`) con un ejemplo concreto antes/después de dictado y limpieza local ES + EN.
4. **Local y privado (`Todo corre en tu Mac` / `Runs on your Mac`)**: arquitectura directa sin nube ni cuentas — `whisper.cpp` nativo en Metal + modelos GGUF de limpieza descargados dentro de la app (sin Ollama en el flujo) + explicación transparente de Micrófono y Accesibilidad.
5. **Modelos (`Modelos locales` / `Local models`)**: tabla agrupada estilo Ajustes del Sistema de macOS con el catálogo real de Whisper GGML (`Base 148 MB`, `Small 488 MB` recomendado, `Large v3 Turbo 574 MB`), modelos GGUF de limpieza integrados y soporte para archivos `.bin` propios, acompañada de la captura real de la vista `Modelos`.
6. **Acceso anticipado (`Descarga / Aviso` / `Early access`)**: cierre compacto con formulario de aviso por correo (stub local documentado + alternativa `mailto:`), requisitos claros (macOS 14+, Apple Silicon) y pie mínimo atribuido a `dotfn.dev`.

## 2. Gesto propio

**Una sola idea visual**: calma nativa de macOS Tahoe (superficies blancas y gris frío `#f5f5f7`, divisores de `1 px`, controles cápsula y tipografía SF Pro) contrastada por el **HUD oscuro flotante con waveform de 9 barras** y el **ícono de la app** (squircle oscuro con 4 barras + punto rojo de grabación).

- La cápsula oscura del HUD (`--hud-bg`) aparece solo donde representa al producto real (hero y demostrador de estados). No se reutiliza para adornar tarjetas genéricas ni badges decorativos.
- Toda captura de interfaz proviene de la app real de `dicta` (sin marcos de navegador falsos ni mocks dibujados a mano).

## 3. Color

Todo color en `landing/` sale de tokens `--l-*` y `--hud-*` en `landing/src/app/globals.css`. Cero hex inline en componentes. Ratios medidos con `lint_design_md.py --contrast`:

| Rol | Token | Valor | Contraste medido | Uso |
|:--|:--|:--|:--|:--|
| Lienzo principal | `--l-bg` | `#ffffff` | — | Fondo general de la página |
| Superficie agrupada | `--l-surface` | `#f5f5f7` | — | Paneles agrupados estilo macOS, caja de ventana |
| Superficie secundaria | `--l-surface-alt` | `#ececef` | — | Fondo de controles segmentados y keycaps |
| Vidrio barra superior | `--l-glass` | `rgba(255, 255, 255, 0.82)` | — | Header translúcido con `blur(20px)` |
| Borde sutil | `--l-border` | `rgba(0, 0, 0, 0.09)` | — | Divisores `1 px` y marcos de grupo |
| Borde de control | `--l-control-border` | `rgba(0, 0, 0, 0.34)` | ≥ 3:1 (WCAG 1.4.11) | Inputs, botones secundarios, keycaps |
| Texto primario | `--l-text` | `#1d1d1f` | `16.83:1` sobre `--l-bg` · `15.46:1` sobre `--l-surface` | Titulares, cuerpo, etiquetas |
| Texto secundario | `--l-text-2` | `#55555a` | `7.41:1` sobre `--l-bg` · `6.81:1` sobre `--l-surface` | Subtítulos, descripciones, notas |
| Acento interactivo | `--l-accent` | `#007aff` | — | Foco visible y detalles no textuales |
| Acento relleno | `--l-accent-fill` | `#0066d6` | `5.42:1` con `#ffffff` | Botón primario y estado activo |
| Acento relleno hover | `--l-accent-fill-hover` | `#0054b3` | `6.70:1` con `#ffffff` | Hover del botón primario |
| Acento texto | `--l-accent-text` | `#0058b8` | `6.80:1` sobre `--l-bg` · `6.25:1` sobre `--l-surface` | Enlaces y etiquetas destacadas |
| Éxito | `--l-green` / `--l-green-soft` | `#12633d` / `#edf6f0` | `6.62:1` | Confirmaciones con texto o ícono |
| Error | `--l-red` / `--l-red-soft` | `#c41d1d` / `#fdf0f0` | `5.50:1` | Validación de formulario |
| HUD oscuro | `--hud-bg` / `--hud-ink` | `rgba(20, 20, 22, 0.94)` / `#f5f5f7` | `16.90:1` | Cápsula flotante del producto |
| HUD secundario | `--hud-muted` | `#adadb2` | `8.23:1` sobre `--hud-bg` | Etiquetas secundarias en la cápsula |
| HUD estado | `--hud-rec` / `--hud-accent` / `--hud-done` | `#ff453a` / `#409cff` / `#30d158` | — | Punto de grabación, pulso transcripción, check |

Dónde nunca se usa color: sin gradientes de texto, sin fondos violetas/índigo, sin halos neón detrás del hero.

## 4. Tipografía y números

- **Sans**: `-apple-system, BlinkMacSystemFont, "SF Pro Display", "SF Pro Text", system-ui, sans-serif`.
- **Mono** (atajos `fn`, `⌘V`, tamaños `488 MB`, latencias `210 ms`): `ui-monospace, "SF Mono", Menlo, monospace` con `font-variant-numeric: tabular-nums`.
- **Escala web** (mínimo `14 px` en toda la landing, conforme a `landing/dotfn-audit.json`):
  - `H1`: `clamp(2.25rem, 4.4vw, 3.375rem)` (`36–54 px`), peso `700`, `line-height: 1.08`, `letter-spacing: -0.03em`, `text-wrap: balance`.
  - `H2`: `clamp(1.625rem, 2.6vw, 2.125rem)` (`26–34 px`), peso `650`, `line-height: 1.16`, `letter-spacing: -0.022em`, `text-wrap: balance`.
  - `H3`: `17–18 px`, peso `600`, `line-height: 1.3`, `text-wrap: balance`.
  - Cuerpo principal: `16–18 px`, `line-height: 1.55`, medida acotada a `45–68ch`.
  - Secundario / controles / tabla: `14–15 px`, `line-height: 1.45`.
- **Nada por debajo de `14 px`** en texto visible de la web.

## 5. Espacio, forma, profundidad

- **Escala de espacio** (declarada en `landing/dotfn-audit.json`): `4, 8, 12, 16, 20, 24, 32, 40, 48, 64, 80, 96` px (más `0` y `2` solo en padding interno de controles segmentados).
- **Ancho de contenido**: contenedor centrado `max-width: 1080px` con padding horizontal `24px` (mobile `16px`).
- **Radios con regla de anidamiento** (`radio interior = radio exterior - inset`):
  - Marco de ventana de producto: `20px` (imagen interior sin borde extra).
  - Contenedores agrupados (`.l-group`): `16px` → filas internas `12px` cuando llevan fondo.
  - Keycaps (`<kbd>`): `8px`.
  - Controles interactivos (botones, segmentados, inputs de píldora, cápsula HUD): `999px` (cápsula) o `12px` para campos de texto.
- **Profundidad**: sombra únicamente en elementos que flotan — la cápsula HUD y el marco de ventana real de macOS (`0 24px 60px rgba(0, 0, 0, 0.14), 0 2px 8px rgba(0, 0, 0, 0.06)`). Los grupos planos sobre la página usan solo fondo `--l-surface` + borde `1px solid var(--l-border)`, sin sombra.

## 6. Movimiento

Solo **3 movimientos intencionales**, estrictamente en `transform` y `opacity`:

1. **Cambio de fase del HUD**: entrada con `180ms cubic-bezier(0.22, 1, 0.36, 1)` sobre `opacity` y `transform: translateY(4px) scale(0.97) → none` (misma curva medida en `src/styles/hud.css`).
2. **Waveform del HUD en estado `Escuchando` / `Listening`**: 9 barras de `2px × 18px` animadas suavemente con `transform: scaleY(...)`, reproduciendo el medidor acústico real de `HudPill.tsx`.
3. **Respuesta táctil de botones cápsula**: `transform: scale(0.985)` en `:active` (`120ms ease-out`).

Sin animaciones de aparición por scroll en cada bloque, sin puntos pulsantes sin estado real.
Bajo `@media (prefers-reduced-motion: reduce)`: todas las animaciones y transiciones quedan en `none` / `0.01ms` (`animation: none !important; transition: none !important;`), dejando la waveform en una postura estática equilibrada.

## 7. Navegación

- Header fijo de `60px` de alto, sin menús desplegables ni hamburguesas.
- Izquierda: marca `dicta` (ícono de `28×28 px` + wordmark `dicta`) como enlace a `#top`.
- Derecha: control segmentado bilingüe `ES` / `EN` + enlace sobrio `dotfn.dev`.
- En mobile (`390px`): el mismo header entra en una sola fila limpia con áreas táctiles ≥ `44×44 px` sin desborde horizontal.

## 8. Estados

- **Idioma**: detección inicial según `navigator.languages` (español por defecto si el navegador incluye `es`, si no inglés; conmutador inmediato `ES` / `EN` persistido en `localStorage` y sincronizado con `<html lang>`).
- **Demostrador del HUD**: 5 estados seleccionables con teclado o clic (`Oculta` / `Barra mínima`, `Escuchando`, `Transcribiendo`, `Limpiando`, `Pegado`) con transcripción cruda y limpia acorde al idioma activo.
- **Formulario de aviso (CTA)**:
  - Reposo: input de email etiquetado + botón primario `"Avisame cuando salga"` / `"Notify me"`.
  - Error: validación clara si el email está vacío o mal formado (`role="alert"`).
  - Enviado: confirmación honesta indicando que el aviso quedó registrado en este navegador y ofreciendo el enlace `mailto:` directo para asegurar recepción mientras se conecta el endpoint definitivo.

## 9. Foco, teclado, puntero

- Foco visible en todo elemento interactivo: `outline: 2px solid var(--l-accent); outline-offset: 2px;`.
- Áreas interactivas: mínimo `44×44 px` en viewports táctiles (`< 1024px`) y al menos `36–44 px` de alto en desktop.
- Etiquetas explícitas (`<label>`) en el campo de email; `role="tablist"`/`role="tab"` o `aria-pressed` en los selectores de idioma y estados del HUD.
- Zoom del viewport nunca restringido (`width=device-width, initial-scale=1`).

## 10. Escritura y tono (ES + EN)

- **Español (primario)** con voz de builder argentino sobrio: directo, técnico cuando importa, voseo natural y medido (`"Mantené fn"`, `"Avisame"`, `"Corre en tu Mac"`), sin exageraciones de marketing ni tono corporativo de LinkedIn.
- **English (primera clase)**: traducción equivalente y natural, sin mezclas ni cadenas a medio traducir.
- **Prohibido**: fórmulas cliché del tipo *"No es X, es Y"* / *"Not X, it's Y"*, signos de exclamación en titulares, subtítulos que repitan el título, prometer un DMG público que todavía no existe.
- **Hechos del producto**: Tauri 2 para macOS Apple Silicon, `whisper.cpp` nativo en Metal, modelos GGUF de limpieza descargables dentro de la app (sin cuenta, sin Ollama en el flujo), ES + EN desde el día 1, HUD oculto por defecto o barra mínima, `fn / Globe` push-to-talk, permisos de Micrófono y Accesibilidad.

## 11. Rechazado de entrada

- **Gradientes violetas/índigo o estética SaaS oscura genérica**: `dicta` es una utilidad nativa de macOS hermana de Lumus Control; el lienzo es claro y calmo, con la oscuridad reservada a la cápsula del HUD.
- **Estética editorial crema + serif + terracota**: ya descartada en `dicta-design`.
- **Tiras de estadísticas, filas de 3–4 iconos en cajitas, grillas de tarjetas en el hero o badges flotantes sobre capturas**: ruido de plantilla.
- **Cromo falso de navegador o mockups dibujados**: se muestran capturas reales de `dicta` en un marco limpio de ventana macOS.
- **Mencionar Ollama en el flujo del producto o inventar un link de descarga `.dmg`**: el flujo del producto usa modelos GGUF in-app y no hay DMG público todavía.

## 12. Trampas conocidas

- En Next.js con `next/image` y `output: 'export'`, usar `images: { unoptimized: true }` para servir los PNG 2x reales sin requerir servidor de optimización.
- `dotfn-audit` evalúa contraste real pintando capas sobre canvas: evitar bordes de controles con baja opacidad (`< 0.32`) porque fallan WCAG 1.4.11 (`3:1`) sobre fondos claros.
- `dotfn-audit` marca cualquier párrafo de más de 2 líneas fuera de `45–80ch` y cualquier valor de `margin`/`padding`/`gap` fuera de la escala declarada: limitar anchos de texto con `max-width` en `ch` y usar solo tokens `--sp-*`.

## 13. Todavía abierto

- URL pública definitiva del instalador `.dmg` firmado y notarizado cuando se publique el primer release.
- Endpoint real de lista de espera (hoy el formulario valida, confirma en cliente y ofrece `mailto:` como canal real inmediato, documentado en `landing/README.md`).

## 14. Antes de dar algo por terminado

1. `cd landing && pnpm build` limpio sin errores de TypeScript ni warnings rotos.
2. `dotfn-audit` Tier 2 contra el build de producción en `1440x900` y `390x844` (y verificando ES + EN): `0` fallos duros, contraste AA limpio, áreas táctiles ≥ `44px` en mobile, `0` desborde horizontal, `0` animaciones activas bajo `prefers-reduced-motion: reduce`.
3. Inspeccionar visualmente las capturas reales de primer viewport desktop y mobile (`390px`) antes de abrir o actualizar el PR.
