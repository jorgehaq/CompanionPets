---
node: hp
cwd: .
plan_id: 065-el-panel-no-debe-sacar-barra-de-scroll
plan_step: exec
plan_total: 1
modo: fix
timeout: 2700
---

# 065: Ejecución

Corrige lo siguiente:

el panel ⋮ no debe sacar barra de scroll en ningún tamaño de mascota (hoy sale con 5 cm y no con 20 cm)

Encargo de exec (agente, hp). Diagnóstico cerrado. La ventana con el panel abierto mide `max(alto_dibujo, PANEL_ALTO)` con `PANEL_ALTO = 522` (src-tauri/src/ventana.rs:28 y 53-56). Con la mascota de 20 cm el dibujo (~756 px) manda y el panel cabe; con 5 cm (~189 px) la ventana queda en 522 y el panel, que tiene `overflow-y: auto` (src/estilos.css:178), saca barra aunque el contenido sobre por pocos píxeles. Cambio: el alto de ventana sale del alto REAL del panel. Lista cerrada de archivos: `src-tauri/src/ventana.rs`, `src-tauri/src/comandos.rs`, `src-tauri/src/main.rs` (solo registrar el comando nuevo), `src/main.ts`, `src/estilos.css`, `src/panel-ui.ts` y `src/panel.ts`. Nada más.
1) `src/estilos.css`: quita `overflow-y: auto` de `.panel` (línea 178) y cualquier `max-height: calc(100vh - 16px)` o `overflow` de las reglas de `.ventana-instancia .panel` (líneas 28-34). El panel es `height: auto`; el tamaño lo pone la ventana.
2) Frontend (`panel-ui.ts`/`panel.ts` y `main.ts`): cuando el panel esté visible, pide `panel.offsetHeight` y llama por el puente a un comando nuevo `ajustar_panel_alto` (`puentes.instancia.ajustarPanelAlto(alto)`; sigue el patrón de `abrirPanel`). Al cerrar el panel, llama con `0`. Re-mide cuando cambie el contenido del panel (confirmación, error).
3) Rust: comando `ajustar_panel_alto(instancia, alto: u32)` en el estilo de `abrir_panel`/`cerrar_panel` (comandos.rs), registrado en `main.rs`. En `ventana.rs`: guarda `alto_panel` real junto al lado/vertical que ya guarda `redimensionar_para_panel`; con panel abierto `alto_total = alto_dibujo.max(alto_panel + 16)` (8 arriba + 8 abajo) y recalcula `y` con la misma lógica de la vertical actual; `alto_ventana` deja de usar `PANEL_ALTO` (sustituye 56, 100-102 y el hit-test y0/y1 de 328-329 por el `alto_panel` real guardado). `PANEL_ALTO` queda solo como valor de partida si aún no hay medición.
4) Prohibido tocar `packs/`, `src-tauri/crates/`, `tools/`, `scripts/`, `src/animacion*.ts`.
Terminado cuando: `npm run build` rc=0 · `npm run test:pure` rc=0 · `npm run test -- packs` rc=0 · `grep -n "overflow-y" src/estilos.css` no devuelva líneas en `.panel`/`.ventana-instancia .panel` · `grep -rn "ajustar_panel_alto\|ajustarPanelAlto" src src-tauri/src` devuelva líneas. Informa en 5 líneas: archivos tocados, los tres rc y la cifra de `alto_panel` que el panel mide.

Antes de tocar UI o CSS, lee la dirección visual del proyecto (.joz-plane/contexto/diseno/brief.md) si existe y las skills de diseño que tenga activas el chat.
Encargo de UNA instrucción: cambio con archivo y línea, comando EXACTO de comprobación, y «Terminado cuando» con su cifra.
Cambio mínimo que resuelva el problema: nada de refactorizar de paso.
Arranca en effort bajo: sube solo si falla dos veces, y en tarea nueva, nunca a mitad (cambiar modelo/effort invalida la caché entera).
Techo: a los 12 minutos de exploración sin escribir, para con lo que tengas, limpia los temporales y reporta.
La verificación es con cifras de comandos (medidas, typecheck, exit 0), nunca con capturas ni volcados que engorden la ventana.
