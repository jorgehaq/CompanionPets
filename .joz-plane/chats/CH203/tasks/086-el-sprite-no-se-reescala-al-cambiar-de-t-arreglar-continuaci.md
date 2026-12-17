---
node: hp
cwd: .
plan_id: 083-el-sprite-no-se-reescala-al-cambiar-de-t
plan_step: arreglar
plan_total: 2
modo: validar-y-arreglar-escritorio
---

# 086: continuación de 084-el-sprite-no-se-reescala-al-cambiar-de-t-arreglar

Retoma la tarea 084-el-sprite-no-se-reescala-al-cambiar-de-t-arreglar, que TARS (que la vigilaba leyendo su log) interrumpió. No repitas lo que ya está hecho: parte del final del log.

## Indicación nueva de TARS (que la vigilaba leyendo su log) (manda sobre la tarea original)

Deja de deliberar y edita YA, limitado a los archivos del encargo: (1) en `aplicar_instancia`/`set_tamano_cm` anclar el pie calculando y_final = pos_actual.y + alto_actual - alto_nuevo usando el rect real de la ventana (ventana.outer_position/inner_size, físico) y el `scale_factor` para convertir con `pose.x`/`pose.y` lógicos, sin mezclar unidades; (2) persistir la nueva y con `almacen.modificar`/`set_posicion_y` una sola vez; (3) re-anclar `decidir_ubicacion_panel`/`ubicacion_panel_ventana` con la pose nueva; (4) en `main.ts` suscribir `onResized` una sola vez y sin capturar estado obsoleto (usar refs o re-suscribir), o el equivalente mínimo; (5) compila con `npm run build` y `scripts/test-pure.mjs` y persigue rc=0. Si el build nativo no está disponible en este nodo, verifica el rc del comando y no des por bueno lo no comprobado.

## Tarea original

# 084: Arreglar con diagnóstico cerrado

Con el informe del paso anterior: arregla SOLO los casos en rojo. Lista cerrada de archivos en el encargo; nada de refactor extra. Terminado cuando: build y tests puros rc=0.

## Lo que ya se hizo (final del log)

````text
…💭 pensando · ~1.877 tok · 20s · «… resizing. But the comment says "La posición del JSON no se toca (D30)". D30 is about monitor recolocation without overw»
  💭 pensando · ~3.806 tok · 40s · «…tion<i32>, and update the config row via `state.almacen.modificar(|cfg| instancias::set_posicion_y(cfg, &id, y))`? There»
  💭 pensó ~5.200 tok en 54s
  ⚙ Bash · sed -n '1,220p' src/panel.ts; echo ---; grep -n "alMedir\|medir" src/panel.ts src/panel-ui…
  ↩ ok (8746 car.) · 0s
  ⚙ Bash · sed -n '80,230p' src-tauri/src/comandos.rs; echo ---; grep -n "pub fn modificar\|pub fn gu…
  ↩ ok (6117 car.) · 0s
  💭 pensando · ~1.838 tok · 20s · «…``rust let x_final = pose.x; // config x let y_final = if recolocada { pose.y } else if previo != alto { y_actual + prev»
  💭 pensando · ~3.576 tok · 40s · «…, the subscription isn't added but the closure references old `actual`, `pack`, `motor`, `ajustarDibujo` — stale. Does `»
  💭 pensando · ~5.382 tok · 1m 0s · «…atch: `decidir_ubicacion_panel` uses `estado.alto_panel(id).unwrap_or(PANEL_ALTO)` = 522; if screen work area height 104»
  💭 pensando · ~6.957 tok · 1m 20s · «…, panel.ts calls aplicarInstancia → alMedir → ajustar_panel_alto → panel window gets `aplicar_rect` with new pose.x,y,an»
  💭 pensando · ~8.786 tok · 1m 40s · «…ms happen to equal dorso defaults (280, 522)? Unlikely (measured height maybe ~480). Could use a "colocado" flag instead»
  💭 pensó ~10.363 tok en 1m 56s
  ⚙ Bash · grep -n "medidasSprite\|ajustarDibujo" src/main.ts; echo ---; sed -n '120,200p' src/estilo…
  ↩ ok (5973 car.) · 0s
  ⚙ Bash · git show 79a710e --stat; echo ---; sed -n '195,320p' tools/medir.ps1; echo ---; sed -n '40…
  ↩ ok (8714 car.) · 0s
  💭 pensando · ~1.939 tok · 20s · «…ix re-render sizing. But wait, also `medidasSprite` when called with `dibujo` non-null? In Tauri pedazo: `medidasSprite(»
  💭 pensó ~3.075 tok en 33s
  ⚙ Bash · sed -n '1,160p' src/instancia.ts; echo ---; grep -n "setPosicion\|set_posicion\|poseActual…
  ↩ ok (6218 car.) · 0s

👁 TARS · 084 · 10m 21s · ~30 % · va bien: lee comandos.rs, ventana.rs y medir.ps1 y delibera el anclaje al pie y la conversión físico/lógico antes de editar; aún sin cambios ni build en este relanzamiento
  💭 pensando · ~1.524 tok · 20s · «… directos a `SetWindowPos` (física) — inconsistencia si escala ≠ 1. Bueno, en el entorno de pc probablemente escala 100%»
  💭 pensando · ~3.034 tok · 40s · «…actual(ventana, pose)` que devuelva la posición real de la ventana (física) si existe, si no `pose`. Mejor: helper `rect»
  💭 pensando · ~4.472 tok · 1m 0s · «…uri `iniciarPanelSuelto` `alAplicar: () => {}`. La ventana mascota recibe el resize por `onResized`. OK. Otro asunto: `a»
  💭 pensando · ~6.032 tok · 1m 20s · «…est`: no usa pose. La sonda usa `ventana.outer_position` real. OK. Ahora `main.ts`: el cambio del WIP — `resizedSuscrito»
  💭 pensando · ~7.514 tok · 1m 40s · «…ait en montar. if a resize happens immediately before subscription? Montar ocurre al cargar; el resize viene del usuario»
  💭 pensó ~7.851 tok en 1m 44s
  ⚙ Bash · cat index.html; echo ---; grep -n "html\|body\|#app\|height: 100" src/estilos.css src/tema…
  ↩ ok (562 car.) · 0s
  ⚙ Bash · git log --oneline -3; git diff HEAD --stat; git status --short
  ↩ ok (199 car.) · 0s
  💭 pensando · ~1.811 tok · 20s · «…rows upward), then the panel positioned adjacent to the drawing at open time stays adjacent-ish? If drawing top rises by»
  💭 pensando · ~3.598 tok · 40s · «…ze. For panel placement and hit-test (hit-test uses local coords, fine). `elegir_ubicacion_panel` uses pose.x/y — should»
  💭 pensando · ~5.391 tok · 1m 0s · «…arAccion ran, the timer was deleted from map in programar callback; terminarAccion's `programar(accion)` clears previo (»
  💭 pensó ~6.881 tok en 1m 20s
  ⚙ Bash · sed -n '630,700p' .joz-plane/contexto/sdd/008-convertir-el-sdd-de-una-mascota-bugs-bu.md; …
  ↩ ok (15976 car.) · 0s
  ⚙ Bash · grep -n 'Que -eq "rect"\|Que -eq "alto"\|profundidad\|tope\|0.7\|70' tools/medir.ps1 | hea…
  ↩ ok (6631 car.) · 0s
  💭 pensando · ~1.820 tok · 20s · «…runtime). If we want the "pose" to pass into `ubicacion_panel_ventana`, it takes pose_x, pose_y (logical x/y), ancho_dib»
  💭 pensando · ~3.804 tok · 40s · «… = pose_x + ancho_dibujo; left side x = pose_x - ancho_ventana_panel. Padding 8 inside panel window gives 8px gap. Good.»
  💭 pensando · ~5.705 tok · 1m 0s · «…(height unchanged → y_final = live y == pose.y). Good. Called from `set_personaje` — heights might differ? Pack manifest»
  💭 pensando · ~7.511 tok · 1m 20s · «… local flag with unsubscribe? The earlier author used flag to avoid multiple subscriptions. But the closure captured the»
  💭 pensando · ~9.282 tok · 1m 40s · «…monitor; medir.ps1 has `Alto-Util $inst.monitor` function (used in rect/alto). So: ```powershell $util = Alto-Util $inst»
  💭 pensando · ~11.069 tok · 2m 0s · «…ncho)/2? Wait anchored at foot and x fixed (left edge stays), so ancho shrinks toward the left, right edge moves left by»
  💭 pensó ~12.228 tok en 2m 13s
  ⚙ Bash · ls src-tauri/target/x86_64-pc-windows-msvc 2>/dev/null | head; ls src-tauri/target/debug 2…
  ↩ ok (1587 car.) · 0s
  ⚙ Bash · timeout 120 ~/.cargo/bin/cargo check --manifest-path src-tauri/Cargo.toml --offline 2>&1 |…
  ↩ ok (121 car.) · 0s
  💭 pensando · ~1.811 tok · 20s · «… PhysicalRect<i32,u32>`, `scale_factor`. These are physical. But maybe in tauri-runtime-wry on Windows they compute work»
  💭 pensó ~2.668 tok en 29s
  ⚙ Bash · ls ~/.cargo/registry/src/index.crates.io-*/ | grep -E "tauri-runtime|tao-" ; echo ---; gre…
  ↩ ok (688 car.) · 0s
  💭 pensando · ~1.764 tok · 20s · «…t.clientHeight || window.innerHeight`), sets CSS vars, and `motor.setTamano(m.ancho, m.alto)`. Does `onResized` fire for»
  💭 pensando · ~3.498 tok · 40s · «…s physical, inner_size physical. So compute new y = pos.y + tam.height - alto_nuevo. And x stays inst.x (or pos.x?). Use»
  💭 pensando · ~5.388 tok · 1m 0s · «…ion with new height. With wip change `colocar_panel` still applies rect in ajustar_alto_panel. Good. And with `ubicacion»
  💭 pensando · ~7.353 tok · 1m 20s · «…ntana` bug plus stale y). With both fixed, re-anchoring keeps it adjacent, which is the desirable behavior. I'll keep re»
  💭 pensando · ~9.349 tok · 1m 40s · «…borrow of `inst` while mutating: `state.almacen.modificar(|cfg| { ... inst.clone() ... })` borrows inst immutably inside»
  💭 pensó ~10.509 tok en 1m 52s
  ⚙ Bash · sed -n '1,240p' src-tauri/src/runtime.rs
  ↩ ok (5033 car.) · 0s
  ⚙ Bash · grep -n "panel_abierto\|marcar_panel\|publicar_runtime\|panel:" src-tauri/src/comandos.rs …
  ↩ ok (2887 car.) · 0s
  💭 pensando · ~1.858 tok · 20s · «…thing is consistently physical-ish (work_area in physical). So the "logical" conversion in the wip code is inconsistent:»
  💭 pensando · ~3.643 tok · 40s · «…ne. For panel quiet: if panel is open and you press preset 5cm, `aplicar_instancia` changes mascot rect and doesn't move»
  💭 pensando · ~5.552 tok · 1m 0s · «…r scale 150%: `alto_util` from Tauri work_area physical=... hmm. Or `set_tamano_cm`: `cm_maximo(alto_util_px) = min(0.70»
  💭 pensando · ~7.136 tok · 1m 20s · «…nt. So must avoid double-counting. Options: do anchoring exclusively in `aplicar_instancia` and then persist y there? It»
  💭 pensando · ~8.932 tok · 1m 40s · «…easure mascot window rect. Fine. But does `set_tamano_cm` work while the panel is a separate window? Yes. One more: `tam»
  💭 pensó ~9.294 tok en 1m 44s
  ⚙ Bash · sed -n '280,460p' src-tauri/src/instancias.rs
  ↩ ok (4255 car.) · 0s
  ⚙ Bash · grep -n "set_tamano_cm\|px_visibles\|proporcion_alto\|\.y\b" src-tauri/src/*.rs scripts/*.…
  ↩ ok (3580 car.) · 0s
  💭 pensando · ~1.932 tok · 20s · «…se.x` unchanged and y preserved foot. Actually the pending summary said: "(4) conservar el pie al redimensionar con `y_f»
  💭 pensando · ~3.762 tok · 40s · «…o panel overlaps the mascot and sits at its top instead of below: gap check in panel-cerca would compute overlap (0) → "»

````
