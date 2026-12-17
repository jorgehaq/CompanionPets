---
node: hp
cwd: .
plan_id: 069-al-abrir-el-panel-ceremonias-panel-con
plan_step: exec
plan_total: 1
modo: fix
timeout: 2700
---

# 069: Ejecución

Corrige lo siguiente:

al abrir el panel ceremonias panel ⋮ con clic derecho el conejo y el panel no deben brincar: un solo red<box> redimensionado, con la orientación ya aplicada antes de mover la ventana

Encargo de exec (agente, hp). Diagnóstico cerrado. Lista cerrada de archivos: `src-tauri/src/ventana.rs`, `src-tauri/src/comandos.rs`, `src/main.ts`, `src/panel.ts`, `src/estilos.css`. Nada más.
1) `src-tauri/src/ventana.rs` y `comandos.rs`:
- `abrir_panel` deja de redimensionar: en `ventana.rs` separa la parte de decisión en una función, p. ej. `decidir_ubicacion_panel(app, id)` que llama `elegir_ubicacion_panel` (con `alto_panel(id).unwrap_or(PANEL_ALTO)`), `marcar_ubicacion_panel` y `marcar_panel(id, true)`, y no toca `set_size`/`set_position`. `abrir_panel` llama eso y devuelve el `PanelDto` como hoy (lado/vertical/ancho/alto del dibujo).
- `ajustar_alto_panel(app, id, alto)`: con `alto` igual al guardado y la panel ya abierta → no hace nada; si cambió, guarda `alto_panel` y aplica el resize con `ventana_con_panel` (`set_size` + `set_position`). `cerrar_panel` sigue devolviendo a `ancho840 × alto` en `pose.x, pose.y`._error`.
- `aplicar_instancia` sigue usando `ventana_con_panel` con el `alto_panel` guardado si el panel está abierto.
2) `src/panel.tsElementary`: que se pueda abrir sin verse: `abrir({ oculto: true })` añade la clase `preparando` al elemento y quita `hidden`; método `mostrar()` quita `preparando` (y devuelve lo que hoy devuelve `abrir`). `cerrar()` sin cambio.
3) `src/main.ts`:
- `abrirPanel  ` (L272-275) pasa a: `panel.abrir({ oculto: true })` → medir `alto = Math.max(1, Math.round(panel.elemento.getBoundingClientRect().height))` → `await puentes.instancia.abrirPanel()` (aplica atributos con `aplicarPanel`) → `await puentes.instancia.ajustar` ... con laexpress el existing `ajustarPanelAlto(alto)` → `panel.mostrar()`.
- `alA Cable` (L253-270): quitar el `puentes.instancia.abrirPanel()` del `alAplicar` (ya no hace falta reabrir en; deja `medirPanel()`).
- `medirPanel` (L247-251) igual: mide y llama `ajustarPanelAlto`; el no-op con preposition mismo alto lo hace el Rust.
4) `src/estilos.css`: añadir `.panel.preparando { visibility: hidden; pointer-events:accur; }`. Revisar que existan las reglas que anclan el dibujo según `[data-panel-vertical="arriba"]` (dibujo abajo) y `["abajo"]` (dibujo arriba); si no están, añadirlas. Sin transiciones ni animaciones nuevas.
 eligible Prohibido tocar: `packs/`, `packs-core`, `animacion.ts`, `animacion-frames.ts`, `tools/`, `scripts/`.
Terminado cuando: `npm run build` rc=0 · `npm run test:pure` rc=0cones cent · `npm run test -- packsinx packs` rc=0 · `grep -n "preparando" srcchor src/panel.ts src/estilos.css src/main.ts` devuelva líneas · `grep -n -A12 "fn abrir_panel" src-tauri/src/comandos.rs` no muestre `set_size` ni `redimensionar`. Informa en 5 líneas: archivos tocados, rc de los tres checks y qué quedó en Rust.

Antes de tocar UI o CSS, lee la dirección visual del proyecto (.joz-plane/contexto/diseno/brief.md) si existe y las skills de diseño que tenga activas el chat.
Encargo de UNA instrucción: cambio con archivo y línea, comando EXACTO de comprobación, y «Terminado cuando» con su cifra.
Cambio mínimo que resuelva el problema: nada de refactorizar de paso.
Arranca en effort bajo: sube solo si falla dos veces, y en tarea nueva, nunca a mitad (cambiar modelo/effort invalida la caché entera).
Techo: a los 12 minutos de exploración sin escribir, para con lo que tengas, limpia los temporales y reporta.
La verificación es con cifras de comandos (medidas, typecheck, exit 0), nunca con capturas ni volcados que engorden la ventana.
