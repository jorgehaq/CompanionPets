---
node: hp
cwd: /opt/fjoz/factory/prod/projects/JZ-WS018-PJ121-CH203-bugsbunny
origen: chat
---

# 045: node-hp

Dos cambios y una comprobación. No tocar Rust salvo el punto 3.

1) QUITAR EL BOTÓN ⋮ (Jorge lo descartó; el panel se abre clicando al conejo).
- src/main.ts: borra el bloque que crea `button.boton-panel` (~108-114), su listener de click (~249-252) y los `aria-expanded`/`aria-label` que sólo usaba el botón.
- src/estilos.css: borra `.boton-panel` y sus reglas asociadas (~136-160, incluidas `.mascota:hover .boton-panel`, `:focus-visible`, `[aria-expanded="true"]`).
- Busca en `src/` cualquier otra referencia y bórrala.

2) ABRIR/CERRAR EL PANEL CON EL CONEJO Y CON CLIC DERECHO.
- El clic izquierdo corto ya lo hace `conectarGesto(cuerpo, puentes.instancia, abrirPanel)` (src/instancia.ts:96-99): no lo toques.
- Añade a `cuerpo` un listener `contextmenu`: `ev.preventDefault()` y, si `panel.estaAbierto()` → cierra con el mismo cierre que usaba el botón (incluye `puentes.instancia.cerrarPanel()`); si no → `abrirPanel()`.

3) LA SONDA DEL HIT-TEST.
- `grep -rn "iniciar_sonda_hit_test" src-tauri/src/`
- Si además de la definición en ventana.rs no hay ninguna llamada, añádela **una vez** en el arranque de Tauri (src-tauri/src/main.rs, en el setup existente) con el handle que corresponda. Si ya está llamada, no toques Rust.

Validación en hp (no hay cargo): `npm run build` y `npm run test:pure` deben salir rc 0.
Alcance cerrado: src/main.ts, src/estilos.css y (si aplica) src-tauri/src/main.rs.

Terminado cuando: `grep -rn "boton-panel" src/ | wc -l` = 0 y `npm run build` + `npm run test:pure` rc 0.
Informa en 5 líneas: si la sonda estaba o no, qué archivos tocaste y la salida de los checks.
