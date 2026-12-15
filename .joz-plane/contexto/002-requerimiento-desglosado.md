# Requerimiento desglosado — Motor de mascotas de escritorio (Windows 11)

Documento del paso 008 del plan `008-convertir-el-sdd-de-una-mascota-bugs-bu`.
Fija qué se pide, qué queda por decidir, el índice del SDD y la lista de features.
**No es el SDD** y no se redacta ninguna sección del SDD aquí.

Sustituye al desglose de la cadena 001 (que describía **una** mascota fija: Bugs Bunny).
Ese texto queda en el historial de git y lo que ya está aprobado (personalidad, tema oscuro,
empaquetado, ventana transparente) se conserva: esta cadena **amplía**, no reescribe.

Nombre de la app (D29/Q-01 **cerrada el 2026-12-14 por Jorge**): **CompanionPets** · `%APPDATA%\CompanionPets\` ·
`CompanionPets.exe`.

Alcance de la entrega: **solo documentación**. Ni una línea de código, ni proyecto Tauri,
ni sprites. La cadena termina en el SDD y espera aprobación de Jorge.

---

## 1. Qué se pide

### 1.1 El cambio de fondo

La unidad deja de ser «la mascota» y pasa a ser **la instancia de un personaje**:
N instancias a la vez, cada una con su personaje, posición, tamaño, ritmo y opacidad.
Un personaje deja de ser código y pasa a ser un **pack declarativo**: una carpeta con
`manifest.json`, sprites y la definición de sus acciones y su personalidad. Añadir un
personaje = añadir una carpeta, sin recompilar.

Consecuencia que manda sobre todo lo demás: **el SDD ya no documenta un conejo, documenta un
motor** con un catálogo. Bugs Bunny es el primer pack; el burro de Shrek es la prueba de que
el catálogo es genérico (trae sus propias acciones, no las de Bugs).

### 1.2 Actores

| Actor | Qué hace | Qué espera |
| --- | --- | --- |
| **Jorge (usuario único)** | Añade mascotas, elige personaje, las arrastra, ajusta tamaño en cm, ritmo y opacidad desde el ⋮ de cada una, quita las que no quiere | Que el escritorio se pueble de personajes sin volverse un circo ni comerse la máquina |
| **Cada instancia (una mascota en pantalla)** | Encarna un personaje con su personalidad, anima sus acciones, recuerda su sitio y su tamaño | Nada: es el objeto animado, no negocia |
| **El motor** | Descubre y valida packs, instancia personajes, programa acciones, persiste el estado | Arrancar y funcionar sin tocar el código al añadir un personaje |
| **Autor de packs (Jorge en el futuro)** | Crea una carpeta con `manifest.json` + sprites y la deja caer | Que funcione sin recompilar y que un pack mal formado no tumbe la app |
| **Windows 11 (SO anfitrión)** | Pinta N ventanas transparentes, las mantiene encima, lanza la app al iniciar sesión, guarda el JSON | Procesos discretos y de bajo consumo |

Sin red, sin cuentas, sin servidor, sin multiusuario. El pack se lee del disco local y **no ejecuta código**.

### 1.3 Acciones

**Del motor (al arrancar y en bucle):**

- M1. Descubrir los packs disponibles (incluidos los de fábrica) y validar cada `manifest.json`.
- M2. Reconstruir las instancias guardadas: personaje, posición, tamaño, ritmo, opacidad.
- M3. Programar las acciones de cada instancia según los rangos del pack y el ritmo propio.
- M4. Ignorar un pack inválido sin caerse, y decirlo en el panel global.

**Del usuario sobre una instancia:**

- U1. Arrastrarla y soltarla en cualquier punto (incluido otro monitor).
- U2. Abrir su ⋮ y cambiar **personaje**, **tamaño en cm**, **ritmo**, **opacidad**, o **quitar** esa mascota.
- U3. Que todos esos valores sobrevivan a cerrar y volver a abrir la app.

**Del usuario sobre el conjunto (panel global mínimo):**

- U4. **Añadir mascota** (elegir personaje del catálogo) y **arrancar con Windows**. Nada más.

**De la app:**

- W1. Una ventana transparente, sin bordes ni barra de título, por cada instancia.
- W2. Ventana siempre encima, conmutable.
- W3. Zonas transparentes que **no bloqueen clics** de lo que hay debajo.
- W4. Persistir todo en un JSON versionado en `%APPDATA%`.
- W5. Cerrarse del todo al salir (sin proceso zombi).

**Del autor de un pack:**

- P1. Declarar en el manifest: identidad, tamaño nativo, pivote, y una lista de acciones con sus frames, su duración y cada cuánto se disparan.
- P2. Declarar la personalidad como datos (poses y tiempos), no como código.

### 1.4 Datos

**Dos archivos, uno del usuario y uno de cada pack.**

**(a) `%APPDATA%\CompanionPets\config.json`** — estado del usuario, **siempre con `schema_version`**.

| Campo | Tipo | Origen |
| --- | --- | --- |
| `schema_version` | entero | migraciones |
| `arranque_con_windows` | booleano | U4 |
| `instancias[]` | lista de objetos | U1–U3 |
| `instancias[].id` | string estable (uuid) | U1 |
| `instancias[].personaje` | string (`pack.id`) | U2 |
| `instancias[].x`, `.y` | entero (px de pantalla) + `monitor` | U1 |
| `instancias[].tamano_cm` | decimal 5–20 | U2 |
| `instancias[].proporcion_alto` | decimal (0–1, derivado de cm) | U2 |
| `instancias[].ritmo` | `lento` \| `normal` \| `rapido` | U2 |
| `instancias[].opacidad` | decimal 0,3–1,0 | U2 |
| `instancias[].siempre_encima` | booleano | U2, W2 |

**(b) `packs/<slug>/manifest.json`** — contrato del personaje (detalle en D21).

| Campo | Tipo | Para qué |
| --- | --- | --- |
| `format_version` | entero | que el motor sepa leer packs viejos |
| `id`, `nombre`, `autor`, `descripcion` | string | catálogo y panel |
| `tamano_nativo_px` | objeto (alto/base) | el tamaño real del dibujo, sin el cual el cm miente |
| `pivote` | objeto (x, y 0–1) | punto por el que se cuelga y se arrastra |
| `acciones[]` | lista | `id`, `tipo`, `sprite`/frames, `duracion_frame_ms`, `cada_min_s`/`cada_max_s`, `veces` |
| `personalidad` | objeto | pose base, respiración, tiempos propios |

**Datos que no existen:** telemetría, red, cuentas, base de datos, logs de usuario.

### 1.5 Límites

**Funcionales (lo que el motor hace y no hace):**

- El motor **no ejecuta código de un pack**: solo lee JSON y PNG. Un manifest con scripts se rechaza.
- Un personaje **no puede traer acciones que el motor no sepa reproducir**; si el manifest pide algo desconocido, esa acción se ignora y se avisa en el panel global.
- La personalidad de Bugs Bunny **no se toca**: quieto con brazos cruzados, respiración de pocos píxeles, parpadeo cada 3–7 s con el ojo cerrado 120 ms, zanahoria cada 20–60 s masticada 1–2 s (D17, cerrada por Jorge).
- La acción futura de tipo «hablar» **se documenta como punto de extensión y no se implementa** (D28).
- Nada de editor de sprites, tienda, cuentas, nube ni reacciones a eventos del escritorio.

**Técnicos y de plataforma:**

- Windows 11 exclusivamente. Linux/macOS fuera.
- Tauri (frontend web + cascarón Rust). Ejecutable de referencia 5–10 MB; con catálogo y varios packs, la cifra se redefine una vez medido.
- N ventanas transparentes, sin decoración, con always-on-top conmutable y **click-through en las zonas sin dibujo**.
- RAM objetivo **por número de mascotas**, no con la cifra de una sola (D25).
- Separación por responsabilidades (ventana / instancias / catálogo / animación / persistencia) y archivos bajo ~400 líneas.
- Panel en **tema oscuro** con contraste medido (WCAG AA 4,5:1 texto normal, 3:1 texto grande y controles). Regla del workspace, no del texto; es RNF obligatorio.
- Sin firma digital: aviso de antivirus/SmartScreen la primera vez.
- Un pack se lee del disco; **ningún pack se descarga**.

**De proceso:**

- Sin código de la app. Solo especificación, fichas y criterios.
- El SDD se redacta en **hp** (esta carpeta); la implementación y las pruebas corren en **pc** (Windows 11).
- Las fichas pasan de 4 a 5: entra «catálogo de personajes» como responsabilidad propia; las otras cuatro se amplían conservando lo aprobado.
- Lo que no se deduzca del texto se marca «(por confirmar)»; no se inventa.

---

## 2. Decisiones que no se deducen del texto

### 2.1 Estado de las decisiones de la cadena 001

| # | Tema | Estado en esta cadena |
| --- | --- | --- |
| D1 | Stack | **Confirmada**: Tauri. El tamaño del ejecutable sigue siendo el argumento |
| D2 | Sprites PNG + sprite sheet | **Vigente** y ahora es la base del pack |
| D3 | Dónde vive el ⋮ | **Cambia**: hay un ⋮ **por mascota** y además un panel global mínimo (D26) |
| D4 / D5 | Ritmo | **Cambia de alcance**: el ritmo es **por instancia**, no global |
| D6 | Nombre de la app | **Cerrada el 2026-12-14 por Jorge**: CompanionPets (pasó a D29) |
| D7 | Multi-monitor | **Vigente y ampliada**: cada instancia puede vivir en otro monitor (D30) |
| D8 | Tamaño en px | **Superada**: el tamaño se expresa en **cm** y se guarda como proporción (D23) |
| D9 | Opacidad 0,3–1,0, panel opaco | **Vigente**, ahora por instancia |
| D10 | Arrastrar vs clic | **Vigente**, por ventana/instancia |
| D11 | Salir y cierre | **Vigente** |
| D12 | Arranque con Windows | **Vigente**; es ajuste **global**, no por mascota. Mecanismo cerrado el 2026-12-14 por Jorge (Q-03): clave `Run` de HKCU (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`), sin administrador y reversible |
| D13 | Siempre encima por defecto | **Vigente** (y conmutable, ahora por instancia) |
| D14 | Solo español | **Vigente** |
| D15 | Cómo se verifica en pc | **Vigente**; ruta del proyecto cerrada el 2026-12-14 por Jorge (Q-06): `C:\Users\jorge\Documents\PJ\companion-pets` |
| D17 | Parpadeo 3–7 s / zanahoria 20–60 s | **Cerrada por Jorge**, requisito firme |

### 2.2 Decisiones nuevas (numeradas, con recomendación)

Cada una lleva opciones y mi recomendación; ninguna se deja «abierta» en el SDD salvo que se marque así.

| # | Decisión | Opciones | Recomendación |
| --- | --- | --- | --- |
| **D18** | Qué identifica a una instancia | id opaco (uuid) / índice en la lista / nombre puesto por el usuario | **uuid interno** + `nombre` visible opcional, **visible y editable en el panel ⋮** (cerrado el 2026-12-14 por Jorge, Q-10; la acción «centrar» se descarta). El índice se rompe al quitar una mascota del medio |
| **D19** | **Una ventana por mascota o una ventana a pantalla completa con click-through** | **(A)** una `WebviewWindow` transparente por instancia, dimensionada al dibujo · **(B)** una sola ventana a pantalla completa que pinta todas y se hace click-through por zonas | **A**. Motivo: cada mascota es dueña de su posición, tamaño, opacidad y z-order con las APIs de ventana, quitarla es cerrar su ventana y el fallo de una no arrastra a las demás. **Coste declarado**: WebView2 abre un proceso de render por ventana (a medir, orden de 20–40 MB por mascota) y hay que resolver el hit-test de las esquinas transparentes (W3). **B** ahorra RAM por mascota pero pinta toda la pantalla en cada frame, compite con el compositor por el always-on-top completo y obliga a resolver a mano el recorte de clics de N formas: más caro de construir y más frágil |
| **D20** | De dónde salen los packs | embebidos en el ejecutable / carpeta junto al `.exe` / `%APPDATA%\CompanionPets\packs\` | **Los dos últimos**: `packs/` junto al ejecutable para los de fábrica (Bugs) y la carpeta de usuario para los que Jorge añada después; se leen ambas, con prioridad al usuario si el `id` coincide |
| **D21** | Esquema del `manifest.json` | mínimo libre / contrato cerrado con `format_version` | **Contrato cerrado y versionado**: `format_version`, `id`, `nombre`, `autor`, `tamano_nativo_px`, `pivote`, `acciones[]`, `personalidad`. Sin `format_version` el pack se rechaza |
| **D22** | Las acciones: tipos conocidos o genéricas | **(A)** el motor conoce `parpadeo`, `zanahoria`, `mirar-reloj` · **(B)** cada acción es «animación + cuándo se dispara» y el `tipo` es informativo | **B**. Es lo único que permite que el burro de Shrek traiga acciones que a Bugs no se le ocurrieron, sin recompilar. El tipado solo añade valor cuando alguna acción necesita lógica de motor (hoy ninguna) |
| **D23** | Cómo se pasa de cm a píxeles | guardar píxeles / guardar proporción de la altura de pantalla / guardar cm y recalcular | **Guardar las dos cosas**: `tamano_cm` (lo que entiende Jorge) y `proporcion_alto` (lo que usa la app). Regla: `px_visibles = proporcion_alto × alto_útil_pantalla_px` y `cm = px_visibles × 2,54 / 96`. Se usa **96 ppp lógicos** como referencia porque el DPI real y el EDID del monitor mienten: Windows puede no saber el tamaño físico del panel y lo que reporta cambia con la escala. Guardar la proporción evita que la mascota se salga de la pantalla al cambiar de monitor. **Comprobación con cifra**: 10 cm ⇒ 10 × 96 / 2,54 = **378 px** de alto en pantalla útil de 1080 px ⇒ `proporcion_alto = 0,35`; se verifica midiendo el PNG renderizado (±2 px) y recalculando el cm. Si Jorge mueve la mascota a un monitor de otra resolución, el cm cambia y la proporción no: **eso es deliberado** y se dice en el SDD |
| **D24** | El control de tamaño | solo presets 5 / 10 / 20 / slider continuo 5–20 / los dos | **Presets + slider 5–20 cm en pasos de 1 cm**, con 5 y 10 marcados. El preset da el gesto rápido; el slider, el ajuste fino |
| **D25** | Cuántas mascotas y cuánta RAM | sin límite / techo fijo / techo configurable | **Techo de 10 instancias**, declarado y avisado en el panel; RAM objetivo a medir en dos puntos: **1 mascota en reposo** y **10 mascotas en reposo**, expresadas como «base + N × por-mascota». La cifra de la cadena 001 (una sola) se retira |
| **D26** | El panel global mínimo | bandeja del sistema / ventana de ajustes / menú del ⋮ de cualquier mascota | **Bandeja del sistema** con dos entradas: «Añadir mascota» y «Arrancar con Windows». Con 0 mascotas (todas quitadas) es la única puerta que queda, así que la bandeja no es opcional |
| **D27** | Cambiar de personaje a una mascota existente | quitarla y añadir otra / cambiarlo desde su ⋮ | **Cambiarlo desde el ⋮**, conservando posición, tamaño y opacidad; el ritmo y las acciones pasan a las del pack nuevo |
| **D28** | El punto de extensión «hablar» | no documentarlo / documentar solo el hueco / documentar el contrato | **Documentar el contrato sin implementar**: una acción de `tipo: "speak"` con `texto`, `voz`, `duracion_max_s`, y un **puerto** `ProveedorDeVoz` con una única implementación nula (`nula` = no habla). El SDD dice qué firma tendría y qué NO se construye: ni TTS, ni IA, ni micrófono |
| **D29** | Nombre definitivo (antes D6) | CompanionPets / otro | **Cerrada el 2026-12-14 por Jorge: CompanionPets.** Arrastra `%APPDATA%\CompanionPets\`, `CompanionPets.exe` y la entrada de arranque |
| **D30** | N instancias y varios monitores | recordar solo x/y / recordar monitor + x/y | **Monitor + x/y por instancia**. Al desconectar un monitor, esas mascotas se recolocan en el primario y **no se pierde la posición original** |
| **D31** | Packs de terceros | ignorarlos / aceptarlos solo en la carpeta de usuario / con validación estricta | **Solo carpeta de usuario, con validación**: si el manifest está mal, el pack no se lista y el panel global muestra «pack descartado: motivo». Nunca bloquea el arranque |
| **D32** | Z-order entre mascotas | orden de creación / arrastrar trae al frente / z-order persistido | **Arrastrar trae al frente**, sin persistir el orden: se reordena solo al usarlas |
| **D33** | Migración del JSON | empezar de cero / `schema_version` con migración | **`schema_version` desde el día uno** y una migración trivial `v1 → v2` documentada. Sin usuarios todavía, pero el JSON ya existe de la cadena 001 y un archivo viejo no puede tumbar el arranque |

---

## 3. Índice de secciones del SDD

Un solo SDD que **amplía** el de la cadena 001 (sin reescribir lo aprobado).
Archivo: `.joz-plane/contexto/sdd/` — el del índice sigue siendo **el archivo único** de esa carpeta;
si el nombre arrastra «una-mascota», se renombra con `git mv` en el paso 009 y se actualizan los enlaces
(el nombre del archivo es el del tema, no el id del plan).

| § | Sección | Qué entra |
| --- | --- | --- |
| 0 | Índice | enlaces a todas las secciones y a las 5 fichas |
| 1 | Resumen de una página | qué es el motor, para qué, qué features salen |
| 2 | Qué es y por qué | de una mascota fija a un motor con catálogo; la personalidad como dato |
| 3 | Alcance | 3.1 dentro · 3.2 fuera (no-objetivos, incluida «hablar» no implementado) |
| 4 | Actores y casos de uso | Jorge, instancia, motor, autor de packs, Windows |
| 5 | **Conceptos y vocabulario** (nueva) | personaje · pack · instancia · acción · tamaño en cm · proporción |
| 6 | Requisitos funcionales | RF-001…: packs, instancias, tamaño en cm, panel por mascota, panel global, persistencia, click-through |
| 7 | Requisitos no funcionales | RNF-TEMA · RNF-RAM **por número de mascotas** · RNF-ESTRUCTURA · RNF-TAMANO · RNF-PLATAFORMA · RNF-ACCESIBILIDAD · RNF-RENDIMIENTO (CPU en reposo con N mascotas) |
| 8 | Modelo de datos | `config.json` versionado con `instancias[]` · `manifest.json` del pack · **conversión cm ↔ proporción con su cifra** (D23) |
| 9 | Interfaces | ventana por mascota (arrastre, ⋮, hit-test) · panel ⋮ por mascota · panel global de bandeja · IPC frontend ↔ cascarón. Sin API de red |
| 10 | Arquitectura | multiventana (D19 con su coste) · carga y validación de packs · motor de acciones · **puntos de extensión** · módulos y el techo de ~400 líneas |
| 11 | **Catálogo de personajes y contrato del pack** (nueva) | `manifest.json` campo a campo, validación, errores, pack de Bugs incluido, el burro de Shrek como prueba del contrato |
| 12 | **Extensión futura «hablar»** (nueva) | contrato de la acción `speak` y el puerto `ProveedorDeVoz`; qué NO se construye (D28) |
| 13 | Empaquetado y ejecución en pc | build en pc, `.exe`/`.msi`, paquete de packs, arranque con Windows, antivirus |
| 14 | Plan de pruebas | qué es comando, qué es acción manual concreta, y cómo se mide la RAM por mascota |
| 15 | Riesgos | click-through y ventanas transparentes en Windows · RAM con N ventanas · always-on-top frente a pantalla completa · packs mal formados · nombre de la app a medio camino |
| 16 | Trazabilidad: frase del requerimiento → dónde se cubre | tabla obligatoria del paso 012 |
| 17 | Por confirmar y decisiones previas a implementar | las D que sigan abiertas al cierre |
| 18 | Qué revisa y aprueba Jorge | el puñado de decisiones que él debe firmar |

Lo que **no** aparece en el índice: base de datos, API HTTP, autenticación, tienda de packs, TTS.

---

## 4. Lista de features (5 fichas)

Las cuatro de la cadena 001 se conservan con su número y su nombre (ampliar, no reescribir);
la quinta es nueva.

| # | Slug | Qué cubre | Requisitos que arrastra |
| --- | --- | --- | --- |
| 001 | `ventana-transparente-y-arrastre` | **Ampliada**: una ventana transparente **por instancia**, sin bordes, siempre encima conmutable, arrastrable, **click-through en las zonas sin dibujo**, posición recordada por instancia y monitor | U1, W1, W2, W3, D19, D30 |
| 002 | `animacion-y-sprites` | **Ampliada**: el motor reproduce las **acciones declaradas en el pack** (frames, duración, cada cuánto) con el ritmo de la instancia; la personalidad de Bugs Bunny intacta (D17) | M3, P2, D4, D5, D22 |
| 003 | `configuracion-y-persistencia` | **Ampliada**: N instancias en un `config.json` versionado · panel ⋮ **por mascota** (personaje, tamaño cm, ritmo, opacidad, quitar) · **panel global mínimo** en bandeja (añadir mascota, arrancar con Windows) · tema oscuro medido | U2, U3, U4, W4, D9, D18, D24, D26, D27, D33 |
| 004 | `empaquetado-y-arranque` | **Ampliada**: build en pc, `.exe`/`.msi`, paquete de packs junto al ejecutable, nombre definitivo de la app, arranque con Windows, aviso de antivirus, **RAM medida con 1 y con 10 mascotas** | M1, W5, D25, D29 |
| 005 | `catalogo-de-packs-de-personajes` | **Nueva**: el pack como carpeta (`manifest.json` + sprites + acciones + personalidad), descubrimiento en las dos rutas, validación y rechazo con motivo, catálogo en el panel global, pack de Bugs Bunny incluido y el burro de Shrek como prueba de que el contrato es genérico | M1, M2, M4, P1, P2, D20, D21, D22, D31 |

**Por qué 5 y no 7:** una responsabilidad por ficha y no un detalle por ficha. El tamaño en cm,
el ritmo y la opacidad son campos del panel (003), no features. La extensión «hablar» es una
sección del SDD (§12), no una ficha: no se implementa. Anclar esto a cinco ficheros es lo que
mantiene el coste bajo.

---

## 5. Lo que queda desalineado y se corrige en los pasos siguientes

No se toca aquí (esta tarea escribe un solo documento), pero queda anotado para que no se pierda:

- `.joz-plane/contexto/001-decisiones-del-proyecto.md`: su línea «Qué es» sigue diciendo *una* mascota; queda obsoleta y se corrige en el cierre.
- `.joz-plane/contexto/003-como-leer-el-sdd.md`: el orden de lectura ya no menciona el catálogo ni las decisiones nuevas.
- `.joz-plane/contexto/glosario.md`: faltan **pack**, **instancia**, **acción** y **proporción de alto**.
- El SDD de la cadena 001 habla en todo su cuerpo de `BugsBunnyPet` y de una sola mascota: el barrido del nombre provisional va en el paso 010, y la tabla de trazabilidad en el 012.
