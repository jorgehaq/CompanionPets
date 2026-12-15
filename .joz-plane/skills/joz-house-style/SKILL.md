---
name: joz-house-style
description: Siempre que escribas código, commits o documentación en cualquier proyecto de Jorge.
---

# Estilo de la casa

## 1. Comentarios en español, y explican el PORQUÉ

No lo que hace la línea —eso se lee— sino la decisión: qué alternativa se descartó y por qué,
o qué se rompió la última vez. Un comentario que repite el código es ruido.

En la app de un proyecto, además, comentarios CORTOS: una línea, el porqué. La historia, las fechas y
los números de plan van en git y en `.joz-plane/contexto/`, no en el código: un archivo con más comentario que
código se paga en cada lectura de cada agente.

## 2. TypeScript estricto

Nada de `any` en frontera pública. Un tipo que describe lo que de verdad llega vale más que
uno que describe lo que te gustaría que llegara.

## 3. Commits semánticos, sin firmas

`feat:`, `fix:`, `docs:`, `refactor:`, `chore:`. **Sin atribución de agente**: ni
`Co-Authored-By`, ni firmas, ni emojis. El cuerpo lleva el `plan_id` cuando viene de un plan.

## 4. Rutas de salida del SDD

    context/sdd/SYSTEM_MAP.md        arquitectura viva
    context/sdd/features/NNN-*.md    micro-fichas por funcionalidad
    context/docs/diagnostics/NNN-*   diagnósticos, con evidencia real
    context/docs/plans/NNN-*         planes atómicos, con rollback por etapa
    context/rawdata/                 historia inmutable: NUNCA se edita

## 5. Diagnóstico antes que arreglo

No adivines. Backend: `curl`, `docker logs`, `psql`. Frontend: un script de Playwright que
saque por consola SOLO cifras (`computed styles`, `bounding boxes`). Prohibido volcar el DOM
entero o hacer capturas indiscriminadas: inunda el contexto y no explica nada.

## 6. Contenedores

`restart: unless-stopped`. Puertos publicados en `127.0.0.1`, nunca en `0.0.0.0`: el acceso
va por Tailscale. Un Postgres por proyecto, en contenedor; ninguno nativo en el nodo.

## 7. Errores hacia la persona

En español, diciendo qué pasó y qué hacer. El texto crudo de una librería se guarda en el log
y se enseña plegado, no como mensaje principal.
