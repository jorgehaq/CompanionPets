# Investigación 001 — Arte y camino para la animación Rive de Bugs Bunny

Fecha: 2026-12-16 (nodo hp). Sin tocar código. Lectura cerrada del repo: ficha 006, ficha 002, ficha 005 y
`packs/bugs-bunny/manifest.json`. Todo lo de abajo sale de búsqueda web el mismo día; cada dato lleva su URL.

Conclusión de una línea: no hay `.riv` público de Bugs Bunny rigado ni arte vectorial con licencia libre para
rigar, así que el camino gratis no existe; el runtime web de Rive sí encaja en Tauri + WebView2 con integración
pequeña y verificable.

## 1. ¿Existe un `.riv` público de Bugs Bunny rigado (con huesos y state machine)?

**No.** Cinco búsquedas (Bing y el buscador de la comunidad de Rive) no devolvieron ni un `.riv` de Bugs Bunny
con huesos y state machine. Lo que sale con «Bugs Bunny rig» son modelos 3D de Sketchfab, DeviantArt,
TurboSquid y Cults3D (`.blend`/`.glb`, no Rive) que no sirven para el contrato `.riv` de la ficha 006.

Búsquedas hechas (todas el 2026-12-16):
- `site:rive.app/community bunny OR rabbit` — 0 resultados de Rive; 10 resultados irrelevantes (bunny.net, Bad Bunny, Psycho Bunny).
- `rive.app/community/files?query=bunny` y `rive.app/community/files?search=bunny` — la página no devuelve resultados ni buscador indexable.
- `rive.app/community/search?q=bunny` — vacío.
- `Bugs Bunny rig free download character file carrot` — modelos 3D: Sketchfab (https://sketchfab.com/3d-models/bugs-bunny-rigged-01a9bab702a14b47a2215db851c89599), DeviantArt (https://www.deviantart.com/tn1608/art/Bugs-Bunny-Rig-Free-Download-976628483), Cults3D (https://cults3d.com/en/3d-model/art/bugs-bunny-with-carrot), TurboSquid, MakerWorld. Ninguno es `.riv` ni vector.
- `"Bugs Bunny" "fla" download OR "source file"` — 0 `.fla` de Bugs; solo Wiki de BFDI y herramientas de FNF (https://gamebanana.com/tools/cats/1604).

Fuerte: haya lo que haya que rigar, se rige desde arte propio o comprado. Además, un `.riv` fan-made no podría
ser libre: el personaje es de Warner Bros. Discovery; quien lo sube solo puede licenciar su dibujo, no el
personaje.

Dudoso: la comunidad de Rive pudo añadir algo después de esta búsqueda; conviene mirar `rive.app/community` a
mano al abrir el editor.

## 2. Imágenes candidatas para rig

Criterio de Jorge: uso personal (no publicación), sin smoking ni varita. Se buscan piezas (cuerpo, brazos,
zanahoria) o arte vectorial editable; un PNG plano **no sirve** para huesos sin recortar piezas a mano.

| # | Candidato | URL | Forma | Licencia declarada | Sirve para rig |
|---|---|---|---|---|---|
| 1 | «Bugs Bunny eps vector» — UIDownload | https://uidownload.com/en/vector-jbrno | EPS (vectorial) | **No comercial** (leído en la página: «License:Non-commercial use») | **Sí, candidato principal.** Vectorial y editable; revisar que no traiga smoking ni varita y separar brazos, orejas y zanahoria |
| 2 | Looney Tunes 100 cliparts bundle — SVGPopStore | https://svgpopstore.com/products/looney-tunes-100-cliparts-bundle-bugs-bunny-svg-cut-files-for-cricut-silhouette-png-dxf-instant-download | SVG, PNG, DXF, PDF, EPS (de pago) | No mostrada en el snippet | **Sí, revisar.** Paquete de piezas; confirmar que incluye a Bugs con zanahoria y sin accesorios |
| 3 | Bugs Bunny SVG — Vecteezy | https://www.vecteezy.com/free-svg/bugs-bunny | SVG | «royalty-free» genérico; no consta que permita uso personal sin atribución | **Dudoso.** Leer la licencia por pieza antes de bajar |
| 4 | Bugs Bunny SVG/Clipart — Etsy | https://etsy.com/listing/1752013036/bugs-bunny-svg-bugs-bunny-clipart | SVG/PNG (descarga inmediata) | No mostrada | **Dudoso.** De pago; licencia por confirmar |
| 5 | Bugs Bunny Rigged — Sketchfab (3D) | https://sketchfab.com/3d-models/bugs-bunny-rigged-01a9bab702a14b47a2215db851c89599 | 3D (.glb/.blend) | — | **No.** Descartado: 3D, no vector |
| 6 | Bugs Bunny with Carrot — MakerWorld (3D print) | https://makerworld.com/en/models/1129864-bugs-bunny-with-carrot | 3D STL | — | **No.** Descartado: impresión 3D |

- Formato: EPS/SVG se importa a Rive como SVG (https://rive.app/docs/editor/assets/svg).
- Hasta donde se buscó, ni Vecteezy ni Etsy aclaran en el snippet una licencia compatible; hay que abrir cada
  página y leer los términos.
- Uso personal de Jorge (no publicación) es la salida más limpia: la app no se redistribuye con el arte.
- **Plan B limpio:** dibujar las piezas propias (cuerpo, brazos, zanahoria, orejas, rostro) en Rive o Inkscape
  a partir de la pose de fábrica; así llegan ya separadas y el rig avanza directo.

**Aviso de licencia:** aunque sea uso personal, la app se queda en el pc de Jorge. Si algún día se publica, el
arte de Bugs es de Warner Bros. y habría que sustituir el pack.

## 3. ¿Rive importa `.fla` de Adobe Animate u otro formato con partes? Qué hace falta para rigar

**Sí, importa `.fla` de Adobe Animate.** Página oficial: https://rive.app/docs/editor/assets/flash (consultada
2026-12-16).

- Acepta `.fla` de Animate CC o posterior y carpetas XFL comprimidas en `.zip`. Arrastras el archivo a la ventana
  de archivos; Rive crea un `.riv` con el mismo nombre y **no conserva el `.fla` original**.
- **Lo que pasa a Rive:** los símbolos de biblioteca (cada uno se vuelve un artboard, colocado como *Component*),
  las líneas de tiempo, tweens clásicos/de movimiento/de forma, animación frame a frame, guías de movimiento
  (→ *Follow Path constraints*), parentesco de capas (→ grupos anidados), máscaras (→ clipping), **huesos y poses
  de Animate (→ Bones)**, bitmaps, sonidos y texto.
- **Lo que no pasa:** solo la primera escena; efectos de color avanzados, filtros y modos de fusión se quitan;
  el ActionScript fuera de `stop()`, `gotoAndPlay()`, `gotoAndStop()` se elimina; imágenes que no decodifican se
  omiten. Las etiquetas de frame se vuelven estados de la state machine.
- El resultado es «un punto de partida»: verificar fuentes, borrar artboards sobrantes y **renombrar estados y
  timelines** antes de usarlo.

**Qué hace falta para rigar** (aunque el arte no venga de Animate):
1. Traer el arte **en piezas separables** (cuerpo, brazos, cabeza, orejas, zanahoria, ojos): SVG/EPS
   vectorial, o un `.fla` con capas y huesos.
2. Si el arte venía plano, separar las piezas en el editor: en Rive se construyen huesos nativos (*Bones*) y
   *Mesh/Weight* para deformar.
3. Crear los **artboards** y las **timelines** de cada gesto: base, sacar zanahoria, masticar, cruzar brazos,
  mirar.
4. Crear la **state machine** con sus entradas y transiciones, y exportar el `.riv` con su `state_machine`
  (ficha 006: `rive: { archivo, state_machine }`).
5. Documentación de runtime: https://rive.app/docs/runtimes/web/web-js.md y
   https://rive.app/docs/runtimes/web/state-machines.md.

Fuerte: el `.fla` es un puente, no requisito: si Jorge consigue arte de Bugs con capas y huesos, la importación
lo come; si no, el rig se hace en Rive desde SVG/EPS y toma más trabajo pero cubre el camino completo.

## 4. Qué hace falta para integrar el runtime de Rive en Tauri + WebView2 en Windows

Verificado contra npm y la documentación web de Rive el 2026-12-16 (no de memoria):

- **Paquete npm:** el recomendado hoy es **`@rive-app/webgl2`**, versión **2.60.0** (https://registry.npmjs.org/@rive-app/webgl2/latest).
  Existen también `@rive-app/canvas` (2.60.0, https://registry.npmjs.org/@rive-app/canvas/latest) y
  `@rive-app/canvas-lite`; comparten la misma API, así que cambiar de uno a otro es cambiar el `npm install` y
  el import (https://rive.app/docs/runtimes/web/web-js.md). WebView2 en Windows 11 es Chromium con WebGL2.
- **Es JS + WASM, con renderer propio:** la librería es un runtime «JavaScript/WASM»; el bucle de dibujo lo lleva
  el runtime, no hay `requestAnimationFrame` propio (casa con RF-025, ficha 006).
- **WASM:** por defecto se descarga de `https://unpkg.com/@rive-app/.../rive.wasm`; en la app sin red hay que
  **autohostearlo** (https://rive.app/docs/runtimes/web/preloading-wasm.md): dejar `rive.wasm` en el bundle con la
  versión exacta del paquete (`rive-<versión>.wasm`), servirlo como `application/wasm` y llamar
  `RuntimeLoader.setWasmUrl(...)` con la misma URL del `<link rel="preload">`.
- **Cargar el `.riv`:** con `src` (URL) o `buffer: ArrayBuffer` (recomendable para reusar el mismo archivo entre
  instancias), `stateMachine: "principal"` por nombre, `autoplay` y `autoBind`.
- **State machine e inputs:** la documentación web describe la state machine «indirectly controlled through
  transitions conditioned on Data Binding properties» y los datos de control están en
  https://rive.app/docs/editor/data-binding/overview.md. **Las entradas trigger/booleano/número de RF-035 se
  manejan por Data Binding (view model properties), no por un método `setInput` clásico en esta versión:** la doc
  empuja a las propiedades del *ViewModel* vinculadas a la máquina. Confirmar la API exacta de la versión 2.60.0
  contra el paquete en el momento de implementar.
- **Tamaño del WASM (doc oficial, https://rive.app/docs/runtimes/runtime-sizes.md):** `canvas-lite` 707 KB sin comprimir
  (222 KB brotli), `canvas` 1 728 KB (567 KB), `webgl2` 2 179 KB (648 KB). Para la app de escritorio importa el
  peso empaquetado: `canvas-lite` es la opción más liviana.
- **En Tauri 2 + WebView2 (Windows 11):** WebView2 ya es Chromium, así que el runtime web corre sin Rust extra. A
  cuidar al implementar: la CSP de `tauri.conf.json` debe permitir `wasm-unsafe-eval` y servir el `.wasm` desde el
  propio origen; el `.riv` viaja junto al `.exe` en `packs\` como los sprites y se lee con `buffer`; el runtime se
  para al quitar la instancia (CA-006-7).

Fuerte: la integración técnica no es un obstáculo (un paquete npm, un `.wasm` local, un `.riv` en la carpeta del
pack). Dudoso: la API fina de inputs en 2.60.0 y la CSP de Tauri se verifican en pc; no se dan por verdes desde hp.

## 5. Veredicto en 3 líneas

- **Camino gratis no existe:** ningún `.riv` público de Bugs con huesos ni arte vectorial con licencia libre; el
  personaje es de Warner Bros.
- **Hay dos caminos reales:** *(a)* bajar o comprar un EPS/SVG de uso personal y rigarlo en Rive a mano (horas
  de editor, sin publicar); *(b)* conseguir un `.fla` con capas/huesos y que el importador de Rive lo convierta en
  artboards + bones + timeline (más rápido, depende de que ese `.fla` exista).
- **Siguiente paso concreto (para Jorge):** abrir `https://uidownload.com/en/vector-jbrno` y
  `https://svgpopstore.com/products/looney-tunes-100-cliparts-bundle-bugs-bunny-svg-cut-files-for-cricut-silhouette-png-dxf-instant-download`,
  confirmar licencia de uso personal y que el arte venga sin smoking ni varita; con el elegido, separar piezas (o
  el `.fla` si aparece) y montar el primer `.riv` en el editor de Rive. En paralelo, en un proyecto de prueba:
  `npm install @rive-app/webgl2@2.60.0` o `@rive-app/canvas-lite`, autohostear `rive.wasm` y medir CSP y tamaño
  en pc.

---

Sources:
- https://rive.app/docs/editor/assets/flash — importación de `.fla`/XFL de Adobe Animate
- https://rive.app/docs/editor/assets/svg — importación SVG
- https://rive.app/docs/editor/data-binding/overview.md — control de la state machine por data binding
- https://rive.app/docs/runtimes/web/web-js.md — paquetes web y carga del `.riv`
- https://rive.app/docs/runtimes/web/preloading-wasm.md — autohosting del `.wasm`
- https://rive.app/docs/runtimes/web/state-machines.md — state machines en web
- https://rive.app/docs/runtimes/runtime-sizes.md — tamaños del WASM
- https://registry.npmjs.org/@rive-app/webgl2/latest y https://registry.npmjs.org/@rive-app/canvas/latest — versión 2.60.0
- https://uidownload.com/en/vector-jbrno — EPS no comercial
- https://svgpopstore.com/products/looney-tunes-100-cliparts-bundle-bugs-bunny-svg-cut-files-for-cricut-silhouette-png-dxf-instant-download — paquete SVG/PNG/EPS
- https://www.bing.com/search?q=... — búsquedas de candidatos, `.riv` y `.fla`
