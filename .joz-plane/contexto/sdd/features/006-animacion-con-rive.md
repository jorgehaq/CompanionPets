# Feature 006 — Animación con Rive

> Estado: **redactada** (paso 066). Entorno de prueba: nodo **pc**, Windows 11 x64.
> Alcance: el personaje con modelo Rive (`.riv` + state machine) lo dibuja el runtime de Rive con su
> propio bucle, y su state machine recibe **inputs** desde TypeScript (trigger, booleano, número).
> Requisitos: RF-025, RF-035 (§6.4 del SDD) · §6 y §11 del SDD (contrato del pack) · RNF-RENDIMIENTO.
> Decisión de Jorge del 2026-12-16 (ficha 002, «Rive para los gestos con vida»).
> **Implementación en otra vuelta, necesita un `.riv` con huesos.**

## Objetivo

Que un pack pueda declarar un **modelo Rive** (`.riv`, huesos y *state machine*) y que el motor lo dibuje con el
runtime de Rive, sin rehacer el contrato del pack: sigue siendo una carpeta con `manifest.json`. Los sprites
siguen siendo la entrada por defecto (sin `rive` todo funciona igual que hoy); con `rive`, los gestos vivos
(sacar la zanahoria del bolsillo, masticar, cruzar los brazos, mirar) los resuelve la state machine, y un agente
o un temporizador los dispara por **inputs** desde TypeScript.

### Reparto entre sprite sheet y Rive

| Qué | Hoy | Pasa a |
|---|---|---|
| Pose base, respiración, parpadeo | sprite sheet + CSS/temporizadores | **se queda en sprite sheet** |
| Sacar la zanahoria del bolsillo, masticar, cruzar los brazos, mirar | sprite sheet (acción `zanahoria`, puente 059) | **Rive** |
| Estímulos y reacciones (mirar, hablar, reaccionar a un agente) | — | **Rive** por inputs de la state machine |

**RF-025 (reescrito):** la animación no se recalcula por frame a 60 fps con un bucle de JavaScript propio; los
sprites avanzan por CSS/temporizadores declarados; un personaje con modelo Rive lo dibuja el runtime de Rive con
su propio bucle; y sigue prohibido `requestAnimationFrame` a mano.

**RF-035 (nuevo):** estímulos — la state machine de un modelo Rive recibe inputs (trigger, booleano, número)
desde TypeScript; un agente o un temporizador puede dispararlos.

## Actores

| Actor | Qué hace aquí | Qué espera |
|---|---|---|
| **Jorge** | Ve la mascota con gestos vivos | Que el personaje saque la zanahoria, mastique y mire sin cortes y sin calentar la CPU |
| **El pack** | Declara `rive: { archivo, state_machine }` y trae el `.riv` en su carpeta | Que el runtime lo dibuje y respete su state machine; sin `rive` sigue igual que hoy |
| **El runtime de Rive** | Carga el `.riv`, dibuja con su propio bucle y evalúa la state machine | Que el motor le pase los inputs y le ceda el dibujo |
| **TypeScript (el motor)** | Dispara inputs (trigger, booleano, número); un temporizador o un agente los decide | Que un input cambie el estado visible sin tocar el `.riv` |
| **Un agente / temporizador** | Decide qué input disparar («mira», «saca la zanahoria», «habla») | Un contrato claro de inputs para dirigir el personaje |

## Flujo principal

1. **Descubrir el modelo:** el manifest declara `"rive": { "archivo": "bugs.riv", "state_machine": "principal" }`;
   `archivo` es ruta relativa a la carpeta del pack, sin `..`, debe existir y terminar en `.riv` (ficha 005,
   `PK-11`). Sin `rive`, el pack funciona igual que hoy: solo sprites.
2. **Validar** igual que el resto del pack: la validación es pura; un `rive` inválido o ausente descarta el pack
   con `PK-11` y no impide arrancar (RF-002).
3. **Cargar** el `.riv` con el runtime de Rive, que trae su propio bucle de dibujo (RF-025): no hay
   `requestAnimationFrame` propio en el motor (solo el del runtime).
4. **Elegir la state machine** declarada (`state_machine` del manifest) y dejarla en su estado inicial.
5. **Recibir inputs desde TypeScript** (RF-035): trigger, booleano o número. El motor expone una operación para
   dispararlos; un temporizador los dispara por cadencia y un agente los dispara por decisión.
6. **Reaccionar** sin cortes: la state machine pasa al estado que corresponde (p. ej. «mira», «saca la zanahoria»,
   «habla») y vuelve a la pose base cuando termina.
7. **Convivencia con el sprite sheet:** respiración y parpadeo siguen en sprite sheet mientras Rive dibuja los
   gestos; el reparto del objetivo manda.
8. **Cambiar de personaje o quitar la instancia:** se para el runtime de Rive y sus inputs igual que hoy se paran
   los temporizadores (`CA-002-11`).
9. **«Reducir animaciones»** activo en Windows: la respiración se desactiva (RF-024); los gestos de Rive y sus
   inputs se mantienen, igual que el parpadeo.

## Casos borde y errores

| Caso | Qué tiene que pasar |
|---|---|
| Manifest sin `rive` | El pack funciona igual que hoy: solo sprites (sprite sheet + CSS/temporizadores) |
| `rive.archivo` no existe, sale de la carpeta, no termina en `.riv` o `state_machine` no existe | El pack se descarta con `PK-11` (por implementar); la app arranca y el resto de packs cargan |
| Un pack declara `rive` válido pero el `.riv` no tiene la state machine declarada | Se descarta el pack con `PK-11` (por implementar) |
| El runtime de Rive no está disponible en la máquina de prueba | El pack sigue funcionando con sus sprites; se avisa en el panel global (manual, a definir al implementar) |
| Input desconocido (no existe en la state machine) | Se ignora y se avisa en el panel global; no tumba la instancia |
| Disparar un input cuando la instancia está en pose base | La state machine cambia de estado y vuelve a la base al terminar; nunca deja la mascota «congelada» |
| Instancia quitada con un input en vuelo | Se cancela como un temporizador (CA-002-11): sin callbacks sobre una instancia que ya no existe |
| Pantalla bloqueada o equipo suspendido | El runtime reanuda al volver; no se acumulan inputs atrasados |

## Criterios de aceptación verificables

| ID | Criterio | Cómo se comprueba | Verde si |
|---|---|---|---|
| **CA-006-1** | Un pack con `rive` inválido o sin `.riv` se descarta con `PK-11` — **por implementar** | `powershell -File .\tools\medir.ps1 -Que descartes -Acciones` con un pack que declara `rive.archivo` inexistente | **Por implementar, no implementado**: ese pack no se lista y el panel global dice `PK-11`; hoy el `rive` se ignora |
| **CA-006-2** | Un personaje sin `rive` funciona igual que antes | `powershell -File .\tools\medir.ps1 -Que eventos -Instancia <id> -Segundos 60` | El pack sin `rive` sigue animando su sprite sheet (ficha 002) |
| **CA-006-3** | El personaje con `rive` lo dibuja el runtime de Rive | Manual: abrir la mascota con `rive` y `tools\medir.ps1 -Que ram -Mascotas 1` | **Por implementar**: la mascota dibuja gestos (sacar la zanahoria, masticar) y no hay `requestAnimationFrame` a mano en el código propio (RF-025) |
| **CA-006-4** | Un input de la state machine cambia lo que se ve | Manual: disparar desde TypeScript el trigger «mira» | **Por implementar**: la mascota gira la cabeza, y sin input sigue en reposo |
| **CA-006-5** | Un temporizador puede disparar un input | Manual: temporizador de `cada_min_s`/`cada_max_s` dispara «saca la zanahoria» | **Por implementar**: la zanahoria sale sola dentro del rango, como hoy el parpadeo |
| **CA-006-6** | CPU en reposo con 10 mascotas dentro del umbral | `Get-Counter '\Process(CompanionPets*)\% Processor Time' -SampleInterval 1 -MaxSamples 60` | **Por implementar**: la media de 60 s es **≤ 3 %** (RNF-RENDIMIENTO, RF-025) |
| **CA-006-7** | Instancia quitada no deja el runtime de Rive vivo | Quitar la instancia con un gesto en vuelo y `Get-Counter '\Process(CompanionPets*)\% Processor Time'` | **Por implementar**: el runtime se para y no hay callbacks sobre la instancia quitada |

## Plan de pruebas

| Prueba | Qué cubre | Tipo | Cómo |
|---|---|---|---|
| **PT-06-rive** | Reparto sprites/Rive y pack sin `rive` | comando + manual | `tools\medir.ps1 -Que descartes` y `tools\medir.ps1 -Que eventos` (CA-006-2) |
| **PT-12** | CPU en reposo con 10 mascotas | comando | `Get-Counter '\Process(CompanionPets*)\% Processor Time'` durante 60 s → media ≤ 3 % (CA-006-6) |
| **PT-35** | Rive válido e inválido (`PK-11`) | comando | Batería de packs de prueba con `rive` y `tools\medir.ps1 -Que descartes` (CA-006-1) |
| **PT-36** | Inputs por TypeScript y por temporizador | manual | Disparar trigger «mira» a mano y con temporizador (CA-006-4, CA-006-5) |

**Regla de cierre de esta ficha:** lo que se mire a ojo va como **manual**; los comandos, con su salida. Ningún CA
se escribe «verde» sin haberlo corrido en pc.

---
Depende de: [002](002-animacion-y-sprites.md) (acciones y ritmo), [005](005-catalogo-de-packs-de-personajes.md)
(contrato del manifest y `PK-11`), [003](003-configuracion-y-persistencia.md) (panel ⋮ y cambio de personaje).

---

**Implementación en otra vuelta, necesita un `.riv` con huesos.** (Nada de esta ficha está implementado hoy: el
campo `rive` y `PK-11` quedaron en el contrato como «por implementar, no implementado».)
