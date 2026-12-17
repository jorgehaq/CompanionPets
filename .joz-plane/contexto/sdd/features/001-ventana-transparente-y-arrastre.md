# Feature 001 — Ventana transparente y arrastre (por instancia)

> Estado: **redactada** (paso 011). Entorno de prueba: nodo **pc**, Windows 11 x64.
> Alcance: una ventana transparente **por instancia**, click-through en las zonas sin dibujo, arrastre y
> posición recordada por instancia y monitor. Decisión de multiventana: D19. Decisión de monitor: D30.
> Requisitos: RF-012, RF-013, RF-014, RF-015, RF-016, RF-019, RF-033, RF-034 (§6.2, §6.3 del SDD).

## Objetivo

Que cada mascota sea una ventana de verdad: un rectángulo del tamaño exacto de su dibujo, sin marco, sin barra
de título y sin sombra, a través de cuyo fondo transparente se vea el escritorio. Que se pueda agarrar y llevar
a cualquier punto de cualquier monitor con el ratón pegado al dibujo, que las esquinas vacías **no se coman los
clics** de lo que hay debajo, que quede siempre encima mientras Jorge trabaja y que, al reabrir la app, cada
mascota aparezca donde estaba y en el monitor donde estaba.

Esta ficha **no** decide qué se dibuja (eso es 002) ni qué se guarda en el JSON (eso es 003): decide cómo se
comporta la ventana que contiene el dibujo.

## Actores

| Actor | Qué hace aquí | Qué espera |
|---|---|---|
| **Jorge** | Arrastra la mascota, la suelta, la tapa y destapa, pulsa en una zona vacía | Que el arrastre sea 1:1, que no robe el foco y que el clic atraviese lo transparente |
| **La instancia** | Ocupa un rect, recuerda su posición y su monitor, mantiene su z-order | Nada: no negocia |
| **El cascarón (Rust, módulo `ventana`)** | Crea la `WebviewWindow`, aplica transparencia/decoración/always-on-top, resuelve el hit-test por alfa y persiste x/y/monitor al soltar | Ser la única fuente de verdad de la geometría |
| **Windows 11 (DWM)** | Compone la transparencia, ordena el z-order, enumera los monitores y su DPI | Que la app no pida imposibles (R-01, R-05) |

## Flujo principal

1. **Arranque.** `main` lee `config.json` (ficha 003) y, por cada instancia, pide a `ventana` crear una
   `WebviewWindow` con `transparent: true`, `decorations: false`, `shadow: false`, `alwaysOnTop` según
   `siempre_encima`, y `skipTaskbar: true`.
2. **Dimensionado.** El rect de la ventana = tamaño del sprite escalado por `tamano_cm`/`proporcion_alto`
   (ficha 003, §8.4 del SDD). Ancho = alto × (`tamano_nativo_px.base` / `tamano_nativo_px.alto`). El alto nunca
   supera el **70 % del alto útil de la pantalla** (Q-09, cerrada el 2026-12-14: en 1080 px da los 20 cm; en
   768 px baja a ~14 cm).
3. **Colocación.** Se posiciona en `x`, `y` del monitor `monitor` (D30). Si el monitor no está conectado, se
   recoloca en el primario **conservando la posición original** en memoria.
4. **Pintado.** El frontend pinta el sprite con fondo transparente y sin márgenes; el `body` y el `html` con
   `background: transparent`.
5. **Hit-test.** El cascarón calcula la máscara alfa del PNG base y hace `set_ignore_cursor_events(true)` en
   las zonas por debajo del umbral de opacidad, con una tolerancia de **+4 px** alrededor de la silueta (Q-07,
   cerrada el 2026-12-14; valor de partida que PT-23 ajusta midiendo en pc).
   El cuerpo del personaje, el ⋮ y el panel abierto quedan interactivos (RF-014).
6. **Distinguir clic de arrastre.** `mousedown` en el cuerpo: si al soltar hay ≤ 4 px de desplazamiento y
   ≤ 250 ms, es **clic** y se abre el panel ⋮ (ficha 003); si se movió más, es **arrastre**.
7. **Arrastre.** `startDragging()` de la ventana (arrastre nativo del SO): el rect sigue al cursor sin salto ni
   desplazamiento relativo, sin cambiar de tamaño.
8. **Soltar.** Al `mouseup`, el cascarón lee el rect y el monitor actuales, llama a `set_posicion` (IPC §9.4)
   y persiste de forma agrupada (≈ 300 ms, ficha 003).
9. **Z-order.** Al empezar el arrastre, la ventana se trae al frente de las demás mascotas; el orden **no** se
   persiste (D32).
10. **Siempre encima.** El interruptor del ⋮ aplica `setAlwaysOnTop` solo a esa ventana (RF-019).
11. **Salida.** `salir` cierra todas las ventanas y el proceso entero; no queda icono ni proceso (RF-032).

## Casos borde y errores

| Caso | Qué tiene que pasar |
|---|---|
| Monitor de la instancia desconectado | La mascota se recoloca en el centro del primario; su `x`/`y`/`monitor` originales **no se sobrescriben**. Al reconectar, vuelve a su sitio (D30, RF-016) |
| Dos monitores con DPI distinto | El rect se calcula con los píxeles lógicos del área de trabajo **de ese** monitor; la escala del SO se aplica una sola vez (§8.4 del SDD) |
| Escala de Windows a 125 % / 150 % | El tamaño en cm no se multiplica dos veces; se mide en pantalla (PT-09) |
| Instancia con x/y fuera de todo monitor | Se recoloca en el centro del monitor primario y se avisa en el panel global |
| Arrastre que termina fuera de la pantalla | Se acepta: Windows recorta; al reabrir, si las coordenadas siguen fuera de rango, se recoloca (tabla §8.1) |
| Ratón sobre una esquina transparente | El clic llega a la ventana de detrás y **no** se abre el panel (RF-014) |
| Ratón sobre el cuerpo con el botón derecho | Menú contextual del SO suprimido en la ventana; no abre el ⋮ |
| App a pantalla completa exclusiva (juego, vídeo) | «Siempre encima» puede perder: es límite del SO, aceptado (R-05). No se intenta forzar |
| Segundo lanzamiento del `.exe` | No se crea otra mascota ni otra ventana: el proceso existente trae sus ventanas al frente **sin robar el foco** (RF-033) |
| Fallo al crear una ventana | Esa instancia no se pinta, las demás siguen; se avisa en el panel global. Nunca se cae el proceso |
| Transparencia negra o con borde fantasma según driver | Es R-01: se detecta con PT-01 desde la primera tarea y se aplica el plan B (recorte por región) |

## Criterios de aceptación verificables

Todas las comprobaciones se corren en **pc**. `tools\medir.ps1` se escribe en la primera tarea de
implementación y es **una sola** herramienta para toda la app (§14 del SDD).

| ID | Criterio | Cómo se comprueba | Verde si |
|---|---|---|---|
| **CA-001-1** | La ventana es transparente y no tiene bordes ni sombra | `powershell -File .\tools\medir.ps1 -Que pixel -Ventana CompanionPets -Punto 8,8` | Imprime `IGUAL` (diferencia ≤ 3 por canal entre lo pintado y el escritorio de debajo) |
| **CA-001-2** | El rect de la ventana coincide con el del dibujo (**con el panel cerrado**) | `powershell -File .\tools\medir.ps1 -Que rect -Instancia <id>` | El ancho impreso = alto × `base/alto` del `manifest.json` (±2 px) y el alto = `proporcion_alto × alto_util` (±2 px). Con el panel abierto la ventana crece y **no** se mide |
| **CA-001-3** | Click-through en las zonas transparentes | `powershell -File .\tools\medir.ps1 -Que clic-fondo` | El clic llega a la ventana de detrás y el panel **no** se abre |
| **CA-001-4** | El cuerpo del personaje sí es interactivo | `powershell -File .\tools\medir.ps1 -Que clic-cuerpo` | Se abre el panel ⋮ de esa instancia; ninguna otra cambia |
| **CA-001-5** | Arrastre 1:1, sin salto ni cambio de tamaño | `powershell -File .\tools\medir.ps1 -Que arrastre -Dx 200 -Dy 120` | Imprime Δx 200±1, Δy 120±1 y «tamaño sin cambios» |
| **CA-001-6** | Clic corto abre el panel; movimiento arrastra | `powershell -File .\tools\medir.ps1 -Que clic-vs-arrastre` | Clic de ≤ 4 px y ≤ 250 ms abre el panel; un desplazamiento de 40 px mueve la ventana y no abre nada |
| **CA-001-7** | La posición se recuerda al reabrir | Mover, «Salir», relanzar y luego `powershell -File .\tools\medir.ps1 -Que posiciones` | Coordenadas iguales al JSON (±0 px) |
| **CA-001-8** | Monitor recordado por instancia | Mover una mascota a un segundo monitor, reiniciar, `powershell -File .\tools\medir.ps1 -Que posiciones` | Cada instancia impresa con su `monitor` y sus `x`/`y` |
| **CA-001-9** | Monitor desconectado no pierde la posición | Con dos pantallas: mover a la segunda, desconectarla, reabrir, `Get-Content "$env:APPDATA\CompanionPets\config.json"` | La instancia aparece en el primario **y** su `monitor`/`x`/`y` en el JSON siguen siendo los originales |
| **CA-001-10** | Siempre encima conmutable y por instancia | `powershell -File .\tools\medir.ps1 -Que zorder -Instancia <id>` con el navegador delante | Con la opción activa la mascota queda encima; al apagarla, detrás; las otras instancias no cambian |
| **CA-001-11** | Arrastrar trae al frente sin persistir el orden | `powershell -File .\tools\medir.ps1 -Que zorder -Solapadas 3` | Tras arrastrar la de atrás queda delante; el JSON no guarda ningún campo de orden |
| **CA-001-12** | Instancia única | Lanzar el `.exe` dos veces y ejecutar `(Get-Process -Name CompanionPets).Count` | Imprime `1` |
| **CA-001-13** | No roba el foco al arrancar | Con el Bloc de notas en primer plano, `powershell -File .\tools\medir.ps1 -Que foco -Ventana "Sin título: Bloc de notas"` | El proceso con el foco sigue siendo el Bloc de notas |
| **CA-001-14** | Salir no deja nada vivo | «Salir» y luego `Get-Process -Name CompanionPets -ErrorAction SilentlyContinue` | No devuelve ninguna línea (código de salida sin procesos) |

## Plan de pruebas

| Prueba | Qué cubre | Tipo | Cómo |
|---|---|---|---|
| **PT-01** | Transparencia sin bordes ni sombra | comando | `tools\medir.ps1 -Que pixel -Ventana CompanionPets -Punto 8,8` → `IGUAL` (CA-001-1) |
| **PT-02** | Click-through en zonas vacías | comando | `tools\medir.ps1 -Que clic-fondo` (CA-001-3) |
| **PT-03** | Arrastre 1:1 | comando | `tools\medir.ps1 -Que arrastre -Dx 200 -Dy 120` (CA-001-5) |
| **PT-04** | Posición y monitor recordados por instancia | comando | Dos mascotas en monitores distintos, reinicio, `tools\medir.ps1 -Que posiciones` (CA-001-7, CA-001-8) |
| **PT-18** | Instancia única | comando | Doble lanzamiento + `(Get-Process -Name CompanionPets).Count` → `1` (CA-001-12) |
| **PT-17** | Salir no deja zombis | comando | `Get-Process -Name CompanionPets` vacío tras «Salir» (CA-001-14) |
| **PT-23** | Umbrales de clic vs. arrastre y tolerancia del hit-test (Q-07) | manual | Abrir el panel con clic corto y arrastrar con clic largo en los cuatro bordes del dibujo; con los valores de partida aprobados el 2026-12-14 (≤ 4 px / ≤ 250 ms = clic; tolerancia +4 px) el umbral que falle se anota y se ajusta en `ventana` |
| **PT-24** | Multi-monitor con DPI distinto (R-08) | manual | Dos pantallas de DPI distinto: arrastrar una mascota de una a otra y anotar si se deforma o salta de sitio. Si no hay dos pantallas disponibles, queda **sin verificar** |

**Regla de cierre de esta ficha:** ningún CA de arriba se escribe como «verde» sin su comando y su salida en
este chat. Lo que solo se mire a ojo va como **manual**; lo que no se pueda correr en pc, **sin verificar**.

- Panel ⋮ (2026-12-16, plan 062): al abrir, la ventana crece según el hueco del monitor (lado derecha/izquierda, vertical abajo/arriba, con `PANEL_ALTO` 522 px); `PanelDto` lleva `lado` y `vertical`; el sprite se mide con el ancho/alto del DIBUJO que devuelve el DTO (no `window.innerHeight`); el CSS ancla con `[data-panel-lado]` y `[data-panel-vertical]`. El scroll queda solo como último recurso en pantallas de menos de 522 px útiles.
