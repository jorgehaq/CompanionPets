---
node: hp
cwd: .
plan_id: 081-los-tres-pendientes-el-menu-nunca-sale
plan_step: exec
plan_total: 1
modo: fix
modo_nombre: Fix rápido
timeout: 2700
---

# 081: Ejecución

Corrige lo siguiente:

los tres pendientes — el menú nunca sale / cuando sale sale con error; logs de traza en tiempo de ejecución; aplicar lo que la doc de Tauri dice para WebView2

Encargo de exec (agente, hp). Diagnóstico cerrado en parte: la doc oficial dice que `WebviewWindowBuilder::new` deadlockea en Windows dentro de un comando síncrono y recomienda async commands con hilo separado («On Windows, this function deadlocks when used in a synchronous command and event handlers … You should use async commands and separate threads when creating windows»). Hoy `alternar_panel`, `abrir_panel`, `cerrar_panel` y `ajustar_panel_alto` son `#[tauri::command]` síncronos en `src-tauri/src/comandos.rs` y `alternar_panel` crea la ventana `panel-{id}` → ese es el sospechoso número uno. Antes de cambiar nada, lee COMPLETOS estos archivos (lista cerrada, no leas nada fuera de ella): `src-tauri/Cargo.toml`, `src-tauri/src/main.rs`, `src-tauri/src/comandos.rs`, `src-tauri/src/ventana.rs`, `src/main.ts`. Prohibido tocar: `packs/`, `crates/`, `tools/`, `scripts/`, `src/animacion*.ts`, `src/estilos.css`, `src/panel.ts`, `package.json`, `src-tauri/capabilities/default.json`.
1) Logging (todo al archivo):
- `src-tauri/Cargo.toml`: añade a `[dependencies]` `tauri-plugin-log = "2"` y `log = "0.4"`. En la dependencia `tauri` añade la feature `devtools` (p. ej. `features = ["devtools"]`).
- `src-tauri/src/main.rs`: en el `.plugin(...)` del Builder añade:
  ```rust
  .plugin(
          .level(log::LevelFilter::Info)
          .timezone_strategy(tauri_plugin_log::TimezoneStrategy::UseLocal)
          .target(tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::Stdout))
          .target(tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::LogDir { file_name: Some("CompanionPets".into()) }))
          .target(tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::Webview))
          .build(),
  )
  ```
  En la creación de la ventana `principal` (y en `crear_ventana` del muñeco si compila ahí) añade `.devtools(true)`.
- `src-tauri/src/comandos.rs`: añade un comando síncrono (no toca ventanas, no hace falta async):
  ```rust
  #[tauri::command]
  fn log_ui(nivel: String, mensaje: String) {
      let msg = mensaje.replace('\n', " ");
      match nivel.as_str() {
          "error" => log::error!("[ui] {msg}"),
          "warn"  => log::warn!("[ui] {msg}"),
          "debug" => log::debug!("[ui] {msg}"),
          _       => log::info!("[ui] {msg}"),
      }
  }
  ```
  y regístralo en el `generate_handler![]` de `src-tauri/src/main.rs`.
2) Trazas del panel (dentro de los archivos ya listados):
- `comandos.rs`: al entrar y salir de `alternar_panel`, `abrir_panel`, `cerrar_panel`, `ajustar_panel_alto` con `log::info!("[panel] <nombre> id={id} …")`. Antes de cada `?` que pueda fallar conviértelo en `match` y `log::error!("[panel] <nombre> id={id} fallo: {e}")` — así el error que el JS recibe queda escrito. En `ajustar_panel_alto` loguea `ancho` y `alto`.
- `ventana.rs`: en `crear_o_mostrar_panel` loguea en cada rama: `log::info!("[panel] crear_o_mostrar_panel id={id} rama=existente|nueva")`, con `let t0 = std::time::Instant::now();` al principio y `log::info!("[panel] listo en {:?}", t0.elapsed())` al final; el resultado de `build()` (`Ok`/`Err(msg)` con `log::error!`), `aplicar_rect` con x/y/w/h, y el de `show()` (`is_ok()`). En `ajustar_alto_panel` y `cerrar_para_panel` también `log::info!` al entrar y el resultado de `show`/`hide`.
3) Arreglo del deadlock:
- `comandos.rs`: `alternar_panel` y `abrir_panel` pasan a `#[tauri::command] async fn ...` conservando exactamente sus parámetros y su `Result<PanelDto, String>` actuales (adaptar las firmas a las que haya en el archivo; `State<'_, EstadoApp>` se mantiene). Sus cuerpos no deben hacer `await` con un `MutexGuard` vivo: si el cuerpo actual toma `estado.paneles.lock()` etc., bloquea, hace lo que haga y suelta el guard antes del final; si hay un `await`, suelta el guard antes. Si `alternar_panel`/`abrir_panel` delegan en un helper síncrono con el cuerpo actual, basta con marcar `async` en el comando.
- Si tras eso el log mostrara que `crear_o_mostrar_panel` entra y no vuelve de `build()`, el siguiente arreglo es envolver la construcción en `tauri::async_runtime::spawn_blocking` (con `AppHandle` clonado). NO lo hagas preventivamente: los logs dirán si hace falta.
4) Frontend (`src/main.ts`):
- Al arranque (antes de repartir por etiqueta), reenvía la consola al archivo: guarda `const orig = { log: console.log, info: console.info, warn: console.warn, error: console.error, debug: console.debug };` y define `const logUi = (nivel: string, args: unknown[]) => { const mensaje = args.map(a => (typeof a === "string" ? a : a instanceof Error ? a.message : JSON.stringify(a))).join(" "); invocar("log_ui", { nivel, mensaje }).catch(() => {}); };` (usa la función `invocar` que ya existe en el archivo). Reemplaza `console.log/info/warn/error/debug` por funciones que llamen al original y a `logUi("info"|"error"|"warn"|…, args)`.
- Justo antes de la llamada a `invocar("alternar_panel", { id })`, pon `console.info("[panel] clic -> alternar_panel", id)`; en la `.then` del resultado `console.info("[panel] alternar_panel devolvió", JSON.stringify(r))`; en la `.catch` déjalo con `console.error` (ya va al archivo por el reenvío).
- En `iniciarPanelSuelto`, tras el `medir()` inicial pon `console.info("[panel] montado id=", id, "medida=", JSON.stringify(m))` con lo que devuelva la medición.
Terminado cuando: `npm run build` rc=0 · `npm run test:pure` rc=0 · `npm run test -- packs` rc=0 · `grep -n "tauri_plugin_log" src-tauri/src/main.rs src-tauri/Cargo.toml` devuelva líneas en los dos · `grep -n "async fn alternar_panel" src-tauri/src/comandos.rs` devuelva línea · `grep -n "log_ui" src-tauri/src/comandos.rs src-tauri/src/main.rs src/main.ts` devuelva líneas en los tres · `grep -n "devtools" src-tauri/src/main.rs src-tauri/src/ventana.rs` devuelva línea. Informa en 5 líneas: archivos tocados, los tres rc, si `alternar_panel`/`abrir_panel` quedaron `async`, y en qué rama quedaron las trazas de `crear_o_mostrar_panel`.

Antes de tocar UI o CSS, lee la dirección visual del proyecto (.joz-plane/contexto/diseno/brief.md) si existe y las skills de diseño que tenga activas el chat.
Encargo de UNA instrucción: cambio con archivo y línea, comando EXACTO de comprobación, y «Terminado cuando» con su cifra.
Cambio mínimo que resuelva el problema: nada de refactorizar de paso.
Arranca en effort bajo: sube solo si falla dos veces, y en tarea nueva, nunca a mitad (cambiar modelo/effort invalida la caché entera).
Techo: a los 12 minutos de exploración sin escribir, para con lo que tengas, limpia los temporales y reporta.
La verificación es con cifras de comandos (medidas, typecheck, exit 0), nunca con capturas ni volcados que engorden la ventana.
