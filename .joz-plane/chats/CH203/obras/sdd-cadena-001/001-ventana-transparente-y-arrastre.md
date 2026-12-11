# Feature 001 — Ventana transparente y arrastre

> Estado: **redactada** (paso 004). Se aprueba junto con el SDD antes de implementar.
> Requisitos: RF-005, RF-006, RF-007 (entrada), RF-012, RF-014, RF-016, RF-019, RF-022 · acciones A5, A6, A9, A10, A11, A13 · límite L8 · decisiones D10, D20, D21, D22.
> SDD: §7 (`posicion`), §8.1, §9 (ventana), §11 (PT-01, PT-02, PT-03, PT-16).
> Entorno de prueba: nodo **pc**, Windows 11 x64.

## Objetivo

Dejar la mascota *pintada* en el escritorio: una ventana del tamaño del conejo, con fondo
transparente, sin marco, sin barra de título y sin sombra del sistema, que se puede arrastrar con el
ratón a cualquier parte y que al reiniciar aparece donde Jorge la dejó. La ventana no roba el foco al
arrancar y, si el personaje quedó fuera de la vista, sigue habiendo una forma de recuperarlo abriendo
el panel **⋮**.

## Actores

| Actor | Qué hace | Qué espera |
|---|---|---|
| **Jorge (usuario único)** | Arrastra al conejo, lo deja donde quiere, apaga «siempre encima» si estorba, lo recupera si se perdió | Se mueve pegado al cursor, sin saltos, y vuelve al mismo sitio |
| **Windows 11** | Compone la transparencia, ordena el Z-order, informa de monitores y DPI | Una ventana normal con opciones de ventana; no un truco |
| **Cascarón Tauri** (módulo `ventana`) | Crea y mueve la ventana, aplica `alwaysOnTop`, valida la posición guardada, centra | Que la configuración de ventana de Tauri alcance sin parches |
| **Bandeja del sistema** | Respaldo de acceso al panel cuando el personaje no está en pantalla | Que el panel sea alcanzable sin buscar el ⋮ |

## Flujo principal

**A. Arranque y colocación**

1. La app arranca y crea la ventana: `transparent: true`, `decorations: false`, `alwaysOnTop` según
   configuración (por defecto `true`), `shadow: false`, sin barra de título ni menú del sistema.
2. Lee `%APPDATA%\BugsBunnyPet\config.json` (ficha 003). Si no existe, usa valores por defecto.
3. Valida la posición: `recordar_posicion` encendido → usa `posicion.x`, `posicion.y` y comprueba que
   el rectángulo de la ventana cabe dentro de algún monitor conectado. Si no cabe o el monitor ya no
   existe, la recoloca en el centro del monitor principal.
4. Muestra la ventana **sin activarla** (`focused: false`): Jorge conserva el teclado en lo que estaba
   escribiendo.
5. La ventana queda con el tamaño del sprite escalado (ancho proporcional al alto, `tamano` de la
   ficha 003) y el contenido web ocupa el 100 % del área, sin márgenes.

**B. Arrastre**

6. `pointerdown` con botón izquierdo sobre cualquier píxel **opaco** del conejo: se registra el punto
   de origen y el instante. Los píxeles transparentes del PNG no capturan el clic (dejan pasar el
   ratón a la ventana de detrás).
7. El movimiento se delega al gestor de ventanas (`startDragging`), de modo que la ventana sigue al
   cursor 1:1, sin acumular desfase aunque el ratón vaya más rápido que la UI.
8. Al soltar (`pointerup`): se decide clic o arrastre.
   - Desplazamiento **≤ 4 px** y duración **≤ 250 ms** → **clic**: abre el panel ⋮ (ficha 003).
   - Cualquier otra cosa → **arrastre**: se guarda la posición (`x`, `y`, monitor) de forma diferida
     (unos 300 ms tras el último movimiento) y se escribe el JSON con escritura atómica.
9. La ventana no cambia de tamaño ni se deforma durante el arrastre; el sprite no se mueve dentro de
   la ventana.

**C. Siempre encima**

10. Con la opción encendida, el Z-order de la ventana queda por encima de las ventanas normales del
    escritorio. Al apagarla, baja al orden normal. El cambio es inmediato, sin reiniciar.

**D. Recuperación**

11. Si el conejo quedó fuera de la vista (monitor desconectado, resolución cambiada), el icono de la
    bandeja abre el mismo panel. Desde el panel, «Centrar ahora» lo trae al centro del monitor
    principal.

## Casos borde y errores

| # | Caso | Comportamiento esperado |
|---|---|---|
| B-01 | El monitor guardado ya no está conectado | Se recoloca en el principal conservando la proporción de x/y; el JSON se corrige al arrancar |
| B-02 | `x`/`y` fuera de cualquier monitor (JSON editado a mano, resolución menor) | Se sustituye por el centro del monitor principal; no se dibuja fuera de la vista |
| B-03 | DPI distinto entre dos monitores | La ventana mantiene su tamaño en px lógicos; si el conejo se deforma, se marca como «sin verificar» y se abre incidencia (R-05) |
| B-04 | El clic es tan corto que no se mueve, pero el usuario quería arrastrar | No hay umbrales mágicos: ≤ 4 px y ≤ 250 ms es clic. Ajustar umbrales requiere cambio documentado en esta ficha |
| B-05 | Se suelta el botón con el cursor fuera de la pantalla | La ventana se queda en el último punto válido; no se sale del área visible |
| B-06 | Segundo lanzamiento con la app ya abierta | No se crea otra ventana; la instancia existente se trae al frente (RF-019) |
| B-07 | Transparencia negra o borde fantasma (drivers) | Plan B documentado en el SDD (R-01): recorte por región o color clave. No se da por bueno el stack hasta que PT-01 pase en pc |
| B-08 | App a pantalla completa exclusiva (juego, vídeo) | «Siempre encima» puede perder; es límite del SO (L8), no un fallo. Se documenta |
| B-09 | Arrastre con el panel abierto | El panel se mueve con el personaje o se cierra; nunca queda flotando lejos de él |
| B-10 | El personaje queda fuera de pantalla y la bandeja no está disponible | El panel se abre por atajo de teclado de emergencia (`Ctrl+Alt+B`); **propuesta abierta en D21**, no decidida: si Jorge la descarta, esta fila y PT-001-11 se reducen a la bandeja |
| B-11 | Se arrastra durante la animación de zanahoria | El arrastre manda: no hay saltos por el cambio de frame |

## Criterios de aceptación verificables

El medidor es **uno solo para toda la app**: `tools\medir.ps1`, con el parámetro `-Que`. Se crea en la
primera tarea de implementación de esta ficha y lo reutilizan las fichas 002–004; no se crea un
medidor por ficha. Cada `-Que` devuelve una línea de resultado y un código de salida (0 = pasa).
El nombre de app usado es `BugsBunnyPet` (D6, por confirmar).

| ID | Criterio | Comando / acción | Verde cuando |
|---|---|---|---|
| **CA-001-01** | Fondo transparente: se ve el escritorio a través del área vacía | `tools\medir.ps1 -Que pixel -Ventana BugsBunnyPet -Punto 8,8` (captura antes y después de arrancar) | Salida `IGUAL`, diferencia ≤ 3 por canal RGB |
| **CA-001-02** | Sin bordes, sin barra de título, sin sombra | `tools\medir.ps1 -Que ventana -Ventana BugsBunnyPet` | Salida `decorada=false sombra=false`; rect de ventana == rect de contenido (0 px de diferencia) |
| **CA-001-03** | Siempre encima encendido | `tools\medir.ps1 -Que zorder -Ventana BugsBunnyPet -Contra chrome` | Salida `ENCIMA` |
| **CA-001-04** | Siempre encima apagado | Mismo comando con la opción off | Salida `DEBAJO` |
| **CA-001-05** | Arrastre 1:1 con el cursor | `tools\medir.ps1 -Que arrastre -Ventana BugsBunnyPet -Dx 200 -Dy 120` | Δx=200±1, Δy=120±1; sin cambio de tamaño |
| **CA-001-06** | Posición recordada al reabrir | Mover, «Salir», reabrir, `tools\medir.ps1 -Que posicion -Ventana BugsBunnyPet` | Coordenadas == `posicion.x/y` del JSON, diferencia 0 px |
| **CA-001-07** | «Recordar posición» apagado centra la ventana | Apagar la opción, salir, reabrir, `tools\medir.ps1 -Que posicion -Esperada centro` | Diferencia ≤ 2 px respecto del centro del monitor principal (redondeo) |
| **CA-001-08** | Se guarda el monitor | `(Get-Content "$env:APPDATA\BugsBunnyPet\config.json" \| ConvertFrom-Json).posicion.monitor` | Devuelve el id del monitor donde está la ventana (`\\\\.\\DISPLAYn`), no vacío ni `null` |
| **CA-001-09** | Posición inválida se corrige al arrancar | Escribir `posicion.x=99999`, arrancar, `tools\medir.ps1 -Que dentro-pantalla -Ventana BugsBunnyPet` | Salida `SI`; el JSON reescrito ya trae el centro |
| **CA-001-10** | Una sola instancia | Lanzar el `.exe` dos veces; `(Get-Process -Name BugsBunnyPet).Count` | Devuelve `1` |
| **CA-001-11** | El ⋮ abre el panel en < 200 ms | `tools\medir.ps1 -Que latencia-panel -Ventana BugsBunnyPet` | Latencia medida < 200 ms |
| **CA-001-12** | No roba el foco al arrancar (RF-022) | Con Notepad en primer plano, arrancar la app, `tools\medir.ps1 -Que foco` | Proceso con el foco == `notepad`, no la app |
| **CA-001-13** | Los píxeles transparentes dejan pasar el clic | `tools\medir.ps1 -Que clic-fondo -Ventana BugsBunnyPet` (clic en esquina transparente) | El clic llega a la ventana de detrás; la mascota no abre el panel |

Un criterio sin comando corrido queda **sin verificar**; nunca «verde» por lo que diga otro documento.

## Plan de pruebas

Todas en **pc**. «Comando» = se lee la salida; «Manual» = se observa.

| ID | Qué prueba | Tipo | Cómo | Cubre |
|---|---|---|---|---|
| PT-001-01 | Transparencia real (no solo el parámetro) | Comando | `medir.ps1 -Que pixel` con el editor detrás en la zona medida | CA-001-01, PT-01 |
| PT-001-02 | Sin marco ni sombra | Comando + Manual | `medir.ps1 -Que ventana` y mirar las esquinas | CA-001-02 |
| PT-001-03 | Z-order on/off | Comando | `medir.ps1 -Que zorder` con la opción en ambos estados | CA-001-03/04, PT-02 |
| PT-001-04 | Arrastre a las cuatro esquinas | Comando + Manual | `medir.ps1 -Que arrastre` con cuatro desplazamientos | CA-001-05, PT-03 |
| PT-001-05 | Persistencia de posición | Comando | Mover, salir, reabrir, `Get-Content` + `-Que posicion` | CA-001-06, PT-03 |
| PT-001-06 | Centrado con la opción apagada | Comando | `-Que posicion -Esperada centro` | CA-001-07, RF-014 |
| PT-001-07 | Pérdida de monitor | Manual + Comando | Desconectar la segunda pantalla y reabrir; `-Que dentro-pantalla` | CA-001-08, BT-01, R-09 |
| PT-001-08 | Segunda instancia | Comando | Doble lanzamiento + `Get-Process` | CA-001-10, PT-16 |
| PT-001-09 | Clic vs. arrastre | Manual | Clic corto (debe abrir el panel) y arrastre corto de 30 px (no debe abrirlo) | B-04, CA-001-11 |
| PT-001-10 | Transparencia con dos monitores de DPI distinto | Manual | Ver tamaño y nitidez del conejo al pasar de uno a otro | B-03, R-05 |
| PT-001-11 | Recuperación por bandeja y atajo | Manual | Mover fuera de pantalla y recuperar por bandeja; luego por `Ctrl+Alt+B` | B-10, RF-007 |
| PT-001-12 | Pantalla completa exclusiva | Manual | Abrir un vídeo a pantalla completa con «siempre encima» on | B-08, L8 |

## Pendientes que bloquean

- **D6** nombre de app y carpeta de `%APPDATA%`: `BugsBunnyPet` es marcador hasta que Jorge lo fije.
- **D22** umbrales de clic (≤ 4 px, ≤ 250 ms): propuesta; se ajustan al primer uso real.
- **D20** detalle de la bandeja (qué ofrece además de abrir el panel, e icono).
- **D21** atajo de emergencia `Ctrl+Alt+B` (B-10): propuesta, no decidida todavía.
- **D15** comandos exactos de verificación en pc: `tools\medir.ps1` sustituye la lista cuando exista.
