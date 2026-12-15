---
name: tauri-escritorio
description: Cascarón Tauri en Windows 11 — ventana transparente por instancia, always-on-top, click-through, arrastre y comandos Rust de disco. Léela antes de tocar ventana, tauri.conf.json o los comandos Rust.
---

# Cascarón Tauri (Windows 11)

Tauri 2 + Rust (toolchain `msvc`). El cascarón es la única fuente de verdad de geometría y estado (§9.4 del SDD).
Detalle y criterios completos: ficha 001 y ficha 004.

## Ventana de cada instancia (ficha 001)

- Una `WebviewWindow` por instancia (D19) con `transparent: true`, `decorations: false`, `shadow: false`,
  `alwaysOnTop` según `siempre_encima`, `skipTaskbar: true`; `html`/`body` con `background: transparent`.
- Rect = sprite escalado por `tamano_cm` / `proporcion_alto`; ancho = alto × (`base`/`alto` del manifest).
  Alto máximo: 70 % del alto útil de la pantalla (Q-09: 1080 px → 20 cm; 768 px → ~14 cm).
- Posición `x`/`y` en el monitor `monitor` (D30). Monitor ausente: recolocar en el primario **sin sobrescribir**
  la posición original.
- Hit-test: máscara alfa del PNG base en Rust; `set_ignore_cursor_events(true)` fuera de la silueta con
  tolerancia **+4 px** (Q-07). El cuerpo, el ⋮ y el panel abierto son interactivos (RF-014).
- Clic vs. arrastre: `mousedown` → si al soltar hay ≤ 4 px y ≤ 250 ms es clic (abre el ⋮); si no, arrastre con
  `startDragging()` nativo (1:1, sin salto ni cambio de tamaño). Al soltar, `set_posicion` persiste agrupado.
- Arrastrar trae la ventana al frente de las demás; el orden **no** se persiste (D32).
- Instancia única: un segundo lanzamiento no crea ventana, trae las existentes al frente sin robar el foco.
- R-01: la transparencia puede verse negra o con borde fantasma según driver; detectarlo el primer día y aplicar
  el plan B (recorte por región) antes de seguir.

## Comandos Rust e IPC

- Comandos de §9.4 (`get_estado`, `crear_instancia`, `set_tamano_cm`, `set_ritmo`, `set_opacidad`,
  `set_siempre_encima`, `set_posicion`, `set_arranque`, `abrir_panel`, `cerrar_panel`, `salir`…).
- `tauri.conf.json`: nombre `CompanionPets`, ventana sin decoración, sin firma; bundle con `packs\` junto al `.exe`.
- El frontend manda la intención y pinta el valor que devuelve el cascarón; nunca escribe JSON ni decide rangos.

## Cuándo leer cada ficha

- **Ficha 001** (`contexto/sdd/features/001-ventana-transparente-y-arrastre.md`): antes de tocar ventanas,
  transparencia, hit-test, arrastre, multi-monitor o z-order.
- **Ficha 004** (`contexto/sdd/features/004-empaquetado-y-arranque.md`): antes de tocar el nombre del binario,
  `tauri.conf.json`, bandeja, arranque con Windows o el empaquetado de packs.
- Ficha 003 para el `config.json` y los paneles; ficha 005 para el catálogo de packs.
- Riesgos R-01, R-02, R-05 y R-08 están en §15 del SDD y mandan sobre cualquier atajo.
