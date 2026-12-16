---
node: hp
cwd: /opt/fjoz/factory/prod/projects/JZ-WS018-PJ121-CH203-bugsbunny
origen: chat
---

# 050: node-hp

Arreglo de ratón (arrastre + hit-test) de CompanionPets. Lista cerrada de archivos que puedes editar: `src-tauri/src/ventana.rs`, `src-tauri/src/comandos.rs`, `src-tauri/src/main.rs`, `src/instancia.ts`, `src/main.ts`. Nada más.

Causa: la ventana nace con `set_ignore_cursor_events(true)` (ventana.rs:188) y solo la sonda de 40 ms (ventana.rs:265-309) la hace interactiva usando `Mascara::es_cuerpo`; si la máscara está vacía o el punto no da opaco, el webview no recibe ni `pointerdown`. Además el arrastre depende de `startDragging` de la API JS.

1) ventana.rs — `Mascara::es_cuerpo` (líneas 96-115): al principio, si `self.ancho == 0 || self.alto == 0`, devolver el rectángulo completo: `x >= 0.0 && y >= 0.0 && x <= ancho_dibujo as f64 && y <= alto_dibujo as f64` (respaldo cuando el PNG no se pudo leer). No cambies el resto del método.

2) Arrastre movido por el cascarón (sin `startDragging`):
   - comandos.rs, `EstadoApp` (líneas 39-58): añade el campo `arrastres: Mutex<HashMap<String, (f64, f64)>>`, inicializado vacío en `nuevo`, y tres métodos:
     - `pub fn iniciar_arrastre_de(&self, id: &str, ox: f64, oy: f64)` (inserta),
     - `pub fn terminar_arrastre(&self, id: &str)` (quita),
     - `pub fn offset_arrastre(&self, id: &str) -> Option<(f64, f64)>`.
   - comandos.rs, `iniciar_arrastre` (líneas 320-325): nueva firma `pub fn iniciar_arrastre(app: AppHandle, state: State<'_, EstadoApp>, id: String) -> Result<(), String>`: obtén la ventana con `app.get_webview_window(&ventana::etiqueta_ventana(&id))`; si `ventana.cursor_position()` y `ventana.outer_position()` dan Ok, guarda `state.iniciar_arrastre_de(&id, cursor.x - pos.x as f64, cursor.y - pos.y as f64)`; luego `ventana::traer_al_frente_ventana(&app, &id)`; `Ok(())`.
   - comandos.rs: comando nuevo `#[tauri::command] pub fn soltar_arrastre(state: State<'_, EstadoApp>, id: String) -> Result<(), String> { state.terminar_arrastre(&id); Ok(()) }`.
   - main.rs: en `tauri::generate_handler![...]` (alrededor de la línea 100, junto a `comandos::iniciar_arrastre`) añade `comandos::soltar_arrastre,`.
   - ventana.rs, sonda (`iniciar_sonda_hit_test`, dentro del `for (etiqueta, ventana) in ventanas`, después de obtener `id`): antes de todo lo demás:
     ```
     if let Some((ox, oy)) = estado.offset_arrastre(&id) {
         if let Ok(cursor) = ventana.cursor_position() {
             let _ = ventana.set_position(PhysicalPosition::new((cursor.x - ox).round() as i32, (cursor.y - oy).round() as i32));
         }
         let _ = ventana.set_ignore_cursor_events(false);
         continue;
     }
     ```
     (`PhysicalPosition` ya está importado en ventana.rs línea 19.)

3) Frontend:
   - `src/instancia.ts`: en `PuenteInstancia` (líneas 16-23) quita `startDragging(): Promise<void>;` y añade `soltarArrastre(): Promise<void>;`; en `puenteDemo` (líneas 120-129) añade `soltarArrastre: async () => {},` y quita `startDragging`; en `iniciarArrastre` interna (líneas 53-64) deja solo `await puente.iniciarArrastre();` (borra la línea de `startDragging`); en `alSoltar` (líneas 80-100), dentro de `if (decision === "arrastre")`, antes de `poseActual()`, añade `await puente.soltarArrastre().catch(() => {});`; en `alCancelar` (líneas 102-105), guarda si había arrastre (`const era = gesto?.arrastrando === true;`) y al final `if (era) void puente.soltarArrastre().catch(() => {});`.
   - `src/main.ts`: en el puente Tauri (líneas 187-204) quita la propiedad `startDragging` y añade `soltarArrastre: async () => void (await invocar("soltar_arrastre", { id: actual.id })),`.

Prohibido: tocar `src-tauri/src/main.rs` fuera de la lista de handlers, `packs/`, `scripts/`, `tools/`, `estilos.css`, `tema.css`. Sin `cargo` en hp: el Rust se compila en la tarea de pc; mantén los tipos tal cual (`f64`, `PhysicalPosition`, `State`).

Terminado cuando: `npm run build` rc=0, `npm run test:pure` rc=0, y `grep -n "soltar_arrastre\|offset_arrastre" src-tauri/src/main.rs src-tauri/src/comandos.rs src-tauri/src/ventana.rs src/main.ts src/instancia.ts` devuelve líneas en los cinco archivos.
Informa en 5 líneas: archivos tocados, salida de los dos checks, y cualquier línea que no pudiste aplicar.
