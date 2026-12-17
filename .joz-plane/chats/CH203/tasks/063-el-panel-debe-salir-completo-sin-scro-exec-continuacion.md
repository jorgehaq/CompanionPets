---
node: hp
cwd: .
plan_id: 062-el-panel-debe-salir-completo-sin-scro
plan_step: exec
plan_total: 1
modo: fix
---

# 063: continuación de 062-el-panel-debe-salir-completo-sin-scro-exec

Retoma la tarea 062-el-panel-debe-salir-completo-sin-scro-exec, que TARS (que la vigilaba leyendo su log) interrumpió. No repitas lo que ya está hecho: parte del final del log.

## Indicación nueva de TARS (que la vigilaba leyendo su log) (manda sobre la tarea original)

Deja de razonar y aplica ya los cambios que faltan, en este orden y sin re-litigar el diseño: (1) termina `src-tauri/src/ventana.rs`: `alto_ventana` con `alto_dibujo.max(PANEL_ALTO)`, `redimensionar_para_panel` con lado/vertical guardados en el estado del panel, hit-test usando ese estado, y coherencia de `aplicar_instancia`/creación; (2) añade `lado`/`vertical` al `PanelDto` (comandos.rs o runtime.rs) y al tipo en `src/tipos.ts`; (3) `src/main.ts`: `abrirPanel` esperando el DTO, `medidasSprite` usando ancho/alto del DIBUJO mientras el panel está abierto, `data-panel-lado`/`data-panel-vertical` en la raíz `.ventana-instancia`, `motor.setTamano` con el tamaño del dibujo, y limpieza al cerrar; (4) `src/estilos.css`: quitar/ajustar el `max-height: calc(100vh - 16px); overflow-y: auto` de `.ventana-instancia .panel` y anclar según los atributos. Decisiones ya tomadas en tu log (valen, no las reabras): lado derecha por defecto y vertical abajo por defecto si no hay monitores; ventana de vuelta a `ancho_dibujo × alto_dibujo` en `pose.x, pose.y` al cerrar; si dudas de un detalle menor elige la opción de la tarea y sigue, y al final compila/verifica con `cargo check`/`tsc` si están disponibles.

## Tarea original

# 062: Ejecución

Corrige lo siguiente:

el panel ⋮ debe salir completo (sin scroll) y autoubicarse a izquierda/derecha y arriba/abajo del conejo según el espacio del monitor, sin salirse de pantalla cuando la figura está junto a un borde

Encargo de exec (agente, hp). Diagnóstico ya cerrado; aplica SOLO estos cambios. Archivos que puedes editar (lista cerrada): `src-tauri/src/ventana.rs`, `src-tauri/src/comandos.rs`, `src-tauri/src/runtime.rs` (solo si el DTO del panel vive ahí), `src/main.ts`, `src/estilos.css`, `src/panel.ts` y `src/tipos.ts` (solo si un tipo del DTO lo vive ahí). Nada más.
Causa, ya localizada: (a) `.ventana-instancia .panel` en `src/estilos.css` tiene `max-height: calc(100vh - 16px); overflow-y: auto` y la ventana mide de alto lo del dibujo (378 px, `alto_ventana` en `ventana.rs`), mientras el panel necesita 522 px (`PANEL_ALTO`) → scroll. (b) `redimensionar_para_panel` (en `ventana.rs`) siempre suma `PANEL_ANCHO + PANEL_GAP` al ancho y pone la ventana en `pose.x`: junto al borde derecho del monitor, esos 288 px quedan fuera de pantalla y el panel no se ve.
1) `src-tauri/src/ventana.rs`:
- `alto_ventana(alto_dibujo, panel_abierto)`: cuando `panel_abierto` → `alto_dibujo.max(PANEL_ALTO)`; cerrado → `alto_dibujo`. (Reinstaura el alto para el panel, pero ahora el sprite se maneja en el punto 3 y no se re-escalea con `window.innerHeight`.)
- `redimensionar_para_panel(app, id, abierto)`: cuando `abierto`, leer la instancia y sus monitores igual que hace `aplicar_instancia` (`instancias::pose_efectiva`, `alto_util_de`), calcular el rect del dibujo con `rect_para` y elegir:
  · lado: derecha si al monitor le queda a la derecha `>= PANEL_ANCHO + PANEL_GAP`; si no, izquierda si a la izquierda le queda eso; si no, el lado con más espacio.
  · vertical: abajo si debajo del dibujo quedan `>= PANEL_ALTO`; si no, arriba si arriba quedan `>= PANEL_ALTO`; si no, el que más espacio tenga.
  · ancho de ventana = `ancho_dibujo + PANEL_ANCHO + PANEL_GAP`; x = `pose.x` si el panel va a la derecha, `pose.x - (PANEL_ANCHO + PANEL_GAP)` si a la izquierda. Alto = `alto_dibujo.max(PANEL_ALTO)`; y = `pose.y` (ventana crece hacia abajo, dibujo arriba) si el panel va abajo, `pose.y + alto_dibujo - alto_total` (crece hacia arriba, dibujo abajo) si va arriba.
  · guardar lado y vertical en el estado del panel junto con `marcar_panel(id, abierto)` para que el hit-test y el cierre los usen. Al cerrar: ventana de vuelta a `ancho_dibujo × alto_dibujo` en `pose.x, pose.y` (el conejo no se mueve).
- Hit-test con el panel abierto (la condición de `ventana.rs` líneas ~244-246 que hoy es `x >= ancho_dibujo && x <= ancho_dibujo + PANEL_ANCHO + PANEL_GAP`): reescribirla con el lado/vertical guardados (si el panel está a la izquierda, `x <= PANEL_ANCHO + PANEL_GAP`; si arriba, la zona `y` correspondiente; el resto del cuadro sigue igual).
- `aplicar_instancia` y la creación de ventana llaman `ancho_ventana`/`alto_ventana`/`y_ventana`; déjalas coherentes con los nuevos parámetros.
2) El DTO del panel (`PanelDto` en `comandos.rs` o `runtime.rs`): añadir `lado: String` (`"derecha"|"izquierda"`) y `vertical: String` (`"abajo"|"arriba"`). `ancho` y `alto` del DTO siguen siendo los del DIBUJO (no los de la ventana). Ajustar el tipo TypeScript si existe en `src/tipos.ts`.
3) `src/main.ts` (medidas y panel):
- `medidasSprite` (L57-64): en Tauri, no uses `window.innerHeight` cuando el panel puede estar abierto: guarda el alto/ancho del dibujo que devuelve `abrirPanel()` (el DTO) y úsalos mientras el panel está abierto; al arrancar sigue valiendo `window.innerHeight`; al cerrar vuelve a ellos.
- `abrirPanel` (L229-237): esperar el DTO de `puentes.instancia.abrirPanel()`, poner en el contenedor de la instancia (`cuerpo` o `.mascota`, el que sea el raíz de la ventana) `data-panel-lado` y `data-panel-vertical` con lo que traiga, y llamar `motor.setTamano(ancho, alto)` con el ancho/alto del DIBUJO. Al cerrar: quitar esos atributos y volver a las medidas del dibujo.
4) `src/estilos.css`:
- `.ventana-instancia .panel`: quitar `right: 8px` fijo y `max-height: calc(100vh - 16px)`/`overflow-y: auto` dejan solo como último recurso para pantallas muy bajas (`max-height: calc(100vh - 16px); overflow-y: auto` puede quedarse; con la ventana de 522 px ya no habrá scroll en una pantalla normal). Colocación: `[data-panel-lado="derecha"] .panel { right: 8px; left: auto }`, `[data-panel-lado="izquierda"] .panel { left: 8px; right: auto }`; con `[data-panel-vertical="arriba"]` anclar el panel abajo (`bottom: 8px; top: auto`) y con `"abajo"` arriba (`top: 8px`).
- El dibujo debe quedar pegado al borde que le toca dentro de la ventana: con el panel arriba, el dibujo abajo (`.mascota`/`.cuerpo` alineado abajo, p. ej. `align-items: flex-end` o el sprite anclado con `bottom: 0`); con el panel abajo, el dibujo arriba. Revisa cómo está el contenedor hoy y lo dejas así con los atributos `data-panel-vertical`.
Terminado cuando: `npm run build` rc=0; `npm run test:pure` rc=0; `npm run test -- packs` rc=0; `grep -n "data-panel-lado\|data-panel-vertical" src/main.ts src/estilos.css` devuelva líneas; `grep -n "PANEL_ALTO" src-tauri/src/ventana.rs` muestre su uso en `alto_ventana` y en la decisión vertical. Informa en 5 líneas: archivos tocados, salida de los tres checks y cualquier caso borde que hayas tenido que dejar con scroll.

Antes de tocar UI o CSS, lee la dirección visual del proyecto (.joz-plane/contexto/diseno/brief.md) si existe y las skills de diseño que tenga activas el chat.
Encargo de UNA instrucción: cambio con archivo y línea, comando EXACTO de comprobación, y «Terminado cuando» con su cifra.
Cambio mínimo que resuelva el problema: nada de refactorizar de paso.
Arranca en effort bajo: sube solo si falla dos veces, y en tarea nueva, nunca a mitad (cambiar modelo/effort invalida la caché entera).
Techo: a los 12 minutos de exploración sin escribir, para con lo que tengas, limpia los temporales y reporta.
La verificación es con cifras de comandos (medidas, typecheck, exit 0), nunca con capturas ni volcados que engorden la ventana.

## Lo que ya se hizo (final del log)

````text
…21s · «…dimensionar calls. Let's implement: ```rust /// Marca el panel abierto en `lado`/`vertical`; con `abierto = false` lo qu»
  💭 pensando · ~9.038 tok · 1m 41s · «…nd we know dibujo size (medidaPanel) and window size; drawing offset within window = (lado izquierda ? 288 : 0, vertical»
  💭 pensando · ~10.995 tok · 2m 1s · «…) } ``` cerrar_panel similar with m. Lado strings for close are stored values, front removes attrs anyway. EstadoApp pan»
  💭 pensando · ~12.763 tok · 2m 21s · «…nelDto>(...)` assigned to `PuenteInstancia`: method returning Promise<PanelDto的领导> not assignable to Promise<void>. Conf»
  💭 pensando · ~14.620 tok · 2m 41s · «…to` already in base .panel; keep. Wait: `.panel` base has `top: 8px; right: calc(-280px - 8px); max-height: calc(100vh -»
  💭 pensó ~15.124 tok en 2m 47s
Ya tengo el panorama completo. Aplico los cambios en Rust primero.
  ⚙ Edit · src-tauri/src/ventana.rs
  ↩ ok (193 car.) · 0s
  💭 pensando · ~1.748 tok · 20s · «…ndow. So panel occupies nearly whole window; then it overlaps the drawing area (378 tall) if drawing is at top and panel»
  💭 pensando · ~3.559 tok · 40s · «…shMap<String, PanelPosicion>>, ``` with `marcar_panel(id, abierto)` keeping as-is? Task says "guardar lado y vertical en»
  💭 pensó ~4.091 tok en 46s
  ⚙ Bash · cat src/hit-test.ts; echo ---; sed -n 285,330p src/animacion.ts; echo ---; grep -rn "PANEL…
  ↩ ok (2863 car.) · 0s
  ⚙ Bash · ls src-tauri/src; grep -rn "#\[cfg(test)\]\|#\[test\]" src-tauri/src | head; grep -rn "pan…
  ↩ ok (2918 car.) · 0s
  ⚙ Bash · cat src/panel-ui.ts; echo ===; cat src/panel-tipos.ts; echo ===; cat src/demo.ts
  ↩ ERROR (10170 car.) · 0s · Exit code 1
// Construcción DOM del panel ⋮ (ficha 003, §9.2): los siete controles en orden, sus etiquetas
// y el pintado de valores. La lógica de intención/estado vive en `panel.ts`.

import type { …
  ⚙ Bash · ls .joz-plane/contexto .joz-plane/contexto/diseno 2>/dev/null; sed -n 1,80p .joz-plane/con…
  ↩ ok (3250 car.) · 0s
  💭 pensando · ~1.788 tok · 20s · «…total] - vertical abajo: y ∈ [0, PANEL_ALTO]? Hmm... el encargo dice "si arriba, la zona `y` correspondiente". Con panel»
  💭 pensó ~3.052 tok en 35s
  ⚙ Bash · ls .joz-plane/chats/CH203/tasks/ .joz-plane/chats/CH203/ 2>/dev/null; echo ---; sed -n 1,2…
  ↩ ok (15966 car.) · 0s
  ⚙ Bash · ls .joz-plane/contexto/planes; grep -rln "panel" .joz-plane/contexto/planes | head
  ↩ ok (532 car.) · 0s
  ⚙ Bash · sed -n 1,60p .joz-plane/chats/CH203/tasks/060-el-panel-no-debe-crecer-en-alto-no-tapa-exec…
  ↩ ERROR (3078 car.) · 0s · Exit code 1
---
node: hp
cwd: .
plan_id: 060-el-panel-no-debe-crecer-en-alto-no-tapa
plan_step: exec
plan_total: 1
modo: fix
timeout: 2700
---

# 060: Ejecución

Corrige lo siguiente:

el panel no deb…
  ⚙ Bash · grep -n "PanelDto\|panel" .joz-plane/chats/CH203/tasks/062-el-panel-debe-salir-completo-si…
  ↩ ok (8690 car.) · 0s
  ⚙ Bash · git status --short; git log --oneline -3; git diff --stat
  ↩ ok (324 car.) · 0s
  ⚙ Bash · tail -30 .joz-plane/chats/CH203/tasks/062-el-panel-debe-salir-completo-sin-scro-exec-LOG.m…
  ↩ ok (1115 car.) · 0s
  💭 pensando · ~1.827 tok · 20s · «…uierda } impl Lado { fn texto(self) -> &'static str { ... } } #[derive(...)] pub enum Vertical { Abajo, Arriba } ``` And»
  💭 pensando · ~3.771 tok · 40s · «…tself, need `.ventana-instancia[data-panel-vertical="abajo"] .panel {...}` and `.ventana-instancia[data-panel-vertical="»
  💭 pensando · ~5.635 tok · 1m 0s · «… of panel vertical anchoring: if you anchor panel top:8 within a 522-tall window, but drawing is 378 at top (vertical ab»
  💭 pensando · ~7.509 tok · 1m 20s · «…click path (contextmenu) calls abrirPanel directly. Hmm, that's existing design. We can keep function `abrirPanel` doing»

👁 TARS · 062 · 10m 30s · ~12 % · va bien: piensa cómo encajar el anclaje vertical y el hit-test tras aplicar el primer cambio en `ventana.rs`
  💭 pensando · ~9.375 tok · 1m 40s · «…s.instancia.abrirPanel` and apply there; then main.ts's `abrirPanel` only needs to call panel.abrir() (attrs already set»
  💭 pensando · ~11.262 tok · 2m 0s · «…"raíz de la ventana" is `.ventana-instancia` (raiz param). CSS selectors from task: `[data-panel-lado="derecha"] .panel`»
  💭 pensando · ~13.001 tok · 2m 20s · «… alto_dibujo = max(522 - alto_dibujo, 0) ≤ 522 ≤ above → y ≥ monitor.y. Good. For horizontal: lado Derecha: window right»
  💭 pensando · ~14.553 tok · 2m 40s · «…nelUbicacion defined in ventana.rs, comandos can use fields como `.ubicacion.lado.texto()`. On close: ubicacion = stored»
  💭 pensando · ~16.422 tok · 3m 0s · «…es.first()) else { return PanelUbicacion { lado: LadoPanel::Derecha, vertical: VerticalPanel::Abajo }; }; let need_w = (»
  💭 pensando · ~18.517 tok · 3m 20s · «… result? Let content determine: Rust y = pose.y if panel va abajo (vertical="abajo") → window extends downward from pose»
  💭 pensó ~19.736 tok en 3m 34s
  ⚙ Bash · sed -n 1,60p src/tema.css; echo ---; grep -n "leerTamano\|mostrarBase\|anchoPose\|altoPose…
  ↩ ok (2431 car.) · 0s
  ⚙ Bash · sed -n 1,80p src/animacion.ts; echo ...; sed -n 180,290p src/animacion.ts
  ↩ ok (6778 car.) · 0s
  💭 pensando · ~1.979 tok · 20s · «… .panel` works with raiz ancestor. And `.ventana-instancia[data-panel-vertical]` works. Actually simplest: set on `raiz`»
  💭 pensando · ~3.762 tok · 40s · «… space below, so the whole 522-tall window fits within the monitor without clipping. The panel (522 tall) is in the side»
  💭 pensando · ~5.421 tok · 1m 0s · «…unlikely), use sane defaults: use pose + assume plenty (e.g. choose derecha/abajo). Compute spaces: ```rust let (mx, my,»
  💭 pensando · ~7.352 tok · 1m 20s · «…zquierda else [ancho, ancho+288], and y in [0, alto_total] when vertical... For vertical arriba/abajo: panel is anchored»
  💭 pensando · ~9.224 tok · 1m 40s · «…And modify `marcar_panel` to remove on close. Also quitar_instancia calls marcar_panel(false) which will clean ubicacion»
  💭 pensando · ~11.056 tok · 2m 0s · «…n_alto * ALTO_UTIL_DEMO, TOPE_ALTO * ALTO_UTIL_DEMO)); return { ancho: Math.round(alto * ratio), alto }; } ``` Hmm ratio»
  💭 pensando · ~12.779 tok · 2m 20s · «… handles result shape; could add ancho/alto to TamanoDto and PuentePanel signature; but many touch points. Re-calling ab»

⏳ sin salida desde hace 1m 35s · lo último: «💭 pensando · ~12.779 tok · 2m 20s · «… handles result shape; could add ancho/alto to TamanoDto and PuentePanel signature; but many touch points. Re-calling ab»»

⏳ sin salida desde hace 3m 5s · lo último: «💭 pensando · ~12.779 tok · 2m 20s · «… handles result shape; could add ancho/alto to TamanoDto and PuentePanel signature; but many touch points. Re-calling ab»»
  💭 pensó ~13.345 tok en 5m 27s
  💭 pensando · ~1.950 tok · 20s · «…dge function: `invocar<PanelDto>("abrir_panel",{id}).then(dto => { aplicarDto(dto); })` — but `conectarGesto` calls `alA»
  💭 pensando · ~3.754 tok · 40s · «… pose.y + alto - alto_total (above). Hit-test with panel open: need to compute whether point (x,y) is interactive: panel»
  💭 pensando · ~5.480 tok · 1m 1s · «…to_ventana open → alto_dibujo.max(PANEL_ALTO) and also says max-height may stay. Perhaps the panel height is measured as»
  💭 pensando · ~7.251 tok · 1m 21s · «…ce below drawing top >= 530 i.e. below drawing >= 522 - alto + 8. Their criterion checks below space >= PANEL_ALTO which»
  💭 pensando · ~8.995 tok · 1m 41s · «… pub struct PanelMedidas { pub ancho: u32, pub alto: u32, pub lado: String, pub vertical: String }. Or keep tuple `(u32,»
  💭 pensando · ~10.837 tok · 2m 1s · «…tancia .panel { max-height: calc(100vh - 16px); overflow-y: auto; } .ventana-instancia[data-panel-lado="derecha"] .panel»
  💭 pensando · ~12.660 tok · 2m 21s · «…putes pose from config (unchanged) and space from pose → same lado/vertical → set same size/pos. Idempotent. So simplest»
  💭 pensando · ~14.385 tok · 2m 41s · «…junto con `marcar_panel(id, abierto)`". We can make `marcar_panel` remain; add `marcar_ubicacion_panel`. Or set location»

````
