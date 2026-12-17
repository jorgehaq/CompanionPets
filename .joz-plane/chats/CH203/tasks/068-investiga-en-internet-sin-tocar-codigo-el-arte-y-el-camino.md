---
node: hp
cwd: .
origen: chat
---

# 068: investiga-en-internet-sin-tocar-codigo-el-arte-y-el-camino

Investiga en internet, sin tocar código, el arte y el camino para la animación Rive de Bugs Bunny (sacar la zanahoria del bolsillo, masticar, cruzar los brazos; reparto en la ficha 006). Deja un informe en `.joz-plane/contexto/investigaciones/001-arte-para-rive.md`.

Lectura cerrada: `.joz-plane/contexto/sdd/features/006-animacion-con-rive.md`, `002-animacion-y-sprites.md`, `005-catalogo-de-packs-de-personajes.md`, `packs/bugs-bunny/manifest.json`. Nada más del repo. Para internet usa web y fetch; no bajes imágenes a la carpeta — solo URL y licencia.

Techo: 15 minutos o 20 búsquedas; al llegar, escribe el informe con lo que tengas (no sigas explorando).

El informe tiene estas secciones, cada una con su URL y fecha:
1. ¿Existe algún `.riv` público de Bugs Bunny rigado (con huesos y state machine)? Si no, dilo con las búsquedas hechas.
2. Imágenes candidatas para rig: paquete de piezas o arte vectorial de Bugs con zanahoria; al menos 3 candidatos con URL, forma (PNG vectorial / .fla / etc.) y licencia. Ojo: uso personal de Jorge (no publicación), y sin smoking ni varita.
3. Si Rive importa `.fla` de Adobe Animate u otro formato con partes, y qué hace falta para rigar.
4. Qué hace falta para integrar el runtime de Rive en Tauri + WebView2 en Windows (paquete npm, si es canvas/WASM, versión actual): verifícalo con la web, no de memoria.
5. Veredicto en 3 líneas: camino gratis / arte propio / pagar, y siguiente paso concreto.

Terminado cuando exista `.joz-plane/contexto/investigaciones/001-arte-para-rive.md` con las 5 secciones y al menos 3 candidatos con URL. Informa en 5 líneas: qué encontraste, qué es fuerte conclusión y qué queda dudoso.
