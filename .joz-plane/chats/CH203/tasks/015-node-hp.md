---
node: hp
cwd: /opt/fjoz/factory/prod/projects/JZ-WS018-PJ121-CH203-bugsbunny
origen: chat
---

# 015: node-hp

Cerrar en la documentación las 8 incógnitas abiertas del SDD (Q-02, Q-03, Q-04, Q-05, Q-06, Q-07, Q-09, Q-10). Jorge aprobó el 2026-12-14 la opción que se le propuso para cada una. Q-01 y Q-08 ya están cerradas: no las toques. NO cambies ninguna otra cifra ni decisión ya cerrada (D1, D2, D17, D19–D33).

Valores aprobados (texto exacto a dejar en la tabla de §17 del SDD y donde se repita la incógnita):
- Q-02 Umbrales de RAM: base ≤ 60 MB con cero mascotas; ≤ 40 MB por mascota; 10 mascotas en reposo ≤ 460 MB. Es el techo de diseño y queda firme tras la medición PT-11 en pc (que corrige la cifra si hace falta). Se mantiene el criterio de estabilidad ya escrito (no crecer más del 10 % en 8 h).
- Q-03 Arranque con Windows: clave Run de HKCU (HKCU\Software\Microsoft\Windows\CurrentVersion\Run). Sin permisos de administrador y reversible: al apagarlo se borra la entrada.
- Q-04 Versiones mínimas: Node 22 LTS · Rust estable con toolchain msvc · Visual Studio Build Tools 2022 (C++) · WebView2 el que trae Windows 11. Se fija «última LTS/estable» al instalar en pc.
- Q-05 Campos desconocidos del config.json: CONSERVAR (una versión futura que añada un campo no pierde datos). Lo comprueba PT-29.
- Q-06 Ruta del proyecto en pc: C:\Users\jorge\Documents\PJ\companion-pets
- Q-07 Clic vs. arrastre y hit-test: ≤ 4 px y ≤ 250 ms = clic; tolerancia +4 px sobre la silueta. Valores de partida, se ajustan midiendo con PT-23 en pc.
- Q-09 Los 20 cm en pantallas pequeñas: tope proporcional al 70 % del alto útil de la pantalla (en 1080 px da los 20 cm; en 768 px baja a ~14 cm).
- Q-10 nombre por mascota y acción «centrar»: SÍ al campo `nombre` por mascota (visible y editable en el panel ⋮); NO a la acción «centrar» (se descarta).

Archivos a revisar (y solo estos):
- .joz-plane/contexto/001-decisiones-del-proyecto.md
- .joz-plane/contexto/002-requerimiento-desglosado.md
- .joz-plane/contexto/sdd/008-convertir-el-sdd-de-una-mascota-bugs-bu.md
- .joz-plane/contexto/sdd/features/001-ventana-transparente-y-arrastre.md
- .joz-plane/contexto/sdd/features/002-animacion-y-sprites.md
- .joz-plane/contexto/sdd/features/003-configuracion-y-persistencia.md
- .joz-plane/contexto/sdd/features/004-empaquetado-y-arranque.md
- .joz-plane/contexto/sdd/features/005-catalogo-de-packs-de-personajes.md
(Ojo: verifica los nombres reales con `ls .joz-plane/contexto/sdd/features/` antes de editar; si un nombre no coincide, usa el que exista.)

Cambios:
1. En el SDD 008, §17 (tabla de incógnitas Q-xx): cada una de las 8 filas pasa a CERRADA el 2026-12-14 con el valor aprobado de arriba. Quita esas 8 de la lista de incógnitas abiertas (incluida la de §1 si las enumera). Deja Q-01 y Q-08 como ya estaban.
2. En las fichas afectadas, donde la incógnita aparezca como pendiente («por confirmar», «pendiente de Q-xx», «abierta», «provisional»), sustitúyela por el valor aprobado:
   - 004 empaquetado-y-arranque: Q-02, Q-03, Q-04
   - 003 configuracion-y-persistencia: Q-05, Q-10
   - 001 ventana-transparente-y-arrastre: Q-07, Q-09
   - 002 animacion-y-sprites: Q-10 (si aparece)
   - 005 catalogo-de-packs: solo si alguna de estas 8 aparece ahí
3. En 001-decisiones-del-proyecto.md y 002-requerimiento-desglosado.md: donde alguna de las 8 figure como pendiente o con opciones «A o B», déjala con la opción aprobada y la fecha 2026-12-14.
4. Añade una entrada corta al final de la sección de decisiones cerradas del SDD registrando las 8 aprobaciones por Jorge el 2026-12-14 (una línea cada una, con Q-xx y el valor).

PROHIBIDO: reescribir secciones enteras, refactorizar, tocar código (no hay código todavía), inventar cifras distintas de las de arriba. Para inspeccionar usa `grep -n` (por ejemplo `grep -n "Q-0[2-7]\|Q-09\|Q-10\|por confirmar\|pendiente" <archivo>`), edita con Edit cambios pequeños y localizados.

Terminado cuando este comando dé 0 líneas (ninguna de las 8 sigue abierta o pendiente):
`grep -rn "Q-0[2-7]\|Q-09\|Q-10" .joz-plane/contexto/ | grep -i "abierta\|por confirmar\|pendiente\|propuest\|opción a\|opción b"`

Informa en 5 líneas: archivos tocados, la salida del comando y si algo quedó pendiente.
