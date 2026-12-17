---
node: hp
cwd: .
plan_id: 062-el-panel-debe-salir-completo-sin-scro
plan_step: exec
plan_total: 1
modo: fix
timeout: 2700
---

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
