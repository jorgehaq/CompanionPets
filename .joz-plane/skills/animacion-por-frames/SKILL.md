---
name: animacion-por-frames
description: Al escribir o tocar animación de sprites por background-position, steps o Web Animations API.
---

Animación de sprites en fila en el proyecto (fichas 002 y SDD RF-025).

- La pose i vive en `x = -i * ancho_pose`. Con `steps(frames, jump-end)` el valor FINAL es `-frames * ancho_pose`, una pose fuera del sheet. `fill: "forwards"` la deja fija: el fondo se ve vacío y la mascota «desaparece». Usa `fill: "none"` (o termina el rango en `-(frames-1)*ancho`).
- Precarga: un `new Image()` por sprite y `.decode()` al montar (`src/animacion.ts`), para que cambiar `background-image` no muestre un frame vacío.
- Prohibido `requestAnimationFrame` a mano (RF-025).
- Colector de pruebas: `npm run test:pure`. Comprobación: `grep -n "forwards" src/animacion-frames.ts` vacío.
- Dónde: `src/animacion-frames.ts` (`animarFrames`), `src/animacion.ts` (`iniciar`). Lee la ficha `002-animacion-y-sprites.md` antes de tocarlas.
