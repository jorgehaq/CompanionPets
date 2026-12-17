---
node: hp
cwd: .
plan_id: 066-abrir-la-vuelta-de-rive-del-sdd-reescr
plan_step: exec
plan_total: 1
modo: fix
timeout: 2700
---

# 066: Ejecución

Corrige lo siguiente:

abrir la vuelta de Rive del SDD — reescribir RF-025, ampliar la ficha 005 con el campo `rive`, añadir la ficha 006 y el estímulo por inputs

Encargo de exec (agente, hp). Vuelta de Rive del SDD (decisión de Jorge del 2026-12-16 ya anotada en la ficha 002: Rive para los gestos con vida). Archivos a tocar (lista cerrada): `.joz-plane/contexto/sdd/008-convertir-el-sdd-de-una-mascota-bugs-bu.md`, `.joz-plane/contexto/sdd/features/002-animacion-y-sprites.md`, `.joz-plane/contexto/sdd/features/005-catalogo-de-packs-de-personajes.md` y una ficha nueva `.joz-plane/contexto/sdd/features/006-animacion-con-rive.md`. NO toques `src/` ni `src-tauri/`: solo documenta.
1) SDD 008, §6: reescribe **RF-025** (línea 362) para permitir el runtime de Rive y seguir vetando bucles a mano — texto: «La animación no se recalcula por frame a 60 fps con un bucle de JavaScript propio: los sprites avanzan por CSS/temporizadores declarados; un personaje con modelo Rive lo dibuja el runtime de Rive con su propio bucle, y sigue prohibido `requestAnimationFrame` a mano», con su criterio de aceptación. Corrige las otras dos menciones que dan por prohibido cualquier bucle (líneas 465 y 776). Añade un **RF nuevo** (el siguiente número libre, p. ej. RF-036): «Estímulos: la state machine de un modelo Rive recibe inputs (trigger, booleano, número) desde TypeScript; un agente o un temporizador puede dispararlos», con su criterio.
2) Ficha 005 (contrato del manifest): campo opcional `rive` con `"rive": { "archivo": "bugs.riv", "state_machine": "principal" }` — `archivo` es ruta relativa a la carpeta del pack, sin `..`, debe existir y terminar en `.riv`; sin `rive` el pack funciona igual que hoy; código de descarte nuevo PK-11 (rive inválido/ausente) y su CA marcado «por implementar, no implementado».
3) Ficha 002: amplía la decisión con el reparto — queda en sprite sheet la respiración y el parpadeo; pasa a Rive sacar la zanahoria del bolsillo, masticar, cruzar los brazos, mirar y los estímulos por inputs.
4) Ficha nueva `006-animacion-con-rive.md` con la forma de las demás: cabecera (RF-025, el RF nuevo, §6 y §11 del SDD), objetivo, actores, flujo, criterios de aceptación; una línea al final: «implementación en otra vuelta, necesita un `.riv` con huesos».
5) En §17 no añadas Q nuevas: la decisión está tomada (2026-12-16); si escribes la falta de arte, hazlo como pendiente, no como Q.
Terminado cuando: `grep -n "Rive" .joz-plane/contexto/sdd/008-*.md` devuelva 3 o más líneas · `grep -n "rive" .joz-plane/contexto/sdd/features/005-*.md` devuelva 3 o más · exista `features/006-animacion-con-rive.md` · `grep -n "requestAnimationFrame" .joz-plane/contexto/sdd/008-*.md` no muestre ninguna frase que lo prohíba en absoluto sin el «a mano». Informa en 5 líneas: qué RF quedó, los archivos tocados y qué dejaste marcado «por implementar».

Antes de tocar UI o CSS, lee la dirección visual del proyecto (.joz-plane/contexto/diseno/brief.md) si existe y las skills de diseño que tenga activas el chat.
Encargo de UNA instrucción: cambio con archivo y línea, comando EXACTO de comprobación, y «Terminado cuando» con su cifra.
Cambio mínimo que resuelva el problema: nada de refactorizar de paso.
Arranca en effort bajo: sube solo si falla dos veces, y en tarea nueva, nunca a mitad (cambiar modelo/effort invalida la caché entera).
Techo: a los 12 minutos de exploración sin escribir, para con lo que tengas, limpia los temporales y reporta.
La verificación es con cifras de comandos (medidas, typecheck, exit 0), nunca con capturas ni volcados que engorden la ventana.
