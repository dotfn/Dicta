---
name: dicta-landing-design
description: Sistema de diseño de la landing page de marketing de dicta (`landing/`). Úsalo al crear o editar cualquier pantalla, sección o componente bajo `landing/`, al elegir colores, tipografía, espaciado, radios, profundidad 3D o animaciones en la web de marketing, y antes de dar por terminada cualquier vista. La skill de la app (`.claude/skills/dicta-design/SKILL.md`) gobierna el chrome nativo del producto; esta skill gobierna la web de marketing y prevalece sobre `dotfn-taste` cuando discrepan.
---

# dicta — diseño de la landing de marketing

Fuente de los valores: `landing/src/app/globals.css` (tokens `--l-*` y `--hud-*`), `landing/src/components/SpatialStage.tsx`, `landing/src/components/LiveDictaWorkspace.tsx`, `landing/src/lib/webStt.ts` (`runonweb/stt`), capturas reales 2x de la app (`General` y `Modelos`, claro y oscuro, ES y EN) y [`.claude/skills/dicta-design/SKILL.md`](../../../.claude/skills/dicta-design/SKILL.md). Si este documento y `landing/` discrepan y el código es correcto, actualizar este documento en el mismo cambio.

## 1. Superficies

La web de marketing vive en `landing/` (Next.js App Router + TypeScript) y cubre una sola página bilingüe (**Español** e **English**):

1. **Barra superior mínima (`header`)**: fija con vidrio translúcido macOS Tahoe (`backdrop-filter: blur(20px) saturate(1.6)`), marca `dicta` con ícono real de la app a la izquierda, selector segmentado `ES` / `EN` y enlace `dotfn.dev` a la derecha.
2. **Primer viewport (`Hero` + espacio vivo en 3D)**: domina la marca `dicta`, un titular conciso, una línea de soporte concreta, un grupo de CTA honesto y, a la derecha, el **espacio interactivo en 3D de `dicta`** (`LiveDictaWorkspace` dentro de `SpatialStage`):
   - Nota editable de macOS en plano medio (`translateZ(24px)`) con controles reales de limpieza (`Sin limpieza` / `Suave` / `Media`) e indicador en reposo (`Barra mínima` / `Oculta`).
   - Cápsula oscura del HUD flotando en primer plano (`translateZ(56px)`) con medidor acústico real de 9 barras.
   - Tecla física 3D `fn / 🌐` (más atajo de teclado `⌥ Option`) conectada al micrófono real del navegador y a **`runonweb/stt`** (`onnx-community/whisper-tiny`, WebGPU/WASM multilingüe ES+EN) más limpieza instantánea ES/EN, junto a frases rápidas de un toque para sentir el flujo completo incluso sin permiso de micrófono.
   - Nunca se etiqueta como "demo": el visitante simplemente usa `dicta` directo en la página.
3. **App nativa en 3D (`#app`)**: explorador interactivo de la ventana real de macOS (`General` / `Modelos` × `Claro` / `Oscuro`, con capturas reales 2x en ES y EN) montado en `SpatialStage` con inclinación sutil ligada al scroll y brillo especular al pasar el cursor.
4. **Local y privado (`#local`)**: lista agrupada estilo Ajustes del Sistema de macOS con hechos concretos (`whisper.cpp · Metal`, limpieza `GGUF in-app` sin Ollama, `fn · ⌘V` global, permisos de Micrófono y Accesibilidad).
5. **Modelos locales (`#models`)**: catálogo tabular (`148 MB`, `488 MB` recomendado, `574 MB`, `GGUF` in-app, `.bin` propio) + nota transparente diferenciando `Whisper Tiny` vía `runonweb` en navegador frente a `whisper.cpp` nativo en Metal en macOS.
6. **Acceso anticipado (`#access`)**: cierre honesto mientras no haya `.dmg` público firmado y notarizado (formulario cliente validado + `mailto:hola@dotfn.dev`) y pie mínimo atribuido a `dotfn.dev`.

## 2. Gesto propio

**Una sola idea visual con profundidad espacial**: superficies claras y luminosas de macOS Tahoe con relieve 3D real (`perspective: 1400px`, planos en `translateZ`, brillo especular sobre vidrio y sombras en capas) contrastadas por dos elementos oscuros táctiles del producto: la **cápsula flotante del HUD** y la **tecla física `fn`**.

- La profundidad 3D se usa para dar presencia física a las superficies del producto (`LiveDictaWorkspace` y el visor nativo `#app`), no para girar tarjetas decorativas.
- Todo el texto de producto se inserta y responde en vivo, reforzando la sensación de usar la aplicación real.

## 3. Color

Todo color en `landing/` sale de tokens `--l-*` y `--hud-*` en `landing/src/app/globals.css`. Cero hex inline en componentes. Ratios medidos:

| Rol | Token | Valor | Contraste medido | Uso |
|:--|:--|:--|:--|:--|
| Lienzo principal | `--l-bg` | `#ffffff` | — | Fondo base |
| Lienzo atmosférico | `--l-canvas-tint` | `#f6f8fb` | — | Gradiente sutil macOS Tahoe del hero y visor |
| Superficie agrupada | `--l-surface` | `#f5f5f7` | — | Paneles agrupados, toolbars, grupos |
| Superficie secundaria | `--l-surface-alt` | `#ececef` | — | Fondo de controles segmentados |
| Vidrio barra superior | `--l-glass` | `rgba(255, 255, 255, 0.84)` | — | Header translúcido |
| Borde sutil | `--l-border` | `rgba(0, 0, 0, 0.1)` | — | Divisores `1 px` y marcos de grupo |
| Borde de control | `--l-control-border` | `#76767c` | `4.54:1` en `#fff` · `4.16:1` en `#f5f5f7` | Inputs, textarea, botones secundarios (WCAG 1.4.11) |
| Texto primario | `--l-text` | `#1d1d1f` | `16.83:1` sobre `--l-bg` | Titulares, cuerpo, controles |
| Texto secundario | `--l-text-2` | `#55555a` | `7.41:1` sobre `--l-bg` · `6.81:1` sobre `--l-surface` | Subtítulos, descripciones, notas |
| Acento relleno | `--l-accent-fill` / `-hover` | `#0066d6` / `#0054b3` | `5.42:1` / `6.70:1` con `#fff` | Botón primario, tecla `fn` activa, foco |
| Acento texto | `--l-accent-text` | `#0058b8` | `6.80:1` sobre `--l-bg` | Enlaces y botón de precarga |
| Tecla física 3D | `--l-key-bg` / `--l-key-ink` | `#1d1d1f` / `#f5f5f7` | `16.0:1` | Tecla `fn / 🌐` en reposo |
| HUD oscuro | `--hud-bg` / `--hud-ink` | `rgba(20, 20, 22, 0.94)` / `#f5f5f7` | `16.90:1` | Cápsula flotante del producto |

Sin gradientes violetas/índigo ni halos neón.

## 4. Tipografía y números

- **Sans**: `-apple-system, BlinkMacSystemFont, "SF Pro Display", "SF Pro Text", system-ui, sans-serif`.
- **Mono** (`fn`, `⌘V`, `488 MB`, `210 ms`): `ui-monospace, "SF Mono", Menlo, monospace` con `font-variant-numeric: tabular-nums`.
- **Escala web** (`minText: 14px` en toda la landing):
  - `H1`: `clamp(2.125rem, 3.6vw, 3.125rem)`, peso `700`, `line-height: 1.06`, `letter-spacing: -0.032em`, `text-wrap: balance`.
  - `H2`: `clamp(1.625rem, 2.5vw, 2.125rem)`, peso `700`, `line-height: 1.15`, `text-wrap: balance`.
  - Cuerpo: `16–17 px`, `line-height: 1.55`, medida acotada a `46–66ch`.
  - Controles, metadatos, tabla y HUD: `14–15 px`.

## 5. Espacio, forma, profundidad

- **Escala de espacio** (`landing/dotfn-audit.json`): `0, 2, 4, 8, 12, 16, 20, 24, 32, 40, 48, 64, 80, 96` px.
- **Contenedor**: `max-width: 1160px`, centrado mediante `flex` en las secciones padre (evitando `margin: auto` calculado fuera de escala).
- **Jerarquía de planos Z en `SpatialStage`**:
  - Fondo de escritorio: `translateZ(0px)`, radio `24px`, sombra de escenario `--l-stage-shadow`.
  - Ventana interactiva de escritura: `translateZ(24px)`, radio `16px`, sombra de ventana `--l-window-shadow`.
  - Cápsula oscura del HUD: `translateZ(56px)`, radio `999px`, sombra profunda `--hud-shadow`.
  - Tecla física `fn`: relieve `4px` en reposo (`--l-key-shadow`) → `1px` al presionar (`translateY(3px)`).

## 6. Movimiento

Movimientos intencionales, fluidos y acelerados por GPU (`transform` y `opacity`):

1. **Escenario 3D reactivo (`SpatialStage`)**: inclinación amortiguada con lerp (`0.12`) hasta `±4.5°` en el workspace del hero y `±3.5°` + asentamiento sutil ligado al scroll (`0–6°`) en el visor nativo, acompañada de reflejo especular radial que sigue al puntero.
2. **Tecla física `fn`**: hundimiento táctil `translateY(3px)` en `110ms cubic-bezier(0.22, 1, 0.36, 1)` y transición de color a `--l-accent-fill` mientras graba.
3. **HUD flotante y waveform**: entrada `180ms cubic-bezier(0.22, 1, 0.36, 1)`, 9 barras impulsadas por RMS real del micrófono (`55ms linear` en `scaleY`) o respiración suave en reposo, y barras de progreso/pulso en `loading` / `transcribing`.
4. **Feedback de pegado**: borde acento breve (`220ms`) alrededor de la ventana de notas al insertar texto en el cursor.

Bajo `@media (prefers-reduced-motion: reduce)`: toda animación, transición, inclinación 3D (`transform: none !important`) y reflejo especular se desactivan por completo.

## 7. Navegación

- Header fijo de `60px`, marca `dicta` a la izquierda, selector `ES / EN` y enlace `dotfn.dev` a la derecha. Sin menús hamburguesa ni desborde en `390px`.

## 8. Estados

- **Espacio interactivo (`LiveDictaWorkspace`)**:
  - Inicial: cápsula oscura visible con waveform, nota editable lista y tecla `fn` lista para dictar.
  - Descargando modelo (`runonweb/stt`): HUD en estado `loading` con barra de progreso real `0–100%` y botón de precarga sincronizado.
  - Grabando: tecla hundida en azul, punto rojo + 9 barras moviéndose con el RMS real del micrófono.
  - Transcribiendo / Limpiando / Pegado: texto parcial en vivo (`onPartial`), limpieza instantánea ES/EN, inserción directa en el cursor del `<textarea>`, barra discreta de comparación `Crudo:` y latencia en `tabular-nums`.
  - Error (micrófono denegado, sin voz o sin red): estado de error nativo en el HUD con retorno automático a reposo.
- **Visor nativo (`#app`)**: 4 combinaciones reales (`General` / `Modelos` × `Claro` / `Oscuro`) × 2 idiomas (`ES` / `EN`).
- **Formulario de acceso (`#access`)**: reposo, error de validación, guardado local honesto + canal `mailto:`.

## 9. Foco, teclado, puntero

- Contorno visible `2px solid var(--l-accent-fill)` con `outline-offset: 2px`.
- Atajo real `⌥ Option` (`Alt`) y soporte de `Space`/`Enter` sobre la tecla `fn` para dictar con teclado.
- En viewports táctiles (`< 1024px`), todos los controles interactivos miden al menos `44×44px`.

## 10. Escritura y tono (ES + EN)

- Español rioplatense sobrio y directo (`Mantené`, `Dictá`, `Avisame`) + English equivalente de primera clase, sin cadenas mezcladas.
- **Nunca escribir la palabra "demo"** en la interfaz: el producto se prueba directamente como parte natural de la página.
- **Prohibido**: fórmulas cliché tipo *"No es X, es Y"*, promesas falsas de `.dmg` disponible o mencionar Ollama en el flujo del producto.

## 11. Rechazado de entrada

- **Páginas planas con capturas estáticas inertes**: la landing debe tener relieve 3D real, iluminación sobre vidrio y una experiencia viva donde el visitante sienta que ya está usando `dicta` (incluyendo voz a texto real en el navegador con `runonweb`).
- **Gradientes violetas/índigo o estética SaaS oscura genérica**.
- **Estética editorial crema + serif + terracota**.
- **Tiras de métricas, filas de iconos en cajitas, cromo falso de navegador o badges flotantes sobre capturas**.
- **Etiquetar el workspace vivo como "demo"**.

## 12. Trampas conocidas

- `runonweb` exporta fuentes TypeScript directas (`./src/stt/index.ts`): declarar `transpilePackages: ["runonweb"]` en `next.config.ts` y alias `onnxruntime-node: false` y `sharp: false` en webpack para que `next build` no intente empaquetar binarios nativos de Node en cliente.
- Importar `runonweb/stt` siempre con `import("runonweb/stt")` dinámico dentro de eventos del cliente para no inflar el bundle inicial ni tocar `AudioContext` en SSR.
- Centrar `.l-container` con `flex` en los padres en vez de `margin: auto` evita lecturas de espaciado fuera de escala en `dotfn-audit`.

## 13. Todavía abierto

- URL pública definitiva del `.dmg` firmado y notarizado cuando se publique el release.
- Endpoint real de lista de espera (hoy persiste en `localStorage` como stub documentado + `mailto:hola@dotfn.dev`).

## 14. Antes de dar algo por terminado

1. `cd landing && pnpm typecheck && pnpm build` limpio y sin warnings.
2. `dotfn-audit` Tier 2 contra el servidor de producción en `1440x900` y `390x844` (ES + EN): `0` fallos duros, contraste AA limpio, áreas táctiles ≥ `44px` en mobile, `0` desborde horizontal, `0` animaciones activas bajo `prefers-reduced-motion: reduce`.
3. Inspeccionar capturas visuales reales (desktop + mobile) y verificar interactividad (frases rápidas, limpieza, switchers de vista/tema y carga de `runonweb/stt`).
