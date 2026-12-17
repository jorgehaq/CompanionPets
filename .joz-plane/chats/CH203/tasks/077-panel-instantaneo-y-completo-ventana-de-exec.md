---
node: hp
cwd: .
plan_id: 077-panel-instantaneo-y-completo-ventana-de
plan_step: exec
plan_total: 1
modo: fix
modo_nombre: Fix rápido
timeout: 2700
---

# 077: Ejecución

Corrige lo siguiente:

panel instantáneo y completo (ventana del panel reutilizada y mostrada tras medir) y el parpadeo del conejo sin desaparecer (animación de frames sin pose fuera del sheet)

Encargo de exec (agente, hp). Diagnóstico cerrado. Lista cerrada de archivos: `src-tauri/src/ventana.rs`, `src-tauri/src/comandos.rs`, `src/main.ts`, `src/estilos.css`, `src/animacion-frames.ts`, `src/animacion.ts` y, solo si un test puro afirma `forwards`, `scripts/test-pure.mjs`. Nada más.
1. `crear_o_mostrar_panel` (ventana.rs:320-353) crea la ventana `panel-{id}` desde cero en cada apertura y la muestra con `show()` antes de que el WebView2 pinte; `cerrar_para_panel` (356-367) hace `hide()+destroy()`, así que cada clic derecho recrea WebView2 → segundos. `ajustar_alto_panel` (373-396) solo dimensiona, nunca muestra.
2. `.ventana-panel` es `display:flex` (dirección fila) y `.panel` queda `align-items: stretch` → el panel se estira al alto de la ventana (522) y su contenido se clipa; `medir()` devuelve ese alto estirado y nunca se corrige al real.
3. `animarFrames` (animacion-frames.ts:21-29) anima `backgroundPositionX` de `0` a `-anchoPose*frames` con `steps(frames, jump-end)` y `fill:"forwards"`: los pasos intermedios caen en poses correctas, pero al terminar el valor es `-frames*ancho` = una pose MÁS ALLÁ del sheet (fondo vacío) hasta que `terminarAccion` restaura la base. El parpadeo se dispara cada 3-7 s ≈ 5 s → «se desaparece».
A) `src-tauri/src/ventana.rs`
- `crear_o_mostrar_panel`: si la ventana `panel-{id}` no existe, créala oculta (`visible(false)` + `inner_size` y `aplicar_rect`) SIN `show()`; si existe, reposiciónala con `aplicar_rect` y llama `let _ = ventana.eval("window.__abrirPanel && window.__abrirPanel()")`; en ningún caso `show()` aquí. `let _ = ventana.set_always_on_top(inst.siempre_encima);` se conserva en ambos casos.
- `ajustar_alto_panel`: tras `aplicar_rect(&win_panel, …)` añade `let _ = win_panel.show(); let _ = win_panel.set_focus();` (el panel se hace visible ya medido y con foco para los inputs).
- `cerrar_para_panel`: solo `let _ = win_panel.hide();` (sin `destroy`), `estado.marcar_panel(id, false)` y devolver el `MedidaPanel`. La ventana queda viva para el siguiente `alternar_panel`.
- `quitar_instancia` (en `comandos.rs` o donde esté): si la ventana `panel-{id}` existe, `destroy()` también (confirma que ya lo hace; si no, añádelo).
- `crear_ventana` NO cambia (no se precrea el panel: costaría un WebView2 por mascota).
B) `src/main.ts`
- En `iniciarPanelSuelto` (271-316), después de crear `panel` y antes del `panel.abrir()`: expón el gancho de reuso: declara `const w = window as unknown as { __abrirPanel?: () => void }; w.__abrirPanel = () => { panel.abrir(); medir(); };` (con `medir` ya definido arriba; `panel.abrir()` no-op si ya está abierto, `medir()` reenvía `ajustar_panel_alto` → Rust hace `show`).
- Deja `panel.abrir()` al final del montaje (al medir que llama `ajustar_panel_alto` hará el `show` la primera vez).
- `alCerrar` sigue siendo `cerrado = true; invocar("cerrar_panel", { id })` (Rust ahora solo oculta).
C) `src/estilos.css`: en la regla `.ventana-panel` añade `align-items: flex-start;` (y deja `.ventana-panel .panel` con `height: auto;`). Revisa que `.ventana-panel .panel` no lleve `max-height` ni `height:100%`.
D) `src/animacion-frames.ts`: en `animarFrames` cambia `fill: "forwards"` por `fill: "none"` (el valor por defecto) y añade comentario de una línea: «sin fill: al terminar, el último paso caería una pose fuera del sheet». No toques `salto` ni el easing `steps(frames, jump-end)` (los intermedios ya caen en pose exacta).
E) `src/animacion.ts`: en `iniciar()` (línea ~107, antes de `mostrarBase()`) precarga las imágenes de TODAS las acciones: `for (const a of this.manifest.acciones) { const img = new Image(); img.src = this.urlDe(a.sprite); img.decode?.().catch(() => {}); this.precargadas.push(img); }` con `private precargadas: HTMLImageElement[] = [];` para que el cambio de `backgroundImage` a `parpadeo.png` no muestre un frame vacío al cargar.
Prohibido tocar: `packs/`, `crates/`, `tools/`, `src/panel.ts`, `src/panel-ui.ts`, `src-tauri/src/main.rs` (no hay comando nuevo).
Terminado cuando: `npm run build` rc=0 · `npm run test:pure` rc=0 · `npm run test -- packs` rc=0 · `grep -n "fill" src/animacion-frames.ts` no muestre `forwards` · `grep -n "destroy" src-tauri/src/ventana.rs` solo aparezca dentro de `cerrar_todas` y `quitar_instancia` · `grep -n "__abrirPanel" src-tauri/src/ventana.rs src/main.ts` devuelva líneas en ambos · `grep -n "align-items: flex-start" src/estilos.css` devuelva la de `.ventana-panel`. Informa en 5 líneas: archivos tocados, los tres rc, salida de los greps y qué quedó en `ajustar_alto_panel`.

Antes de tocar UI o CSS, lee la dirección visual del proyecto (.joz-plane/contexto/diseno/brief.md) si existe y las skills de diseño que tenga activas el chat.
Encargo de UNA instrucción: cambio con archivo y línea, comando EXACTO de comprobación, y «Terminado cuando» con su cifra.
Cambio mínimo que resuelva el problema: nada de refactorizar de paso.
Arranca en effort bajo: sube solo si falla dos veces, y en tarea nueva, nunca a mitad (cambiar modelo/effort invalida la caché entera).
Techo: a los 12 minutos de exploración sin escribir, para con lo que tengas, limpia los temporales y reporta.
La verificación es con cifras de comandos (medidas, typecheck, exit 0), nunca con capturas ni volcados que engorden la ventana.
