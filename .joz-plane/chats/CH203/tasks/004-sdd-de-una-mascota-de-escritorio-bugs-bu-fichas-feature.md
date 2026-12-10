---
node: hp
cwd: .
depends_on: 003
plan_id: 001-sdd-de-una-mascota-de-escritorio-bugs-bu
plan_step: fichas-feature
plan_total: 6
modo: documentar-requerimiento-sdd
timeout: 2700
---

# 004: Una ficha por feature

Rellena cada archivo de `features/` con: objetivo, actores, flujo principal paso a paso, casos borde y errores, criterios de aceptación verificables y plan de pruebas. Cada criterio de aceptación debe poder comprobarse con un comando, una consulta o una acción concreta; nada de «funciona bien». Terminado cuando `grep -rc "por completar" .joz-plane/contexto/sdd/features/` devuelve 0 en total.
