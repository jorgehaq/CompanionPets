---
node: hp
cwd: /opt/fjoz/factory/prod/projects/JZ-WS018-PJ121-CH203-bugsbunny
origen: chat
cadena: 1
---

# 047: node-hp

Reemplazar los sprites del pack `packs/bugs-bunny` por imágenes reales descargadas de internet (uso personal de Jorge; no se publica). Los PNG actuales los dibuja `scripts/generar-sprites.mjs` con elipses y rectángulos, y Jorge dijo que el conejo no parece Bugs Bunny y la zanahoria «parece un pene gigante».

1. Lee `packs/bugs-bunenst/manifest.json` y anota las dimensiones exactas (ancho×alto) de cada PNG del pack, y cuántos frames tiene cada sprite sheet. Lista cerrada de lectura: ese `manifest.json` y los PNG del pack.
2. Busca en internet con curl/descarga directa (o WebSearch) un PNG de Bugs Bunny con fondo transparente, cuerpo entero, y una zanahoria PNG transparente real (naranja con hoja verde, proporción de zanahoria). Guárdalos en /tmp/sprite-orig/.
3. Con Python3 + PIL (comprueba si está; si no, ImageMagick `convert`; como último recurso, un script node con el codificador PNG que ya usa el proyecto) recorta el alfa, escalalos sin deformar sobre lienzo transparente a las dimensiones exactas que espera el manifest actual y escribe `packs/bugs-bunny/*.png` con los mismos nombres y número de frames. Para el párpado cerrado: duplica el frame base y oscurece solo la zona de los ojos (no cambies el resto). La zanahoria debe ser una zanahoria real, no un rectángulo.
4. Verifica: dimensiones de cada PNG = las anotadas antes; `PATH="$HOME/.cargo/bin:$PATH" npm run test -- packs` rc=0; `ls -l packs/bugs-bunny/`.

Prohibido tocar `src/`, `src-tauri/`, `scripts/generar-sprites.mjs`, `packs/shrek-donkey`, `packs-prueba/`. Si no encuentras una imagen válida de Bugs Bunny de cuerpo entero, para y dilo (no dejes un PNG a medias).
Terminado cuando: `npm run test -- packs` rc=0 y las dimensiones coinciden con las del manifest.
Informa en 5 líneas: URL de origen, dimensiones resultantes, checks y qué quedó fuera.
```
(JOZ-PLANE aplicó: tarea «node: hp» · 047-node-hp · en cola)

¿Me confirmas con el `.exe` nuevo si (a) el conejo se arrastra y (b) el clic derecho abre el panel?



**Avance:** 3 de 4 pasos en pc · **Falta:** tu prueba de arrastre y clic derecho con el `.exe` nuevo, los sprites reales (047) y la cifra de Q-02 (PT-11).
