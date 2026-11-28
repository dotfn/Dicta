---
name: dicta-design
description: Sistema de diseño de la app de escritorio dicta (dictado local push-to-talk para macOS, hermana visual de Lumus Control estilo macOS Tahoe + HUD estilo Wispr Flow). Úsalo al tocar cualquier pantalla o componente bajo `.mac-app` (App, SettingsView, OnboardingView, primitives) o el HUD flotante (`HudPill`, `hud.css`), al elegir un color, espacio, radio, tipografía o animación, y antes de dar por terminada una pantalla.
---

# dicta — diseño de la app

Fuente de los valores: `src/styles/app.css` (tokens `--m-*` y componentes de ventana principal), `src/components/primitives.tsx` (primitivas compartidas), `src/styles/hud.css` (cápsula flotante HUD) y `src/i18n/translations.ts` (EN + ES). Si este documento y el código discrepan y el código está bien, actualizar este documento en el mismo cambio.

Referencias de origen: `NavigationSplitView` nativo de macOS (barra lateral full-bleed translúcida de altura completa pegada a los bordes superior/izquierdo/inferior detrás de los semáforos, separada del panel derecho sólido por un divisor fino de 1 px), listas agrupadas de Ajustes del Sistema (controles cápsula, sobriedad sin chrome redundante) y Wispr Flow (HUD oculto por defecto en reposo, opción de barra mínima ultra discreta en el borde inferior central y cápsula oscura compacta con waveform real al dictar).

## 1. Superficies

- **Ventana principal (`main`)**:
  - **General**: tarjeta compacta de estado (`DictaTile` 44×44 px + estado vivo + atajo `<kbd>` sin repetir el logo ni el estado), sección de Dictado (atajo global, modo de activación, idioma de dictado para Whisper), Indicador flotante y pegado (`Oculta` / `Barra mínima` y pegado automático), Apariencia (Tema `Sistema` / `Claro` / `Oscuro` + Idioma de la interfaz `Sistema` / `English` / `Español` sincronizado con macOS `NSLocale.preferredLanguages`) y Permisos de macOS (con acción contextual `Comprobar`).
  - **Modelos (`Models` / `Modelos`)**: catálogo limpio de modelos Metal Whisper (descarga con progreso, selección activa, borrado con botón de ícono 28×28 px y confirmación inline liviana `"Delete?"` / `"¿Eliminar?"` para liberar espacio en disco) y selector compacto de archivo GGML `.bin` personalizado.
  - **Limpieza (`Cleanup` / `Limpieza`)**: control unificado de nivel (`Desactivada` / `Suave` / `Media`), estado y selector de Ollama local (opcional, con acción `Comprobar`) y área de prueba inmediata.
  - **Historial (`History` / `Historial`)**: dictados recientes en memoria de sesión con latencia en `tabular-nums`, origen discreto en texto plano, copia al portapapeles y vaciado.
  - **Configuración inicial (`OnboardingView`)**: pantalla única concisa con permisos, modelos Whisper y prueba rápida (solo visible cuando permisos y modelo están listos), más selector rápido de idioma en la barra superior arrastrable.
- **HUD flotante (`hud`)**:
  - Ventana transparente, siempre visible encima de todos los Spaces y apps en pantalla completa, click-through (`ignoresMouseEvents`) y sin robar nunca el foco (`orderFrontRegardless` / `orderOut`).
  - Estados localizados (EN + ES): `idle` (`Hidden`/`Oculta` por defecto o `Minimal bar`/`Barra mínima` 44×6 px), `recording` (`Listening`/`Escuchando` + waveform de 9 barras en tiempo real), `transcribing` (`Transcribing`/`Transcribiendo`), `cleaning` (`Cleaning`/`Limpiando`), `done` (`Pasted`/`Pegado` o `Copied`/`Copiado`), `error` (ej. `Microphone permission required` / `Falta permiso de Micrófono`).
- **Barra de menú (Tray)**:
  - Menú nativo de macOS localizado según `ui_language` al iniciar y reconstruido en caliente al cambiar el idioma en Ajustes.

## 2. Gesto propio

- En la ventana principal: el **mosaico de estado de dictado** (`DictaTile`, 44×44 px radio 12 px en la tarjeta de estado de General y en Onboarding), que refleja de un vistazo si `dicta` está listo, grabando, procesando o pendiente de modelo/permisos. Todo lo demás es neutro más el acento del sistema.
- En el escritorio: el **HUD mínimo estilo Wispr Flow**, invisible cuando no se usa (o reducido a una línea-cápsula de 44×6 px en el borde inferior) que se expande a una cápsula oscura compacta con barras de audio reales solo al dictar.

## 3. Color

Todo color de la ventana principal sale de un token `--m-*` definido en `.mac-app` (claro) y `.dark .mac-app` (oscuro). Ningún hex inline en componentes, salvo los fondos fijos de `IconTile`.

| Rol | Token | Claro | Oscuro | Uso |
|:--|:--|:--|:--|:--|
| Fondo del panel derecho | `--m-bg` | `#ffffff` (sólido incluso en `.vibrant`) | `#1e1e20` (sólido incluso en `.vibrant`) | Superficie principal limpia y opaca (`.mac-main`) |
| Barra lateral full-bleed | `--m-sidebar` | `#f3f3f5` (`transparent` en `.vibrant`) | `#262629` (`transparent` en `.vibrant`) | Sidebar de altura completa sobre vibrancia nativa `.sidebar` |
| Divisor de barra lateral | `--m-sidebar-border` | `rgba(0,0,0,0.09)` | `rgba(255,255,255,0.09)` | Divisor nativo `1 px` entre sidebar y panel derecho |
| Grupo | `--m-group` | `rgba(0,0,0,0.035)` | `rgba(255,255,255,0.05)` | Listas agrupadas y tarjeta de estado |
| Superficie elevada | `--m-elevated` | `#ffffff` | `#2c2c2e` | Segmento activo, popovers |
| Vidrio | `--m-glass` + `--m-glass-shadow` | `rgba(255,255,255,0.82)` | `rgba(255,255,255,0.1)` | Botones flotantes de barra superior |
| Texto | `--m-text`, `--m-text-2` | `#1d1d1f`, `#55555a` | `#f5f5f7`, `#adadb2` | Primario y secundario (≥ 4.5:1) |
| Decorativo | `--m-text-3` | `#8e8e93` | `#8e8e93` | Solo íconos/glifos decorativos |
| Acento | `--m-accent` | `#007aff` | `#0a84ff` | Interruptores, progreso, foco |
| Acento con texto | `--m-accent-fill` | `#0066d6` | `#0a66cc` | Fila activa y botón primario (texto `#fff` ≥ 4.5:1) |
| Enlace / texto acento | `--m-accent-text` | `#0058b8` | `#54a8ff` | Texto de acento legible |
| Destructivo sólido | `--m-red-solid`, `--m-red-solid-hover` | `#c41d1d`, `#a61717` | `#c41d1d`, `#a61717` | Confirmación destructiva inline (`#fff` ≥ 5.8:1) |
| Estados | `--m-green`, `--m-orange`, `--m-red` | `#12633d`, `#9a4700`, `#c41d1d` | `#34d058`, `#ffaa33`, `#ff827a` | Siempre acompañados de texto o ícono |

HUD flotante (`--hud-*` en `hud.css`): siempre oscuro para contraste sobre cualquier fondo de escritorio (`rgba(20, 20, 22, 0.92)`, borde `rgba(255, 255, 255, 0.15)`, texto `#f5f5f7`).

## 4. Tipografía y números

- Fuente del sistema: `-apple-system, BlinkMacSystemFont, 'SF Pro Text', system-ui, sans-serif`.
- Monoespaciada (atajos, rutas, tamaños MB, latencias): `ui-monospace, 'SF Mono', Menlo, monospace` con `font-variant-numeric: tabular-nums`.
- Escala: `12 px` (secundario, métricas, botones) · `13 px` (cuerpo, filas, controles) · `14 px / 600` (título de tarjeta de estado) · `15 px / 600` (título de barra superior y marca lateral) · `17 px` (estado vacío) · `20 px / 700` (encabezado de onboarding).
- **Nada por debajo de 12 px.**

## 5. Espacio, forma, profundidad

- Escala de espacio: `2, 4, 6, 8, 10, 12, 14, 16, 20, 24, 28, 32, 40, 48, 64` (declarada en `dotfn-audit.json`).
- Radios: panel lateral full-bleed `0` (pegado a los bordes de ventana) → grupo y tarjeta de estado `16` → `DictaTile` `12` → campo/textarea `10` → fila lateral `8`.
- Controles en **cápsula** (`999px`): botones, botones de ícono (`28×28 px`), control segmentado, select, chips, interruptores y perillas.
- Sombra solo en elementos flotantes: cajón lateral en ventana angosta, cápsulas de vidrio, perillas de interruptor, HUD flotante. El sidebar full-bleed, los grupos y la tarjeta de estado no llevan sombra.
- Bordes de `0.5 px` en grupos internos y `1 px` en el divisor de sidebar, controles interactivos y el HUD para nitidez y contraste WCAG 1.4.11.

## 6. Movimiento

- Interruptor: `200 ms cubic-bezier(0.3, 0.7, 0.3, 1)`.
- Entrada/salida del HUD: `180 ms cubic-bezier(0.22, 1, 0.36, 1)` en `transform` y `opacity`; salida más rápida (`140 ms`).
- Barras de waveform del HUD: `55 ms linear` sobre `transform: scaleY(...)`.
- Selección de fila lateral: sin transición (respuesta inmediata).
- `prefers-reduced-motion: reduce`: todas las animaciones y transiciones desactivadas (`0.01ms` / `none`).

## 7. Navegación y arrastre de ventana

- Barra lateral persistente **full-bleed** (`224 px`, 100 % de altura, pegada a los bordes superior/izquierdo/inferior sin margen ni tarjeta flotante, separada por divisor `1 px` del panel derecho sólido), colapsable a cajón por debajo de `640 px` (`@container app`).
- Marca `dicta` sola arriba del panel lateral (sin duplicar estado) y 4 secciones directas (`General`, `Models`/`Modelos`, `Cleanup`/`Limpieza`, `History`/`Historial`) sin rótulo innecesario.
- El acceso a `Setup Guide` / `Guía de inicio` aparece en el pie del sidebar **solo cuando falta un permiso o un modelo**; cuando el setup está completo, el pie del sidebar desaparece.
- Toda la franja superior (`52 px` en sidebar + `52 px` en toolbar con título limpio de la vista, sin botón de refresh global ni subtítulos redundantes) es región de arrastre nativa (`data-tauri-drag-region`) con permiso `core:window:allow-start-dragging`. Botones y controles nunca llevan `data-tauri-drag-region`.
- `trafficLightPosition: { x: 20, y: 26 }` alineado con el eje izquierdo de `20 px` (`10 + 10`) y centrado verticalmente en `.mac-sidebar__top--traffic` (`52 px`).

## 8. Estados

- **Sin modelo descargado o permisos pendientes**: la tarjeta de estado superior en General adopta tono ámbar accionable con acceso directo a Modelos o instrucciones claras, sin apilar banners duplicados.
- **Ollama offline**: aviso informativo sereno indicando que la limpieza determinista ES/EN sigue activa al instante.
- **Historial vacío**: estado vacío centrado con ícono, título breve y atajo global configurado.

## 9. Foco, teclado, puntero

- Foco visible: contorno de `2 px` de `var(--m-accent)` (`outline-offset: 2px`).
- Área mínima de puntero `24×24 px` (botones `26–28 px` de alto, filas laterales `32 px`, filas de ajuste `46 px`).
- `role="switch"` en interruptores, `role="radiogroup"` / `role="radio"` en controles segmentados, `role="status"` / `aria-live="polite"` en el HUD y tarjeta de estado.

## 10. Escritura e internacionalización (EN + ES)

- Idioma de interfaz configurable (`ui_language`: `system` por defecto | `en` | `es`). En `system` lee `NSLocale.preferredLanguages` desde macOS: `es` / `es-*` → Español; cualquier otro idioma → English.
- Claramente separado del idioma de dictado (`language`: `auto` / `es` / `en` para Whisper).
- Cobertura 100 % EN y ES sin mezclas en ventana principal, onboarding, HUD flotante, menú de barra superior (tray) y mensajes de error del backend.
- Frases cortas y sobrias, sin signos de exclamación ni subtítulos que repitan el encabezado.
- Unidades con espacio: `"488 MB"`, `"280 ms"`.
- Botones nombran el resultado: `"Download"` / `"Descargar"`, `"Use"` / `"Usar"`, `"Recheck"` / `"Comprobar"`, `"Clear"` / `"Vaciar"`.

## 11. Rechazado

- **Panel lateral en caja flotante con margen externo y esquinas redondeadas**: rompe la continuidad nativa del `NavigationSplitView` de macOS y crea un borde artificial alrededor de los semáforos; el sidebar debe ir full-bleed de borde a borde con vibrancia nativa y divisor fino de `1 px` frente al panel derecho sólido.
- **Estética editorial papel/serif (`Instrument Serif` + crema + bermellón)**: descartada para unificar `dicta` como hermana nativa de `lumus-control` en macOS.
- **Píldora permanente con texto `"dicta | ⌥ Der"` en reposo**: genera ruido visual constante; reemplazada por `Oculta` por defecto y `Barra mínima` opcional estilo Wispr Flow.
- **Repetir `dicta · Listo` en el sidebar y un hero grande `dicta · Listo · ⌥ Der` en General**: duplicación innecesaria; el estado vive una sola vez en la tarjeta compacta de General y cada vista tiene un título limpio en la toolbar.
- **Botón azul `"Mantén para dictar"` dentro del sidebar**: no tiene sentido en una app de atajo global (nadie mantiene pulsado el mouse dentro de Ajustes para dictar en otra app).
- **Botón global circular de refresh (`↻`) en la toolbar**: no aporta valor en todas las vistas; cada sección con estado refrescable (Permisos, Ollama) tiene su propia acción contextual.
- **`Guía de inicio` fija en el sidebar con el setup completo**: ocupa protagonismo permanente sin necesidad; solo se muestra cuando faltan permisos o modelo.
- **Switch `Activar limpieza` + opción `Ninguna` en intensidad al mismo tiempo**: estado redundante; unificado en un único control segmentado (`Desactivada` / `Suave` / `Media`).
- **Píldoras de color sobre metadatos ordinarios del historial**: reemplazadas por texto secundario limpio para reducir ruido visual.
- **Ventana sin capacidad de arrastre**: nunca omitir `core:window:allow-start-dragging` ni dejar hijos sin `data-tauri-drag-region` bloqueando la franja superior.

## 12. Trampas conocidas

- En Tauri v2, `core:window:default` **no** incluye `core:window:allow-start-dragging`; debe declararse explícitamente en `src-tauri/capabilities/default.json`.
- `data-tauri-drag-region` solo dispara el arrastre si el `event.target` exacto posee el atributo; los `div`/`span`/`h1` no interactivos dentro de la toolbar deben heredarlo o usar `pointer-events: none`.
- En macOS, `navigator.language` dentro de WKWebView puede no coincidir con el idioma preferido del sistema: leer siempre `NSLocale.preferredLanguages` desde Rust.
- En macOS, mostrar el HUD con `window.show()` puede robar foco o activar la app; usar `NSWindow::orderFrontRegardless()` para mostrar y `NSWindow::orderOut(None)` para ocultar.
- `.mac-app button { color: inherit }` gana por especificidad sobre una clase suelta: usar `.mac-app .mac-btn--primary` y `.mac-app .mac-btn--destructive`.

## 13. Antes de dar algo por terminado

1. `pnpm build`, `cargo test --lib --release`, `cargo clippy --lib --release -- -D warnings`.
2. `dotfn-audit` sobre la ventana principal (EN + ES, claro y oscuro, todas las vistas) y sobre los estados del HUD: 0 faltas de contraste de texto, 0 texto menor a 12 px, 0 áreas de puntero menores a 24 px, 0 desbordes horizontales, 0 animaciones activas bajo `prefers-reduced-motion`.
3. Verificar el `.app` compilado firmado (`pnpm build:signed` + `codesign --verify --deep --strict`).
