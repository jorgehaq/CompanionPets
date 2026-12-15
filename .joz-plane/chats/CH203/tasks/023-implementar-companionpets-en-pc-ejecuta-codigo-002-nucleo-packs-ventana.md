---
node: hp
cwd: .
depends_on: 022
plan_id: 021-implementar-companionpets-en-pc-ejecuta
plan_step: codigo
plan_total: 6
modo: ejecutar-sdd-v3
item: .joz-plane/contexto/planes/lotes/002-nucleo-packs-ventana.md
retries: 1
timeout: 5400
---

# 023: Código por lotes · 002-nucleo-packs-ventana

> Esta tarea cubre SOLO `.joz-plane/contexto/planes/lotes/002-nucleo-packs-ventana.md` (paso «Código por lotes», una tarea por archivo). No implementes los demás: tienen su propia tarea en la cadena.

Implementa el lote .joz-plane/contexto/planes/lotes/002-nucleo-packs-ventana.md ENTERO y deja código completo y real: nada de esqueletos, stubs ni TODO. En esta fase no escribes pruebas. Lee solo .joz-plane/contexto/planes/lotes/002-nucleo-packs-ventana.md, su fila del índice .joz-plane/contexto/planes/000-indice-ejecucion.md y los archivos del lote anterior que .joz-plane/contexto/planes/lotes/002-nucleo-packs-ventana.md nombre; NO leas la especificación completa ni los lotes de otros. Puerta de salida del lote: que el comando que fija .joz-plane/contexto/planes/lotes/002-nucleo-packs-ventana.md (typecheck o build) pase en verde y, si el lote deja el proyecto arrancable, que levante y responda (el humo de arranque que .joz-plane/contexto/planes/lotes/002-nucleo-packs-ventana.md fije). Un lote no se da por hecho con errores de tipos ni con el servicio caído; eso se arregla aquí, no en el maratón. Al terminar escribe 5 líneas en .joz-plane/contexto/planes/lotes/002-nucleo-packs-ventana.md, sección Estado: qué quedó hecho, qué archivos tocaste, qué contratos dejas expuestos y qué falta. El lote siguiente lee eso, no tu código.

Techo: a los 12 minutos de exploración sin escribir, para y escribe con lo que tengas.
Terminado cuando: el comando de puerta que fija .joz-plane/contexto/planes/lotes/002-nucleo-packs-ventana.md pasa en verde (typecheck o build, y el humo si el lote deja algo servible).
