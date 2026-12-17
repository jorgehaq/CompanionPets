---
node: hp
cwd: .
plan_id: 075-el-menu-panel-se-muestra-en-su-propi
plan_step: exec
plan_total: 1
modo: fix
modo_nombre: Fix rápido
timeout: 2700
---

# 075: Ejecución

Corrige lo siguiente:

el menú (panel ⋮) se muestra en su propia ventana y la ventana del muñeco nunca cambia de tamaño ni de posición: deja de brincar a cualquier tamaño

Encargo de exec (agente, hp). Diagnóstico cerrado. Lista cerrada de archivos: `src-tauri/src/ventana.rs`, `src-tauri/src/comandos.rs`, `src-tauri/src/main.rs`, `src-tauri/capabilities/` (el .json que liste `mascota-*`), `src/main.ts`, `src/panel.ts`, `src/estilos.css`. Nada más.
A) `src-tauri/src/ventana.rs`
- `etiqueta_panel(id) = format!("panel-{id}")`.
- `crear_o_mostrar_panel(app, id)`: busca `app.get_webview_window(&etiqueta_panel(id))`; si no existe la crea con el mismo patrón de `crear_ventana` (transparent, decorations(false), shadow(false), skip_taskbar(true), resizable(false), focused(false), visible(false), always_on_top según `inst.siempre_encima`, `WebviewUrl::App("index.html".into())`, `inner_size(ancho_panel+16, alto_panel+16)`), la posiciona con `aplicar_rect` y la muestra; si existe, la posiciona y la muestra. Devuelve su ventana o None si falla.
- `ubicacion_panel_ventana(pose_x, pose_y, ancho_dibujo, alto_dibujo, ubic, ancho_ventana_panel, alto_ventana_panel) -> (i32, i32)`: lado «derecha» → `x = pose_x + ancho_dibujo`; «izquierda» → `x = pose_x - ancho_ventana_panel`; vertical «abajo» → `y = pose_y`; «arriba» → `y = pose_y + alto_dibujo - alto_ventana_panel`. (El panel va con 8 px de margen dentro de su ventana, de ahí la separación.)
- `abrir_panel` en comandos llama a esto: se conserva `elegir_ubicacion_panel` con las posiciones de la pose actual del dibujo (usa `rect_para` + pose guardada como hoy), se guarda lado/vertical y `marcar_panel(id, true)`, y crea/muestra la ventana panel con las medidas guardadas o, si no hay, `ancho = 280 + 16`, `alto = PANEL_ALTO + 16`. NO toca `mascota-{id}`. Devuelve el `PanelDto` como hoy (ancho/alto del dibujo, abierto, lado, vertical).
- `ajustar_alto_panel(app, id, ancho, alto)`: guarda ancho y alto reales del panel; si la ventana panel existe, la posiciona con `ubicacion_panel_ventana` y `aplicar_rect(win_panel, x, y, ancho + 16, alto + 16)`; si no existe, solo guarda. La ventana del muñeco NO se toca, nunca.
- `cerrar_para_panel(app, id)`: si existe `panel-{id}`, `destroy()` (o `hide()` + `destroy()`); no toca la ventana del muñeco; devuelve la pose/rect actual del dibujo.
- `aplicar_instancia`: quita la rama `if panel_abierto { ventana_con_panel(...) }` para `mascota-{id}`: siempre rect del dibujo (solo cambia si cambió `tamano_cm`). Si hay panel abierto para esa instancia y existe su ventana, reposiciona además la ventana panel con `ubicacion_panel_ventana` (sigue al muñeco si cambió de tamaño o de sitio).
- `aplicar_hit_test`: quita el caso `en_panel`; solo máscara del dibujo en `mascota-{id}` (la ventana del panel es otra y es su propia zona).
- `rects_runtime`: el dibujo es el rect de `mascota-{id}` sin desplazamiento.
- `cerrar_todas` y `quitar_instancia`: destruir también `panel-{id}` si existe.
- Deja de llamar `ancho_ventana`, `ventana_con_panel`, `y_ventana` y `desplazamiento_dibujo` (pueden quedarse como funciones muertas o borrarse si es directo).
B) `src-tauri/src/comandos.rs`
- Estado: añade `anchos_panel: Mutex<HashMap<String, u32>>` y helpers `ancho_panel`/`marcar_ancho_panel`; `marcar_panel(id, false)` lo borra igual que `altos_panel`.
- `ajustar_panel_alto` pasa a recibir `{ id: String, ancho: u32, alto: u32 }`: si `ancho == 0 || alto == 0` devuelve el dto vacío como hoy; si no, `ventana::ajustar_alto_panel(&app, &id, ancho, alto)` y devuelve dto abierto con lado/vertical.
- Nuevo comando `alternar_panel(id) -> Result<PanelDto, String>`: si `panel_abierto(id)` → `ventana::cerrar_para_panel` (dto abierto false); si no → lo de `abrir_panel`.
C) `src-tauri/src/main.rs`: registra `comandos::alternar_panel` en `generate_handler!`.
D) `src-tauri/capabilities/` (el .json que tenga `"mascota-*"`): añade `"panel-*"` a la lista `windows` junto a `mascota-*`.
E) `src/main.ts`
- `idDeEtiqueta(etiqueta)` → `{ tipo: "mascota" | "panel", id } | null` (null si no empieza por ninguna de las dos; `principal` sigue saliendo como null y la ventana no hace nada).
- En la ventana `mascota-{id}`: ya NO se crea `crearPanel`; `contextmenu` y el clic izquierdo llaman `invocar<PanelDto>("alternar_panel", { id })` y no pintan panel. `conectarGesto` no debe abrir panel en el muñeco; si su callback llama `puentes.instancia.abrirPanel`, sustitúyelo por la misma llamada a `alternar_panel`.
- En la ventana `panel-{id}`: nueva función `iniciarPanelSuelto(id)`: `get_estado`, encuentra la instancia y los packs, crea un host `div.ventana-panel` en `#app`, llama `crearPanel(mascotaHost, {…})` con los mismos puentes `panel` (id de instancia), `panel.abrir()` normal, y `alMedir` → `invocar("ajustar_panel_alto", { id, ancho: Math.round(panel.elemento.getBoundingClientRect().width), alto: Math.round(panel.elemento.getBoundingClientRect().height) })`. Tras montar, llama `alMedir` una vez (ajusta la ventana del panel a su tamaño real). `alCerrar` no hace nada (Rust destruye la ventana); `alQuitar` igual.
- Revisa `esTauri`: en la ventana del panel también es Tauri.
F) `src/panel.ts`: sin cambios de fondo; comprueba que `abrir()` (sin `oculto`) llama `alMedir` y que `cerrar()` sigue llamando `op.alCerrar()`; no añadas nada para ocultar ventanas (lo hace Rust).
G) `src/estilos.css`
- Nuevas reglas: `.ventana-panel { width: 100%; height: 100%; box-sizing: border-box; padding: 8px; display: flex; }` y `.ventana-panel .panel { position: static; width: 100%; top: auto; right: auto; bottom: auto; left: auto; box-sizing: border-box; }`.
- Las reglas de `[data-panel-lado]`/`[data-panel-vertical]` que anclan el dibujo (`align-items`, `justify-content`) ya no las dispara nadie: déjalas o quítalas, no importa.
Prohibido tocar: `packs/`, `crates/`, `animacion*.ts`, `tools/`, `scripts/`, `panel-ui.ts` (salvo que sea imprescindible para el host; si lo es, dilo).
Terminado cuando: `npm run build` rc=0 · `npm run test:pure` rc=0 · `npm run test -- packs` rc=0 · `grep -rn "alternar_panel" src-tauri/src/main.rs src-tauri/src/comandos.rs src/main.ts` devuelva líneas en los tres · `grep -n "ventana_con_panel\|y_ventana\|ancho_ventana" src-tauri/src/ventana.rs` no muestre llamadas fuera de sus definiciones · `grep -n "panel-" src-tauri/src/ventana.rs src-tauri/capabilities/*.json` devuelva líneas. Informa en 5 líneas: archivos tocados, los tres rc y cómo quedó el cierre/reapertura del panel.

Antes de tocar UI o CSS, lee la dirección visual del proyecto (.joz-plane/contexto/diseno/brief.md) si existe y las skills de diseño que tenga activas el chat.
Encargo de UNA instrucción: cambio con archivo y línea, comando EXACTO de comprobación, y «Terminado cuando» con su cifra.
Cambio mínimo que resuelva el problema: nada de refactorizar de paso.
Arranca en effort bajo: sube solo si falla dos veces, y en tarea nueva, nunca a mitad (cambiar modelo/effort invalida la caché entera).
Techo: a los 12 minutos de exploración sin escribir, para con lo que tengas, limpia los temporales y reporta.
La verificación es con cifras de comandos (medidas, typecheck, exit 0), nunca con capturas ni volcados que engorden la ventana.
