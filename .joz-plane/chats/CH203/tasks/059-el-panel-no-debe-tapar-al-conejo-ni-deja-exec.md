---
node: hp
cwd: .
plan_id: 059-el-panel-no-debe-tapar-al-conejo-ni-deja
plan_step: exec
plan_total: 1
modo: fix
timeout: 2700
---

# 059: Ejecución

Corrige lo siguiente:

el panel no debe tapar al conejo ni dejarlo recortado al cerrarse; la acción de la zanahoria no debe sustituir al conejo, sino superponerse en su boca/bolsillo

Encargo de exec (agente, hp). Dos causas ya localizadas; aplica SOLO estos cambios. Lista cerrada de archivos que puedes editar: `src-tauri/src/ventana.rs`, `src/animacion.ts`, `src/tipos.ts`, `packs/bugs-bunny/manifest.json`, el struct/validador de acciones de `src-tauri/crates/packs-core`, y las fichas `.joz-plane/contexto/sdd/features/002-animacion-y-sprites.md` y `005-catalogo-de-packs-de-personajes.md`. Nada más.
1) PANEL (`src-tauri/src/ventana.rs`): `alto_ventana` (líneas 53-60) debe devolver siempre `alto_dibujo`, aunque el panel esté abierto: quita el caso de `PANEL_ALTO`. Con eso `y_ventana` (63-65) queda en `pose.y` y la ventana solo crece a la derecha los 280+8 px que ya da `ancho_ventana` (45-51). No toques `ancho_ventana` ni `PANEL_ANCHO`/`PANEL_GAP`; `PANEL_ALTO` puede quedar como constante sin usar. El sprite del frontend (`src/main.ts`, `medidasSprite`) usa `window.innerHeight`, que ahora es el alto del dibujo, así que ya no se re-escala al abrir el panel; el CSS `.ventana-instancia .panel` (fixed, right 8, `max-height: calc(100vh - 16px)`, `overflow-y: auto`) deja el panel al lado del conejo con scroll si no caben los controles.
2) ACCIÓN SUPERPUESTA (`src/animacion.ts`): hoy `iniciarAccion` (≈214-231) hace `aplicarFondo(this.capaBase, accion)` y sustituye la pose base. Cámbialo: crea al arrancar una capa más, `capaAccion` (un `div` con clases `capa capa-accion`, `hidden = true`) hija de `sprite`, después de `capaBase`. En `iniciarAccion`: NO toques `capaBase` ni ocultes las capas loop; aplica el fondo de la acción a `capaAccion`, `capaAccion.hidden = false`, y programa su fin con `duracionAccion` como ahora. En `terminarAccion`: `capaAccion.hidden = true` y `mostrarBase()`. `aplicarFondo` debe aceptar el elemento destino (base, full; acción, según su caja). La animación de frames de la acción (WAAPI con `steps()`) sigue igual (`animacion-frames.ts`, RF-025).
3) CAJA opcional en `acciones[]` del pack: `"caja": { "x": 0.30, "y": 0.45, "ancho": 0.40, "alto": 0.40 }`, fracciones 0..1 del rectángulo de la pose (como `pivote`). Declaración: `Accion.caja?: { x: number; y: number; ancho: number; alto: number }` en `src/tipos.ts`; campo `caja: Option<Caja>` con `#[serde(default, skip_serializing_if = "Option::is_none")]` y `Caja { x, y, ancho, alto }` en el struct de acciones de `packs-core`; si existe, validar que las cuatro cifras estén en 0..1 y ancho/alto > 0, con el mismo estilo de descarte de pack que ya usa el validador y un pack de prueba si la lista de `packs-prueba` lo permite sin romper pruebas. En `animacion.ts`: si la acción trae `caja`, pone en `capaAccion` `left`/`top`/`width`/`height` en % desde la caja y `backgroundSize` = ancho×frames del PNG; si no trae caja (p. ej. `parpadeo`), `capaAccion` cubre toda la pose (100 %). Añade `caja` solo a la acción `zanahoria` del manifest de bugs-bunny (arriba los valores son un punto de partida: si puedes medir el PNG con python, ajusta a la boca; no lo dejes fuera de 0..1).
4) DOCUMENTACIÓN viva: en la ficha 002 (animación) y en la ficha 005 (contrato del `manifest.json`) añade en una línea el campo opcional `caja` de las acciones (fracciones 0..1, por defecto la pose entera). No reescribas nada más de esas fichas.
Terminado cuando: `npm run build` rc=0; `npm run test:pure` rc=0; `npm run test -- packs` rc=0; `grep -n "caja" packs/bugs-bunny/manifest.json src/tipos.ts src/animacion.ts` devuelve líneas; `sed -n '53,60p' src-tauri/src/ventana.rs` muestra `alto_ventana` sin `PANEL_ALTO`. Informa en 5 líneas: archivos tocados, salida de los tres checks y qué quedó fuera.
Encargo de verify (shell, hp): corre `npm run build` y `npm run test:pure` y `npm run test -- packs`, e imprime el rc de cada uno.

Antes de tocar UI o CSS, lee la dirección visual del proyecto (.joz-plane/contexto/diseno/brief.md) si existe y las skills de diseño que tenga activas el chat.
Encargo de UNA instrucción: cambio con archivo y línea, comando EXACTO de comprobación, y «Terminado cuando» con su cifra.
Cambio mínimo que resuelva el problema: nada de refactorizar de paso.
Arranca en effort bajo: sube solo si falla dos veces, y en tarea nueva, nunca a mitad (cambiar modelo/effort invalida la caché entera).
Techo: a los 12 minutos de exploración sin escribir, para con lo que tengas, limpia los temporales y reporta.
La verificación es con cifras de comandos (medidas, typecheck, exit 0), nunca con capturas ni volcados que engorden la ventana.
