# Leer un SDD de JOZ-PLANE

Un SDD se lee del archivo más general al más concreto, y en `.joz-plane/contexto/` ese orden es fijo: decisiones → desglose → SDD principal → fichas.

## El orden, archivo por archivo

1. **`001-decisiones-del-proyecto.md`** — qué quedó decidido: stack, alcance, dónde corre cada cosa. 30 segundos, y manda si algo choca.
2. **`002-requerimiento-desglosado.md`** — el texto en bruto troceado en actores, límites y dudas numeradas (D1, D2…). Se vuelve aquí cuando no se sabe de dónde salió un requisito.
3. **`sdd/00N-…md` (el principal)** — cómo se resuelve en conjunto. Se lee por secciones, no entero.
4. **`sdd/features/00N-….md`** — una por feature: el detalle del trozo que se va a implementar. Nunca antes del principal.

## El SDD principal, en este orden

- **§0 índice** — la tabla que dice dónde está cada cosa sin leerlo entero.
- **§1 resumen** — qué se documentó y qué fichas salieron.
- **§3 alcance** — lo de «fuera» es lo que más se discute: ahí está lo que NO se hace.
- **§5 requisitos funcionales** — RF-001…; detenerse solo en los que llevan cifras.
- **§6 no funcionales** — tema, RAM, estructura. Corto.
- **§9 arquitectura** — qué stack y qué se descartó.
- **§14 por confirmar** — las decisiones que faltan.
- **§15 qué apruebas** — la lista para dar el visto bueno.
- El resto (§7 datos, §8 interfaces, §10 compilación, §11 pruebas, §12 riesgos, §13 trazabilidad) es consulta: se abre cuando una ficha manda.

## Una ficha de feature, en este orden

Cabecera (qué RF cubre y a qué § apunta) · Objetivo · Actores · Flujo principal (aquí está el diseño) · Criterios de aceptación (lo que se convierte en pruebas).

## Trampas

- **Empezar por una ficha** sin el SDD: se lee el capítulo sin saber el libro.
- **Las «D» no son fallos:** son decisiones abiertas, cada una con su sitio para cerrarse. Ninguna impide leer.
- **Criterio sin comando no está verde:** si dice «manual» o «sin verificar», no se aprueba por buen aspecto.
- **Un RF que no aparece en ninguna ficha** es un hueco real de la documentación.
