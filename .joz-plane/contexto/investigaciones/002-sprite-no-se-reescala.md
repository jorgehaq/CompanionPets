# 002 · El sprite no se reescala, el panel sale lejos y la mascota se mueve al cambiar de tamaño

Informe de MEDIR (083, `.exe` de 15:56). Líneas de la rama `dev` actuales.

## (c) y (d) — de 10 a 5 cm solo se ve una pata; a 20 cm no crece
- Mecanismo: la ventana `mascota-{id}` sí se redimensiona (`aplicar_instancia`, `ventana.rs:274` → `aplicar_rect`), pero el sprite pinta su tamaño con `medidasSprite(actual, pack, null)` = `window.innerHeight` **fijado solo al montar** (`ajustarDibujo`, `main.ts:149-158`); no hay `onResized` en `main.ts` y `set_tamano_cm` (frontend `main.ts:119-120` → Rust `comandos.rs:340-354`) llama a `state.aplicar` → `aplicar_instancia`, que no toca la ventana del muñeco de vuelta a la Web. Con la ventana más chica el dibujo conserva su ancho viejo y solo se recorta una pata; más grande, queda chico.
- Comando: `powershell -File .\tools\medir.ps1 -Que tamano-sprite` (comparar rect de `mascota-{id}` a 5/10/20 cm; el PNG re-renderizado es manual).

## (a) — el panel sale muy alejado del dibujo
- Mecanismo: `ubicacion_panel_ventana` (`ventana.rs:48-68`) pone `y = pose_y` en vertical «abajo» (el panel, de ~538 px, flota sobre el dibujo y no bajo él) y `y = pose_y + alto_dibujo - alto_ventana_panel` en «arriba»; el caso «abajo» debería ser `pose_y + alto_dibujo` y «arriba» `pose_y - alto_ventana_panel`. El `x` (`ventana.rs:57-61`) ya está bien.
- Comando: `powershell -File .\tools\medir.ps1 -Que panel-cerca`.

## (b) — al cambiar el tamaño la mascota y su panel se mueven
- Mecanismo 1: `aplicar_instancia` (`ventana.rs:278-289`) recalcula el rect de `panel-{id}` en cada cambio de tamaño/instancia y lo aplica con `aplicar_rect` (`ventana.rs:285`), así que el panel salta; además la ventana del muñeco conserva `pose.y` fijo al crecer el alto (`ventana.rs:273-275`), por lo que el pie se mueve con el tamaño.
- Mecanismo 2: el sprite no reescala (ver (c)) y su `ajustarDibujo` al recibir el DTO deja el dibujo descolocado respecto de la ventana.
- Comando: `powershell -File .\tools\medir.ps1 -Que tamano-sprite` y `-Que panel-cerca` (rect de ambas ventanas antes/después).
