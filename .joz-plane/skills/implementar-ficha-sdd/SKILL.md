---
name: implementar-ficha-sdd
description: Al implementar o modificar código que cubre una ficha SDD de .joz-plane/contexto/sdd/features/.
---

# Implementar una ficha SDD

Una ficha SDD es un contrato: dice qué construir, qué archivos tocar y cómo probarlo. No improvises fuera de ella.

## Antes de escribir código
1. Lee la ficha completa (`.joz-plane/contexto/sdd/features/{nnn}-{slug}.md`) y el índice del SDD.
2. Lista sus criterios de aceptación (CA-xxx-n): son tu definición de terminado.
3. Lista sus «Archivos planificados»: esos creas; si necesitas otro, di por qué.
4. Lee sus «Fuera de alcance»: eso NO se implementa.

## Reglas
- Cada requisito (RF-xxx) de la ficha → al menos una función o ruta que lo cumpla.
- Cada CA debe poder comprobarse con un comando literal; si no puedes, está a medias.
- Respeta el orden de migraciones (0001_users → 0002_games → 0003_hints → 0004_pencil_marks).
- No hardcodees secretos: van por envfile (`DATABASE_URL`, `SESSION_SECRET`).
- El servidor es la autoridad: errores, estado y validación se deciden en backend; el cliente solo pinta.

## Terminado cuando
- Corren las pruebas de la ficha y pasan.
- Se cumplen sus CA uno a uno.
