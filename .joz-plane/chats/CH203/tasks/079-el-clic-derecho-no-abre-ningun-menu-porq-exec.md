---
node: hp
cwd: .
plan_id: 079-el-clic-derecho-no-abre-ningun-menu-porq
plan_step: exec
plan_total: 1
modo: fix
modo_nombre: Fix rápido
timeout: 2700
---

# 079: Ejecución

Corrige lo siguiente:

el clic derecho no abre ningún menú porque la ventana panel nace oculta y su show depende de que el WebView2 oculto mida; mostrarla al crearla y al reusarla

Encargo de exec (agente, hp). Diagnóstico cerrado. Lista cerrada de archivos: `src-tauri/src/ventana.rs` y `src/main.ts`. Nada más.
A) `src-tauri/src/ventana.rs`
- En la rama nueva de `crear_o_mostrar_panel`: `.visible(true)` en lugar de `.visible(false)` (la ventana se muestra junto con `aplicar_rect`, que va después del build; si prefieres, deja `visible(false)` y añade `let _ = ventana.show();` justo tras `aplicar_rect(&ventana, x, y, ancho_win, alto_win)`; una de las dos, no ambas).
- En la rama existente (`existente == true`): antes del `eval`, `let _ = ventana.show();`.
- Comentario de una línea en la rama nueva: «visible desde que se crea: WebView2 no ejecuta la página en ventana oculta y el show dependía de que el frontend midiera».
- No toques `ajustar_alto_panel` (allí queda el ajuste fino al tamaño medido) ni `cerrar_para_panel` (`hide()` se queda).
B) `src/main.ts`
- En `alternarPanel` (línea 208-210): cambia `.catch(() => {})` por `.catch((e) => console.error("alternar_panel", e))` para que un fallo del comando se vea en la consola del WebView2.
Prohibido tocar: `packs/`, `crates/`, `tools/`, `src/panel.ts`, `src-tauri/src/comandos.rs`, `src/estilos.css`.
Terminado cuando: `npm run build` rc=0 · `npm run test:pure` rc=0 · `npm run test -- packs` rc=0 · `grep -n "visible\|show()" src-tauri/src/ventana.rs | sed -n '1,40p'` muestre `.visible(true)` (o `show()` tras `aplicar_rect`) en `crear_o_mostrar_panel` y `show()` en su rama de reuso · `grep -n "alternar_panel" src/main.ts` muestre el `console.error`. Informa en 4 líneas: archivos tocados, los tres rc y las líneas de `crear_o_mostrar_panel` que cambiaron.

Antes de tocar UI o CSS, lee la dirección visual del proyecto (.joz-plane/contexto/diseno/brief.md) si existe y las skills de diseño que tenga activas el chat.
Encargo de UNA instrucción: cambio con archivo y línea, comando EXACTO de comprobación, y «Terminado cuando» con su cifra.
Cambio mínimo que resuelva el problema: nada de refactorizar de paso.
Arranca en effort bajo: sube solo si falla dos veces, y en tarea nueva, nunca a mitad (cambiar modelo/effort invalida la caché entera).
Techo: a los 12 minutos de exploración sin escribir, para con lo que tengas, limpia los temporales y reporta.
La verificación es con cifras de comandos (medidas, typecheck, exit 0), nunca con capturas ni volcados que engorden la ventana.
