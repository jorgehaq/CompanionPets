---
node: hp
cwd: .
depends_on: 018
plan_id: 018-implementar-companionpets-motor-de-masc
plan_step: pruebas
plan_total: 3
modo: ejecutar-sdd-v3
timeout: 5400
---

# 019: Maratón de pruebas y parches

Control de daños, después de que todo el código exista. 1) Levanta el proyecto completo (contenedores, servidor, build) y ejecuta TODO junto: la suite de pruebas del proyecto y los criterios de aceptación automatizables del índice .joz-plane/contexto/planes/000-indice-ejecucion.md, cada uno con el comando que el índice fija. 2) Recoge los fallos juntos —no de uno en uno—, agrúpalos por causa raíz y escribe un plan de parches corto antes de tocar nada. 3) Parchea en bucle cerrado hasta que la suite completa y los criterios queden en verde. Lo que no puedas dejar en verde se anota como deuda con su error literal; jamás maquilles una prueba para que pase. 4) Escribe y corre las pruebas que el SDD exija y no existan, incluidas las de navegador si el SDD las pide. Deja el informe dentro de .joz-plane/contexto.
Terminado cuando: la suite completa y los criterios del índice salen en verde (o quedan anotados como deuda con su error literal) y el informe está en .joz-plane/contexto.
