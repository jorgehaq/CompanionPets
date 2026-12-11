---
node: hp
cwd: .
depends_on: 008
plan_id: 008-convertir-el-sdd-de-una-mascota-bugs-bu
plan_step: esqueleto
plan_total: 6
modo: documentar-requerimiento-sdd
timeout: 2700
---

# 009: Esqueleto e índice del SDD

Crea la carpeta de documentación del proyecto (estándar JOZ-PLANE: .joz-plane/contexto/sdd/) con el índice del SDD en `008-convertir-el-sdd-de-una-mascota-bugs-bu.md` y, por cada feature de la lista, un archivo `features/008-convertir-el-sdd-de-una-mascota-bugs-bu.md` numerado consecutivamente. En cada archivo deja las secciones con su encabezado y la marca «por completar». El índice debe enlazar todos los archivos. Terminado cuando `ls .joz-plane/contexto/sdd/features/ | wc -l` coincide con la lista de features y el índice los enlaza sin huecos.
