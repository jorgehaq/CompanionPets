---
node: hp
cwd: /opt/fjoz/factory/prod/projects/JZ-WS018-PJ121-CH203-bugsbunny
timeout: 1200
origen: chat
cadena: 1
---

# 056: node-hp

Arreglo de «el ratón no llega». Lista cerrada de archivos: `src-tauri/src/ventana.rs` (solo este).

Cambio: en `src-tauri/src/ventana.rs`, TODAS las llamadas a `set_ignore_cursor_events(...)` deben pasar a `false` (las localizas con `grep -n "set_ignore_cursor_events" src-tauri/src/ventana.rs`; habrá en `crear_ventana`, `aplicar_instancia`/`redimensionar_para_panel` con `!abierto`, y `aplicar_hit_test` con el resultado de la máscara). Cambia solo el argumento, ni la estructura ni el nombre de las funciones.

No toques nada más (ni `src/`, ni `comandos.rs`, ni `main.rs`).

Terminado cuando:
- `grep -n "set_ignore_cursor_events" src-tauri/src/ventana.rs | grep -v "set_ignore_cursor_events(false)"` → 0 líneas.
- `npm run build` rc=0.

Informa en 4 líneas: cuántas llamadas cambiaste, salida del grep, y el rc de `npm run build`.
