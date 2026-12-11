# Feature 002 — Animación y sprites

> Estado: **redactada** (paso 004). Se aprueba junto con el SDD antes de implementar.
> Requisitos: RF-001, RF-002, RF-003, RF-004 · acciones A1, A2, A3, A4 · decisiones D2, D4, D5, D17.
> SDD: §9 (animación), §11 (PT-04, PT-05, PT-06), R-08.
> Entorno de prueba: nodo **pc**, Windows 11 x64.

## Objetivo

Que el personaje **sea** Bugs Bunny y no un GIF: pose base quieta con los brazos cruzados y cara de
aburrimiento, una respiración de pocos píxeles que se nota sin moverse del sitio, un parpadeo seco cada
3–7 s y, cada 20–60 s, una zanahoria que aparece sin aviso, se come en 1–2 s y desaparece. Todo con un
sprite sheet PNG con fondo transparente, timers aleatorios y un único control de ritmo (lento · normal ·
rápido) que escala los dos eventos a la vez.

## Actores

| Actor | Qué hace | Qué espera |
|---|---|---|
| **Jorge (usuario único)** | Mira al conejo de reojo; cambia el ritmo si le parece nervioso o muerto | Que el personaje respire sin distraer y que la zanahoria sorprenda |
| **La mascota** | Posa, respira, parpadea, come zanahoria, vuelve a la pose base | Nada: no reacciona al escritorio, ni al ratón, ni a la hora |
| **Módulo `animacion`** (web) | Programa los timers aleatorios, elige frames, controla el estado | Temporizadores estables, sin acumular intervalos ni fugas |
| **Sprite sheet** (recurso) | Aporta las poses en una rejilla fija | Coherencia de anclaje entre poses (R-08) |

## Flujo principal

1. Al cargar la ventana, el módulo `animacion` pide la configuración vigente (`ritmo`, `tamano`) y
   entra en **pose base**: cuerpo entero, brazos cruzados, cara de aburrimiento, mirando al frente.
2. Arranca el ciclo de **respiración**: un balanceo de ±1–2 px vertical en bucle continuo (CSS
   `transform`), con periodo según el ritmo. No cambia la posición de la ventana ni el tamaño del
   sprite.
3. Programa el **primer parpadeo** con un retardo aleatorio uniforme dentro del rango del ritmo.
   Al dispararse: muestra la pose de ojos cerrados ~120 ms (D17) y vuelve a la base.
4. Al terminar cada parpadeo programa el siguiente con un nuevo aleatorio. El proceso no se acumula:
   un solo timer activo a la vez por evento.
5. Programa el **primer evento de zanahoria** con un aleatorio dentro del rango del ritmo. Al
   dispararse, reproduce la secuencia de frames de la zanahoria (sacar · morder · masticar · tragar)
   durante 1–2 s, y vuelve a la pose base.
6. El cambio de frames se hace con CSS `steps()` sobre el sprite sheet: **no** hay un bucle de
   JavaScript a 60 fps (RNF-RAM). JavaScript solo decide *cuándo* empieza cada animación.
7. Al cambiar el ritmo en el panel, los dos timers se reprograman con los rangos nuevos, sin reiniciar
   la app ni recargar la ventana. El cambio se ve en el siguiente evento.
8. Al reescalar el tamaño, el sprite se reescala con `image-rendering` adecuado: mismas proporciones,
   sin deformación.
9. Si la ventana pierde visibilidad (minimizada, bloqueada por una app a pantalla completa), los timers
   se pausan y se reanudan al volver: no se acumulan eventos atrasados en ráfaga.

## Rangos por ritmo

Rangos fijos por defecto (D4/D5). El control único mueve **ambos** eventos; no hay dos controles.

| Ritmo | Parpadeo (intervalo) | Zanahoria (intervalo) | Periodo de respiración |
|---|---|---|---|
| **Lento** | 4,5 – 10,5 s | 30 – 90 s | 14 s |
| **Normal** | 3 – 7 s | 20 – 60 s | 10 s |
| **Rápido** | 1,8 – 4,2 s | 12 – 36 s | 6 s |

Duraciones fijas: ojos cerrados ~120 ms (D17) · zanahoria completa 1–2 s.

## Sprite sheet (requisito del recurso)

- **Un solo PNG**, fondo transparente (canal alfa real, no color clave), rejilla regular de celdas del
  mismo tamaño.
- Poses mínimas: `base` (1), `parpadeo` (2: ojos cerrados y semi), `zanahoria` (4–6 frames),
  `respiracion` (misma imagen con offset, o 2 frames).
- **Anclaje fijo:** el centro de masa del personaje cae en el mismo punto de la celda en todas las
  poses; si no, el conejo «salta» al parpadear (R-08).
- Mismas dimensiones de personaje en todas las celdas; sin recortes en los bordes de la celda.
- Generado **de una vez, un solo set**; no se mezclan sets de sesiones distintas.

## Casos borde y errores

| # | Caso | Comportamiento esperado |
|---|---|---|
| B-01 | El sprite sheet no existe, está corrupto o una celda está vacía | La app arranca mostrando la pose base; se registra el error una vez en el log de desarrollo. La app no se cierra ni queda en blanco |
| B-02 | Las celdas tienen anclajes distintos (salto visible) | Se rechaza el set antes de animar; el medidor `-Que sprites` lo detecta y marca el recurso como inválido |
| B-03 | Ritmo cambiado a mitad de un evento | El evento en curso termina; los siguientes usan los rangos nuevos. No hay dos animaciones a la vez |
| B-04 | El equipo se suspende y vuelve horas después | Los timers se reprograman con un retardo nuevo; no se disparan 20 parpadeos en ráfaga al despertar |
| B-05 | Dos eventos coinciden (parpadeo mientras come la zanahoria) | La zanahoria tiene prioridad; el parpadeo se reprograma. Nunca se superponen dos secuencias |
| B-06 | El sistema tiene «reducir animaciones» activado en Accesibilidad | La respiración se desactiva; el parpadeo y la zanahoria se mantienen (son contenido, no decoración). Se documenta |
| B-07 | Frame rate bajo (equipo cargado) | El reloj es de timers, no de frames: los intervalos se mantienen aunque se pierdan frames |
| B-08 | Tamaño al máximo (320 px) | El sprite escala sin pixelarse en los valores válidos (rango en D8, ficha 003) |

## Criterios de aceptación verificables

**Instrumentación (condición de todos los criterios de tiempos).** En compilación de **desarrollo** la
app escribe un archivo de eventos `%TEMP%\bugsbunny-anim.log`, una línea por transición:
`2026-12-10T15:04:05.123;parpadeo;inicio` / `…;parpadeo;fin` / `…;zanahoria;inicio` / `…;zanahoria;fin`.
En la compilación de **release** ese archivo no se escribe (se verifica leyendo el fuente: la escritura
está detrás de una comprobación de modo dev, y en release el archivo no aparece tras 5 min de uso).
Los criterios de conteo se calculan sobre ese log con `tools\medir.ps1 -Que anim`. El medidor es el
mismo de la ficha 001: uno solo para toda la app.

| ID | Criterio | Comando / acción | Verde cuando |
|---|---|---|---|
| **CA-002-01** | Pose base con brazos cruzados, cuerpo entero, sin recortes | `tools\medir.ps1 -Que sprites -Ruta src\recursos\bugs.png` | Salida `celdas=OK anclaje=OK bordes=OK`; revisión visual de la pose base |
| **CA-002-02** | Respiración perceptible sin desplazar al personaje | `tools\medir.ps1 -Que respiracion -Segundos 20` | Diferencia de píxeles confinada a una franja vertical ≤ 2 px; posición de ventana sin cambios (Δx=Δy=0) |
| **CA-002-03** | Parpadeo cada 3–7 s en ritmo normal | `tools\medir.ps1 -Que anim -Segundos 60 -Evento parpadeo` | Entre **8 y 20** eventos en 60 s |
| **CA-002-04** | Ningún parpadeo con el ojo cerrado más de ~200 ms | `tools\medir.ps1 -Que anim -Segundos 60 -Evento parpadeo -Duracion` | Todas las duraciones ≤ 200 ms; mediana entre 80 y 160 ms |
| **CA-002-05** | Zanahoria cada 20–60 s, de 1–2 s, terminando en pose base | `tools\medir.ps1 -Que anim -Segundos 180 -Evento zanahoria` | Entre **3 y 9** eventos en 3 min; cada duración entre 1 y 2 s; el último estado del log tras cada evento es `base` |
| **CA-002-06** | Los intervalos son aleatorios dentro del rango (no un fijo disfrazado) | `tools\medir.ps1 -Que anim -Segundos 300 -Evento parpadeo -Rango` | Mínimo ≥ 2,8 s y máximo ≤ 7,2 s; al menos 3 valores distintos con desviación típica > 0,5 s |
| **CA-002-07** | Ritmo «rápido» sube ambos eventos | `medir.ps1 -Que anim -Ritmo rapido -Segundos 60 -Evento parpadeo` y lo mismo con zanahoria | Parpadeos > 20 en 60 s; zanahorias ≥ 1 en 60 s |
| **CA-002-08** | Ritmo «lento» baja ambos eventos | Ídem con `-Ritmo lento` | Parpadeos ≤ 14 en 60 s; zanahoria: ninguna antes de 30 s |
| **CA-002-09** | Un solo timer activo por evento (sin acumulación) | `medir.ps1 -Que anim -Segundos 600 -Evento parpadeo -Acumulacion` | Ningún intervalo < 1 s entre parpadeos consecutivos |
| **CA-002-10** | Sin bucle de animación en JavaScript a 60 fps | Inspección de código: buscar `requestAnimationFrame` y `setInterval(…, 16)` | Sin coincidencias en `src/`; la animación se dispara por CSS `steps()` |
| **CA-002-11** | En release no queda el log de instrumentación | Tras el build de release, usar la app 5 min y comprobar `Test-Path "$env:TEMP\bugsbunny-anim.log"` | `False` |
| **CA-002-12** | Recursos y timers no crecen con el uso | `tools\medir.ps1 -Que ram -Minutos 30` (de la ficha 004) | Working set estable (±10 %) y sin crecimiento sostenido |

## Plan de pruebas

| ID | Qué prueba | Tipo | Cómo | Cubre |
|---|---|---|---|---|
| PT-002-01 | Validación del sprite sheet | Comando | `medir.ps1 -Que sprites` sobre el PNG final | CA-002-01, R-08 |
| PT-002-02 | Parpadeo, conteo y duración | Comando | `medir.ps1 -Que anim -Segundos 60 -Evento parpadeo -Duracion` | CA-002-03/04, PT-04 |
| PT-002-03 | Zanahoria, conteo y duración | Comando | `medir.ps1 -Que anim -Segundos 180 -Evento zanahoria` | CA-002-05, PT-05 |
| PT-002-04 | Aleatoriedad de los intervalos | Comando | `medir.ps1 -Que anim -Segundos 300 -Evento parpadeo -Rango` | CA-002-06 |
| PT-002-05 | Control único de ritmo | Comando | Comparar 60 s en rápido y 60 s en lento | CA-002-07/08, PT-06, RF-010 |
| PT-002-06 | Respiración sutil | Comando + Manual | `-Que respiracion` y mirar 20 s seguidos | CA-002-02, RF-002 |
| PT-002-07 | Coincidencia de eventos | Comando | Buscar solapes en el log (mismo `ts` con dos `inicio`) | B-05 |
| PT-002-08 | Suspensión y reanudación | Manual | Suspender el equipo 2 min y volver; revisar el log | B-04 |
| PT-002-09 | Reducir animaciones del SO | Manual | Activar «Efectos de animación» off en Windows y abrir la app | B-06 |
| PT-002-10 | Sprite ausente | Manual | Renombrar el PNG y abrir la app | B-01 |
| PT-002-11 | Sin `requestAnimationFrame` | Comando | `Select-String -Path src\*.js,src\*.ts -Pattern "requestAnimationFrame"` | CA-002-10 |

## Pendientes que bloquean

- **D17** cerrada el 2026-12-10 por Jorge: párpado cerrado 120 ms (parpadeo cada 3–7 s) y masticación
  de 1–2 s (zanahoria cada 20–60 s). Ya no bloquea.
- **D8** rango de tamaño (ficha 003) afecta a la nitidez del escalado.
- Los PNG del sprite sheet **no existen todavía**: hay que generarlos antes de poder correr
  CA-002-01. Mientras no existan, todos los criterios de esta ficha quedan **sin verificar**, no «verdes».
