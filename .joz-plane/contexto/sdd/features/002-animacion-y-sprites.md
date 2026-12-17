# Feature 002 — Animación y acciones del pack

> Estado: **redactada** (paso 011). Entorno de prueba: nodo **pc**, Windows 11 x64.
> Alcance: el motor reproduce las **acciones declaradas en el pack** (frames, duración, cada cuánto) con el
> ritmo de la instancia. La personalidad de Bugs Bunny es requisito firme y no se toca (D17).
> Requisitos: RF-020, RF-022, RF-023, RF-024, RF-025 (§6.3, §6.4 del SDD) · RNF-RENDIMIENTO.

## Objetivo

Que un personaje se mueva **porque su `manifest.json` lo dice**, no porque el código lo sepa. El motor sabe
una sola cosa: reproducir una acción declarada —una tira de frames, cuánto dura cada frame y cada cuánto se
dispara— y volver a la pose base. Qué acciones existen y con qué tiempos lo decide el pack; el motor no tiene
ninguna rama que pregunte «¿es Bugs?» (§10.5 del SDD).

De ahí salen las dos cosas que esta ficha defiende: la **personalidad de Bugs** (D17, cerrada por Jorge) dicha
como datos, y el **consumo en reposo**: la animación no puede mantener la CPU despierta todo el día (RF-025).

## Actores

| Actor | Qué hace aquí | Qué espera |
|---|---|---|
| **Jorge** | Mira la mascota y mueve el ritmo en su ⋮ | Que parpadee y coma zanahoria como se acordó, y que el ordenador no se caliente |
| **El pack** | Declara sus acciones: `id`, `tipo`, `sprite`, `frames`, `duracion_frame_ms`, `cada_min_s`/`cada_max_s`, `veces`, y la `personalidad` | Que sus números se respeten tal cual, sin reinterpretarlos |
| **El motor (Web, módulo `animacion`)** | Programa temporizadores, avanza frames, aplica el ritmo y la respiración | Que la instancia le diga el ritmo y el pack le diga el resto |
| **La instancia** | Aporta su `ritmo` (lento · normal · rápido) | Que sea el único ajuste por mascota sobre la personalidad (RF-020) |

## Flujo principal

1. **Al crear la instancia**, el motor toma las acciones del pack y separa la **base** (la única con
   `es_base: true`): la base se pinta siempre.
2. **Acciones con disparador** (`tipo: "puntual"` con `cada_min_s`/`cada_max_s`): por cada una se programa un
   temporizador con un valor **aleatorio** dentro del rango, multiplicado por el factor del `ritmo`.
3. **Al dispararse**, se reproduce la acción `veces` veces: cada frame dura `duracion_frame_ms`; al terminar la
   última repetición se vuelve a la acción base.
4. **Al acabar**, se recalcula el siguiente disparo del mismo modo (nuevo aleatorio dentro del rango). El rango
   nunca se agota ni se fija en un valor.
5. **Acciones `loop`** que no son la base (p. ej. `cola` del burro): se quedan en marcha mientras la instancia
   está en la base; no llevan temporizador de disparo.
6. **Base y respiración**: la respiración es una transformación de pocos píxeles (`personalidad.respiracion`:
   `amplitud_px` 0–4, `periodo_s` 2–10) aplicada con CSS sobre la base, no un bucle de JavaScript.
7. **Avance de frames**: con sprite sheet y CSS (`steps()`), o con temporizadores declarados. **Nunca** con un
   `requestAnimationFrame` a mano (RF-025); un personaje con modelo Rive lo dibuja el runtime de Rive con su propio bucle (ficha 006).
8. **Cambio de ritmo** en el ⋮: se cancelan y se reprograman los temporizadores de **esa** instancia con el
   factor nuevo. Las demás instancias no se tocan. Los tres valores del JSON son `lento` · `normal` · `rapido`
   (sin tilde, §8.1 del SDD); las tildes son de la etiqueta en pantalla.
9. **Cambio de personaje** en el ⋮ (ficha 003): se paran los temporizadores viejos, se cargan las acciones del
   pack nuevo y se reprograman desde cero. Posición, tamaño y opacidad se conservan (RF-010).
10. **Quitar la instancia**: se cancelan todos sus temporizadores y su respiración. Nada queda corriendo.

## Acciones declaradas y personalidad de Bugs Bunny

Requisito **firme** (D17, cerrada por Jorge). Estos valores los declara el `manifest.json` de fábrica **tal
cual**; el motor no los conoce.

| Acción | `tipo` | Frames | Duración | Cada cuánto |
|---|---|---|---|---|
| `base` | `loop` (`es_base: true`) | 1 | — | Siempre. Pose quieto con **brazos cruzados** |
| respiración | — (`personalidad.respiracion`) | — | `periodo_s: 4` | Continua, `amplitud_px: 2` (±2 px) |
| `parpadeo` | `puntual` | 2 | `duracion_frame_ms: 120` | Aleatorio entre **3 y 7 s** |
| `zanahoria` | `puntual` | 8 | 200 ms/frame → **1,6 s** | Aleatorio entre **20 y 60 s**, masticada 1–2 s |

**Lo que el pack de fábrica tiene que decir literalmente** (§11.4): `cada_min_s: 3` / `cada_max_s: 7` para el
parpadeo con `duracion_frame_ms: 120` en el frame de ojo cerrado; `cada_min_s: 20` / `cada_max_s: 60` para la
zanahoria con una masticación de 1–2 s.

**Ritmo** (`lento` · `normal` · `rapido` en el JSON; «Rápido» en el panel): escala **a la vez** los intervalos
de todas las acciones de esa mascota. Los tiempos por frame no cambian (un parpadeo sigue tardando 120 ms cerrado); lo que cambia es cada
cuánto ocurre.

**Acciones genéricas (D22).** El `tipo` es informativo. Solo tres consecuencias hoy: `loop` se queda,
`puntual` se dispara y vuelve a la base, y **lo desconocido se ignora con aviso** en el panel global (RF-006).
Nombres como `parpadeo`, `zanahoria`, `orejas` o `rebuzno` son datos: el motor no los conoce.

## Sprite sheet (requisito del recurso)

Un **sprite** es una imagen con alfa que la app cambia por tiempos. Un **sprite sheet** trae todas las poses
de una acción en **fila horizontal** y la app lo recorta por frame. Reglas que el pack tiene que cumplir:

| Regla | Detalle |
|---|---|
| Formato | `.png` con canal alfa. Sin `.gif` animado, sin vídeo, sin SVG |
| Disposición | `frames` poses en **una sola fila**; ninguna otra rejilla |
| Ancho | `ancho = ancho_pose × frames`, donde `ancho_pose / alto_pose = tamano_nativo_px.base / tamano_nativo_px.alto` |
| Alto | Igual en todas las poses y en todos los sprites del pack: el pivote no se mueve al cambiar de acción (R-09) |
| Fondo | Transparente de verdad (alfa 0), no blanco ni un color «casi transparente»: el hit-test de la ficha 001 se calcula sobre esa máscara |
| En la app | Se muestra **una** pose a la vez: el contenedor recorta al ancho de una pose |

**Por qué es requisito y no consejo:** si una pose cambia de alto o de encuadre, el personaje «salta» al
cambiar de acción (R-09) y el pivote de una acción no coincide con el de la base. Eso se comprueba con
`tools\medir.ps1 -Que sprites` antes de animar nada.

## Casos borde y errores

| Caso | Qué tiene que pasar |
|---|---|
| Acción `puntual` sin `cada_min_s`/`cada_max_s` | Se trata como `loop` y se avisa en el panel global (tabla §11.2) |
| `cada_max_s` menor que `cada_min_s` | El **pack** se rechaza con `PK-09` (ficha 005); la instancia no se crea |
| `frames: 1` con `duracion_frame_ms: 0` | Válido: es una pose quieta, sin temporizador de frame |
| `frames > 1` con `duracion_frame_ms: 0` | El pack se rechaza con `PK-08` |
| `veces: 0` o negativo | Se usa `1` y se avisa en el panel global |
| Acción de tipo desconocido (`speak`, etc.) | Se ignora la acción, el pack sigue animándose con las demás y el panel global dice cuál y por qué (RF-006, `PK-10`) |
| Sprite de una acción inexistente o fuera de la carpeta | El pack se rechaza con `PK-07` (ficha 005) |
| «Reducir animaciones» activo en Windows | La **respiración** se desactiva; el **parpadeo** y la **zanahoria** se mantienen (RF-024). El personaje nunca desaparece |
| Panel ⋮ abierto | La animación no se detiene ni se acelera; el panel es opaco y no cambia el ritmo (RF-021) |
| Instancia quitada con un temporizador en vuelo | El temporizador se cancela: no hay callbacks sobre una instancia que ya no existe |
| Pack cambiado a mitad de una acción | La acción en curso se descarta y se arranca con las acciones del pack nuevo; nunca se mezclan frames de dos packs |
| Pantalla bloqueada o equipo suspendido | Los temporizadores se reprograman al volver; no se acumulan disparos atrasados |

## Criterios de aceptación verificables

| ID | Criterio | Cómo se comprueba | Verde si |
|---|---|---|---|
| **CA-002-1** | El manifest de fábrica declara la personalidad de D17 **tal cual** | `Get-Content .\packs\bugs-bunny\manifest.json \| ConvertFrom-Json \| Select-Object -ExpandProperty acciones \| Format-Table id,tipo,frames,duracion_frame_ms,cada_min_s,cada_max_s` | Imprime `parpadeo` con `frames 2`, `duracion_frame_ms 120`, `cada_min_s 3`, `cada_max_s 7` y `zanahoria` con `frames 8` y `cada_min_s 20`, `cada_max_s 60` |
| **CA-002-2** | Parpadeo en pantalla dentro del rango | Manual: 60 s mirando una mascota en ritmo `normal` y contando | Entre **8 y 20** parpadeos, ninguno con el ojo cerrado más de ~200 ms |
| **CA-002-3** | Zanahoria en pantalla dentro del rango | Manual: 3 min mirando la misma mascota en ritmo `normal` | Entre **3 y 9** zanahorias, cada una masticada **1–2 s** |
| **CA-002-4** | El ritmo escala **solo** esa instancia | `powershell -File .\tools\medir.ps1 -Que eventos -Instancia <id> -Segundos 60` con dos mascotas a ritmos distintos | En `rapido` los eventos de esa instancia suben y en `lento` bajan; la otra conserva su cuenta (±0) |
| **CA-002-5** | Un pack con acciones inventadas se reproduce sin tocar código | Copiar el pack del burro a `packs\`, reabrir, `powershell -File .\tools\medir.ps1 -Que eventos -Instancia <id> -Segundos 180` | Imprime eventos de `orejas`, `rebuzno` y `cola` (los tres nombres) dentro de los rangos de su manifest |
| **CA-002-6** | Una acción de tipo desconocido no tumba el pack | Copiar a `packs\` un pack de prueba con una acción `tipo: "speak"` y reabrir | `Get-Process -Name CompanionPets` responde, el personaje se anima con las demás acciones y el panel global dice «acción <id> ignorada» |
| **CA-002-7** | «Reducir animaciones» quita la respiración y no el parpadeo | Activar «Reducir animaciones» en Windows, reabrir, luego `powershell -File .\tools\medir.ps1 -Que respiracion -Instancia <id>` | Imprime «respiración: desactivada»; manual: el personaje sigue parpadeando y comiendo |
| **CA-002-8** | No hay `requestAnimationFrame` a mano (sí lo usa el runtime de Rive) | `Select-String -Path .\src\*.ts,.\src\**\*.ts -Pattern "requestAnimationFrame"` | No devuelve ninguna línea en el código propio de animación; lo que quede dentro del runtime de Rive no cuenta (RF-025) |
| **CA-002-9** | CPU en reposo con 10 mascotas | `Get-Counter '\Process(CompanionPets*)\% Processor Time' -SampleInterval 1 -MaxSamples 60` | La media de 60 s es **≤ 3 %** (RNF-RENDIMIENTO) |
| **CA-002-10** | Los sprite sheets cumplen forma y alfa | `powershell -File .\tools\medir.ps1 -Que sprites -Pack packs\bugs-bunny` | Por cada acción: ancho = `ancho_pose × frames` (±0), alto igual en todos los sprites (±0) y esquina con alfa 0 |
| **CA-002-11** | Quitar una mascota cancela sus temporizadores | Quitar una instancia con una acción en vuelo y ejecutar durante 60 s `powershell -File .\tools\medir.ps1 -Que eventos -Instancia <id>` | Imprime «instancia inexistente» y no hay errores en consola |

## Plan de pruebas

| Prueba | Qué cubre | Tipo | Cómo |
|---|---|---|---|
| **PT-05** | Personalidad de Bugs: parpadeo 3–7 s / 120 ms y zanahoria 20–60 s / 1–2 s | **comando + manual** | (a) comando: `Get-Content .\packs\bugs-bunny\manifest.json` y comparar las cuatro cifras (CA-002-1); (b) manual: 60 s → 8–20 parpadeos; 3 min → 3–9 zanahorias de 1–2 s (CA-002-2, CA-002-3). **Las dos partes hacen falta** |
| **PT-06** | Acciones propias de otro pack sin tocar código | comando + manual | Copiar el pack del burro a `packs\` y reabrir → se lista; `tools\medir.ps1 -Que eventos -Segundos 180` (CA-002-5) y observación de `orejas`, `rebuzno`, `cola` |
| **PT-12** | CPU en reposo con 10 mascotas | comando | `Get-Counter '\Process(CompanionPets*)\% Processor Time'` durante 60 s → media ≤ 3 % (CA-002-9) |
| **PT-25** | Sprite sheets coherentes entre poses (R-09) | comando | `tools\medir.ps1 -Que sprites -Pack packs\bugs-bunny` (CA-002-10) |
| **PT-26** | Ritmo por instancia sin efecto cruzado | comando | `tools\medir.ps1 -Que eventos` con dos instancias a ritmos distintos (CA-002-4) |
| **PT-27** | «Reducir animaciones» en Windows | manual + comando | Activar la opción de accesibilidad, reabrir y correr `tools\medir.ps1 -Que respiracion` (CA-002-7) |

**Regla de cierre de esta ficha:** lo que se cuente a ojo (parpadeos, zanahorias) va como **manual** con la
cifra anotada; los comandos, con su salida. Ningún CA se escribe «verde» sin haberlo corrido en pc.

---
Ver también: [005 — catálogo de packs](005-catalogo-de-packs-de-personajes.md) para el contrato del `manifest.json`
y los códigos `PK-*`; [001](001-ventana-transparente-y-arrastre.md) para el hit-test sobre la máscara alfa.

---

## Decisión (2026-12-16, Jorge): Rive para los gestos con vida

El movimiento «de caricatura» (sacar la zanahoria del bolsillo, masticar, cruzar los brazos, y en el futuro reaccionar) no se hace con más poses en sprite sheet ni con GIF. El personaje pasa a un **rig de Rive**: un archivo `.riv` con huesos y *state machine*. El sprite sheet queda para el parpadeo y la respiración actuales; la acción `zanahoria` superpuesta (tarea 059) es un puente, no la solución.

Lo que cambia —pendiente, (sin confirmar) hasta medirlo en pc—:
- **Reparto:** queda en **sprite sheet** la respiración y el parpadeo (más la pose base); pasa a **Rive** sacar la zanahoria del bolsillo, masticar, cruzar los brazos, mirar y los estímulos por inputs (trigger, booleano, número). Detalle en la ficha 006.
- **Contrato del pack (ficha 005):** campo opcional `rive` `{archivo, state_machine}` — ruta relativa sin `..`, debe existir y terminar en `.riv`; sin `rive` el pack funciona igual que hoy. Código nuevo `PK-11` (por implementar, no implementado).
- **RF-025 reescrito:** el runtime de Rive trae su propio bucle de dibujo; se permite su renderer y se siguen vetando los `requestAnimationFrame` a mano. Los sprites siguen por CSS/temporizadores declarados.
- **RF-035 nuevo:** los inputs de la state machine (trigger, booleano, número) se disparan desde TypeScript; un agente o un temporizador puede dispararlos.
- **Regla «sin `.gif` animado»:** se mantiene. GIF = bucle cerrado sin estados.
- **Puente con IA:** la state machine se dirige por **inputs** (trigger, booleano, número) desde TypeScript; un agente decide el input («mira», «saca la zanahoria», «habla») y el personaje reacciona sin cortes.
```

````memoria
archivo: contexto/sdd/008-convertir-el-sdd-de-una-mascota-bugs-bu.md
modo: ampliar
---

---

## Decisión (2026-12-16): animación con Rive para los gestos vivos

Jorge decidió que los gestos con vida del personaje (sacar la zanahoria del bolsillo, masticar, cruzar los brazos) se abordan con **Rive** (`.riv`, huesos + *state machine*) y no con más poses en sprite sheet ni con GIF animado. Implica añadir un modelo Rive al contrato del pack (ficha 005), revisar RF-025 (el runtime trae su propio bucle de dibujo) y dejar la state machine dirigible desde TypeScript por inputs para conectarle una IA más adelante. Detalle en la ficha 002. Hasta entonces, la acción `zanahoria` superpuesta (tarea 059) queda como puente.
```

La 059 sigue corriendo: es el arreglo del panel y de la zanahoria sustituta. Cuando la dé el vista, te aviso para que la pruebes.
