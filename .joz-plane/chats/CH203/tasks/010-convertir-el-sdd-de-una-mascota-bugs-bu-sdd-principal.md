---
node: hp
cwd: .
depends_on: 009
plan_id: 008-convertir-el-sdd-de-una-mascota-bugs-bu
plan_step: sdd-principal
plan_total: 6
modo: documentar-requerimiento-sdd
timeout: 2700
---

# 010: Redactar el SDD principal

Rellena el cuerpo del SDD: qué es y por qué, alcance (dentro / fuera), requisitos funcionales numerados (RF-001 en adelante), requisitos no funcionales, modelo de datos, interfaces o API si aplica, decisiones de arquitectura (cada una con la alternativa descartada y el motivo) y riesgos. Cada requisito debe derivarse de algo que diga Convertir el SDD de «una mascota Bugs Bunny» en el de un MOTOR DE MASCOTAS de escritorio para Windows 11: catálogo de personajes por packs declarativos (Bugs Bunny primero; después otros como el burro de Shrek con sus propias acciones), varias mascotas simultáneas en pantalla, tamaño por mascota en cm (pequeño 5 · mediano 10 · grande hasta 20) ajustable desde el panel ⋮ de cada una, y arquitectura extensible a funciones futuras (p. ej. mensajes hablados por IA). Nombre de la app fuera de «BugsBunnyPet».

Nombre provisional (decisión D6, Jorge no lo ha confirmado): CompanionPets · carpeta %APPDATA%\CompanionPets · ejecutable CompanionPets.exe. Se usa en toda la documentación y, si Jorge elige otro, se cambia en una sola pasada.
Lo que cambia de fondo:
- La unidad deja de ser «la mascota» y pasa a ser «la instancia de un personaje»: N instancias simultáneas, cada una con personaje, posición, tamaño, ritmo y opacidad propios.
- Un personaje es un PACK declarativo (carpeta con manifest.json + sprites + definición de acciones y personalidad), no código: añadir personaje = añadir carpeta, sin recompilar. Las acciones típicas (parpadeo, zanahoria, mirar-reloj) son entradas del manifest.
- La personalidad de Bugs Bunny es la ya aprobada: quieto con brazos cruzados, respiración de pocos píxeles, parpadeo 3–7 s con ojo cerrado 120 ms, zanahoria cada 20–60 s masticada 1–2 s. No se toca.
- El tamaño se expresa al usuario en cm (pequeño 5, mediano 10, grande hasta 20) y se guarda como proporción de la altura de pantalla con equivalencia en cm; documentar la conversión, por qué (el DPI y el EDID del monitor mienten) y cómo se comprueba con una cifra.
- El panel ⋮ es POR MASCOTA (personaje, tamaño, ritmo, opacidad, quitar) y existe además un ajuste global mínimo (arranque con Windows, añadir mascota).
- Varias mascotas: documentar los dos caminos (una ventana por mascota / una ventana a pantalla completa con click-through) y decidir uno con su motivo y su coste; no dejarlo abierto.
- Extensibilidad: documentar el punto de extensión para una acción futura de tipo «hablar» SIN implementarla.
Requisitos no funcionales vigentes: tema oscuro del panel con contraste medido (WCAG AA 4,5:1 / 3:1), separación por responsabilidades y ~400 líneas por archivo, y RAM baja — el objetivo de reposo hay que redefinirlo por número de mascotas, no con la cifra de una sola.
NO implementar nada: solo documentación. o .joz-plane/contexto; lo que no se deduzca se marca «(por confirmar)» y nunca se inventa. Terminado cuando cada sección del índice tiene contenido real o un «(por confirmar)» explícito.
