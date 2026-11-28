---
name: dicta-design
description: Sistema de diseño de la app de escritorio dicta (dictado local push-to-talk para macOS, hermana visual de Lumus Control estilo macOS Tahoe + HUD estilo Wispr Flow). Úsalo al tocar cualquier pantalla o componente bajo `.mac-app` (App, SettingsView, OnboardingView, primitives) o el HUD flotante (`HudPill`, `hud.css`), al elegir un color, espacio, radio, tipografía o animación, y antes de dar por terminada una pantalla.
---

# dicta — diseño de la app

Fuente de los valores: `src/styles/app.css` (tokens `--m-*` y componentes de ventana principal), `src/components/primitives.tsx` (primitivas compartidas) y `src/styles/hud.css` (cápsula flotante HUD). Si este documento y el código discrepan y el código está bien, actualizar este documento en el mismo cambio.

Referencias de origen: `lumus-control` (panel lateral flotante translúcido estilo macOS Tahoe, listas agrupadas de Ajustes del Sistema, controles cápsula, radios concéntricos) y Wispr Flow (HUD oculto por defecto en reposo, opción de barra mínima ultra discreta en el borde inferior central y cápsula oscura compacta con waveform real al dictar).

## 1. Superficies

- **Ventana principal (`main`)**:
  - **General**: estado del motor de dictado (hero con `DictaTile`), atajo global y modo de activación, comportamiento del HUD en reposo (`Oculta` / `Barra mínima`), idioma, pegado automático, apariencia (Sistema / Claro / Oscuro) y permisos de macOS.
  - **Motor STT**: catálogo de modelos Metal Whisper (descarga con progreso, selección activa) y carga de archivo GGML `.bin` personalizado.
  - **Limpieza**: activación e intensidad (`Ninguna` / `Suave` / `Media`), estado y selector de modelo de Ollama local, y área de prueba inmediata.
  - **Historial**: dictados recientes en memoria de sesión con métricas en `tabular-nums`, copia al portapapeles y vaciado.
  - **Guía de inicio (`OnboardingView`)**: permisos, descarga de modelo y campo de prueba en vivo con el mismo lenguaje de secciones agrupadas y barra superior arrastrable.
- **HUD flotante (`hud`)**:
  - Ventana transparente, siempre visible encima de todos los Spaces y apps en pantalla completa, click-through (`ignoresMouseEvents`) y sin robar nunca el foco (`orderFrontRegardless` / `orderOut`).
  - Estados: `idle` (`Oculta` por defecto o `Barra mínima` 44×6 px), `recording` (waveform de 9 barras en tiempo real), `transcribing`, `cleaning`, `done`, `error`.

## 2. Gesto propio

- En la ventana principal: el **mosaico de estado de dictado** (`DictaTile`, 60×60 px radio 17 px en el encabezado), que refleja de un vistazo si `dicta` está listo, grabando, procesando o pendiente de modelo/permisos. Todo lo demás es neutro más el acento del sistema.
- En el escritorio: el **HUD mínimo estilo Wispr Flow**, invisible cuando no se usa (o reducido a una línea-cápsula de 44×6 px en el borde inferior) que se expande a una cápsula oscura compacta con barras de audio reales solo al dictar.

## 3. Color

Todo color de la ventana principal sale de un token `--m-*` definido en `.mac-app` (claro) y `.dark .mac-app` (oscuro). Ningún hex inline en componentes, salvo los fondos fijos de `IconTile`.

| Rol | Token | Claro | Oscuro | Uso |
|:--|:--|:--|:--|:--|
| Fondo de ventana | `--m-bg` | `#ffffff` (vibrant `rgba(255,255,255,0.62)`) | `#1e1e20` (vibrant `rgba(24,24,26,0.62)`) | Superficie principal |
| Panel lateral | `--m-sidebar` | `#f3f3f5` (vibrant `rgba(255,255,255,0.5)`) | `#28282b` (vibrant `rgba(255,255,255,0.07)`) | Sidebar flotante |
| Grupo | `--m-group` | `rgba(0,0,0,0.035)` | `rgba(255,255,255,0.05)` | Listas agrupadas |
| Superficie elevada | `--m-elevated` | `#ffffff` | `#2c2c2e` | Segmento activo, popovers |
| Vidrio | `--m-glass` + `--m-glass-shadow` | `rgba(255,255,255,0.78)` | `rgba(255,255,255,0.1)` | Cápsulas de barra superior |
| Texto | `--m-text`, `--m-text-2` | `#1d1d1f`, `#636366` | `#f5f5f7`, `#a1a1a6` | Primario y secundario (≥ 4.5:1) |
| Decorativo | `--m-text-3` | `#8e8e93` | `#7c7c80` | Solo íconos/glifos decorativos |
| Acento | `--m-accent` | `#007aff` | `#0a84ff` | Interruptores, progreso, foco |
| Acento con texto | `--m-accent-fill` | `#0068d9` | `#0a69d2` | Fila activa y botón primario (texto `#fff` ≥ 4.5:1) |
| Enlace / texto acento | `--m-accent-text` | `#0058b8` | `#409cff` | Texto de acento legible |
| Estados | `--m-green`, `--m-orange`, `--m-red` | `#1a7f37`, `#b25000`, `#d70015` | `#30d158`, `#ff9f0a`, `#ff6961` | Siempre acompañados de texto o ícono |

HUD flotante (`--hud-*` en `hud.css`): siempre oscuro para contraste sobre cualquier fondo de escritorio (`rgba(22, 22, 24, 0.92)`, borde `rgba(255, 255, 255, 0.14)`, texto `#f5f5f7`).

## 4. Tipografía y números

- Fuente del sistema: `-apple-system, BlinkMacSystemFont, 'SF Pro Text', system-ui, sans-serif`.
- Monoespaciada (atajos, rutas, tamaños MB, latencias): `ui-monospace, 'SF Mono', Menlo, monospace` con `font-variant-numeric: tabular-nums`.
- Escala: `12 px` (secundario, encabezados de barra lateral, métricas) · `13 px` (cuerpo, filas, controles) · `15 px` (título de barra) · `17 px` (estado vacío) · `22 px / 700` (título hero).
- **Nada por debajo de 12 px.**

## 5. Espacio, forma, profundidad

- Escala de espacio: `2, 4, 6, 8, 10, 12, 14, 16, 20, 24, 28, 32` (declarada en `dotfn-audit.json`).
- Radios concéntricos: ventana `26` (macOS) → panel lateral `18` (`26 - 8`) → grupo y aviso `16` → fila lateral `10` → campo/textarea `10`.
- Controles en **cápsula** (`999px`): botones, control segmentado, select, chips, grupo de barra superior, interruptores y perillas.
- Sombra solo en elementos flotantes: panel lateral, cápsulas de vidrio, perillas de interruptor, HUD flotante. Los grupos no llevan sombra.
- Bordes de `0.5 px` (o `1 px` en el HUD para nitidez sobre escritorios diversos).

## 6. Movimiento

- Interruptor: `200 ms cubic-bezier(0.3, 0.7, 0.3, 1)`.
- Entrada/salida del HUD: `180 ms cubic-bezier(0.22, 1, 0.36, 1)` en `transform` y `opacity`; salida más rápida (`140 ms`).
- Barras de waveform del HUD: `55 ms linear` sobre `transform: scaleY(...)`.
- Selección de fila lateral: sin transición (respuesta inmediata).
- `prefers-reduced-motion: reduce`: todas las animaciones y transiciones desactivadas (`0.01ms` / `none`).

## 7. Navegación y arrastre de ventana

- Panel lateral persistente (`224 px`), colapsable a cajón por debajo de `640 px` (`@container app`).
- Toda la franja superior (`52 px` en sidebar + `52 px` en toolbar, y cabecera de onboarding) es región de arrastre nativa (`data-tauri-drag-region` en contenedor y nodos de texto no interactivos) con permiso `core:window:allow-start-dragging`. Botones y controles nunca llevan `data-tauri-drag-region`.
- `trafficLightPosition: { x: 22, y: 28 }` alineado con `.mac-sidebar__top--traffic` (`52 px`).

## 8. Estados

- **Sin modelo descargado**: aviso ámbar accionable con acceso directo a Motor STT.
- **Permisos pendientes**: aviso claro con botones directos para solicitar y abrir Ajustes del Sistema.
- **Ollama offline**: aviso informativo sereno indicando que el limpiador determinista ES/EN sigue activo sin latencia.
- **Historial vacío**: estado vacío centrado con ícono, explicación breve y atajo configurado.

## 9. Foco, teclado, puntero

- Foco visible: contorno de `3 px` de `rgba(var(--m-accent-rgb), 0.55)` (`outline-offset: 1px`).
- Área mínima de puntero `24×24 px` (botones `28 px` de alto, filas laterales `32 px`, filas de ajuste `46 px`).
- `role="switch"` en interruptores, `role="radiogroup"` / `role="radio"` en controles segmentados, `role="status"` / `aria-live="polite"` en el HUD.

## 10. Escritura

- Español neutro claro, frases cortas, sin signos de exclamación innecesarios.
- Unidades con espacio: `"488 MB"`, `"320 ms"`.
- Botones nombran el resultado: `"Descargar"`, `"Usar"`, `"Comprobar"`, `"Limpiar"`.

## 11. Rechazado

- **Estética editorial papel/serif (`Instrument Serif` + crema + bermellón)**: descartada para unificar `dicta` como hermana nativa de `lumus-control` en macOS.
- **Píldora permanente con texto `"dicta | ⌥ Der"` en reposo**: genera ruido visual constante; reemplazada por `Oculta` por defecto y `Barra mínima` opcional estilo Wispr Flow.
- **Ventana sin capacidad de arrastre**: nunca omitir `core:window:allow-start-dragging` ni dejar hijos sin `data-tauri-drag-region` bloqueando la franja superior.

## 12. Trampas conocidas

- En Tauri v2, `core:window:default` **no** incluye `core:window:allow-start-dragging`; debe declararse explícitamente en `src-tauri/capabilities/default.json`.
- `data-tauri-drag-region` solo dispara el arrastre si el `event.target` exacto posee el atributo; los `div`/`span` no interactivos dentro de la toolbar deben heredarlo o usar `pointer-events: none`.
- En macOS, mostrar el HUD con `window.show()` puede robar foco o activar la app; usar `NSWindow::orderFrontRegardless()` para mostrar y `NSWindow::orderOut(None)` para ocultar.
- `.mac-app button { color: inherit }` gana por especificidad sobre una clase suelta: usar `.mac-app .mac-btn--primary` y `.mac-app .mac-btn--destructive`.

## 13. Antes de dar algo por terminado

1. `pnpm build`, `cargo test --lib`, `cargo clippy --all-targets`.
2. `dotfn-audit` sobre la ventana principal (todas las vistas en claro y oscuro) y sobre los estados del HUD: 0 faltas de contraste de texto, 0 texto menor a 12 px, 0 áreas de puntero menores a 24 px, 0 desbordes horizontales, 0 animaciones activas bajo `prefers-reduced-motion`.
3. Verificar el `.app` compilado real en macOS: arrastre fluido desde toda la barra superior, translucidez nativa y HUD sin robar foco.
