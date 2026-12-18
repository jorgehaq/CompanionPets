# 003 · Ubicación del panel ⋮ — por qué acaba en una esquina (plan 088, paso medir)

Líneas en `src-tauri/src/ventana.rs` (salvo nota): `ubicacion_panel_ventana` 48 · `colocar_panel` 72 ·
`elegir_ubicacion_panel` 89 · `decidir_ubicacion_panel` 348 · `crear_o_mostrar_panel` 365 ·
`ajustar_alto_panel` 446; `abrir_panel` y `alternar_panel` en `src-tauri/src/comandos.rs` 404 y 441.

## (a) Por qué el panel sale en una esquina
`elegir_ubicacion_panel` decide DOS ejes: `lado` (93–101, por hueco horizontal, correcto) y `vertical`
(102–111) por la altura libre arriba/abajo. El panel real mide ~522 px de alto (`PANEL_ALTO`);
si el dibujo tiene poco sitio debajo (`abajo < alto_panel + 16`, línea 104), cae a `"arriba"` (107/111).
Con `vertical == "arriba"`, `ubicacion_panel_ventana` pone `y = pose_y - alto_ventana_panel` (línea 64):
la ventana del panel queda ENCIMA del dibujo y pegada a su borde superior (y=0 si el dibujo está arriba).
Con `"abajo"`, `y = pose_y + alto_dibujo` (66): el panel arranca a la altura de los pies del dibujo, no
centrado. Resultado: panel desplazado en vertical (arriba o abajo), nunca al lado centrado.
`ajustar_alto_panel` (467) recoloca con la `ubicacion` guardada sin recalcularla: si el alto real difiere
del `PANEL_ALTO` de partida, el `y` queda viejo.

## (b) Sobre qué monitor se calcula
`decidir_ubicacion_panel` (354–358) usa `pose_efectiva` → `pose.monitor` = `inst.monitor` de `config.json`
(salvo monitor vacío o inexistente). `pose.x/pose.y` también son los de config (`inst.x/inst.y`).
`crear_o_mostrar_panel` (369–375) hace lo mismo y `colocar_panel` (72) ni siquiera recibe monitor: no
aplica clamp. `set_posicion` (comandos.rs 379 → instancias.rs 242) persiste x/y/monitor al soltar el
arrastre, así que en condiciones normales coinciden; pero si el dibujo se movió por `y_anclada_al_pie`
(ventana.rs 305–313, solo `y`) o la config quedó a medias, el monitor viejo manda. Se aplicará el monitor
que contiene AHORA el centro del dibujo (`pose_x + ancho/2`, `pose_y + alto/2`) en `available_monitors()`,
con respaldo `pose.monitor` y luego el primario. `monitores_de` (173) ya usa el área de trabajo.

## (c) Regla a aplicar
- Lado: derecha si `derecha >= PANEL_ANCHO + PANEL_GAP`, si no izquierda si cabe, si no el mayor (como hoy).
- `x`: izquierda → `pose_x - ancho_ventana_panel`; si no → `pose_x + ancho_dibujo`.
- `y = pose_y + (alto_dibujo - alto_ventana_panel)/2`, acotado a `[m.y, m.y + m.alto - alto_ventana_panel]`
  (panel más alto que el monitor → `m.y`). `vertical` sigue en `PanelDto` para JS (valor informativo).
- `ajustar_alto_panel` y el re-ancla de `colocar_panel` recalculan `ubicacion` y aplican la `y` nueva.

## Medición
`tools/medir.ps1` gana `panel-lado` y `panel-centro` (rects reales de `mascota-{id}` y `panel-{id}` vía
`GetWindowRect`; el borde del monitor se lee con `[Windows.Forms.Screen]` WorkingArea).
