---
node: hp
cwd: .
depends_on: 088
plan_id: 088-el-panel-debe-salir-al-lado-derecho-de
plan_step: arreglar
plan_total: 2
modo: validar-y-arreglar-escritorio
modo_nombre: Validar y arreglar una app de escritorio (Windows/Tauri)
timeout: 2700
---

# 089: Arreglar con diagnóstico cerrado

Con el informe del paso anterior: arregla SOLO los casos en rojo. Lista cerrada de archivos en el encargo; nada de refactor extra. Terminado cuando: build y tests puros rc=0.
