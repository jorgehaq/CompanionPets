---
node: hp
cwd: .
plan_id: 018-implementar-companionpets-motor-de-masc
plan_step: preparar
plan_total: 3
modo: ejecutar-sdd-v3
timeout: 2700
---

# 018: Índice y lotes

Lee .joz-plane/contexto COMPLETO una sola vez y deja dos artefactos; después de esto nadie vuelve a leer la especificación entera. 1) .joz-plane/contexto/planes/000-indice-ejecucion.md: por cada archivo o ficha, ruta, alcance en una línea, archivos a tocar, criterios de aceptación automatizables con el comando exacto que los verifica y qué queda manual. 2) .joz-plane/contexto/planes/lotes/NNN-<nombre>.md, entre 3 y 6, agrupando el trabajo por afinidad técnica y en orden de dependencia (por ejemplo: esqueleto → datos y servidor → interfaz → integraciones). Reglas duras: el LOTE 1 es siempre un esqueleto que arranca (walking skeleton): el camino mínimo que ya se puede VER funcionando de punta a punta —el proyecto levanta, responde y muestra su primera pantalla real— aunque nada más exista todavía. Cada lote declara: qué fichas cubre, qué archivos crea o modifica con rutas reales, qué contratos, tipos o esquemas deja escritos para los siguientes, y su puerta de salida (compilación; y el humo de arranque si el lote deja algo servible). Ningún lote toca archivos que otro escriba, y lo compartido lo escribe el anterior y lo documenta. Techo: el total nunca pasa de 6 lotes; si el SDD es muy grande se agrupa más, no se añaden lotes. Sin archivos en .joz-plane/contexto/planes/lotes/ el paso de código no crearía tareas. Lo ambiguo se anota como duda en el lote, no se para la cadena.

Techo de exploración: a los 12 minutos de lectura sin escribir, para con lo que tengas y escribe el índice con lo que viste.
Terminado cuando: existen .joz-plane/contexto/planes/000-indice-ejecucion.md y entre 3 y 6 lotes (`ls .joz-plane/contexto/planes/lotes/*.md | wc -l` entre 3 y 6).
