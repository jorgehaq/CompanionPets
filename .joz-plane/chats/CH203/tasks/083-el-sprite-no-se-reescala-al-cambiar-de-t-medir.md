---
node: hp
cwd: .
plan_id: 083-el-sprite-no-se-reescala-al-cambiar-de-t
plan_step: medir
plan_total: 2
modo: validar-y-arreglar-escritorio
modo_nombre: Validar y arreglar una app de escritorio (Windows/Tauri)
timeout: 2700
---

# 083: Reproducir y medir

Lee el sprite no se reescala al cambiar de tamaño (de 10 a 5 cm solo se ve una pata; a 20 cm no crece), el panel sale muy alejado del dibujo, al cambiar de tamaño la mascota se mueve de sitio y el panel también — con un medidor que valide los cuatro casos

Encargo de MEDIR (agente, hp). Lista cerrada de lectura: `src-tauri/src/ventana.rs`, `src-tauri/src/comandos.rs`, `src/main.ts`, `src/instancia.ts`, `tools/medir.ps1`. No edites código de la app en este paso; solo `tools/medir.ps1` y el informe.
Síntomas de Jorge (17-dic, `.exe` de 15:56): (a) el panel sale muy alejado del dibujo; (b) al cambiar el tamaño la mascota se mueve y su panel también; (c) de 10 a 5 cm la ventana se achica pero el dibujo no (solo se ve una pata); (d) de 10 a 20 cm no crece.
1. Con `grep -n` localiza y anota la línea ACTUAL (pueden haberse movido tras la 081): en `ventana.rs`, `ubicacion_panel_ventana` y el cálculo de `y` en sus ramas abajo/arriba; en `aplicar_instancia`, el bloque que reposiciona `panel-{id}` y la llamada que redimensiona la ventana del muñeco; en `main.ts`, `medidasSprite`, `ajustarDibujo`, `montar` y si hay o no `onResized`; dónde se invoca `set_tamano_cm` y qué comando Rust atiende.
2. Escribe `.joz-plane/contexto/investigaciones/002-sprite-no-se-reescala.md` (máx 40 líneas): por síntoma, la línea, el mecanismo en una frase y el comando exacto con que se mide.
3. Amplía `tools/medir.ps1` (UTF-8 con BOM, conserva todos los casos actuales, sintaxis compatible con PowerShell 5.1) con dos `-Que` nuevos:
   - `panel-cerca`: provoca la apertura del panel (clic derecho en el centro del rect del dibujo) y comprueba que la ventana `panel-{id}` queda a ≤ 8 px del borde del dibujo por su lado; si no se puede automatizar, imprime `manual` y el motivo.
   - `tamano-sprite`: cambia el tamaño a 5 y 20 cm (botón/preset del panel o lo que exista) y comprueba que el rect de `mascota-{id}` cambia en proporción al cm (5→medio, 20→doble de 10); lo que no se pueda medir del PNG re-renderizado se marca `manual` con su razón.
Terminado cuando: `grep -n "panel-cerca" tools/medir.ps1` y `grep -n "tamano-sprite" tools/medir.ps1` devuelvan líneas; el informe existe con las líneas exactas; `npm run build` rc=0. Informa en 5 líneas: las líneas halladas de cada bloque, los dos casos añadidos y la salida de los greps.
Encargo de ARREGLAR (agente, hp). Lista cerrada de archivos a editar: `src-tauri/src/ventana.rs`, `src-tauri/src/comandos.rs`, `src/main.ts`, `tools/medir.ps1`, `package.json`. Lee el informe de MEDIR y solo los tramos que necesites con `sed -n 'A,Bp'` (máximo una segunda lectura completa por archivo). Cambio mínimo; nada de refactor de paso.
1) Panel pegado al dibujo — `ventana.rs`, `ubicacion_panel_ventana`: vertical «abajo» → `y = pose_y + alto_dibujo as i32`; vertical «arriba» → `y = pose_y - alto_ventana_panel as i32`. El `x` ya está bien; no toques `elegir_ubicacion_panel`.
2) Panel quieto al cambiar tamaño — `ventana.rs`, `aplicar_instancia`: elimina el bloque que recalcula y aplica el rect de `panel-{id}`; conserva solo el `set_always_on_top` si el panel está abierto. Debe quedar como máximo UNA llamada `aplicar_rect` sobre `panel-{id}` en el archivo, y en función de abrir/medir, no de cambiar tamaño.
3) El sprite se reescala al cambiar el tamaño de la ventana — `src/main.ts`, `montar` (rama Tauri): importa `getCurrentWindow` de `@tauri-apps/api/window` y suscribe una sola vez (flag para no duplicar en remontajes) `getCurrentWindow().onResized(() => { ajustarDibujo(); const m = medidasSprite(actual, pack, null); motor.setTamano(m.ancho, m.alto); })`. En `medidasSprite`, rama Tauri sin `dibujo`: usa `document.documentElement.clientHeight || window.innerHeight`.
4) Conservar el pie al cambiar tamaño — `ventana.rs`, `aplicar_instancia`: si el alto lógico nuevo difiere del actual, `let alto_previo_logico = (ventana.inner_size()?.height as f64 / ventana.scale_factor()?).round() as i32;` y `y_final = pose.y + alto_previo_logico - alto as i32`; si coincide, `y_final = pose.y`. Llama `aplicar_rect(&ventana, pose.x, y_final, ancho, alto)`. No persistas ese y en config.
5) `tools/medir.ps1`: completa lo que MEDIR dejó en `manual` si es medible con rects/`runtime.json`; si el script no arranca en PS 5.1, arréglalo. NO montes WebdriverIO ni `tauri-driver` ahora; anota 3 líneas al final del informe de ARREGLAR: el camino oficial E2E de Tauri es WebdriverIO + `@wdio/tauri-service` (Windows con `tauri-driver`).
Terminado cuando: `npm run build` rc=0 · `npm run test:pure` rc=0 · `npm run test -- packs` rc=0 · `grep -n "pose_y + alto_dibujo" src-tauri/src/ventana.rs` devuelva línea · `grep -n "onResized" src/main.ts` devuelva línea · `grep -c "win_panel" src-tauri/src/ventana.rs` devuelva el número y en su informe se vea que en `aplicar_instancia` ya no hay `aplicar_rect` del panel. Informa en 5 líneas: archivos tocados, los tres rc, y la línea donde quedó cada cambio. y el medidor del proyecto (.joz-plane/config.json → vista, `tools/medir.ps1` o equivalente). Si falta un caso que reproduzca cada síntoma reportado, amplía el medidor antes de tocar código. Corre el medidor y escribe un informe corto con cada caso, su cifra y su comando. Terminado cuando: el informe lista cada caso con la cifra actual y el comando exacto que lo mide.
