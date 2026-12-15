# Leer un SDD de JOZ-PLANE

Un SDD se lee del archivo más general al más concreto, y en `.joz-plane/contexto/` ese orden es fijo: decisiones → desglose → SDD principal → fichas.

## El orden, archivo por archivo

1. **`001-decisiones-del-proyecto.md`** — qué quedó decidido: stack, alcance, dónde corre cada cosa. 30 segundos, y manda si algo choca.
2. **`002-requerimiento-desglosado.md`** — el texto en bruto troceado en actores, límites y dudas numeradas (D1, D2…). Se vuelve aquí cuando no se sabe de dónde salió un requisito.
3. **`sdd/00N-…md` (el principal)** — cómo se resuelve en conjunto. Se lee por secciones, no entero. Cuando el SDD se rehace, el número cambia: hoy es el `008-`.
4. **`sdd/features/00N-….md`** — una por feature: el detalle del trozo que se va a implementar. Nunca antes del principal.

## El SDD principal, en este orden

- **Resumen de la cadena** — una página al principio del índice: qué es, qué salió y qué falta decidir. Es lo primero.
- **§0 índice** — la tabla que dice dónde está cada cosa sin leerlo entero.
- **§1 resumen** — qué se documentó y qué fichas salieron.
- **§3 alcance** — lo de «fuera» es lo que más se discute: ahí está lo que NO se hace.
- **§6 requisitos funcionales** — RF-001…; detenerse solo en los que llevan cifras.
- **§7 no funcionales** — tema, RAM, estructura. Corto.
- **§17 por confirmar** — las decisiones que faltan, numeradas Q-01…
- **§18 qué apruebas** — la lista para dar el visto bueno.
- De consulta, se abren cuando una ficha manda: **§14**, **§15**, **§16 trazabilidad** y **§19 cierre de la cadena**.

## Una ficha de feature, en este orden

Cabecera (qué RF cubre y a qué § apunta) · Objetivo · Actores · Flujo principal (aquí está el diseño) · Criterios de aceptación (lo que se convierte en pruebas).

Hay una ficha por **responsabilidad**, no por detalle: ventana y arrastre · animación y sprites · configuración y persistencia · empaquetado · catálogo de packs. Que el tema crezca (otro personaje, varias mascotas) no añade fichas si no añade responsabilidad.

## Trampas

- **Empezar por una ficha** sin el SDD: se lee el capítulo sin saber el libro.
- **Las «Q» (antes «D») no son fallos:** son decisiones abiertas, cada una con su sitio para cerrarse. Ninguna impide leer.
- **Criterio sin comando no está verde:** si dice «manual» o «sin verificar», no se aprueba por buen aspecto.
- **Un RF que no aparece en ninguna ficha** es un hueco real de la documentación.
- **Los § cambian al ampliar el SDD:** el índice bueno es el de `003-como-leer-el-sdd.md`, no la memoria.
