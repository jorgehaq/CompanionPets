---
name: panel-en-ventana-propia
description: Al tocar el panel ⋮, su ventana en Tauri, mostrarlo/ocultarlo o cambiar su tamaño.
---

El panel ⋮ NO vive en la ventana de la mascota (ficha 001).

- Ventanas: `mascota-{id}` (solo el dibujo; nunca cambia de tamaño ni de posición al abrir el panel) y `panel-{id}` (el panel). Si se abre el panel redimensionando la del muñeco, el dibujo brinca: no lo hagas.
- Ventana del panel reutilizada: créala una vez oculta (`visible(false)`) y al cerrar haz `hide()`, no `destroy()`; cada destroy = WebView2 nuevo = segundos de demora.
- No la muestres (`show`) hasta que el frontend mida el panel y `ajustar_panel_alto` la posicione con el tamaño real; `__abrirPanel` del frontend reabre/repinta el DOM reusado.
- Host `.ventana-panel`: `display:flex; padding:8px; align-items:flex-start;`, y `.panel` con `height:auto` sin `max-height` ni `height:100%`; si se estira, se clipa y la medida sale mal.
- `alternar_panel` en `comandos.rs` y `panel-*` en `src-tauri/capabilities/`.
- Comprobación: `npm run build` rc=0 y `grep -n "__abrirPanel" src-tauri/src/ventana.rs src/main.ts`. Ficha `001-ventana-transparente-y-arrastre.md`.
