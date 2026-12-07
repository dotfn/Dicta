---
name: dicta-landing-design
description: Sistema de diseño de la landing page de marketing de dicta (`landing/`). Úsalo al crear o editar cualquier pantalla, sección o componente bajo `landing/`, al elegir colores, tipografía, espaciado, radios, profundidad 3D, transiciones o animaciones en la web de marketing, y antes de dar por terminada cualquier vista. La skill de la app (`.claude/skills/dicta-design/SKILL.md`) gobierna el chrome nativo del producto; esta skill gobierna la web de marketing y prevalece sobre `dotfn-taste` cuando discrepan.
---

# Dicta — diseño de la landing de marketing

Fuente de los valores: captura real de referencia de `affectui.com` (`--dark-btn-*`, `--shadow-card`, `--shadow-pop`, `--ease-out`, `--rc-ease`, `@keyframes lp-rise`), identidad real del creador **Nicolás Jiménez (`dotfn`)** desde `dotfn.dev`, capturas reales 2x de la app de escritorio (`General`, `Modelos` y `Limpieza`, claro y oscuro, ES y EN) y [`.claude/skills/dicta-design/SKILL.md`](../../../.claude/skills/dicta-design/SKILL.md).

## 1. Superficies

Una sola página bilingüe (**Español** e **English**) con lenguaje de galería arquitectónica blanca de alta precisión (inspirada en `affectui.com`) + profundidad 3D macOS Tahoe + ecosistema **dotfn**:

1. **Header translúcido (`64px`)**: marca `Dicta` (ícono + wordmark) + sello discreto con el logo SVG real de `dotfn` (`2:1` ajustado) a la izquierda; navegación anclada (`Arquitectura`, `App nativa`, `Modelos`, `Proyectos`) en el centro; selector `ES / EN` + botón oscuro maquinado `Instalar` a la derecha.
2. **Hero arquitectónico centrado + espacio vivo 3D (`#top`)**:
   - Composición centrada (`max-width: 1080px`) con entrada escalonada `lp-rise` (blur `4px` → nítido + `translateY(10px → 0)`), flanqueada en escritorio por fragmentos sutiles y traslúcidos del producto en los márgenes que se disuelven hacia blanco.
   - Sello interactivo de versión (`Dicta · v0.1.0 · macOS 14+ Apple Silicon · Apache-2.0`) + H1 en peso `500` con tracking cerrado (`-0.035em`) + línea de soporte + par de botones (`Descargar v0.1.0 (.dmg)` maquinado + `Ver en GitHub` suave) + barra copiable de Homebrew (`brew install --cask dotfn/tap/dicta`).
   - Directamente debajo, en el primer plano del hero: el **espacio interactivo 3D de `Dicta`** (`LiveDictaWorkspace` dentro de `SpatialStage`), con nota editable, controles reales de limpieza y reposo, cápsula oscura del HUD en `translateZ(56px)`, tecla física 3D `fn / 🌐` y voz a texto real en el navegador con **`runonweb/stt`** (`WebGPU/WASM`). Nunca se etiqueta como "demo".
3. **Grilla Bento interactiva (`#craft`)** (inspirada en la galería de tarjetas con `inset` de `affectui.com`):
   - **Fila superior (2 tarjetas amplias)**:
     - Izquierda: **Flujo Push-to-Talk vivo** (escena interactiva animada `Captura` → `Metal` → `Limpieza` → `Anclaje`).
     - Derecha: **Ecosistema orbital** (anillos concéntricos finos con el ícono de `Dicta` al centro y nodos `ES`, `EN`, `Metal`, `GGUF`, `Brew`, `⌘V`).
   - **Fila inferior (3 tarjetas)**:
     - **100 % en tu disco**: vista limpia del directorio `ai.dotfn.dicta / models` con pesos reales en `tabular-nums`.
     - **Controles reales de limpieza y atajo**: switches y selector interactivo que transforman una frase real dentro de la tarjeta al instante.
     - **Claro y oscuro nativo**: interruptor interactivo en la esquina superior derecha que alterna con transición suave la vista interna entre modo claro y oscuro de macOS Tahoe.
4. **App nativa en 3D (`#app`)**: explorador interactivo de capturas reales 2x (`General` / `Modelos` / `Limpieza` × `Claro` / `Oscuro`) montado en `SpatialStage` con inclinación ligada al scroll y brillo especular.
5. **Modelos locales (`#models`)**: lista agrupada estilo Ajustes del Sistema de macOS con el catálogo real (`Base 148 MB`, `Small 488 MB` recomendado, `Large v3 Turbo 574 MB`, `Qwen2.5 0.5B / 1.5B GGUF`, `Servidor externo o solo reglas 0 MB`) + nota técnica diferenciando `runonweb` en navegador frente a `whisper.cpp` nativo en Metal.
6. **Creador y ecosistema dotfn (`#creator`)**:
   - Encabezado con el **squircle oscuro `48×48` con `DotfnMark`** (sin foto personal) y bio real de **Nicolás Jiménez (`dotfn`, Mar del Plata, Argentina)** + enlaces directos (`dotfn.dev`, LinkedIn, GitHub, X).
   - **Acordeón horizontal expandible** (inspirado en las tarjetas `--rc-*` de `affectui.com` con curva `cubic-bezier(0.45, 0, 0.2, 1)`): muestra las apps de escritorio publicadas por Nicolás (`lumus-control`, `dotphin`, `brewmenu`) con sus íconos reales, métricas/pruebas y enlaces directos.
7. **CTA final luminoso (`#install`)**: tarjeta de instalación real para macOS Apple Silicon con cintas suaves de luz azul hielo en movimiento sutil, comando copiable de Homebrew (`brew install --cask dotfn/tap/dicta`), descarga directa del `.dmg` de GitHub Releases, enlace al repositorio `dotfn/Dicta` (Apache-2.0) y mail directo `dotfn.contact@gmail.com`.
8. **Footer arquitectónico multi-columna**: logo `Dicta × •fn` + firma de Nicolás Jiménez a la izquierda; columnas limpias de `Dicta`, `Proyectos` y `Creador` a la derecha.

## 2. Gesto propio

**Precisión arquitectónica blanca (`affectui.com`) + relieve espacial macOS Tahoe + hardware oscuro táctil (`HUD` + botón maquinado + tecla `fn`)**.
Las superficies base son blanco puro `#ffffff` y `#fafafa` con bordes casi imperceptibles (`rgba(10, 10, 10, 0.07)`), marcos anidados (`padding: 6px` + radio exterior `18px` → radio interior `12px`), y botones oscuros con bisel superior de luz (`--dark-btn-*`).

## 3. Color

Todo color sale de tokens en `landing/src/app/globals.css`. Ratios medidos para cumplir WCAG AA (`≥ 4.5:1` texto normal, `≥ 3:1` controles):

| Rol | Token | Valor | Uso |
|:--|:--|:--|:--|
| Lienzo | `--l-bg` | `#ffffff` | Fondo general |
| Superficie panel | `--l-panel` | `#fcfcfc` | Tarjetas bento exteriores |
| Superficie preview | `--l-preview` | `#fafafa` | Lienzo interior anidado de cada tarjeta |
| Superficie suave | `--l-surface` | `#f5f5f5` | Botones secundarios, segmentados, filas |
| Borde fino | `--l-border` | `rgba(10, 10, 10, 0.08)` | Marcos de tarjetas y divisores |
| Borde de control | `--l-control-border` | `#737378` | Inputs, textarea y controles con borde (WCAG 1.4.11 ≥ 4.5:1) |
| Tinta primaria | `--l-text` | `#0a0a0a` | Titulares y texto principal (`19.7:1` en `#fff`) |
| Tinta secundaria | `--l-text-2` | `#52525b` | Subtítulos y descripciones (`7.6:1` en `#fff`) |
| Botón maquinado | `--dark-btn-top` / `--dark-btn-bottom` | `#323137` / `#201e25` | CTA primario, tecla `fn` y botones oscuros (`#fafafa`, `15.1:1`) |
| Acento macOS | `--l-accent-fill` / `--l-accent-text` | `#0066d6` / `#0058b8` | Switches, foco, badges activos y enlaces (`5.42:1` / `6.80:1`) |
| Éxito | `--l-green` / `--l-green-soft` | `#12633d` / `#edf6f0` | Confirmaciones y estado `Pegado` |
| HUD oscuro | `--hud-bg` / `--hud-ink` | `rgba(20, 20, 22, 0.94)` / `#f5f5f7` | Cápsula flotante del producto (`16.9:1`) |

## 4. Tipografía y números

- **Display y cuerpo**: `Inter` (self-hosted vía `next/font/google`) + `-apple-system, BlinkMacSystemFont, "SF Pro Display", system-ui, sans-serif`.
- **Mono**: `ui-monospace, "SF Mono", Menlo, monospace` con `font-variant-numeric: tabular-nums`.
- **Pesos clave** (tomados de `affectui.com`): `500` para `H1` y `H2` (más refinado que `700` pesado) con tracking `-0.035em` en `H1` y `-0.025em` en `H2`; `600` solo en etiquetas cortas, botones y nombres de marca.
- **Mínimo `14px`** en todo texto visible (`dotfn-audit.json`).

## 5. Espacio, forma, profundidad

- **Escala de espacio** (`landing/dotfn-audit.json`): `0, 2, 4, 6, 8, 12, 16, 20, 24, 32, 40, 48, 64, 80, 96` px.
- **Contenedor**: `max-width: 1080px`, centrado mediante `flex` en los contenedores padre (cero `margin: auto` fuera de escala).
- **Anidamiento**: tarjeta `18px` con inset `6px` → preview interno `12px`. Sombras medidas: `--shadow-card` y `--shadow-pop` (`0 4px 42px rgba(0,0,0,0.06), 0 2px 6px rgba(0,0,0,0.05)`).

## 6. Movimiento y transiciones

Sistema de movimiento capturado de `affectui.com` + profundidad 3D de `dicta`:

1. **Entrada `lp-rise` (`520ms cubic-bezier(0.22, 1, 0.36, 1)`)**: `opacity: 0; filter: blur(4px); transform: translateY(10px)` → nítido en hero (escalonado) y en secciones al entrar en viewport (`Reveal` via `IntersectionObserver`).
2. **Interacción táctil (`180ms cubic-bezier(0.22, 1, 0.36, 1)`)**: botones presionan a `scale(0.97)`; tecla física `fn` se hunde `translateY(3px)`.
3. **Escenario 3D reactivo (`SpatialStage`)**: tilt suavizado por lerp (`0.12`, máx `±4°`) + reflejo especular radial + planos `translateZ`.
4. **Acordeón horizontal de proyectos (`420ms cubic-bezier(0.45, 0, 0.2, 1)`)**: expansión fluida de ancho (`flex-grow` / `grid-template-columns`) y fade de contenido al seleccionar cada proyecto de `dotfn`.
5. **Escenas vivas bento**: órbita suave en tarjeta de ecosistema, waveform 60fps en HUD, cross-fade claro/oscuro y cintas luminosas suaves (`lp-cta-drift`) en el cierre.
6. **`prefers-reduced-motion: reduce`**: desactiva todas las animaciones, transiciones, blur de entrada y transformaciones 3D (`animation: none !important; transition: none !important; transform: none !important; opacity: 1 !important; filter: none !important`).

## 7. Navegación, Estados, Foco y Escritura

- Header sticky limpio; en mobile `< 1024px` oculta los enlaces anclados del centro para mantener una sola fila despejada con áreas táctiles ≥ `44×44px`.
- Foco visible `2px solid var(--l-accent-fill)` con `outline-offset: 2px`.
- Voz de creador argentino directa y sobria en ES, English natural en EN. Nunca escribir la palabra "demo". Email real del creador: `dotfn.contact@gmail.com`.

## 8. Rechazado de entrada

- Páginas planas con cajas grises genéricas o capturas inertes.
- Titulares pesados `700` con mucho ruido visual en vez de `500` con tracking ajustado.
- Etiquetar el espacio interactivo como "demo".
- Inventar enlaces de descarga `.dmg` falsos o correos ficticios en vez de los canales reales de `dotfn`.
- **Repetir texto `"dotfn"` / `"por dotfn"` al lado de `DotfnMark` (`•fn`)**: el isotipo `•fn` ya se lee como la marca; duplicar la palabra genera ruido visual.
- **Desmontar contenido al cambiar tarjetas expandibles o pestañas de distinta altura**: provoca reflow violento del texto y saltos de altura durante la animación. Usar `container-type: inline-size` con ancho fijo `var(--rc-open)` y altura bloqueada en acordeones horizontales, y `aspect-ratio` fijo con cross-fade en visores de capturas.

## 9. Antes de dar algo por terminado

1. `cd landing && pnpm build && pnpm typecheck` limpio sin warnings.
2. `dotfn-audit` Tier 2 en `1440×900` y `390×844` (ES + EN): `0` fallos duros, `0` bajo contraste, `0` targets pequeños, `0` animaciones activas bajo `prefers-reduced-motion: reduce`, `0` errores de consola/red.
3. Inspección visual real de las capturas desktop y mobile.
