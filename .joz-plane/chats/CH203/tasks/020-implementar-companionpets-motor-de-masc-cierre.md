---
node: hp
cwd: .
depends_on: 019
plan_id: 018-implementar-companionpets-motor-de-masc
plan_step: cierre
plan_total: 3
modo: ejecutar-sdd-v3
timeout: 2700
---

# 020: Trazabilidad

Cierra el SDD con trazabilidad usando .joz-plane/contexto/planes/000-indice-ejecucion.md como mapa: recorre los requisitos y criterios y deja escrito dónde quedaron implementados y con qué prueba se verifican (automatizada o manual); lista lo que quedó fuera, las deudas y los criterios manuales. No reimplementes nada: un criterio en rojo se anota, no se arregla a escondidas. Deja el proyecto arrancable por cualquiera siguiendo el README.
Terminado cuando: la trazabilidad existe en .joz-plane/contexto cubriendo todos los criterios del índice (`grep -c "CA-" .joz-plane/contexto/planes/trazabilidad*` ≥ los del índice) y el README explica cómo arrancar.
