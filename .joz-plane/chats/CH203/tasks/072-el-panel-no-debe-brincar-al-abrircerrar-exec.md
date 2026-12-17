---
node: hp
cwd: .
plan_id: 072-el-panel-no-debe-brincar-al-abrircerrar
plan_step: exec
plan_total: 1
modo: fix
timeout: 2700
---

# 072: Ejecución

Corrige lo siguiente:

el panel no debe brincar al abrir/cerrar en ningún tamaño: mover y redimensionar la ventana en una sola llamada atómica a Windows (SetWindowPos) en vez de set_size + set_position

Encargo de exec (agente, hp). Diagnóstico cerrado. Lista cerrada de archivos: `src-tauri/Cargo.toml`, `src-tauri/src/ventana.rs`. Nada más (no frontend, no `comandos.rs` salvo un import que falte).
1) `src-tauri/Cargo.toml`: añade la dependencia `windows` con la MISMA versión mayor que la que ya está en `src-tauri/Cargo.lock` (busca `name = "windows"` en el lock; no inventes versión), con features `["Win32_Foundation", "Win32_UI_WindowsAndMessaging"]` y `default-features = false`. La crate ya está en el lock como transitiva de Tauri: no debe descargar nada nuevo.
2) `src-tauri/src/ventana.rs`: helper único
```rust
#[cfg(windows)]
fn aplicar_rect(ventana: &WebviewWindow, x: i32, y: i32, ancho: u32, alto: u32) {
    // Una sola llamada: tamaño y posición se aplican en el mismo frame (sin brinco).
    if let Ok(h) = ventana.hwnd() {
        use windows::Win32::UI::WindowsAndMessaging::{SetWindowPos, SWP_NOACTIVATE, SWP_NOREPOSITION, SWP_NOZORDER}; /* ajusta los flags a la firma real de la versión del crate que uses; NO uses SWP_NOREPOSITION si impide mover: SWP_NOZORDER | SWP_NOACTIVATE basta */
        unsafe { let _ = SetWindowPos(h, None, x, y, ancho as i32, alto as i32, SWP_NOZORDER | SWP_NOACTIVATE); }
    }
}
#[cfg(not(windows))]
fn aplicar_rect(ventana: &WebviewWindow, x: i32, y: i32, ancho: u32, alto: u32) {
    let _ = ventana.set_size(PhysicalSize::new(ancho, alto));
    let _ = ventana.set_position(PhysicalPosition::new(x, y));
}
```
Escribe la firma real de `SetWindowPos` según la versión que haya en el lock (en algunas el segundo argumento es `Option<HWND>`, en otras `HWND(std::ptr::null_mut())`); que compile es la puerta. Si la versión de `windows` del lock no casa con la que Tauri reexporta en `ventana.hwnd()`, usa `HWND` desde el `hwnd` que devuelve Tauri tal cual (`SetWindowPos(h, ...)` sin envolver) o `windows-sys` con la versión del lock. `x`/`y`/`ancho`/`alto` ya son píxeles físicos.
3) Sustituye las parejas `set_size`+`set_position` de `crear_ventana` (237-238), `aplicar_instancia` (263-264), `cerrar_para_panel` (309-310) y `ajustar_alto_panel` (338-339) por `aplicar_rect(&ventana, x, y, ancho, alto)`. No toques la sonda de 40 ms ni `set_ignore_cursor_events`.
4) En `aplicar_instancia`, antes de llamar a `aplicar_rect`: si `ventana.outer_position()` y `ventana.inner_size()` ya dan exactamente `(ancho_v, alto_v, x_v, y_v)` (redondeando como Tauri), no llames; así un ajuste de opacidad o nombre no repinta la ventana. Fuera de Windows tolera el error y llama.
5) Prohibido tocar `src/`, `packs/`, `crates/`, `tools/`, `scripts/` y el frontend.
Terminado cuando: `npm run build` rc=0 · `npm run test:pure` rc=0 · `npm run test -- packs` rc=0 · `grep -n "set_size\|set_position" src-tauri/src/ventana.rs` devuelva líneas SOLO dentro de `aplicar_rect` (ninguna en `crear_ventana`, `aplicar_instancia`, `cerrar_para_panel`, `ajustar_alto_panel`) · `grep -n "SetWindowPos" src-tauri/src/ventana.rs` devuelva al menos una. Informa en 5 líneas: versión de `windows` usada, archivos tocados, los tres rc y qué quedó en `aplicar_rect`.

Antes de tocar UI o CSS, lee la dirección visual del proyecto (.joz-plane/contexto/diseno/brief.md) si existe y las skills de diseño que tenga activas el chat.
Encargo de UNA instrucción: cambio con archivo y línea, comando EXACTO de comprobación, y «Terminado cuando» con su cifra.
Cambio mínimo que resuelva el problema: nada de refactorizar de paso.
Arranca en effort bajo: sube solo si falla dos veces, y en tarea nueva, nunca a mitad (cambiar modelo/effort invalida la caché entera).
Techo: a los 12 minutos de exploración sin escribir, para con lo que tengas, limpia los temporales y reporta.
La verificación es con cifras de comandos (medidas, typecheck, exit 0), nunca con capturas ni volcados que engorden la ventana.
