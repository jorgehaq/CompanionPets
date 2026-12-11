---
node: hp
cwd: /opt/fjoz/factory/prod/projects/JZ-WS018-PJ121-CH203-bugsbunny
origen: chat
---

# 007: node-hp

Cerrar la decisión D17 en la documentación del SDD: Jorge aprobó el 2026-12-10 las dos cifras (parpadeo 3–7 s con párpado cerrado 120 ms y zanahoria cada 20–60 s masticada 1–2 s). Dejan de ser propuestas y pasan a requisito firme. NO tocar ninguna otra cifra ni ninguna otra decisión.

Lista cerrada de archivos que puedes editar (y solo estos):
1. .joz-plane/contexto/001-decisiones-del-proyecto.md
2. .joz-plane/contexto/002-requerimiento-desglosado.md
3. .joz-plane/contexto/sdd/001-sdd-de-una-mascota-de-escritorio-bugs-bu.md
4. .joz-plane/contexto/sdd/features/002-animacion-y-sprites.md

Cambios exactos:

A) .joz-plane/contexto/001-decisiones-del-proyecto.md, línea 10: reescribir la viñeta D17 para que diga que está CERRADA entera el 2026-12-10 por Jorge: parpadeo cada 3–7 s con párpado cerrado 120 ms, y zanahoria cada 20–60 s con masticación de 1–2 s. Quitar la frase «La duración de la masticación (1-2 s) sigue pendiente de su visto bueno».

B) .joz-plane/contexto/002-requerimiento-desglosado.md, línea 31: quitar el paréntesis «(sugerido en el consolidado; cifra a confirmar)». Línea 32: quitar el paréntesis «(idem: valor propuesto, a confirmar)». Ambas quedan como afirmación limpia con sus cifras.

C) .joz-plane/contexto/sdd/001-sdd-de-una-mascota-de-escritorio-bugs-bu.md: en la tabla de §14 (aproximadamente línea 642) la fila de D17 deja de ser decisión abierta: márcala como CERRADA el 2026-12-10 con las dos cifras y su valor aprobado. En la lista de decisiones abiertas de §1 (aproximadamente línea 75) quita D17 de la enumeración. NO renumeres las demás decisiones.

D) .joz-plane/contexto/sdd/features/002-animacion-y-sprites.md, línea 127: la viñeta de D17 pasa a decir que está cerrada el 2026-12-10 con los valores aprobados (ojo cerrado 120 ms; masticación 1–2 s).

PROHIBIDO: Read paginado con pages. Máximo 2 lecturas completas del mismo archivo; para ver una línea usa sed -n 'Np'. Usa Edit para los cambios. Sin refactorizar, sin reescribir secciones enteras, sin tocar frontmatter.

Terminado cuando estos dos comandos den el resultado indicado:
1. `grep -n "a confirmar\|sugerido en el consolidado\|valor propuesto, a confirmar" .joz-plane/contexto/002-requerimiento-desglosado.md` → sin coincidencias en las líneas 31 y 32.
2. `grep -rn "D17" .joz-plane/contexto/ | grep -c "CERRAD"` → al menos 2 (la viñeta de 001-decisiones y la fila del SDD o de la ficha).

Informa en 5 líneas: qué cambiaste en cada archivo, la salida de los dos comandos y qué falta.
