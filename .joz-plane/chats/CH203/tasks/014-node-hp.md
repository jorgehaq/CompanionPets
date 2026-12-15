---
node: hp
cwd: /opt/fjoz/factory/prod/projects/JZ-WS018-PJ121-CH203-bugsbunny
origen: chat
---

# 014: node-hp

Cerrar la incógnita Q-01 (nombre definitivo de la app) en la documentación del SDD: Jorge aprobó el 2026-12-14 que la app se llama CompanionPets (carpeta %APPDATA%\CompanionPets, ejecutable CompanionPets.exe). El nombre ya se usa en toda la documentación como provisional: ahora deja de ser decisión abierta y queda firme. NO tocar ninguna otra decisión ni ninguna otra cifra.

Archivos a revisar (y solo estos):
- .joz-plane/contexto/001-decisiones-del-proyecto.md
- .joz-plane/contexto/002-requerimiento-desglosado.md
- .joz-plane/contexto/sdd/008-convertir-el-sdd-de-una-mascota-bugs-bu.md
- .joz-plane/contexto/sdd/features/001-ventana-transparente-y-arrastre.md
- .joz-plane/contexto/sdd/features/003-configuracion-y-persistencia.md
- .joz-plane/contexto/sdd/features/004-empaquetado-y-arranque.md

Cambios:
1. Donde aparezca CompanionPets marcado como provisional, propuesto o por confirmar (por ejemplo «(provicional)», «(decisión D6, Jorge no lo ha confirmado)», «por confirmar» junto al nombre), déjalo como decidido el 2026-12-14 por Jorge. Si el texto ya dice CompanionPets sin marca, no lo toques.
2. En el SDD 008, §17 (tabla de Q-xx): la fila de Q-01 pasa a CERRADA el 2026-12-14 con el valor CompanionPets; quita Q-01 de la lista de incógnitas abiertas. En la lista de §1 donde enumere incógnitas, quita Q-01.
3. En las demás tablas/decisiones donde figure D6 o el nombre como pendiente, márcalo cerrado con el valor CompanionPets.

PROHIBIDO: leer el archivo entero más de 2 veces; para inspeccionar usa grep -n (por ejemplo `grep -n -i "companionpets\|Q-01\|por confirmar\|provisional" <archivo>`). Usa Edit para cambios pequeños. Sin refactorizar ni reescribir secciones enteras.

Terminado cuando el siguiente comando no muestre Q-01 abierta:
`grep -rn "Q-01\|CompanionPets" .joz-plane/contexto/ | grep -i "abierta\|por confirmar\|provicional\|propuest"` → 0 líneas que digan que Q-01 sigue abierta o que el nombre está por confirmar.

Informa en 5 líneas: qué archivos cambiaste, la salida del comando y si algo quedó pendiente.
