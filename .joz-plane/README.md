# .joz-plane — 001-INFO

Carpeta de JOZ-PLANE. Todo lo que el chat necesita para trabajar en este proyecto vive aquí,
para que la raíz quede solo con tus archivos. Se versiona con git (salvo lo que dice `.gitignore`):
al clonar el repo en otro nodo, un chat nuevo sobre la carpeta la encuentra y la usa tal cual.

| Ruta | Qué es |
|---|---|
| `chats/<CH>/` | Lo de cada chat, aunque varios compartan la carpeta: `RESUMEN.md` (para retomarlo; se actualiza solo), `tasks/` (especificaciones y logs de sus tareas) y `consolidados/`. |
| `STATE.md` | Resumen común de la carpeta (formato previo): se lee mientras un chat no tenga el suyo. |
| `PROYECTO.md` | Ficha del proyecto que mantiene la IA (stack, comandos, decisiones). |
| `reglas.md` | Reglas de la carpeta (prompt de nivel Carpeta). Se inyectan en cada tarea. |
| `config.json` | Solo lo propio del proyecto: checks, afterPull, clones, fijados (pins). Opcional. |
| `contexto/` | Documentación viva y memoria (sdd, docs, resúmenes). |
| `skills/` | Skills activas del chat, copiadas del catálogo. |

Las carpetas nacen cuando se usan. La configuración de agentes (CLAUDE.md, .claude/) no va aquí:
vive en la raíz y la administra el chat cuando ejecuta agentes.
