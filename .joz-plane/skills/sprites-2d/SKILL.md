---
name: sprites-2d
description: Validar y crear un pack de personaje (packs/<slug>/manifest.json + sprites PNG con alfa). Léela antes de tocar packs, manifest.json, sprites o animación.
---

# Sprites 2D y packs

Un personaje es **contenido**: una carpeta con `manifest.json` + PNG. Añadir personaje = copiar carpeta, sin
recompilar. Contrato campo a campo y códigos `PK-01`…`PK-10`: ficha 005 y §11 del SDD.

## Forma del pack

```
packs/<slug>/
├── manifest.json
└── sprites/
    ├── base.png
    ├── parpadeo.png
    └── zanahoria.png
```

- `format_version: 1` obligatorio; `id` con `^[a-z0-9][a-z0-9-]{1,40}$` (el `id` manda, no el nombre de carpeta).
- `tamano_nativo_px: { alto, base }` enteros > 0; `pivote: { x, y }` en fracción 0–1 (ausente → `{0.5, 1.0}`).
- `acciones[]` (1–20, exactamente una `es_base: true`): `id`, `tipo`, `sprite`, `frames` ≥ 1,
  `duracion_frame_ms` (0 solo si `frames: 1`), y si `tipo: "puntual"` → `cada_min_s`, `cada_max_s`, `veces`.
- `personalidad`: `pose_base` (id de una acción del pack) y `respiracion { activa, amplitud_px 0–4, periodo_s 2–10 }`.
- **El pack no guarda posición ni tamaño**: eso es del usuario en `config.json`. Rutas de sprite relativas a la
  carpeta del pack; nada de scripts, ejecutables, `.url` ni rutas absolutas (`PK-04`).

## Sprites PNG

- PNG con canal alfa, fondo transparente real (alfa 0), sin `.gif`, vídeo ni SVG.
- Sprite sheet: `frames` poses en **una sola fila**; `ancho = ancho_pose × frames`.
- Alto igual en todas las poses y en todos los sprites del pack (mismo pivote, R-09): si cambia, la mascota «salta».
- Se muestra una pose a la vez (recorte); la animación va con CSS `steps()` o temporizadores declarados,
  **nunca** `requestAnimationFrame` continuo (RF-025). La respiración es CSS (±píxeles), no bucle.

## Cifras de D17 (pack de fábrica `bugs-bunny`, firmes)

| Acción | `tipo` | Frames | Duración | Cada cuánto |
|---|---|---|---|---|
| `base` | `loop` (`es_base`) | 1 | — | siempre; brazos cruzados |
| `parpadeo` | `puntual` | 2 | 120 ms | 3–7 s (`cada_min_s: 3`, `cada_max_s: 7`) |
| `zanahoria` | `puntual` | 8 | 200 ms/frame (1,6 s) | 20–60 s, masticación 1–2 s |

Respiración: `amplitud_px: 2`, `periodo_s: 4`. El `ritmo` de la instancia (`lento`/`normal`/`rapido`) escala
**solo** los intervalos de esa instancia, no la duración por frame.

## Descarte y validación

- Sin `manifest.json` → `PK-01`; JSON inválido o con scripts → `PK-04`; falta campo obligatorio o `id` inválido →
  `PK-05`; sprite inexistente o fuera de la carpeta → `PK-07`; frames/duración incoherentes → `PK-08`; base o
  rangos incoherentes → `PK-09`. Un pack descartado **no** impide arrancar.
- `PK-10` (tipo desconocido) descarta solo la acción; el pack sigue y se avisa.
- Dos rutas: `packs\` junto al `.exe` (fábrica) y `%APPDATA%\CompanionPets\packs\` (usuario); gana usuario.
- Validar sprites antes de animar: `powershell -File .\tools\medir.ps1 -Que sprites -Pack packs\bugs-bunny`.
- Leer la ficha 005 (contrato, códigos y los packs de prueba Bugs y burro) y la ficha 002 (motor de acciones).
