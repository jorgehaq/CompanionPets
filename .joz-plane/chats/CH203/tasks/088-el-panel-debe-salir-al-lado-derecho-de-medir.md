---
node: hp
cwd: .
plan_id: 088-el-panel-debe-salir-al-lado-derecho-de
plan_step: medir
plan_total: 2
modo: validar-y-arreglar-escritorio
modo_nombre: Validar y arreglar una app de escritorio (Windows/Tauri)
timeout: 2700
---

# 088: Reproducir y medir

Lee el panel ⋮ debe salir al lado derecho de la mascota (o al izquierdo si no hay espacio a la derecha), centrado en altura con el dibujo y nunca en una esquina; y explicar/corregir el tamaño entre monitor vertical y horizontal

Encargo de MEDIR (agente, hp). Lista cerrada de lectura/edición: `src-tauri/src/ventana.rs`, `tools/medir.ps1`, `.joz-plane/contexto/diseno/brief.md`. No edites código de la app en este paso.
1. Con `grep -n` en `ventana.rs`, anota el número de línea actual de: `elegir_ubicacion_panel`, `ubicacion_panel_ventana` (o `colocar_panel`), `decidir_ubicacion_panel`, `ajustar_alto_panel`, `abrir_panel`/`alternar_panel`. Con `sed -n 'A,Bp'` lee solo esos tramos.
2. Escribe `.joz-plane/contexto/investigaciones/003-panel-usabilidad.md` (máx 40 líneas) con: (a) por qué el panel acaba en la esquina superior (qué rama de `elegir_ubicacion_panel` elige `vertical = "arriba"` y qué `y` produce `ubicacion_panel_ventana`, con líneas); (b) sobre qué monitor se calcula la ubicación: ¿`pose.monitor` de la config o el monitor donde está el dibujo ahora? Comprueba si `decidir_ubicacion_panel` y `colocar_panel` usan el monitor viejo tras arrastrar; (c) la regla que se va a aplicar: lado derecho si cabe, si no izquierdo, y centrado en altura con `y = pose_y + (alto_dibujo - alto_ventana_panel)/2` acotado al área de trabajo del monitor.
3. Amplía `tools/medir.ps1` (UTF-8 con BOM, PowerShell 5.1) con dos casos nuevos, y contesta con la salida de sus greps.
   - `panel-lado`: con la app viva y el panel abierto, lee los rects de `mascota-{id}` y `panel-{id}`; aprueba si el panel está a la derecha del dibujo o, si no cabe a la derecha, a la izquierda, con ≤ 8 px de separación; sino `manual` con motivo.
   - `panel-centro`: aprueba si el centro vertical del panel difiere del centro vertical del dibujo en como mucho 24 px (o si está acotado contra el borde del monitor); sino `manual`.
Terminado cuando: `grep -n "panel-lado" tools/medir.ps1` y `grep -n "panel-centro" tools/medir.ps1` devuelvan líneas; el informe existe con las líneas exactas; `npm run build` rc=0. Informa en 5 líneas: las líneas halladas, qué monitor se usa de verdad, y la salida de los greps.
Encargo de ARREGLAR (agente, hp). Lee el informe de MEDIR y solo los tramos necesarios (`sed -n 'A,Bp'`, máximo una segunda lectura completa por archivo). Lista cerrada de archivos a editar: `src-tauri/src/ventana.rs`, `src-tauri/src/comandos.rs`, `tools/medir.ps1`, `.joz-plane/contexto/diseno/brief.md`. NO toques `src/main.ts`, `src/estilos.css` ni `tauri.conf.json`.
1) `ventana.rs`, `elegir_ubicacion_panel`: el lado se decide por hueco como ya está (derecha si `derecha >= PANEL_ANCHO + PANEL_GAP`, si no izquierda, si no el mayor); quita que la altura libre decida todo: el panel debe salir al lado del dibujo, no «arriba» ni «abajo» como posición.
2) `ventana.rs`, `ubicacion_panel_ventana` / `colocar_panel`: `x` igual que hoy (`lado == "izquierda"` → `pose_x - ancho_ventana_panel`, else `pose_x + ancho_dibujo`). `y` = `pose_y + (alto_dibujo - alto_ventana_panel) / 2`, después `clamp` a `[m.y, m.y + m.alto - alto_ventana_panel]` (si el panel es más alto que el monitor, `m.y`). El margen de 8 px sigue en el padding de la ventana del panel. No cambies el tipo `PanelDto` ni el valor `vertical` que consume JS.
3) `ventana.rs`, `decidir_ubicacion_panel`: el monitor para ubicar el panel debe ser el que contiene ahora el centro del dibujo (`pose_x + ancho/2`, `pose_y + alto/2`) buscado en `app.available_monitors()`; si ninguno lo contiene, el de `pose.monitor`; si no, el primario. Igual en `colocar_panel`: si no recibe el monitor, pásaselo desde quien la llama. Y cuando `ajustar_alto_panel` re-mida el panel, recalcula y aplica la nueva `y` centrada con el alto nuevo.
4) `.joz-plane/contexto/diseno/brief.md`: sustituye la línea «se abre a la derecha del personaje (el cascarón crece la ventana para contenerlo, no lo recorta)» por la regla nueva, con su motivo en una línea: «al lado derecho si hay hueco; si no al izquierdo; centrado en altura con el dibujo; nunca en esquina ni encima un lado y debajo otro; acotado al área de trabajo del monitor».
5) `tools/medir.ps1`: completa lo que quedó en `manual` si es medible con rects.
Terminado cuando: `npm run build` rc=0 · `npm run test:pure` rc=0 · `npm run test -- packs` rc=0 · `grep -n "alto_dibujo - alto_ventana_panel" src-tauri/src/ventana.rs` devuelva línea · `grep -n "Ubicación del panel" .joz-plane/contexto/diseno/brief.md` devuelva línea · `grep -c "panel-centro" tools/medir.ps1` devuelva un número > 0. Informa en 5 líneas: archivos tocados, los tres rc, y la línea donde quedó cada cambio. y el medidor del proyecto (.joz-plane/config.json → vista, `tools/medir.ps1` o equivalente). Si falta un caso que reproduzca cada síntoma reportado, amplía el medidor antes de tocar código. Corre el medidor y escribe un informe corto con cada caso, su cifra y su comando. Terminado cuando: el informe lista cada caso con la cifra actual y el comando exacto que lo mide.
