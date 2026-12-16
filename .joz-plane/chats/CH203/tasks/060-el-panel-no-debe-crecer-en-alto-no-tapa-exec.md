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

el panel no debe crecer en alto (no tapa ni recorta al conejo al cerrarse) y quitar del pack de fábrica la acción zanahoria para que el conejo no desaparezca

Encargo de exec (agente, hp). Dos cambios puntuales, nada más. Lista cerrada de archivos que puedes editar: `src-tauri/src/ventana.rs`, `packs/bugs-bunny/manifest.json`, y —solo para quitar expectativas sobre la acción `zanahoria` del pack de fábrica— `scripts/test-pure.mjs` / `scripts/test-packs.mjs`. Ningún otro.
NO leas por gusto ni midas PNG: de la tarea anterior se sabe que el camino `capaAccion` + `caja` fue el atasco; esta vez NO existe. Prohibido añadir `caja`, `capaAccion` o tocar `src/animacion.ts`, `src/tipos.ts` y `packs-core`. Este mismo comentario es el diagnóstico.
1) `src-tauri/src/ventana.rs` líneas 53-60: `alto_ventana` devuelva SIEMPRE `alto_dibujo` aunque el panel esté abierto (renombra el parámetro a `_panel_abierto` para no dejar aviso; no toques `ancho_ventana` ni `PANEL_ANCHO`/`PANEL_GAP`; `PANEL_ALTO` puede quedar sin usar como `#[allow(dead_code)]` o comentado). Si algún test de Rust llama `alto_ventana(…, true)` esperando 522, actualízalo a `alto_dibujo` (es el mismo cambio; solo ese).
2) `packs/bugs-bunny/manifest.json` líneas 29-39: borra el objeto de la acción `"id": "zanahoria"` y la coma anterior. Deja `base` y `parpadeo` intactos, y el resto del manifest intacto.
3) `scripts/test-pure.mjs` y `scripts/test-packs.mjs`: si al correr las pruebas falla una expectativa que exige la acción `zanahoria` en el pack de fábrica (p. ej. CA-002-3), quitala o ajusta esa sola aserción al pack sin zanahoria. Si nada falla por eso, no las toques.
Comandos de comprobación (en hp, `cwd` de la carpeta):
`npm run build` · `npm run test:pure` · `npm run test -- packs` · `cargo test -p packs-core` (desde `src-tauri`).
Terminado cuando: los cuatro den rc=0; `grep -n "zanahoria" packs/bugs-bunny/manifest.json` devuelva 0 líneas; `grep -n "alto_ventana" src-tauri/src/ventana.rs` muestre la función devolviendo `alto_dibujo` sin `.max(PANEL_ALTO)`. Informa en 5 líneas: archivos tocados, los rc, y si algún test de Rust/esm cambió por zanahoria.

Antes de tocar UI o CSS, lee la dirección visual del proyecto (.joz-plane/contexto/diseno/brief.md) si existe y las skills de diseño que tenga activas el chat.
Encargo de UNA instrucción: cambio con archivo y línea, comando EXACTO de comprobación, y «Terminado cuando» con su cifra.
Cambio mínimo que resuelva el problema: nada de refactorizar de paso.
Arranca en effort bajo: sube solo si falla dos veces, y en tarea nueva, nunca a mitad (cambiar modelo/effort invalida la caché entera).
Techo: a los 12 minutos de exploración sin escribir, para con lo que tengas, limpia los temporales y reporta.
La verificación es con cifras de comandos (medidas, typecheck, exit 0), nunca con capturas ni volcados que engorden la ventana.
