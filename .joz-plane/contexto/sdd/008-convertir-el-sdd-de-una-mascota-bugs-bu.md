# SDD — Motor de mascotas de escritorio para Windows 11 (CompanionPets)

> Estado: **cerrado** (pasos 010–013). Las secciones 1–19 tienen cuerpo, las cinco fichas están enlazadas y
> §16 recorre el requerimiento frase por frase con sus huecos y contradicciones cerrados. No se implementa nada
> hasta que Jorge apruebe (§18); las incógnitas de §17 quedaron cerradas el 2026-12-14. El cierre de la cadena está en §19.
> Nombre de la app: **CompanionPets** (D29/Q-01, decidido el 2026-12-14 por Jorge). `%APPDATA%\CompanionPets\`,
> ejecutable `CompanionPets.exe`.
> Fuentes: [requerimiento desglosado](../002-requerimiento-desglosado.md) (actores, acciones M/U/W/P, dudas
> D1–D33) y [decisiones del proyecto](../001-decisiones-del-proyecto.md).
> La especificación anterior de la cadena 001 («una mascota Bugs Bunny») **no se pierde**: vive como
> referencia en [`../../chats/CH203/obras/sdd-cadena-001/`](../../chats/CH203/obras/sdd-cadena-001/).

## Resumen de la cadena (qué es este documento y qué sale de él)

**Qué se documentó.** La especificación, sin una línea de código, de **CompanionPets**: un motor de mascotas de
escritorio para Windows 11. Personajes animados sobre el escritorio en ventanas transparentes, sin bordes,
siempre encima, arrastrables y que no roban el foco. El cambio de alcance respecto de la cadena 001 es de fondo:
allí se especificaba **un** Bugs Bunny; aquí se especifica un **motor** con **catálogo de personajes** y
**N mascotas a la vez**. La unidad ya no es la mascota sino la **instancia** (un personaje + posición, monitor,
tamaño, ritmo y opacidad), y un personaje ya no es código sino un **pack**: una carpeta con `manifest.json` y
sprites PNG que el motor valida y reproduce. Añadir un personaje es añadir una carpeta.

**Para qué sirve.** Para que Jorge pueda tumbar decisiones caras (nombre, coste de la multiventana, tamaño en
cm, el hueco de «hablar») **antes** de que exista implementación, y para que quien implemente en el nodo `pc`
tenga contrato, modelo de datos y criterios de aceptación sin tener que adivinarlos. Es también el registro de
lo que se descartó y por qué, para no volver a discutirlo.

**Qué features salieron (5 fichas).** Se pasó de cuatro a cinco responsabilidades porque el **catálogo de
personajes** dejó de ser un detalle de la configuración y pasó a ser dueño de su propio contrato:

| # | Ficha | Qué cubre |
|---|---|---|
| 001 | [ventana-transparente-y-arrastre](features/001-ventana-transparente-y-arrastre.md) | Ventana por instancia, click-through, arrastre 1:1, posición recordada por monitor |
| 002 | [animacion-y-sprites](features/002-animacion-y-sprites.md) | Reproducir las acciones que declara el pack con el ritmo de la instancia; personalidad de Bugs intacta |
| 003 | [configuracion-y-persistencia](features/003-configuracion-y-persistencia.md) | `config.json` versionado con `instancias[]`, ⋮ por mascota, panel global mínimo, tema oscuro medido |
| 004 | [empaquetado-y-arranque](features/004-empaquetado-y-arranque.md) | Build en pc, `.exe`/`.msi`, arranque con Windows, RAM con 1 y con 10 mascotas |
| 005 | [catalogo-de-packs-de-personajes](features/005-catalogo-de-packs-de-personajes.md) | El pack como carpeta declarativa: descubrimiento, validación, rechazo con motivo, catálogo y dos packs de prueba |

**Lo que quedó «(por confirmar)» y que Jorge cerró el 2026-12-14** — detalle y valor de cada una en §17:

- **Q-02 · Los umbrales de RAM** (base, por mascota, total con 10): cerrada el 2026-12-14 — base ≤ 60 MB con cero mascotas, ≤ 40 MB por mascota, 10 mascotas en reposo ≤ 460 MB (techo de diseño; PT-11 en pc corrige la cifra si hace falta).
- **Q-03 · Arranque con Windows**: cerrada el 2026-12-14 — clave `Run` de HKCU (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`), sin permisos de administrador y reversible: al apagarlo se borra la entrada.
- **Q-04 · Versiones mínimas**: cerrada el 2026-12-14 — Node 22 LTS · Rust estable con toolchain `msvc` · Visual Studio Build Tools 2022 (C++) · WebView2 el que trae Windows 11; se fija «última LTS/estable» al instalar en pc.
- **Q-05 · Campos desconocidos** del `config.json`: cerrada el 2026-12-14 — se conservan (una versión futura que añada un campo no pierde datos); lo comprueba PT-29.
- **Q-06 · La ruta del proyecto en pc**, fuera de la SSoT: cerrada el 2026-12-14 — `C:\Users\jorge\Documents\PJ\companion-pets`.
- **Q-07 · Umbrales de clic vs. arrastre** y tolerancia del hit-test: cerrada el 2026-12-14 — ≤ 4 px y ≤ 250 ms = clic; tolerancia +4 px sobre la silueta. Valores de partida, se ajustan midiendo con PT-23 en pc.
- **Q-08 · El nombre del archivo del SDD** — cerrada en el paso 013: se conserva el slug del plan (ver §19).
- **Q-09 · Los 20 cm en pantallas pequeñas**: cerrada el 2026-12-14 — tope proporcional al 70 % del alto útil de la pantalla (en 1080 px da los 20 cm; en 768 px baja a ~14 cm).
- **Q-10 · Dos campos que el JSON acepta y el panel no ofrece**: cerrada el 2026-12-14 — SÍ al campo `nombre` por mascota (visible y editable en el panel ⋮); NO a la acción «centrar» (se descarta).

**Y lo que Jorge firma en §18**, que es la puerta real: la instancia como unidad, el nombre, la personalidad de
Bugs como contenido del pack, el coste de la multiventana, el tamaño en cm y que «hablar» queda fuera.

**Sin código.** Esta cadena termina aquí: no hay implementación ni vista previa, porque todavía no hay app que
arrancar. Lo que sigue, si Jorge aprueba, es implementar en `pc` ficha por ficha, empezando por 005 (el contrato
del pack) y 001 (la ventana).

## 0. Índice

### 0.1 Secciones del SDD

| § | Sección | Qué entra | Estado |
|---|---|---|---|
| — | [Resumen de la cadena](#resumen-de-la-cadena-qué-es-este-documento-y-qué-sale-de-él) | Una página: qué se documentó, para qué, las 5 features y lo que falta decidir | redactado |
| 1 | [Resumen de una página](#1-resumen-de-una-página) | Qué es el motor, para qué y qué fichas salen | redactado |
| 2 | [Qué es y por qué](#2-qué-es-y-por-qué) | De una mascota fija a un motor con catálogo; la personalidad como dato | redactado |
| 3 | [Alcance](#3-alcance) | 3.1 dentro · 3.2 fuera, con el motivo de cada no-objetivo | redactado |
| 4 | [Actores y casos de uso](#4-actores-y-casos-de-uso) | Jorge, instancia, motor, autor de packs, Windows | redactado |
| 5 | [Conceptos y vocabulario](#5-conceptos-y-vocabulario) | personaje · pack · instancia · acción · tamaño en cm · proporción | redactado |
| 6 | [Requisitos funcionales](#6-requisitos-funcionales) | RF-001 … RF-035 | redactado |
| 7 | [Requisitos no funcionales](#7-requisitos-no-funcionales) | RNF-TEMA · RNF-RAM por número de mascotas · RNF-ESTRUCTURA · RNF-TAMANO · RNF-PLATAFORMA · RNF-ACCESIBILIDAD · RNF-RENDIMIENTO · RNF-ROBUSTEZ · RNF-PRIVACIDAD | redactado |
| 8 | [Modelo de datos](#8-modelo-de-datos) | `config.json` versionado con `instancias[]` · `manifest.json` del pack · conversión cm ↔ proporción (D23) | redactado |
| 9 | [Interfaces](#9-interfaces) | ventana por mascota · panel ⋮ por mascota · panel global de bandeja · IPC. Sin API de red | redactado |
| 10 | [Arquitectura](#10-arquitectura) | multiventana (D19) · carga y validación de packs · motor de acciones · puntos de extensión · módulos | redactado |
| 11 | [Catálogo de personajes y contrato del pack](#11-catálogo-de-personajes-y-contrato-del-pack) | `manifest.json` campo a campo, validación, errores, pack de Bugs, el burro de Shrek como prueba | redactado |
| 12 | [Extensión futura «hablar»](#12-extensión-futura-hablar) | contrato de la acción `speak` y el puerto `ProveedorDeVoz`; qué NO se construye (D28) | redactado |
| 13 | [Empaquetado y ejecución en pc](#13-empaquetado-y-ejecución-en-pc) | build en pc, `.exe`/`.msi`, paquete de packs, arranque con Windows, antivirus | redactado |
| 14 | [Plan de pruebas](#14-plan-de-pruebas) | qué es comando, qué es acción manual y cómo se mide la RAM por mascota | redactado |
| 15 | [Riesgos](#15-riesgos) | click-through y ventanas transparentes · RAM con N ventanas · always-on-top · packs mal formados · nombre a medio camino | redactado |
| 16 | [Trazabilidad](#16-trazabilidad--frase-del-requerimiento--dónde-se-cubre) | frase del requerimiento → dónde se cubre, con huecos, descartes y contradicciones cerradas | redactado |
| 17 | [Por confirmar](#17-por-confirmar-y-decisiones-previas-a-implementar) | las diez incógnitas y su estado; todas cerradas | redactado |
| 18 | [Qué revisa y aprueba Jorge](#18-qué-revisa-y-aprueba-jorge) | las decisiones que él debe firmar | redactado |
| 19 | [Cierre de la cadena](#19-cierre-de-la-cadena) | qué se entregó, qué se conservó de la cadena 001 y qué se corrigió al ampliar el alcance | redactado |

Lo que **no** aparece en el índice: base de datos, API HTTP, autenticación, tienda de packs, TTS.

### 0.2 Fichas de feature (5)

| # | Ficha | Qué cubre |
|---|---|---|
| 001 | [ventana-transparente-y-arrastre](features/001-ventana-transparente-y-arrastre.md) | Una ventana transparente **por instancia**, sin bordes, siempre encima conmutable, arrastrable, click-through, posición recordada por instancia y monitor |
| 002 | [animacion-y-sprites](features/002-animacion-y-sprites.md) | El motor reproduce las **acciones declaradas en el pack** con el ritmo de la instancia; personalidad de Bugs intacta |
| 003 | [configuracion-y-persistencia](features/003-configuracion-y-persistencia.md) | N instancias en un `config.json` versionado · panel ⋮ **por mascota** · panel global mínimo · tema oscuro medido |
| 004 | [empaquetado-y-arranque](features/004-empaquetado-y-arranque.md) | Build en pc, `.exe`/`.msi`, paquete de packs, arranque con Windows, antivirus, RAM con 1 y con 10 mascotas |
| 005 | [catalogo-de-packs-de-personajes](features/005-catalogo-de-packs-de-personajes.md) | El pack como carpeta declarativa, descubrimiento en las dos rutas, validación y rechazo con motivo, catálogo, pack de Bugs y el burro de Shrek |

### 0.3 Fuentes

- [Requerimiento desglosado](../002-requerimiento-desglosado.md) · [Decisiones del proyecto](../001-decisiones-del-proyecto.md) · [Cómo leer el SDD](../003-como-leer-el-sdd.md) · [Glosario](../glosario.md).
- Requerimiento en bruto: `../../chats/CH203/consolidados/001-Mascota Bugs Bunny en Windows.md`.
- Especificación anterior (cadena 001): [`../../chats/CH203/obras/sdd-cadena-001/`](../../chats/CH203/obras/sdd-cadena-001/).

## 1. Resumen de una página

**Qué se documenta.** El motor de una app de escritorio para **Windows 11** que pone **personajes animados
sobre el escritorio**: ventanas transparentes, sin bordes, siempre encima, arrastrables, que no roban el foco.
La diferencia con la cadena 001 es de fondo: allí se especificaba **un** Bugs Bunny; aquí se especifica un
**motor** con un **catálogo de personajes** y **N mascotas a la vez**.

**La unidad ya no es «la mascota», es la instancia.** Cada mascota en pantalla es una **instancia** de un
**personaje**, y lleva sus propios valores: personaje, posición, monitor, tamaño, ritmo y opacidad. Se pueden
tener hasta diez a la vez, cada una con su ⋮. Quitar una es cerrar su ventana, no tocar a las demás.

**Un personaje es un pack, no código.** Un pack es una carpeta con `manifest.json` + sprites PNG. Declara su
identidad, su tamaño nativo, su pivote, sus acciones (qué se dibuja, cuánto dura cada frame, cada cuánto se
dispara) y su personalidad. **Añadir un personaje = añadir una carpeta, sin recompilar.** El motor solo lee
JSON y PNG: un pack no ejecuta código. Bugs Bunny es el primer pack; el burro de Shrek es la prueba de que el
contrato es genérico, porque trae acciones que a Bugs no se le ocurrieron.

**El tamaño se pide en centímetros** (pequeño 5 · mediano 10 · grande hasta 20), con presets y un slider
continuo, desde el ⋮ de cada mascota. Por dentro se guarda como **proporción de la altura de pantalla**, con
su equivalencia en cm; el porqué y la cifra están en §8.4.

**Bugs Bunny no cambia.** Su personalidad sigue siendo requisito firme: quieto con los brazos cruzados,
respiración de pocos píxeles, parpadeo cada 3–7 s con el ojo cerrado 120 ms y zanahoria cada 20–60 s masticada
1–2 s (D17, cerrada por Jorge). Lo que cambia es que ahora eso **se declara en un manifest** en lugar de estar
escrito en el código.

**Qué sale de esta cadena.** Un SDD (estas secciones) y **cinco fichas de feature**:

| Ficha | De qué es dueña |
|---|---|
| **001 · Ventana y arrastre** | Que cada mascota se vea pintada en el escritorio, se mueva pegada al cursor, deje pasar los clics y vuelva donde estaba |
| **002 · Animación** | Que el motor reproduzca las acciones del pack con el ritmo de la instancia |
| **003 · Configuración y persistencia** | El ⋮ de cada mascota, el panel global de la bandeja, el tema oscuro medido y el `config.json` versionado |
| **004 · Empaquetado y arranque** | Que salga un `.exe` de 5–10 MB, arranque con Windows y aguante diez mascotas sin ahogar la máquina |
| **005 · Catálogo de packs** | El pack como carpeta declarativa: descubrimiento, validación, rechazo con motivo, catálogo y los dos packs de prueba |

- **Stack:** Tauri (frontend web + cascarón Rust), ejecutable de 5–10 MB (§10).
- **Multiventana:** una `WebviewWindow` transparente por instancia (D19), con su coste declarado en RAM.
- **RNF obligatorios:** tema oscuro con contraste medido (§7 RNF-TEMA), separación por responsabilidades con
  archivos bajo ~400 líneas (RNF-ESTRUCTURA), RAM expresada **por número de mascotas** (RNF-RAM).
- **Qué no es:** ni red, ni cuentas, ni nube, ni tienda de packs, ni voz (la acción «hablar» se documenta como
  hueco y **no se implementa**, §12).
- **Quién lo implementa y lo prueba:** el nodo **pc** (Windows 11), con rutas de pc (§13). El SDD se escribe y
  se versiona en **hp**.

## 2. Qué es y por qué

Una mascota de escritorio es un personaje que ocupa la pantalla sin pedir nada: no abre ventanas, no notifica,
no interrumpe. Su valor no está en la función sino en la **compañía y el ritmo**: pausas largas, cara de
espera, impaciencia contenida. Sin ese ritmo es un monigote que se mueve; con él es Bugs Bunny.

**Por qué se pasa de una mascota a un motor.** La cadena 001 resolvía un caso concreto —un conejo, un juego de
ajustes, un JSON plano— con el personaje escrito dentro de la app. Ese diseño se agota en el primer personaje
nuevo: cada personaje obligaría a tocar código, recompilar y volver a probar, y dos mascotas en pantalla
obligarían a duplicar la configuración entera. El requerimiento cambia la pregunta: no «¿cómo pinto a Bugs?»,
sino «¿qué tiene que saber el motor para pintar a cualquier personaje, y cuántos a la vez?».

La respuesta son tres cosas, y son las que mandan sobre el resto del documento:

1. **El personaje es dato, no código.** Un pack declarativo (`manifest.json` + sprites). El motor no sabe qué
   es Bugs Bunny: sabe leer un manifest, validarlo y reproducir las acciones que declara. La personalidad del
   conejo —brazos cruzados, respiración, parpadeo, zanahoria— pasa a ser **contenido del pack**, con las
   mismas cifras aprobadas.
2. **La instancia es la unidad de estado.** Nada de configuración global del personaje: cada mascota tiene su
   personaje, su posición, su monitor, su tamaño, su ritmo y su opacidad. Dos Bugs distintos en pantalla son
   dos instancias del mismo pack con valores distintos, y eso tiene que funcionar sin casos especiales.
3. **Lo global se reduce al mínimo.** Solo dos cosas son del conjunto: **arrancar con Windows** y **añadir
   mascota**. Todo lo demás vive en el ⋮ de la mascota que se va a tocar. Con cero mascotas, la bandeja del
   sistema es la única puerta que queda, y por eso no es opcional.

**Lo que no cambia.** La app sigue siendo de fondo, abierta todo el día, sin red, sin cuentas, sin telemetría.
Sigue siendo Tauri por tamaño y RAM. Sigue siendo Windows 11 exclusivamente. Y la personalidad de Bugs sigue
siendo la que Jorge aprobó (D17): si al implementar hubiera que sacrificar algo, se sacrifica el catálogo
antes que el ritmo del conejo.

**Extensibilidad declarada.** El requerimiento pide una arquitectura extensible a funciones futuras, con el
ejemplo de mensajes hablados por IA. Lo que se hace aquí es **reservar el hueco con su contrato** (§12): una
acción de tipo `speak` y un puerto `ProveedorDeVoz` con una única implementación nula. No se construye ni TTS,
ni IA, ni micrófono. Un hueco documentado cuesta cero; un hueco improvisado después cuesta rehacer el motor de
acciones.

## 3. Alcance

### 3.1 Dentro

**Catálogo y packs**
- Descubrimiento de packs en dos rutas (`packs/` junto al ejecutable y `%APPDATA%\CompanionPets\packs\`), con
  prioridad del usuario cuando el `id` coincide (D20).
- Contrato cerrado y versionado del `manifest.json` con `format_version` (D21, §11).
- Validación estricta: un pack mal formado **no se lista**, se dice el motivo en el panel global y **nunca
  bloquea el arranque** (D31).
- Acciones genéricas: cada acción es «animación + cuándo se dispara»; el `tipo` es informativo (D22).
- Pack de Bugs Bunny incluido de fábrica, con su personalidad intacta.
- El burro de Shrek como segundo pack de prueba, con acciones propias.

**Instancias**
- N instancias simultáneas, cada una independiente, con **techo de 10** declarado y avisado (D25).
- Identidad por `id` opaco (uuid) más un `nombre` visible opcional (D18), editable en el panel ⋮ (Q-10, cerrada el 2026-12-14).
- Añadir mascota eligiendo personaje del catálogo; cambiar de personaje sin perder posición, tamaño ni
  opacidad (D27); quitar una mascota sin tocar a las demás.
- Posición, monitor, tamaño, ritmo y opacidad **por instancia**; arrastrar trae al frente (D32).

**Ventana**
- Una ventana transparente, sin decoración ni sombra, por instancia (D19).
- Siempre encima conmutable por instancia.
- Click-through en las zonas sin dibujo: los píxeles transparentes del PNG no capturan el clic.
- Arrastre 1:1 con el cursor; memoria de posición con monitor, y recolocación si el monitor desaparece (D30).

**Configuración**
- Panel **⋮ por mascota**: nombre, personaje, tamaño en cm, ritmo, opacidad, siempre encima, quitar.
- Panel **global mínimo** en la bandeja del sistema: añadir mascota y arrancar con Windows (D26).
- Tamaño en cm con presets 5 / 10 / 20 y slider continuo 5–20 en pasos de 1 cm (D23, D24); el máximo en una
  pantalla pequeña es el 70 % de su alto útil (Q-09, cerrada el 2026-12-14).
- Persistencia en un `config.json` versionado, con `schema_version` desde el día uno y migración documentada
  (D33), escritura atómica y respaldo del archivo corrupto.
- Tema oscuro con contraste medido (RNF-TEMA).

**Operación**
- Arranque con Windows conmutable, que **revierte** su entrada al desactivarse.
- Salida limpia: sin proceso zombi ni icono huérfano en la bandeja.
- Instancia única de la app.
- Cero red.
- Empaquetado a `.exe` / `.msi`, instalación por usuario sin administrador, sin firma digital.
- Ejecución y pruebas en el nodo **pc**.

**Documentación:** este SDD, 5 fichas y el plan de pruebas (§14).

### 3.2 Fuera (no-objetivos)

| No-objetivo | Motivo |
|---|---|
| **Voz, TTS o IA conversacional** | El requerimiento pide dejar el hueco, no la función. Se documenta el contrato en §12 y **no se implementa** (D28). Construirlo ahora obliga a elegir proveedor, credenciales y red, y todo eso está fuera del alcance de la app |
| **Tienda, descarga o instalador de packs** | El pack se lee del disco y punto. Una tienda trae red, cuentas, versiones y confianza en contenido de terceros: otro producto |
| **Editor de sprites o de packs** | El autor de packs usa un editor de imágenes y un editor de texto. Un editor dentro de la app es una segunda app |
| **Otros sistemas operativos** | Windows 11 x64 es el único objetivo. Linux y macOS no se prueban; que el código quede portable no es criterio de aceptación |
| **Red, cuentas, nube, sincronización, telemetría, actualizaciones automáticas** | Cero peticiones salientes, y eso es criterio verificable (RF-029) |
| **Backend, app móvil, versión web publicada** | Es una app de escritorio local; no hay servicio que sirva |
| **Reacciones a eventos del escritorio** (hora, notificaciones, clics externos, ventanas activas) | Convierte el motor en un vigilante del sistema: permisos, consumo y una superficie de fallos nueva. El personaje se anima solo, con su ritmo |
| **Temas claros, i18n o selector de idioma** | Regla del workspace: tema oscuro. Interfaz solo en español |
| **Firma digital / cuenta de desarrollador** | Se distribuye sin firmar; SmartScreen avisa la primera vez y se documenta |
| **Ganar a apps a pantalla completa exclusiva (juegos, vídeo)** | Límite del SO, no de la app. Se documenta en el README |
| **Gestión avanzada de escritorios virtuales o DPI mixtos** | Se guarda monitor + x/y y se recoloca; lo que haga Windows con el DPI se acepta y se prueba, no se corrige |
| **Límite de instancias distinto de 10, o límite configurable** | Un techo fijo y avisado es más simple y suficiente para un usuario. Se puede subir cambiando una constante, pero no se ofrece en la UI |
| **Persistencia en base de datos o en el Registro** | Un JSON versionado es inspeccionable, respaldable y migrable. El Registro es mal sitio para configuración de usuario (solo se usa la clave `Run` para el arranque) |
| **Acción «centrar» en el panel ⋮** | Descartada por Jorge el 2026-12-14 (Q-10): la posición se recuerda siempre (RF-016) y la app recoloca sola si el monitor desaparece |

## 4. Actores y casos de uso

| Actor | Qué hace | Qué espera |
|---|---|---|
| **Jorge (usuario único)** | Añade mascotas, elige personaje, las arrastra, ajusta tamaño en cm, ritmo y opacidad desde el ⋮ de cada una, quita las que no quiere | Que el escritorio se pueble de personajes sin volverse un circo ni comerse la máquina |
| **Cada instancia (una mascota en pantalla)** | Encarna un personaje con su personalidad, anima sus acciones, recuerda su sitio y su tamaño | Nada: es el objeto animado, no negocia |
| **El motor** | Descubre y valida packs, instancia personajes, programa acciones, persiste el estado | Arrancar y funcionar sin tocar el código al añadir un personaje |
| **Autor de packs (Jorge en el futuro)** | Crea una carpeta con `manifest.json` + sprites y la deja caer | Que funcione sin recompilar y que un pack mal formado no tumbe la app |
| **Windows 11 (SO anfitrión)** | Pinta N ventanas transparentes, las mantiene encima, lanza la app al iniciar sesión, guarda el JSON | Procesos discretos y de bajo consumo |

**Casos de uso**

- **CU-01 Arranque en frío.** Jorge abre la app → el motor descubre y valida packs → reconstruye las instancias
  guardadas donde estaban → todas empiezan a animarse solas. Sin splash, sin diálogo, sin bienvenida. Si no hay
  ninguna instancia guardada, arranca con **una** instancia del pack de fábrica y el icono en la bandeja.
- **CU-02 Colocar una mascota.** Jorge la arrastra → la suelta → la posición y el monitor se guardan al soltar
  → al reiniciar aparece donde la dejó. La mascota arrastrada pasa al frente de las demás.
- **CU-03 Ajustar una mascota.** Jorge abre el ⋮ de **esa** mascota → cambia personaje, tamaño en cm, ritmo u
  opacidad → ve el cambio en vivo, sin afectar a las otras → cierra el panel. Cada cambio se persiste.
- **CU-04 Poblar el escritorio.** Jorge abre la bandeja → «Añadir mascota» → elige personaje del catálogo →
  aparece una instancia nueva, cerca del centro, con los valores por defecto. Repite hasta el techo de 10.
- **CU-05 Cambiar de personaje sin mover nada.** Jorge abre el ⋮ de una mascota → elige otro personaje → el
  dibujo y las acciones cambian; posición, tamaño y opacidad se conservan; el ritmo y las acciones pasan a las
  del pack nuevo (D27).
- **CU-06 Despedir una mascota.** Jorge abre el ⋮ → «Quitar esta mascota» → esa ventana desaparece y las demás
  siguen igual. Si era la última, la app sigue viva y solo queda la bandeja (D26).
- **CU-07 Convivencia.** Jorge trabaja en el navegador o el editor con las mascotas encima; si estorban, baja
  la opacidad de una, la arrastra a un borde o apaga su «siempre encima». El resto no se entera.
- **CU-08 Salir.** Jorge sale desde la bandeja → el proceso termina entero (visible en el Administrador de
  tareas) y no queda icono huérfano.
- **CU-09 Autor de packs.** Jorge copia una carpeta a `%APPDATA%\CompanionPets\packs\` → reabre la app → el
  personaje aparece en el catálogo, sin recompilar. Si la carpeta está mal, el panel global dice qué pack se
  descartó y por qué, y todo lo demás funciona igual.
- **CU-10 Datos rotos.** El JSON se corrompe o se edita a mano con basura → la app arranca con valores por
  defecto, guarda copia del archivo malo y no se cuelga.

## 5. Conceptos y vocabulario

| Término | Qué es | Dónde se ve |
|---|---|---|
| **Personaje** | La identidad de un dibujo animado: Bugs Bunny, el burro de Shrek. Es **contenido**, no código. Su definición completa vive en un pack | El catálogo del panel global y el ⋮ de cada mascota lo listan por su `nombre` |
| **Pack** | La carpeta que define un personaje: `manifest.json` + sprites. Es la unidad que se copia para añadir un personaje | `packs/bugs-bunny/`, `%APPDATA%\CompanionPets\packs\shrek-donkey\` |
| **`manifest.json`** | El contrato del pack: identidad, tamaño nativo, pivote, acciones y personalidad. Versionado con `format_version` | Dentro de cada carpeta de pack (§11) |
| **Instancia** | Una mascota concreta en pantalla: un personaje **más** su estado (posición, monitor, tamaño, ritmo, opacidad, siempre encima). Es la unidad de configuración y de persistencia | Una fila de `instancias[]` en `config.json`; una ventana; un ⋮ |
| **Acción** | Una animación del pack con su disparador: qué frames, cuánto dura cada uno, cada cuánto se repite y cuántas veces. El `tipo` es informativo (D22) | El manifest, y en pantalla cuando se reproduce |
| **Acción base** | La pose que ocupa la mayor parte del tiempo (Bugs: quieto con los brazos cruzados). Es una acción marcada en el manifest | Lo que se ve casi siempre |
| **Ritmo** | Multiplicador por instancia de los intervalos de las acciones (lento · normal · rápido) | El segmentado del ⋮ |
| **Tamaño en cm** | Lo que Jorge elige: cuántos centímetros de alto ocupa el personaje en pantalla. Presets 5 / 10 / 20 y slider 5–20 en pasos de 1 cm | El slider del ⋮, en centímetros |
| **Proporción de alto** | Cómo se guarda ese tamaño por dentro: fracción de la altura útil de pantalla (0–1). Es lo que hace que cambiar de monitor no saque a la mascota de la pantalla | `proporcion_alto` en `config.json`; no se muestra |
| **Altura útil de pantalla** | Alto en píxeles del área de trabajo del monitor (sin la barra de tareas, sin la escala de Windows aplicada dos veces) | Se calcula al arrancar y al cambiar de monitor |
| **Tamaño nativo** | Los píxeles reales del dibujo del pack (`tamano_nativo_px`). Sin él, el cm miente: el motor no sabría qué escalar | El manifest; el motor lo usa para escalar sin deformar |
| **Pivote** | El punto del dibujo por el que se cuelga y se arrastra, en fracción del ancho/alto (0–1) | El manifest; define dónde queda «el suelo» del personaje |
| **Click-through** | Dejar pasar el clic a la ventana de detrás cuando el píxel es transparente | Se nota al intentar pulsar algo que está debajo de la mascota |
| **Panel ⋮** | El panel de ajustes de **una** mascota | El botón ⋮ sobre el personaje, arriba a la derecha |
| **Panel global** | El menú del icono de la bandeja: añadir mascota y arrancar con Windows | El icono junto al reloj |
| **`config.json`** | El estado del usuario: ajustes globales e `instancias[]`. Versionado con `schema_version` | `%APPDATA%\CompanionPets\config.json` |
| **Puerto `ProveedorDeVoz`** | El hueco por donde entraría la voz en el futuro. Hoy solo tiene la implementación `nula` | §12. No se ve en pantalla |

Dos precisiones que evitan confusiones de implementación:

- **Personaje ≠ instancia.** Dos instancias del mismo pack son dos mascotas distintas con vidas separadas.
  Quitar una no cambia el pack ni la otra.
- **Pack ≠ instalación.** Un pack no se instala ni se registra: se copia una carpeta. El motor lo descubre al
  arrancar. Borrar la carpeta quita el personaje del catálogo, no la app.

## 6. Requisitos funcionales

Convención: cada RF es una **acción observable**. «Criterio» es lo que se mira; cómo se verifica y si es
comando o manual está en §14 y en la ficha correspondiente.

### 6.1 Packs y catálogo

| ID | Requisito | Criterio de aceptación |
|---|---|---|
| **RF-001** | El motor descubre los packs de las dos rutas al arrancar: `packs/` junto al ejecutable (fábrica) y `%APPDATA%\CompanionPets\packs\` (usuario). Si dos packs comparten `id`, gana el de usuario (D20). | Copiar un pack válido a la carpeta de usuario y reabrir → aparece en el catálogo. Copiar uno de usuario con el mismo `id` que el de fábrica → se usa el de usuario, y el catálogo muestra una sola entrada de ese personaje. |
| **RF-002** | Todo pack se valida contra el contrato de §11. Un pack inválido **no se lista**, se registra el motivo y el resto de packs y la app funcionan igual (D31). | Poner una carpeta con un `manifest.json` roto → la app arranca, el catálogo no lo muestra y el panel global dice «pack descartado: <id o carpeta> — <motivo>». |
| **RF-003** | El catálogo se ofrece en el panel global y en el ⋮ de cada instancia, con el `nombre` de cada personaje y una miniatura de su acción base. | «Añadir mascota» lista todos los packs válidos con nombre y miniatura; no aparece ningún pack descartado. |
| **RF-004** | El pack **no ejecuta código**: el motor solo lee JSON y PNG. Un manifest con scripts, binarios o rutas fuera de la carpeta del pack se rechaza. | Un manifest con una clave `script` o un `sprite` con `..\` en la ruta → el pack se descarta con motivo (RF-002) y no se reproduce nada. |
| **RF-005** | Las acciones son genéricas: el motor reproduce cualquier acción declarada (frames, duración por frame, intervalo entre disparos, veces) sin conocer su nombre ni su `tipo` (D22). | Un pack de prueba con tres acciones de nombres inventados se reproduce completo, sin tocar código. |
| **RF-006** | Una acción cuyo `tipo` el motor no reconoce **no tumba el pack**: se ignora esa acción y el panel global avisa. | Un pack con una acción `tipo: "speak"` (hoy desconocida) se carga; el personaje se anima con las demás y el panel global dice qué acción se ignoró y por qué. |

### 6.2 Instancias

| ID | Requisito | Criterio de aceptación |
|---|---|---|
| **RF-007** | Se pueden tener **N instancias simultáneas** del mismo o de distintos personajes, independientes entre sí, con techo declarado de **10** (D25). Al intentar la once → no se crea y se avisa en el panel global. | Con 10 mascotas en pantalla, cada una se arrastra, se ajusta y se quita sin afectar a las demás. La número 11 no se crea y el panel global lo dice con texto. |
| **RF-008** | Cada instancia tiene `id` opaco estable (uuid) y un `nombre` visible opcional (D18). El índice en la lista nunca se usa como identidad. | Quitar la mascota del medio de la lista → las demás conservan su configuración y su posición; ningún ajuste se «corre» a la de al lado. |
| **RF-009** | Añadir mascota: desde el panel global, eligiendo personaje del catálogo. La nueva instancia aparece con valores por defecto y sin tapar exactamente a otra. | Añadir tres mascotas → aparecen las tres, con posición por defecto distinta entre ellas, y las tres se ven. |
| **RF-010** | Cambiar de personaje desde el ⋮ de una instancia conserva posición, monitor, tamaño y opacidad; el ritmo y las acciones pasan a las del pack nuevo (D27). | Cambiar Bugs por el burro en una mascota de 15 cm al 70 % de opacidad → sigue en el mismo sitio, a 15 cm y al 70 %; se anima con las acciones del burro. |
| **RF-011** | Quitar una mascota la elimina de la pantalla y del `config.json`, sin tocar a las demás. Si era la última, la app **sigue viva** y queda la bandeja (D26). | Quitar una mascota → desaparece su ventana y su fila del JSON; las otras siguen animándose. Quitar la última → el proceso sigue corriendo y el icono de la bandeja sigue ahí. |
| **RF-012** | Arrastrar una mascota la trae al frente de las demás; el z-order no se persiste (D32). | Con tres mascotas solapadas, arrastrar la de atrás la deja delante; al reabrir la app el orden puede ser otro y ninguna configuración cambia. |

### 6.3 Ventana, posición y tamaño

| ID | Requisito | Criterio de aceptación |
|---|---|---|
| **RF-013** | Una ventana por instancia, **transparente, sin bordes, sin barra de título y sin sombra del SO** (D19). | El escritorio y las ventanas de detrás se ven a través del área vacía; no hay marco ni sombra; el rect de la ventana coincide con el del contenido. |
| **RF-014** | **Click-through por píxel**: donde el PNG es transparente, el clic pasa a la ventana de detrás. Solo el cuerpo del personaje, el ⋮ y el panel abierto son interactivos. | Con una ventana debajo de la mascota, pulsar en una esquina transparente activa la ventana de detrás y **no** abre el panel. |
| **RF-015** | Arrastre 1:1: clic izquierdo sostenido sobre el cuerpo mueve la ventana pegada al cursor, sin salto ni desplazamiento relativo; al soltar, se queda donde está. | Arrastrar 200 × 120 px → la ventana se desplaza 200 × 120 (±1 px) y no cambia de tamaño. |
| **RF-016** | Memoria de posición: la instancia vuelve a su `x`, `y` y monitor al reabrir. Con el monitor desconectado, se recoloca en el primario y **no se pierde la posición original** (D30). | Mover, salir, reabrir → mismas coordenadas (±0 px). Desconectar el monitor → la mascota aparece en el primario; al reconectarlo, vuelve a su sitio. |
| **RF-017** | **Tamaño en cm por instancia**: presets 5 / 10 / 20 y slider continuo 5–20 en pasos de 1 cm; afecta al tamaño del personaje en pantalla, no a la calidad del dibujo (D23, D24). | Mover el slider de 10 a 15 → el alto visible pasa de ≈378 px a ≈567 px en una pantalla de 1080 px útiles; se mide el PNG renderizado (±2 px) y se recalcula el cm (§8.4). |
| **RF-018** | Cambiar de resolución o de monitor **no** cambia el tamaño elegido en cm de forma descontrolada: se conserva la **proporción** y se recalcula el cm. La diferencia se muestra al usuario en el ⋮. | Mover una mascota de 10 cm de una pantalla de 1080 px a una de 1440 px útiles → la proporción no cambia; el ⋮ dice el cm resultante, y la mascota no se sale de la pantalla. |
| **RF-019** | **Siempre encima conmutable por instancia**, encendido por defecto. | Con la opción activa, la mascota queda por encima del navegador y del editor al solaparse; al apagarla, queda detrás. Apagar una no cambia a las demás. |
| **RF-020** | **Ritmo por instancia**: lento · normal · rápido, un solo control que escala a la vez los intervalos de todas las acciones de esa mascota. | En «rápido» aumentan los eventos de esa mascota; en «lento» bajan; las otras mascotas no cambian de ritmo. |
| **RF-021** | **Opacidad por instancia** entre 0,3 y 1,0 en pasos de 0,05, sin afectar al panel, que siempre es opaco. | Bajar la opacidad de una mascota la vuelve translúcida; el panel abierto conserva su opacidad y su legibilidad. |

### 6.4 Animación

| ID | Requisito | Criterio de aceptación |
|---|---|---|
| **RF-022** | El motor reproduce las acciones del pack **según los rangos del manifest y el ritmo de la instancia**: cada cuánto se dispara (aleatorio dentro del rango), cuánto dura cada frame y cuántas veces se repite. | Con el manifest de Bugs en ritmo normal, en 60 s se cuentan entre 8 y 20 parpadeos y, en 3 min, entre 3 y 9 eventos de zanahoria; ninguno con el ojo cerrado más de ~200 ms y cada zanahoria de 1–2 s. |
| **RF-023** | La **personalidad de Bugs Bunny es requisito firme** (D17, cerrada por Jorge): pose base quieto con brazos cruzados, respiración de pocos píxeles (±1–2 px), parpadeo cada 3–7 s con el párpado cerrado 120 ms, zanahoria cada 20–60 s masticada 1–2 s. Esos valores los declara **su pack**, y el pack de fábrica los trae exactamente así. | El manifest de fábrica declara `cada_min_s: 3` / `cada_max_s: 7` para el parpadeo con `duracion_frame_ms: 120` en el frame de ojo cerrado, y `20` / `60` con 1–2 s de masticación para la zanahoria. Se comprueba en el JSON **y** en pantalla (§14). |
| **RF-024** | La respiración se desactiva si el sistema tiene «reducir animaciones» activo; el parpadeo y la zanahoria **se mantienen**. | Con «reducir animaciones» activo, el personaje sigue visible, sin balanceo, y sigue parpadeando y comiendo. |
| **RF-025** | La animación no se recalcula por frame a 60 fps con un bucle de JavaScript propio: los sprites avanzan por CSS/temporizadores declarados; un personaje con modelo Rive lo dibuja el runtime de Rive con su propio bucle, y sigue prohibido `requestAnimationFrame` a mano (RNF-RENDIMIENTO). | En reposo, el consumo de CPU del conjunto se mantiene en el umbral de RNF-RENDIMIENTO medido con `Get-Counter`; no hay `requestAnimationFrame` a mano en el código propio (el que use el runtime de Rive no cuenta). |
| **RF-035** | **Estímulos**: la state machine de un modelo Rive recibe inputs (trigger, booleano, número) desde TypeScript; un agente o un temporizador puede dispararlos. | Con un pack con `rive`, disparar un input desde TypeScript (p. ej. el trigger «mira») cambia lo que se ve en pantalla según la state machine; sin input, la mascota sigue en reposo. |

### 6.5 Configuración, persistencia y operación

| ID | Requisito | Criterio de aceptación |
|---|---|---|
| **RF-026** | **Panel ⋮ por mascota** con siete controles: nombre, personaje, tamaño en cm, ritmo, opacidad, siempre encima, y la acción «Quitar esta mascota». Se abre con clic corto sobre el cuerpo o con el botón ⋮. | El panel de una mascota muestra los siete controles, todos con etiqueta textual; no aparece ningún ajuste de otra mascota. |
| **RF-027** | **Panel global mínimo** en la bandeja del sistema con dos entradas propias: «Añadir mascota» y «Arrancar con Windows», más «Salir» (RF-032). Ningún otro ajuste. | El icono de la bandeja abre un menú con exactamente esas tres entradas —dos de ajuste y «Salir»— y desde ahí se añade una mascota. |
| **RF-028** | **Arranque con Windows** conmutable; al activarlo se crea la entrada de inicio de sesión y al desactivarlo **desaparece**, sin dejar entrada huérfana. | Activar → reiniciar sesión → aparece. Desactivar → reiniciar sesión → no aparece y no queda entrada en el registro ni en el Programador de tareas. |
| **RF-029** | **Cero red**: el proceso no abre conexiones salientes (ni telemetría, ni comprobación de actualizaciones, ni fuentes remotas). | `Get-NetTCPConnection` filtrado por el PID de la app durante 5 min → cero conexiones salientes establecidas. |
| **RF-030** | **Persistencia versionada**: todo el estado vive en `%APPDATA%\CompanionPets\config.json` con `schema_version`, `instancias[]` y los ajustes globales. Escritura **atómica** (`.tmp` + rename) y nunca en cada frame: se escribe al cambiar un valor y al soltar un arrastre. | Cambiar cualquier ajuste, cerrar y reabrir → el valor se mantiene y el JSON en disco lo refleja. Durante 60 s sin tocar nada, la fecha de modificación del JSON no cambia. |
| **RF-031** | **Recuperación**: si el JSON está corrupto, ilegible o con valores fuera de rango, la app arranca con valores por defecto, deja copia `config.json.bak-<timestamp>` y sigue. Si no hay permisos de escritura, funciona en memoria y avisa una vez. | Corromper el JSON a mano → reabrir → arranca con valores por defecto sin error visible y existe ≥ 1 `.bak-*`. |
| **RF-032** | **Salir** cierra el proceso entero, sin diálogo de confirmación y sin dejar icono ni ventana huérfana. La única puerta es la bandeja: el ⋮ de una mascota no ofrece ajustes globales (§9.2). | Tras «Salir», la app no aparece en el Administrador de tareas y no queda icono en la bandeja. |
| **RF-033** | **Instancia única**: si la app ya corre, un segundo lanzamiento no crea otra mascota; las ventanas existentes se traen al frente **sin robar el foco**. | Lanzar el `.exe` dos veces → sigue habiendo un solo proceso y las mismas mascotas. |
| **RF-034** | **No roba el foco** al arrancar: las ventanas aparecen sin activarse y el teclado se queda donde Jorge estaba escribiendo. El panel sí toma el foco al abrirse. | Con el Bloc de notas en primer plano, arrancar la app → el proceso con el foco sigue siendo el Bloc de notas. |

**Trazabilidad interna.** Cada RF tiene **una** ficha dueña (la que lleva su criterio de aceptación `CA-*`) y,
si hace falta, una ficha que lo consume. El mapa completo está en la tabla final «Fichas de feature»; el
resumen: RF-001…RF-006 → 005 · RF-007…RF-011, RF-017, RF-018, RF-021, RF-026, RF-027, RF-030…RF-032 → 003 ·
RF-012…RF-016, RF-019, RF-033, RF-034 → 001 · RF-020, RF-022…RF-025 → 002 · RF-028 y RF-029 → 004 ·
RF-035 → 006. Comprobación: ningún RF se queda
sin ficha y ninguna ficha cita un RF que no exista (§16).

## 7. Requisitos no funcionales

### RNF-TEMA — Tema oscuro con contraste medido (WCAG AA)

Obligatorio por regla del workspace. Tema **oscuro**, y oscuro **entero**: personaje, los dos paneles, menús,
estados vacíos y de error, foco visible y scrollbar. Nada de `filter: invert()` ni de interruptor de tema.

Tokens de partida (contraste calculado con la fórmula WCAG 2.1 sobre `--fondo`; **a re-medir con herramienta al
implementar**):

| Token | Valor | Uso | Contraste sobre `--fondo` |
|---|---|---|---|
| `--fondo` | `#121212` | Fondo de los paneles | — |
| `--texto` | `#E8E8E8` | Texto normal | 15,3:1 ✔ (≥ 4,5) |
| `--texto-tenue` | `#A8A8A8` | Etiquetas secundarias | 7,9:1 ✔ (≥ 4,5) |
| `--acento` | `#F5C542` | Zanahoria: valores activos, foco | 11,5:1 ✔ (≥ 4,5) |
| `--error` | `#FF6B6B` | Mensajes de error y packs descartados | 6,8:1 ✔ (≥ 4,5) |
| `--borde` | `#3A3A3A` | Separadores decorativos | 1,65:1 (decorativo, no lleva información) |
| `--borde-control` | `#6E6E6E` | Contorno de controles, anillo de foco | 3,7:1 ✔ (≥ 3 en UI) |

**Criterio:** mínimo **4,5:1** en texto normal y **3:1** en texto grande y en bordes/indicadores de interfaz;
ningún estado (error, aviso, éxito, deshabilitado, pack descartado) se distingue **solo** por color; el foco de
teclado se ve siempre. Un criterio sin medición no cuenta: se mide con herramienta (§14, PT-14).

### RNF-RAM — Consumo en reposo **por número de mascotas**

Es una app de fondo abierta todo el día. La cifra de la cadena 001 (una sola mascota, ≤ 100 MB) **se retira**:
con la arquitectura multiventana (D19) el consumo depende del número de instancias, y una cifra única mentiría.

La meta se expresa como **base + N × por-mascota**, con la suma de todos los procesos de la app (principal +
un proceso de render de WebView2 por ventana):

| Punto | Qué se mide | Objetivo (Q-02, cerrada el 2026-12-14) |
|---|---|---|
| `base` | App viva con **0 mascotas** (solo bandeja) | ≤ 60 MB |
| `por-mascota` | `(total_10 − total_0) / 10` — la misma fórmula que usa PT-11 | ≤ 40 MB |
| Meta operativa | **10 mascotas** (techo) en reposo | ≤ 460 MB |

Estos tres números son el **techo de diseño**, cerrado por Jorge el 2026-12-14 (Q-02): quedan firmes tras la
medición PT-11 en pc, que corrige la cifra si hace falta.

Además: **sin crecimiento sostenido en 8 h** de uso (proceso estable, sin fugas). Si al medir el consumo con
10 mascotas se pasa de lo razonable para una máquina de 16 GB, la palanca es el número de instancias, no la
calidad de la animación.

### RNF-ESTRUCTURA — Responsabilidades y ~400 líneas

Seis responsabilidades separadas y sin mezclarse: **ventana** (transparencia, arrastre, encima, medidas,
multi-monitor), **instancias** (alta, baja, cambio de personaje, estado de cada una), **catálogo** (descubrir y
validar packs), **animación** (temporizadores, frames, ritmo), **configuración/persistencia** (paneles y JSON)
y **arranque** (inicio con Windows, instancia única, bandeja).

Ningún archivo de código pasa de **~400 líneas**; si crece, se parte por responsabilidad antes de seguir. La
lógica de negocio (validación del manifest, defaults, conversión cm ↔ proporción) **no vive en el HTML**.
Es un criterio del proyecto entero, no de una ficha: se comprueba una vez con **PT-38**.

### RNF-TAMANO — Ejecutable 5–10 MB

El binario principal en release pesa **entre 5 y 10 MB**. El instalador (`.msi`/NSIS) puede ser mayor. Se
acepta depender del **WebView2 Runtime** del sistema (viene con Windows 11) en lugar de empaquetarlo; si no
estuviera, el instalador avisa y ofrece instalarlo.

Con el catálogo y varios packs el binario no crece de forma apreciable (los packs son carpetas), así que la
cifra se mantiene; se **redefine una vez medido** con el pack de fábrica incluido.

### RNF-PLATAFORMA — Solo Windows 11

Objetivo único: **Windows 11 x64**. Se compila y se prueba en el nodo **pc**. Windows 10 no es objetivo (puede
funcionar, no se prueba). Linux y macOS, fuera.

### RNF-ACCESIBILIDAD — Foco y teclado de los paneles

Ambos paneles se manejan con teclado: `Tab` recorre los controles en orden lógico, el foco es visible (anillo
de 2 px con `--acento` o `--borde-control`), `Esc` cierra el panel y devuelve el foco al personaje. Todo
control tiene etiqueta textual, no solo icono. El **tamaño en cm** se anuncia como número además de como
posición del slider (el slider no es la única forma de saber el valor).

### RNF-RENDIMIENTO — CPU en reposo con N mascotas

Con 10 mascotas visibles y ningún panel abierto, la app no debe mantener la CPU despierta: objetivo de
**≤ 3 % de CPU sostenido** en el conjunto, medido como media de 60 s con `Get-Counter`. Consecuencia de diseño:
los sprites avanzan por CSS/temporizadores declarados, no por un bucle de JavaScript propio a 60 fps; un
personaje con modelo Rive lo dibuja el runtime de Rive con su propio bucle (RF-025).

### RNF-ROBUSTEZ — Un pack roto no puede tumbar la app

Todo lo que entra de fuera (manifest, sprites, `config.json`, ids de monitor) se valida antes de usarse. Un
pack inválido se descarta con motivo y no bloquea el arranque; un JSON corrupto se respalda y se sustituye por
defaults. **Ningún dato de entrada puede impedir que la app arranque.**

### RNF-PRIVACIDAD — Sin datos del usuario

No hay telemetría, ni logs de uso, ni cuentas, ni red. El `config.json` guarda posiciones, tamaños y
preferencias: **ninguna ruta de instalación, credencial o dato personal**. Los packs no contienen rutas absolutas
del autor.

### RNF-IDIOMA — Solo español

Toda la interfaz (paneles, mensajes de error, motivos de descarte de packs, README y desinstalación) en
español. Sin selector de idioma.

## 8. Modelo de datos

Dos archivos, uno del usuario y uno por pack. Sin base de datos, sin telemetría, sin red.

### 8.1 `%APPDATA%\CompanionPets\config.json` — estado del usuario

Un único archivo, **siempre con `schema_version`** (D33). Nombre de carpeta **CompanionPets** (D29 cerrada el 2026-12-14).

```json
{
  "schema_version": 1,
  "arranque_con_windows": false,
  "instancias": [
    {
      "id": "6f1c2a9e-8d4b-4c53-9f0a-2b7e51c4a8d1",
      "nombre": "Bugs",
      "personaje": "bugs-bunny",
      "x": 120,
      "y": 640,
      "monitor": "\\\\.\\DISPLAY1",
      "tamano_cm": 10,
      "proporcion_alto": 0.35,
      "ritmo": "normal",
      "opacidad": 1.0,
      "siempre_encima": true
    }
  ],
  "instancias_huerfanas": []
}
```

| Campo | Tipo | Defecto | Válido | Si llega inválido |
|---|---|---|---|---|
| `schema_version` | entero | `1` | `1` | Mayor que el soportado → se avisa una vez y se usan defaults **sin sobrescribir** el archivo (no se destruye lo que no se entiende) |
| `arranque_con_windows` | booleano | `false` | `true`/`false` | No booleano → defecto, y se **reconcilia con la entrada real del SO** |
| `instancias_huerfanas` | lista de objetos con la misma forma que `instancias[]` | `[]` | 0…N objetos | No es lista → se ignora. Guarda las filas cuyo `personaje` no existe hoy, con su `x`/`y`/`monitor` intactos; al volver el pack, la fila vuelve a `instancias[]` (RF-016, PT-28) |
| `instancias` | lista | una instancia del pack de fábrica en el centro | 0…10 objetos | No es lista → se usa el defecto. Más de 10 → se recortan las sobrantes al final (se avisa) |
| `instancias[].id` | string uuid | se genera | único, no vacío | Duplicado o vacío → se genera un uuid nuevo para la segunda y las siguientes |
| `instancias[].nombre` | string | `null` | libre, ≤ 40 caracteres | Se recorta; vacío → `null` (se muestra el `nombre` del pack) |
| `instancias[].personaje` | string (`pack.id`) | `bugs-bunny` | un `id` de pack válido | Pack inexistente o descartado → la instancia **no se crea**; se avisa en el panel global y su fila se conserva en un bloque `instancias_huerfanas` para no perder la posición si el pack vuelve |
| `instancias[].x`, `.y` | entero (px de pantalla) | centro del monitor principal | dentro de algún monitor conectado | Fuera de rango → se recoloca en el centro del monitor |
| `instancias[].monitor` | string (id del monitor) | monitor principal | id existente | Monitor ausente → se recoloca en el primario **conservando la posición original** para cuando vuelva (D30) |
| `instancias[].tamano_cm` | decimal | `10` | `5–20`, paso `1` | Se recorta al extremo más cercano |
| `instancias[].proporcion_alto` | decimal | derivado de `tamano_cm` | `0,05–0,95` | Fuera de rango → se recalcula desde `tamano_cm` |
| `instancias[].ritmo` | enum | `"normal"` | `"lento"`/`"normal"`/`"rapido"` | Desconocido → `"normal"` |
| `instancias[].opacidad` | decimal | `1.0` | `0,3–1,0`, paso `0,05` | Se recorta |
| `instancias[].siempre_encima` | booleano | `true` | `true`/`false` | No booleano → defecto |

**Reglas de escritura**

- **Atómica**: se escribe `config.json.tmp` y se renombra sobre el definitivo. Nunca un JSON a medias.
- Se escribe al cambiar un valor en un panel, al soltar un arrastre, al añadir o quitar una mascota y al salir.
  **Nunca en cada frame.** Se agrupa con un retardo corto (≈ 300 ms) para que mover un slider no escriba cien
  veces.
- **Campos desconocidos** al reescribir: se **conservan** (tolerancia a versiones futuras). Cerrado por Jorge
  el 2026-12-14 (Q-05); lo comprueba PT-29.
- **Archivo corrupto**: no se borra. Se renombra a `config.json.bak-<timestamp>`, se generan defaults y se sigue
  (RF-031).
- **Sin permisos de escritura**: la app funciona en memoria esa sesión y avisa **una vez** en el panel global.

### 8.2 `packs/<slug>/manifest.json` — contrato del personaje

El campo a campo, con la validación y los motivos de rechazo, está en **§11.2**. Aquí solo la forma:

```json
{
  "format_version": 1,
  "id": "bugs-bunny",
  "nombre": "Bugs Bunny",
  "autor": "Jorge",
  "descripcion": "Conejo de cuerpo entero, brazos cruzados.",
  "tamano_nativo_px": { "alto": 480, "base": 260 },
  "pivote": { "x": 0.5, "y": 1.0 },
  "acciones": [
    {
      "id": "base",
      "tipo": "loop",
      "es_base": true,
      "sprite": "sprites/base.png",
      "frames": 1,
      "duracion_frame_ms": 0
    },
    {
      "id": "parpadeo",
      "tipo": "puntual",
      "es_base": false,
      "sprite": "sprites/parpadeo.png",
      "frames": 2,
      "duracion_frame_ms": 120,
      "cada_min_s": 3,
      "cada_max_s": 7,
      "veces": 1
    },
    {
      "id": "zanahoria",
      "tipo": "puntual",
      "es_base": false,
      "sprite": "sprites/zanahoria.png",
      "frames": 8,
      "duracion_frame_ms": 200,
      "cada_min_s": 20,
      "cada_max_s": 60,
      "veces": 1
    }
  ],
  "personalidad": {
    "pose_base": "base",
    "respiracion": { "activa": true, "amplitud_px": 2, "periodo_s": 4 }
  }
}
```

### 8.3 Reglas de consistencia entre los dos archivos

- `instancias[].personaje` **debe** existir como `id` de un pack válido en alguna de las dos rutas (RF-001). Si
  no, la instancia no se crea (tabla §8.1).
- La **personalidad** la declara el pack; la **instancia** solo puede modularla con el `ritmo` (RF-020). No hay
  ningún ajuste de personalidad por instancia: eso sería otro producto.
- El pack **no** guarda posiciones ni tamaños: eso es del usuario. La carpeta del pack debe poder copiarse de
  una máquina a otra y funcionar igual.

### 8.4 Conversión cm ↔ proporción de alto (D23) — por qué y con qué cifra

**La regla.** Se guardan las dos cosas: `tamano_cm` (lo que entiende Jorge) y `proporcion_alto` (lo que usa la
app).

```
px_visibles     = proporcion_alto × alto_util_pantalla_px
cm              = px_visibles × 2,54 / 96
proporcion_alto = px_visibles / alto_util_pantalla_px
```

**Por qué 96 ppp lógicos como referencia.** El DPI real del monitor y el EDID **mienten**: Windows puede no
saber el tamaño físico del panel, y lo que reporta cambia con la escala de la pantalla y con el driver. Si el
tamaño se guardara en píxeles absolutos, la mascota crecería o se saldría de la pantalla al cambiar de monitor
o de resolución. Guardando la **proporción**, la mascota ocupa siempre la misma fracción de la pantalla.

**La cifra que se comprueba.**

| Elegido | Píxeles visibles (96 ppp) | Proporción sobre 1080 px útiles |
|---|---|---|
| 5 cm (pequeño) | 5 × 96 / 2,54 = **189 px** | 0,175 |
| 10 cm (mediano) | 10 × 96 / 2,54 = **378 px** | **0,35** |
| 20 cm (grande) | 20 × 96 / 2,54 = **756 px** | 0,70 |

**Comprobación**: con la mascota a 10 cm en una pantalla de 1080 px útiles, se mide el alto del PNG renderizado
en pantalla (captura + `tools\medir.ps1 -Que alto`), que debe dar **378 ± 2 px**, y se recalcula el cm con la
fórmula; el resultado tiene que volver a dar 10 ± 0,1 cm. Si no vuelve, la conversión está mal, no el criterio.

**Consecuencias que se dicen al usuario y que están aceptadas:**

- **Mover una mascota a un monitor de otra resolución cambia su cm, no su proporción.** Es deliberado: lo que se
  respeta es «ocupa esta fracción de la pantalla». El ⋮ de esa mascota muestra el cm resultante.
- **20 cm en una pantalla de 1080 px es el 70 % del alto.** No es un error de la conversión: es lo que pidió el
  requerimiento («grande hasta 20»). Se avisa en el propio slider con el valor y en §15 (R-07).
- **En pantallas pequeñas el tope es proporcional** (Q-09, cerrada el 2026-12-14): el tamaño máximo es el 70 %
  del alto útil de la pantalla; en 1080 px da los 20 cm y en 768 px baja a ~14 cm.
- **La escala de Windows (125 %, 150 %) no se aplica dos veces.** El alto útil se toma en píxeles lógicos del
  área de trabajo del monitor, y el escalado del PNG usa el factor del SO una sola vez.

## 9. Interfaces

Sin API HTTP ni sockets: la app es local y la comunicación es por comandos Tauri internos (IPC). Lo que sigue
son las tres superficies con las que Jorge interactúa y el contrato entre frontend y cascarón.

### 9.1 Ventana de una instancia

- Superficie del tamaño del sprite escalado (ancho proporcional al alto, del `tamano_nativo_px` del pack),
  **fondo transparente**, sin decoración ni sombra.
- Toda la silueta del personaje es **zona de arrastre**; el resto de la ventana es **click-through** (RF-014).
- **Clic vs. arrastre:** si el botón se suelta con ≤ 4 px de desplazamiento y en ≤ 250 ms, es clic y abre el
  panel; si se mueve más, es arrastre. Valores de partida (Q-07, cerrada el 2026-12-14: ≤ 4 px / ≤ 250 ms y
  tolerancia +4 px sobre la silueta); se ajustan midiendo con PT-23 en pc.
- **⋮** en la esquina superior derecha del personaje: visible al pasar el ratón y siempre con el panel abierto.
- **Con el panel abierto la ventana crece** hasta contenerlo (personaje + 280 px de panel) y vuelve al rect del
  dibujo al cerrarlo. La superficie añadida no es click-through: es el panel. Con el panel cerrado, el rect de
  la ventana es exactamente el del dibujo (CA-001-2 se mide así).
- No hay barra de título, ni botón de cerrar del SO, ni menú contextual.

### 9.2 Panel ⋮ de una mascota

Un panel compacto (propuesta: 280 px de ancho) anclado junto al personaje de **esa** instancia, fondo
`--fondo`, todos los controles visibles sin scroll a 100 % de escala.

| Control | Tipo | Rango / valores | Efecto |
|---|---|---|---|
| Nombre | campo de texto | libre, ≤ 40 caracteres; vacío → `null` | Nombre visible de esa mascota (Q-10, cerrada el 2026-12-14: **sí** al `nombre` visible y editable en el ⋮). Vacío muestra el `nombre` del pack |
| Personaje | selector con miniatura | todos los packs válidos | Cambia el dibujo y las acciones; conserva posición, tamaño y opacidad (RF-010) |
| Tamaño | slider + presets **5 · 10 · 20** | 5–20 cm, paso 1 cm | Escala el personaje en vivo; el valor se anuncia en cm (RF-017) |
| Ritmo | segmentado | Lento · Normal · Rápido | Escala los intervalos de las acciones de esa mascota (RF-020) |
| Opacidad | slider | 0,3–1,0, paso 0,05 | Opacidad del personaje; el panel no cambia (RF-021) |
| Siempre encima | interruptor | on/off | `alwaysOnTop` de esa ventana (RF-019) |
| Quitar esta mascota | botón destructivo | — | Cierra la instancia y borra su fila (RF-011). Pide confirmación en el propio panel (no un diálogo del SO) |

Estados de cada control: normal, hover, activo, foco, deshabilitado y error (p. ej. «no se pudo guardar»), con
texto en `--error`. `Esc` cierra el panel y devuelve el foco al personaje.

**Lo que el ⋮ NO tiene** (porque es global): arrancar con Windows, añadir mascota, salir. Están en la bandeja.
La acción «centrar» está **descartada** (Q-10, cerrada el 2026-12-14): no se añade al ⋮.

### 9.3 Panel global — bandeja del sistema (D26)

| Entrada | Efecto |
|---|---|
| **Añadir mascota** | Submenú con los packs válidos (nombre + miniatura). Al elegir, crea una instancia nueva con valores por defecto (RF-009). Con 10 instancias, la entrada aparece deshabilitada **con el motivo escrito** |
| **Arrancar con Windows** | Interruptor de la entrada de inicio de sesión (RF-028) |
| **Salir** | Cierra toda la app (RF-032) |

Además, la bandeja es donde se **avisa** lo que no cabe en un panel de mascota: packs descartados con su
motivo, acciones ignoradas, techo de instancias alcanzado y errores de escritura del JSON. Un aviso de error no
se distingue solo por color (RNF-TEMA).

### 9.4 IPC frontend ↔ cascarón

| Comando | Entrada | Salida |
|---|---|---|
| `get_estado` | — | `config.json` vigente + lista de packs válidos + packs descartados |
| `listar_packs` | — | catálogo (`id`, `nombre`, miniatura, ruta de origen) |
| `crear_instancia` | `personaje` | instancia creada con valores por defecto, o el motivo del rechazo (techo, pack inválido) |
| `quitar_instancia` | `id` | estado aplicado |
| `set_personaje` | `id`, `personaje` | instancia actualizada |
| `set_tamano_cm` | `id`, `tamano_cm` | `tamano_cm` recortado y `proporcion_alto` calculada |
| `set_ritmo` | `id`, `ritmo` | instancia actualizada |
| `set_opacidad` | `id`, `opacidad` | instancia actualizada |
| `set_siempre_encima` | `id`, `booleano` | estado aplicado |
| `set_posicion` | `id`, `x`, `y`, `monitor` | posición aplicada (se llama al soltar el arrastre) |
| `set_arranque` | `booleano` | estado **real** del arranque en el SO |
| `abrir_panel` / `cerrar_panel` | `id` | — |
| `salir` | — | cierra el proceso |

Regla: **el cascarón es la única fuente de verdad** de lo que se persiste. El frontend nunca escribe el JSON ni
decide un valor fuera de rango: manda la intención y recibe el valor aplicado, y pinta eso.

## 10. Arquitectura

### 10.1 Stack: Tauri (D1, confirmada)

Frontend web (HTML/CSS/TS) en ventanas `WebviewWindow` y cascarón Rust para las APIs de ventana, disco,
bandeja y arranque. Ventana transparente, sin decoración y siempre encima son opciones de configuración casi de
fábrica, el binario queda en el rango de 5–10 MB y el proceso no arrastra un Chromium completo.

| Alternativa descartada | Motivo |
|---|---|
| **Electron** | ~150 MB de distribución y RAM alta para algo abierto todo el día: incumple RNF-TAMANO y presiona RNF-RAM. Es lo más fácil de generar con IA, pero el coste se paga todos los días |
| **.NET WPF / WinUI 3** | Nativo y de consumo mínimo, pero animar sprites y pintar transparencia cuesta bastante más código para el mismo resultado; Jorge y los agentes rinden mejor en web |
| **Python + PySide6** | Rápido de escribir, pero empaquetar a `.exe` engorda y la transparencia por ventana en Windows da problemas conocidos |

### 10.2 Multiventana: una ventana por mascota (D19, decidido)

**Decisión: (A) una `WebviewWindow` transparente por instancia, dimensionada al dibujo.**

**Motivo.** Cada mascota es dueña de su posición, su tamaño, su opacidad y su z-order con las APIs de ventana.
Quitarla es cerrar su ventana; el fallo de una no arrastra a las demás; el arrastre y el hit-test los resuelve
el SO por ventana, no un cálculo propio sobre una superficie enorme.

**Coste declarado, que se acepta a sabiendas.** WebView2 abre un proceso de render por ventana: del orden de
20–40 MB por mascota (a medir, RNF-RAM). Con el techo de 10 eso es la diferencia entre ~60 MB y 260–460 MB en
reposo, y es la razón de que el techo exista y de que la RAM se exprese como «base + N × por-mascota».

**Alternativa descartada: (B) una sola ventana a pantalla completa que pinta todas las mascotas y se hace
click-through por zonas.** Ahorra RAM por mascota, pero pinta toda la pantalla en cada frame, compite con el
compositor por el always-on-top del escritorio completo y obliga a resolver a mano el recorte de clics de N
formas solapadas. Más caro de construir y más frágil. Si al medir la RAM con 10 mascotas el resultado fuera
inaceptable para la máquina, **esa** es la conversación que se reabre (D19), no un cambio sobre la marcha.

### 10.3 Carga y validación de packs

1. **Descubrir**: enumerar `packs/` junto al ejecutable y `%APPDATA%\CompanionPets\packs\` (RF-001).
2. **Leer** cada `manifest.json` como JSON. Si no parsea → pack descartado (`PK-04`).
3. **Validar** contra el contrato de §11.2: campos obligatorios, tipos, rangos, `id` con formato válido,
   `sprite` existente **dentro** de la carpeta del pack, una y solo una acción base.
4. **Resolver colisiones** de `id`: gana la carpeta de usuario; se avisa en el panel global de que el de fábrica
   quedó tapado.
5. **Publicar** el catálogo: válidos y descartados con motivo. Un descarte **nunca** bloquea el arranque
   (RNF-ROBUSTEZ).

La validación es **pura** (entra JSON, sale veredicto con motivo) y vive en un módulo propio, sin tocar ventanas
ni disco más allá de leer: es lo que hace testeable el contrato sin abrir la app.

### 10.4 Motor de acciones

Para cada instancia, el motor:

1. Toma las acciones del pack (menos la base, que siempre está disponible).
2. Para cada acción con disparador (`cada_min_s`/`cada_max_s`), programa un temporizador con un valor
   **aleatorio** dentro del rango, escalado por el `ritmo` de la instancia (RF-020, RF-022).
3. Al dispararse, reproduce la acción `veces` veces: cada frame dura `duracion_frame_ms`; al terminar, vuelve a
   la acción base.
4. Recalcula el siguiente disparo del mismo modo. Si la acción no tiene rango (es un `loop`), no se programa por
   temporizador: es la base o un bucle permanente.

Los frames avanzan con CSS (sprite sheet + `steps()`), con el reloj del navegador, **no** con un bucle de
`requestAnimationFrame` a mano (RF-025); un personaje con modelo Rive lo dibuja el runtime de Rive con su
propio bucle y su state machine recibe inputs desde TypeScript (RF-035). La base y la respiración usan
transformaciones de pocos píxeles.

**Decisión: las acciones son genéricas (D22).** El `tipo` es informativo y solo tres valores tienen
consecuencia hoy: `loop` (se queda), `puntual` (se dispara y vuelve a la base) y los que el motor no conozca
(se ignoran con aviso, RF-006). Descartado: que el motor conozca `parpadeo`, `zanahoria` y `mirar-reloj` por
nombre — es lo que impediría que el burro de Shrek traiga acciones que a Bugs no se le ocurrieron sin
recompilar. El tipado solo añadiría valor cuando una acción necesitara lógica de motor, y hoy ninguna la necesita.

### 10.5 Puntos de extensión

| Punto | Qué permite añadir mañana | Cómo está preparado hoy |
|---|---|---|
| **Un personaje nuevo** | Cualquier dibujo animado | Copiar una carpeta de pack (§11). Cero código |
| **Una acción nueva de un personaje** | Saltar, mirar, dormir | Una entrada más en `acciones[]` del manifest. Cero código |
| **Una acción que hable** | Mensajes de voz o de IA | Contrato documentado en §12 y puerto `ProveedorDeVoz` con implementación `nula`. **No se implementa** (D28) |
| **Otra fuente de packs** | Un pack que llegue de otro sitio | La lista de rutas de descubrimiento y la validación son dos piezas separadas; añadir una ruta no toca el motor de acciones |
| **Otro ajuste por mascota** | P. ej. «tamaño de la zanahoria» | Un campo en `instancias[]`, un control en el ⋮ y una rama en la validación. `schema_version` sube |

Regla que hace que esto sea cierto: **el motor no tiene ninguna rama que pregunte «¿es Bugs?»**. Si al
implementar aparece una, es una señal de que el dato debería estar en el manifest.

### 10.6 Módulos y el techo de ~400 líneas

Nombres tentativos; se fijan al implementar.

| Módulo | Responsabilidad | Lado |
|---|---|---|
| `main` | Arranque, instancia única, creación de las ventanas guardadas | Rust |
| `ventana` | Transparencia, sin bordes, `alwaysOnTop`, arrastre, tamaño, centrado, multi-monitor, hit-test | Rust |
| `instancias` | Alta, baja, cambio de personaje, estado de cada instancia | Rust (estado) + Web (pintado) |
| `packs` | Descubrimiento, lectura y **validación pura** del manifest, catálogo y descartes | Rust |
| `config` | Lectura/escritura atómica, `schema_version` y migraciones, defaults, respaldo de corrupto | Rust |
| `arranque` | Alta/baja del arranque con Windows, reconciliación con el estado real del SO | Rust |
| `bandeja` | Icono, menú global y avisos | Rust |
| `comandos` | Puente IPC (§9.4) | Rust |
| `animacion` | Temporizadores, frames, ritmo y conversión cm ↔ proporción | Web |
| `panel` | ⋮ de cada mascota: controles, estados, foco, tema | Web |
| `estilos` | Tokens del tema oscuro (RNF-TEMA) | Web |

## 11. Catálogo de personajes y contrato del pack

### 11.1 Qué es un pack

Una carpeta con esta forma:

```
packs/bugs-bunny/
├── manifest.json          # el contrato (§11.2)
└── sprites/
    ├── base.png           # sprite sheet de la pose base
    ├── parpadeo.png
    └── zanahoria.png
```

Reglas de la carpeta: el nombre de la carpeta es libre (el `id` manda); los `sprite` son **rutas relativas a la
carpeta del pack** y no pueden salir de ella; se admiten `.json`, `.png` y, con `rive`, el `.riv` declarado
(los `.json` que no sean el manifest se ignoran). Nada de ejecutables, scripts, `.url` ni accesos directos.

### 11.2 `manifest.json` campo a campo

| Campo | Tipo | Obligatorio | Validación | Si falla |
|---|---|---|---|---|
| `format_version` | entero | **sí** | `1` (el soportado) | Falta o no es entero → **pack rechazado** (`PK-02`). Mayor que 1 → rechazado con «versión de pack más nueva que la app» (`PK-03`) |
| `id` | string | **sí** | `^[a-z0-9][a-z0-9-]{1,40}$`, único entre packs válidos | Formato inválido o repetido tras resolver prioridad → rechazado (`PK-05`, `PK-06`) |
| `nombre` | string | **sí** | 1–40 caracteres | Vacío → rechazado (`PK-05`) |
| `autor` | string | no | ≤ 60 caracteres | Se muestra tal cual o vacío |
| `descripcion` | string | no | ≤ 200 caracteres | Se ignora |
| `tamano_nativo_px` | objeto `{alto, base}` | **sí** | enteros > 0, ambos | Falta o ≤ 0 → rechazado (`PK-05`): sin tamaño nativo el cm miente |
| `pivote` | objeto `{x, y}` | **sí** | decimales 0–1 | Fuera de rango → se recorta a 0–1 y se avisa; ausente → `{x: 0.5, y: 1.0}` |
| `acciones` | lista | **sí** | 1–20 entradas; exactamente **una** con `es_base: true` | Ninguna base → la primera se toma como base y se avisa (`PK-09`). Más de una base → se rechaza (`PK-09`) |
| `acciones[].id` | string | **sí** | slug único dentro del pack | Repetido → rechazado (`PK-05`) |
| `acciones[].tipo` | string | no | libre; `loop`, `puntual` u otro | Desconocido → **la acción se ignora** y se avisa (`PK-10`); el pack sigue |
| `acciones[].es_base` | booleano | **sí** | exactamente una `true` | Ver arriba (`PK-09`) |
| `acciones[].sprite` | string | **sí** | ruta relativa, `.png`, existente, dentro de la carpeta | No existe o sale de la carpeta → rechazado (`PK-07`) |
| `acciones[].frames` | entero | **sí** | ≥ 1 | ≤ 0 → rechazado (`PK-08`) |
| `acciones[].duracion_frame_ms` | entero | **sí** | ≥ 0; `0` solo si `frames: 1` | ≤ 0 con varios frames → rechazado (`PK-08`) |
| `acciones[].cada_min_s` / `cada_max_s` | decimal | solo si `tipo: "puntual"` | ≥ 0 y `cada_max_s ≥ cada_min_s` | Invertidos → rechazado (`PK-09`); ausentes en una acción puntual → se tratan como `loop` y se avisa |
| `acciones[].veces` | entero | no | ≥ 1, defecto `1` | ≤ 0 → se usa `1` y se avisa |
| `personalidad.pose_base` | string | **sí** | `id` de una acción del propio pack | No existe → se usa la acción marcada `es_base` (`PK-09`) |
| `personalidad.respiracion` | objeto `{activa, amplitud_px, periodo_s}` | no | `amplitud_px` 0–4, `periodo_s` 2–10 | Fuera de rango → se recorta; ausente → `{activa:true, amplitud_px:2, periodo_s:4}` |
| `rive` | objeto `{archivo, state_machine}` | no | `archivo` ruta relativa a la carpeta del pack, sin `..`, debe existir y terminar en `.riv`; `state_machine` nombre de la máquina | Inválido o ausente el `.riv` → rechazo `PK-11`; sin `rive` el pack funciona igual (solo sprites) |
| **cualquier campo con scripts** | — | — | claves `script`, `exec`, `command`, `bat`, `ps1` o rutas absolutas | **pack rechazado** (`PK-04`): el motor no ejecuta código (RF-004) |

### 11.3 Motivos de descarte (lo que se ve en el panel global)

| Código | Qué pasó | Texto para Jorge |
|---|---|---|
| `PK-01` | La carpeta no tiene `manifest.json` | «pack descartado: <carpeta> — no tiene manifest.json» |
| `PK-02` | Falta `format_version` o no es un entero | «pack descartado: <carpeta> — manifest sin format_version» |
| `PK-03` | `format_version` mayor que el soportado | «pack descartado: <carpeta> — hecho para una versión más nueva de la app» |
| `PK-04` | JSON inválido, o contiene claves de ejecución/rutas absolutas | «pack descartado: <carpeta> — manifest ilegible o no permitido» |
| `PK-05` | Falta un campo obligatorio o un `id` no es válido | «pack descartado: <carpeta> — le falta <campo>» |
| `PK-06` | `id` repetido y no es el de usuario | «pack descartado: <carpeta> — el personaje <id> ya existe en <otra ruta>» |
| `PK-07` | Un `sprite` no existe o apunta fuera de la carpeta | «pack descartado: <carpeta> — falta el sprite <ruta>» |
| `PK-08` | `frames`/`duracion_frame_ms` incompatibles | «pack descartado: <carpeta> — la acción <id> no tiene frames válidos» |
| `PK-09` | Base/`personalidad`/rangos incoherentes | «pack descartado» o «aviso» según el caso, con el campo |
| `PK-10` | Acción de tipo desconocido | «personaje <nombre>: acción <id> ignorada (tipo <tipo> desconocido)» — **el pack sigue** |
| `PK-11` | El campo `rive` es inválido o el `.riv` no existe | «pack descartado: <carpeta> — el modelo Rive <ruta> no existe o no es válido» |

`PK-01`…`PK-09` descartan el pack. `PK-10` solo descarta la acción. `PK-11` descarta el pack. **Ninguno de los once impide arrancar.**

### 11.4 El pack de fábrica: Bugs Bunny

Va en `packs/bugs-bunny/` junto al ejecutable y trae la personalidad **ya aprobada** (D17), sin reinterpretarla:

| Acción | Tipo | Frames | Duración | Cada cuánto |
|---|---|---|---|---|
| `base` | `loop` | 1 | — | siempre; es la pose por defecto |
| `respiracion` | `loop` | — | — | continua, ±2 px, periodo 4 s (`personalidad.respiracion`) |
| `parpadeo` | `puntual` | 2 | **120 ms** | aleatorio entre **3 y 7 s** |
| `zanahoria` | `puntual` | 8 | 200 ms (1,6 s en total) | aleatorio entre **20 y 60 s** |

Nada de esto es código: son filas del `manifest.json`, y por eso el pack se puede copiar, editar o reemplazar
sin recompilar la app.

### 11.5 El segundo pack: el burro de Shrek (prueba del contrato)

No es un personaje más: es **la prueba de que el contrato es genérico**. Debe traer acciones que Bugs no tiene
—por ejemplo `orejas`, `rebuzno` y `cola`— y **una acción que Bugs no use con otro tipo**, para demostrar que
el motor no tiene nombres cableados:

- `orejas` · `puntual` · cada 8–15 s.
- `rebuzno` · `puntual` · cada 45–120 s, más largo que la zanahoria.
- `cola` · `loop` continuo, siempre en marcha mientras está en la base.

**Criterio de que el contrato es genérico:** con el pack de Bugs sin tocar y **cero cambios de código**, el
burro se lista, se instancia, se anima con sus tiempos, se le cambia el tamaño en cm y se quita como cualquier
otra mascota. Si algo de eso exigiera tocar el motor, el contrato está mal y se corrige el contrato.

## 12. Extensión futura «hablar»

**Decisión (D28): se documenta el contrato y no se implementa.** Cero TTS, cero IA, cero micrófono, cero red.
Lo que sigue es lo que hay que respetar el día que se construya, para no rehacer el motor de acciones.

### 12.1 La acción `speak` en el manifest

Una acción de tipo `speak` sería una entrada más de `acciones[]`, con los campos de hoy más estos:

| Campo | Tipo | Para qué |
|---|---|---|
| `texto` | string o lista de strings | Lo que dice. Lista = elige una al azar |
| `voz` | string | Identificador de la voz pedida (`proveedor:voz`). El pack **pide**, no impone |
| `duracion_max_s` | decimal | Techo de duración: si el proveedor tarda más, la acción se corta y vuelve a la base |

Hoy esa acción cae en `PK-10`: se ignora y se avisa. Eso es correcto y está probado por RF-006.

### 12.2 El puerto `ProveedorDeVoz`

Un puerto con una única implementación, `nula`:

```
hablar(texto: string, voz: string) -> { duracion_s: number } | error
```

- **`nula`** (la única de hoy): devuelve duración 0 y no hace nada. La acción termina al instante y se vuelve a
  la base. Es lo que permite que un pack con `speak` se cargue y se comporte sin voz.
- Implementaciones futuras (TTS local, TTS remoto, IA) **no cambian el contrato**: se enchufan al puerto. Si
  alguna necesita red, la app deja de ser «cero red» y ese será el momento de decidirlo, no antes.

### 12.3 Qué NO se construye ahora

| No | Motivo |
|---|---|
| Motor de voz, síntesis o reproducción de audio | Requiere dependencias de audio y licencias: otra cadena |
| Llamadas a un proveedor de IA | Trae credenciales, red, coste y latencia a una app que hoy es local y gratis |
| Micrófono o reconocimiento de voz | Es otra función (escuchar), no la que se pidió (hablar) |
| Configuración de voz en el panel | Un control que no hace nada es peor que su ausencia |
| Una ficha de feature para «hablar» | No se implementa; una ficha sin código es deuda disfrazada de plan |

## 13. Empaquetado y ejecución en pc

Este SDD se escribe y se versiona en **hp** (Linux). La implementación, la compilación y **todas** las pruebas
de §14 corren en el nodo **pc** (Windows 11 x64): el producto es un binario de Windows y no se puede compilar ni
verificar desde hp. Las rutas de esta sección son de **pc**.

| Qué | Ruta en pc |
|---|---|
| Raíz del proyecto (Q-06, cerrada el 2026-12-14) | `C:\Users\jorge\Documents\PJ\companion-pets\` |
| Código del frontend | `<proyecto>\src\` |
| Cascarón Rust | `<proyecto>\src-tauri\` |
| Configuración de Tauri | `<proyecto>\src-tauri\tauri.conf.json` |
| Packs de fábrica | `<proyecto>\packs\` (y `packs\` junto al `.exe` empaquetado) |
| Salida del build | `<proyecto>\src-tauri\target\release\CompanionPets.exe` |
| Instalador | `…\target\release\bundle\msi\` y `…\bundle\nsis\` |
| Datos de usuario | `%APPDATA%\CompanionPets\config.json` y `%APPDATA%\CompanionPets\packs\` |
| Herramienta de medición | `<proyecto>\tools\medir.ps1` (se escribe en la primera tarea de implementación) |

**Requisitos en pc:** Node 22 LTS, Rust estable con toolchain `msvc`, Visual Studio Build Tools 2022 (C++),
WebView2 (el que trae Windows 11). Cerrado por Jorge el 2026-12-14 (Q-04); se fija «última LTS/estable» al
instalar en pc.

**Comandos de referencia** (PowerShell, desde la raíz del proyecto):

```powershell
npm install                                    # dependencias del frontend
npm run tauri dev                              # desarrollo con recarga en caliente
npm run tauri build                            # release → src-tauri\target\release\
Get-Item .\src-tauri\target\release\CompanionPets.exe | Select-Object Length
Get-Content "$env:APPDATA\CompanionPets\config.json"
Get-Process -Name CompanionPets | Select-Object WorkingSet64
powershell -File .\tools\medir.ps1 -Que ram -Mascotas 10
```

**Instalación:** por usuario, sin administrador; datos en `%APPDATA%\CompanionPets\`. **Firma:** ninguna;
SmartScreen puede avisar la primera ejecución y el antivirus puede marcar un binario recién compilado (R-03).

**Arranque con Windows:** se activa desde el panel global (RF-028). Mecanismo cerrado por Jorge el 2026-12-14
(Q-03): clave `Run` de HKCU (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`), sin permisos de
administrador y reversible: al apagarlo se borra la entrada.

**Desinstalación:** quita el programa y la entrada de arranque; el `config.json` y los packs de usuario en
`%APPDATA%` **se conservan**, y se dice en el README.

**Empaquetado de los packs:** los de fábrica viajan dentro del instalador en `packs\` junto al `.exe`; los del
usuario viven en `%APPDATA%` y **no se tocan** al actualizar ni al desinstalar.

**Instancia de producción:** es una app de escritorio local, no un servicio. No hay `docker compose`, ni
puertos, ni `tailscale serve`.

## 14. Plan de pruebas

Convención de esta sección: **comando** = se ejecuta y se lee la salida (queda verde o rojo, sin interpretación);
**manual** = una acción concreta y observable, con lo que hay que ver escrito. **Nada se da por verde sin
haberlo corrido en pc**; lo que no se pueda probar se marca «sin verificar», nunca «verde».

| ID | Qué prueba | Tipo | Cómo |
|---|---|---|---|
| **PT-01** | Transparencia y ausencia de bordes/sombra | comando | `tools\medir.ps1 -Que pixel -Ventana CompanionPets -Punto 8,8` → `IGUAL` (diferencia ≤ 3 por canal) |
| **PT-02** | Click-through en zonas transparentes | comando | `tools\medir.ps1 -Que clic-fondo` → el clic llega a la ventana de detrás y el panel no se abre |
| **PT-03** | Arrastre 1:1 | comando | `tools\medir.ps1 -Que arrastre -Dx 200 -Dy 120` → Δx 200±1, Δy 120±1, sin cambio de tamaño |
| **PT-04** | Posición y monitor recordados por instancia | comando | Mover dos mascotas a monitores distintos, reiniciar, `tools\medir.ps1 -Que posiciones` → cada una en su monitor y coordenadas |
| **PT-05** | PERSONALIDAD DE BUGS: parpadeo 3–7 s / 120 ms y zanahoria 20–60 s / 1–2 s | mixto | (a) comando: el `manifest.json` de fábrica declara esos valores — se lee con `Get-Content` y se comparan las cuatro cifras; (b) manual: 60 s de observación → 8–20 parpadeos; 3 min → 3–9 zanahorias de 1–2 s. **Las dos partes hacen falta** |
| **PT-06** | Acciones propias de otro pack sin tocar código | comando + manual | Copiar el pack de prueba del burro a `packs\` y reabrir → se lista; manual: se ve `orejas`, `rebuzno` y `cola` con sus tiempos |
| **PT-07** | Pack roto no tumba la app | comando | Copiar una carpeta con `manifest.json` inválido → `Get-Process -Name CompanionPets` responde y el panel global muestra el motivo `PK-0x` |
| **PT-08** | Techo de 10 instancias | comando + manual | Añadir 11 → `(Get-Content "$env:APPDATA\CompanionPets\config.json" \| ConvertFrom-Json).instancias.Count` → `10`, y el panel global dice el motivo |
| **PT-09** | Conversión cm ↔ proporción con cifra | comando | Poner 10 cm, `tools\medir.ps1 -Que alto -Instancia <id>` → 378 ± 2 px en pantalla de 1080 px útiles; recalcular cm → 10 ± 0,1 |
| **PT-10** | Persistencia y escritura atómica | comando | Cambiar los seis ajustes del ⋮ (nombre, personaje, tamaño, ritmo, opacidad, siempre encima) y mover la mascota, reiniciar → `(Get-Content …).instancias` con los **siete valores**; esperar 60 s sin tocar nada → la fecha de modificación del JSON no cambia |
| **PT-11** | **RAM por número de mascotas** | comando | `tools\medir.ps1 -Que ram -Mascotas 0`, `-Mascotas 1` y `-Mascotas 10` → suma de `WorkingSet64` de todos los procesos de la app; se escribe la terna `base` / `+9` / `total` en §7 |
| **PT-12** | CPU en reposo con 10 mascotas | comando | `Get-Counter '\Process(CompanionPets*)\% Processor Time'` durante 60 s → media ≤ 3 % |
| **PT-13** | Ejecutable 5–10 MB | comando | `(Get-Item .\src-tauri\target\release\CompanionPets.exe).Length / 1MB` → entre 5 y 10 |
| **PT-14** | Contraste del tema oscuro | comando | `tools\medir.ps1 -Que contraste` sobre los dos paneles → mínimo 4,5:1 en texto normal y 3:1 en texto grande y controles; `solo-color=0` en los estados |
| **PT-15** | Foco, teclado y etiquetas | comando + manual | `tools\medir.ps1 -Que foco` → anillo visible en cada control y orden igual a §9.2; manual: `Tab` recorre los siete controles y `Esc` cierra |
| **PT-16** | Cero red | comando | `tools\medir.ps1 -Que red -Minutos 5` → cero conexiones salientes del proceso |
| **PT-17** | Salir no deja zombis | comando | Salir → `Get-Process -Name CompanionPets -ErrorAction SilentlyContinue` → no devuelve nada; tampoco icono en la bandeja |
| **PT-18** | Instancia única | comando | Lanzar dos veces → `(Get-Process -Name CompanionPets).Count` → `1` |
| **PT-19** | Arranque con Windows reversible | manual | Activar → reiniciar sesión → aparece. Desactivar → reiniciar sesión → no aparece y no queda entrada (se comprueba con `Get-ItemProperty HKCU:\Software\Microsoft\Windows\CurrentVersion\Run`) |
| **PT-20** | JSON corrupto se respalda y se recupera | comando | `Set-Content config.json "basura{"` → reabrir → existe ≥ 1 `.bak-*` y el JSON nuevo es válido |
| **PT-21** | Aviso de antivirus/SmartScreen | manual | Instalar en pc limpio y anotar el aviso exacto la primera vez; se documenta en el README |
| **PT-22** | Desinstalar conserva la configuración | manual | Desinstalar → no queda entrada de arranque; `%APPDATA%\CompanionPets\config.json` sigue existiendo |
| **PT-23** | Umbrales de clic vs. arrastre y tolerancia del hit-test (Q-07) | manual | Abrir el ⋮ con clic corto y arrastrar con clic largo en los cuatro bordes del dibujo; con los valores de partida aprobados (≤ 4 px / ≤ 250 ms, tolerancia +4 px) el umbral que falle se anota y se ajusta en `ventana` |
| **PT-24** | Multi-monitor con DPI distinto (R-08) | manual | Dos pantallas de DPI distinto: arrastrar una mascota de una a otra y anotar si se deforma o salta de sitio. Sin dos pantallas, queda **sin verificar** |
| **PT-25** | Sprite sheets coherentes entre poses (R-09) | comando | `tools\medir.ps1 -Que sprites -Pack packs\bugs-bunny` → ancho = `ancho_pose × frames`, alto igual en todos los sprites y esquina con alfa 0 |
| **PT-26** | El ritmo escala solo su instancia | comando | `tools\medir.ps1 -Que eventos -Instancia <id> -Segundos 60` con dos mascotas a ritmos distintos → sube/baja en una y la otra conserva su cuenta |
| **PT-27** | «Reducir animaciones» de Windows | manual + comando | Activar la opción de accesibilidad, reabrir → `tools\medir.ps1 -Que respiracion` dice «desactivada»; a ojo, el parpadeo y la zanahoria siguen (RF-024) |
| **PT-28** | Instancia huérfana conserva su posición | comando | Renombrar la carpeta de un pack en uso, reabrir → su fila está en `instancias_huerfanas` con `x`/`y`; restaurar la carpeta y reabrir → la instancia vuelve |
| **PT-29** | Campos desconocidos del `config.json` se conservan (Q-05) | comando | Añadir a mano `"campo_futuro": 1` a una instancia, cambiar el tamaño desde el ⋮ y releer el JSON → `campo_futuro` sigue ahí |
| **PT-30** | Reinstalar sobre una instalación con mascotas | comando | Instalar con 3 mascotas puestas y leer el JSON → las 3 siguen con sus posiciones |
| **PT-31** | El `.exe` movido de carpeta | manual | Copiar `.exe` + `packs\` a otra carpeta → arranca con el pack de fábrica; copiar solo el `.exe` → arranca con los packs de usuario y avisa del de fábrica |
| **PT-32** | Prioridad del pack de usuario sobre el de fábrica | comando | Duplicar `bugs-bunny` en la carpeta de usuario → `tools\medir.ps1 -Que packs -Id bugs-bunny` lista **una** entrada, la de usuario (RF-001, D20) |
| **PT-33** | Los once códigos `PK-*` con su texto | comando | Batería de packs de prueba, uno por código → `tools\medir.ps1 -Que descartes` imprime una línea por caso con `<carpeta>` y el texto de §11.3 (`PK-11` por implementar) |
| **PT-34** | Catálogo sin descartados y con miniatura | comando + manual | `tools\medir.ps1 -Que catalogo` y abrir «Añadir mascota» en la bandeja → los descartados no aparecen (RF-003) |
| **PT-35** | La instancia es la unidad: dos del mismo personaje, con valores distintos | comando | Crear dos instancias de `bugs-bunny`, poner una a 5 cm y otra a 15 cm en sitios distintos, reabrir → `tools\medir.ps1 -Que instancias` imprime dos filas con `id` distintos y cada una con sus valores (RF-008) |
| **PT-36** | Independencia entre instancias: ritmo, opacidad y siempre encima no se contagian | comando | Con tres mascotas, cambiar ritmo y opacidad de la primera y apagar su «siempre encima» → `tools\medir.ps1 -Que instancias` muestra la primera con los valores nuevos y las otras dos intactos (RF-007, RF-019, RF-021) |
| **PT-37** | Los dos paneles tienen lo suyo y nada más | comando + manual | `tools\medir.ps1 -Que panel -Instancia <id>` → siete controles del ⋮ (incluido nombre) y ningún ajuste global; `tools\medir.ps1 -Que bandeja` → «Añadir mascota», «Arrancar con Windows», «Salir» y nada más (RF-026, RF-027) |
| **PT-38** | ~400 líneas por archivo (RNF-ESTRUCTURA) | comando | `Get-ChildItem .\src,.\src-tauri\src -Recurse -Include *.ts,*.tsx,*.rs \| ForEach-Object { [pscustomobject]@{ F=$_.FullName; N=(Get-Content $_).Count } } \| Where-Object { $_.N -gt 400 }` → no imprime ningún archivo. Es del proyecto entero, no de una ficha |
| **PT-39** | La opacidad es del personaje, no del panel | comando | Bajar una instancia a 0,35 y correr `tools\medir.ps1 -Que alpha -Instancia <id> -Panel abierto` → el personaje con alfa ≈ 0,35 y el panel con alfa 1,0 (RF-021) |

**Cómo se mide la RAM por mascota (detalle de PT-11).** No basta con mirar el Administrador de tareas a ojo:

1. Arrancar con **0** instancias (quitar todas), esperar 30 s de reposo y sumar `WorkingSet64` de **todos** los
   procesos cuyo nombre empiece por `CompanionPets` y de los procesos de render de WebView2 hijos.
2. Añadir una, esperar 30 s, sumar igual → `base + 1`.
3. Llegar a 10, esperar 30 s, sumar → `base + 10`.
4. `por-mascota ≈ (total_10 − total_0) / 10`. Se anota en §7 con la fecha y la pantalla usada.

**La herramienta es una sola.** `tools\medir.ps1` recibe qué medir (`-Que`) y no se escribe una herramienta por
ficha ni por etapa: once criterios de arriba la usan y todos deben funcionar con el mismo archivo.

**Criterios que quedan como «manual» y nunca como «verde»:** PT-05(b), PT-19, PT-21, PT-22, PT-24 (cuando no
haya dos pantallas), PT-31 y la parte visual de cualquier medición que se haga sobre captura.

## 15. Riesgos

| ID | Riesgo | Prob. | Impacto | Mitigación |
|---|---|---|---|---|
| **R-01** | La transparencia se ve negra o con borde fantasma según drivers y tarjeta gráfica | Media | Alto | Probarlo en pc desde el primer día con un rectángulo de prueba; plan B: ventana con recorte por región o color clave |
| **R-02** | El click-through por píxel no es exacto y la mascota se «come» clics de lo que hay debajo (o no deja pulsarla) | Media | Alto | El hit-test se resuelve en el cascarón con la máscara alfa del PNG de la base; **tolerancia de +4 px** alrededor de la silueta (Q-07, cerrada el 2026-12-14), ajustable. Probar con el navegador debajo desde la primera tarea de la ficha 001 |
| **R-03** | Antivirus/SmartScreen marca el `.exe` sin firmar | Media | Medio | Documentar el aviso (PT-21); no prometer instalación silenciosa |
| **R-04** | La RAM se dispara con N ventanas: 10 procesos de render son la diferencia entre 60 MB y 260–460 MB | **Alta** | Alto | Es el riesgo central de D19. Medir con 1 y con 10 **antes** de dar la cadena por buena (PT-11) y, si el total no es aceptable, reabrir D19 hacia la ventana única |
| **R-05** | «Siempre encima» no gana a apps a pantalla completa exclusiva (juegos, vídeo) | Alta | Bajo | Aceptado como límite del SO; se documenta en el README |
| **R-06** | Un pack mal formado impide arrancar o deja una mascota invisible | Media | Alto | Validación estricta con motivo (`PK-01`…`PK-10`), descarte sin bloquear (RF-002) y la instancia huérfana conservada en `instancias_huerfanas` |
| **R-07** | Los cm engañan: 20 cm es el 70 % de una pantalla de 1080 px y en un monitor pequeño la mascota no cabe | Media | Medio | El ⋮ muestra el cm resultante; el tamaño se guarda como proporción y el máximo es el 70 % del alto útil de la pantalla (Q-09, cerrada el 2026-12-14: en 1080 px da los 20 cm; en 768 px baja a ~14 cm) |
| **R-08** | Multi-monitor: el DPI distinto por pantalla descoloca o deforma al personaje | Media | Medio | Guardar monitor + x/y y la proporción; probar con dos pantallas de DPI distinto; si no se puede probar, marcar «sin verificar» |
| **R-09** | Los sprites generados con IA no son coherentes entre poses (el personaje «salta» al cambiar de acción) | Media | Alto | Un solo set generado a la vez, mismas dimensiones y pivote fijo; revisar el sprite sheet antes de animar (ficha 002) |
| **R-10** | El nombre de la app no estaba cerrado y se empaqueta con él: renombrar después obliga a migrar carpeta y clave del registro | Media | Medio | **Cerrada el 2026-12-14 por Jorge: CompanionPets** (D29/Q-01). D29 se decidió antes del empaquetado (§17) |
| **R-11** | El arranque con Windows deja una entrada huérfana al desinstalar | Media | Bajo | Baja de la entrada al desactivar y al desinstalar (RF-028, PT-22) |
| **R-12** | Diez mascotas en pantalla se vuelven un circo (estorban, tapan el trabajo) | Media | Bajo | Techo de 10, opacidad por instancia y always-on-top conmutable por instancia: las tres salidas están en el ⋮ |
| **R-13** | El `config.json` crece con basura de versiones futuras y alguna migración pierde posiciones | Baja | Medio | `schema_version` desde el día uno, migración documentada y respaldo `.bak` antes de migrar |

## 16. Trazabilidad — frase del requerimiento → dónde se cubre

Recorrido **frase por frase**, cerrado en el paso 012. Cada línea dice dónde queda cubierta —sección del SDD,
ficha, prueba— o, si queda fuera, **por qué**. Dos recorridos: el encargo de esta cadena (§16.1) y el
requerimiento en bruto del chat (`consolidados/001-Mascota Bugs Bunny en Windows.md`, §16.2). §16.3 conserva lo
que se descartó con su motivo y §16.4 las contradicciones que este paso encontró y cerró.

### 16.1 El encargo de esta cadena

| Frase del requerimiento | Dónde se cubre | Ficha | Prueba |
|---|---|---|---|
| «catálogo de personajes por packs declarativos» | §5, §6.1 (RF-001…RF-006), §11 | 005 | PT-06, PT-07, PT-33 |
| «un personaje es un pack declarativo (carpeta con manifest.json + sprites + acciones y personalidad), no código» | §5, §10.3, §11.1, §11.2 | 005 | PT-33 |
| «añadir personaje = añadir carpeta, sin recompilar» | §6.1 (RF-001), §10.5, CU-09 (§4) | 005 | PT-06, PT-32 |
| «las acciones típicas (parpadeo, zanahoria, mirar-reloj) son entradas del manifest» | §6.1 (RF-005), §10.4, §11.2 | 002, 005 | PT-06 |
| «Bugs Bunny primero» | §11.4, RF-023 | 002, 005 | PT-05 |
| «después otros como el burro de Shrek con sus propias acciones» | §11.5, RF-005 | 005 | PT-06 |
| «la personalidad de Bugs Bunny es la ya aprobada … no se toca» | §6.4 (RF-023), §11.4, D17 | 002 | PT-05 |
| «la unidad deja de ser la mascota y pasa a ser la instancia de un personaje» | §1, §2, §5, §6.2 (RF-007, RF-008), §8.1 | 003 | PT-35 |
| «N instancias simultáneas, cada una con personaje, posición, tamaño, ritmo y opacidad propios» | §6.2 (RF-007…RF-012), §8.1, §10.2 | 001, 003 | PT-08, PT-36 |
| «varias mascotas simultáneas en pantalla» | §6.2 (RF-007…RF-012), §10.2 | 001, 003 | PT-08 |
| «tamaño por mascota en cm (pequeño 5 · mediano 10 · grande hasta 20)» | §6.3 (RF-017, RF-018), §8.4 | 003 | PT-09 |
| «ajustable desde el panel ⋮ de cada una» | §6.5 (RF-026), §9.2 | 003 | PT-15 |
| «el tamaño se guarda como proporción de la altura de pantalla con equivalencia en cm» | §8.1, §8.4 | 003 | PT-09 |
| «documentar la conversión, por qué (el DPI y el EDID del monitor mienten) y cómo se comprueba con una cifra» | §8.4 | 003 | PT-09, CA-003-10 |
| «panel ⋮ por mascota (personaje, tamaño, ritmo, opacidad, quitar)» | §6.5 (RF-026), §9.2 | 003 | PT-15, PT-37 |
| «además un ajuste global mínimo (arranque con Windows, añadir mascota)» | §6.5 (RF-027, RF-028), §9.3, D26 | 003, 004 | PT-19, PT-37 |
| «varias mascotas: documentar los dos caminos y decidir uno con su motivo y su coste; no dejarlo abierto» | §10.2 (D19: una ventana por mascota, con su coste en RAM) | 001, 004 | PT-11 |
| «arquitectura extensible a funciones futuras (p. ej. mensajes hablados por IA)» | §10.5, §12 | — | — (no se implementa, D28) |
| «documentar el punto de extensión «hablar» SIN implementarla» | §12.1, §12.2, §12.3 | — | — (contrato, no código) |
| «nombre de la app fuera de BugsBunnyPet» | D29, §17 Q-01 | 004 | CA-004-12 |
| «tema oscuro del panel con contraste medido (4,5:1 / 3:1)» | §7 RNF-TEMA | 003 | PT-14 |
| «separación por responsabilidades y ~400 líneas por archivo» | §7 RNF-ESTRUCTURA, §10.6 | todas | PT-38 |
| «RAM baja, redefinida por número de mascotas, no con la cifra de una sola» | §7 RNF-RAM | 004 | PT-11 |
| «NO implementar nada: solo documentación» | Todo el documento; §3.1 «Documentación» | — | — (la cadena termina aquí) |

### 16.2 El requerimiento en bruto (consolidado 001 del chat)

| Frase del requerimiento | Dónde se cubre | Ficha | Prueba |
|---|---|---|---|
| «una app de escritorio en Windows 11» | RNF-PLATAFORMA, §3.1/§3.2 | 004 | PT-13 |
| «un Bugs Bunny de cuerpo entero, parado con los brazos cruzados» | RF-023, §11.4 | 002 | PT-05 |
| «se queda quieto con los brazos cruzados y cara de aburrimiento» | RF-023 (pose base), §11.4 | 002 | PT-05 |
| «respira y se balancea unos píxeles» | RF-023, `personalidad.respiracion` (§11.2) | 002 | PT-27 |
| «parpadea cada 3–7 s (unos 120 ms)» | RF-023, §11.4 | 002 | PT-05, CA-002-1 |
| «cada 20–60 s se lleva una zanahoria a la boca y mastica 1–2 s» | RF-023, §11.4 | 002 | PT-05 |
| «se arrastra con clic izquierdo y se suelta en cualquier parte» | RF-015, §9.1 | 001 | PT-03 |
| «recuerda dónde quedó» | RF-016, §8.1 | 001 | PT-04 |
| «vive siempre encima del resto de ventanas, sin bordes ni barra de título» | RF-013, RF-019 | 001 | PT-01 |
| «un menú de configuración en tres puntos» | RF-026, §9.2 | 003 | PT-15 |
| «un ⋮ en una esquina del personaje … o en la bandeja del sistema» | **Los dos** (D3 cambia a dos paneles): ⋮ por mascota (§9.2) y bandeja (§9.3) | 003 | PT-15, PT-37 |
| «tamaño del conejo» en el panel | RF-017, §9.2 | 003 | PT-09 |
| «frecuencia de parpadeo y zanahoria» | **Sustituida** por el `ritmo` por instancia (RF-020): un solo control que escala todas las acciones. Motivo en §8.3 | 002, 003 | PT-26 |
| «opacidad y siempre-encima» | RF-021, RF-019 | 001, 003 | PT-36, PT-39 |
| «arrancar con Windows» | RF-028, §9.3 | 004 | PT-19 |
| «posición (recordar o centrar)» | Se **recuerda siempre** (RF-016). La opción «centrar» queda fuera (§3.2) | 001 | PT-04 |
| «salir» | RF-032, §9.3 (solo desde la bandeja) | 003 | PT-17 |
| «todo se guarda en un `.json` en `%APPDATA%`» | RF-030, §8.1 | 003 | PT-10 |
| «Tauri (recomendada)» y las tres alternativas descartadas | §10.1 (D1) | 004 | PT-13 |
| «sprites PNG» | §10.4, ficha 002 (sprite sheet) | 002 | PT-25 |
| «sprites generados con IA» | **Fuera de la app**: el pack trae los PNG ya hechos; generarlos no es función del motor. La coherencia entre poses sí es requisito de recurso | 002 | PT-25 (R-09) |
| «SVG/CSS dibujado» | **Descartado** (D2): queda un icono plano, no la caricatura. Motivo escrito en ficha 002 | 002 | — |
| «sprite sheet + CSS steps» | §10.4, ficha 002 (reglas del sheet) | 002 | PT-25 |
| «la personalidad es el ritmo: pausas largas, cara de espera, impaciencia contenida» | §2, RF-023 | 002 | PT-05 |
| «sin firma digital: ejecutable propio y listo» | §3.2, §13 | 004 | PT-21 |
| «un ejecutable sin firmar puede dar aviso del antivirus la primera vez» | R-03, §13 (README) | 004 | PT-21, CA-004-11 |
| «no queda por encima de algunas apps a pantalla completa (juegos)» | R-05, §3.2 | — | — (límite del SO, aceptado) |
| «cómo se haría: 1 ventana … 2 sprites … 3 zanahoria, arrastre y ⋮ … 4 empaquetar» | Es el orden de las fichas 001 → 002 → 003 → 004 | todas | — |
| «por confirmar: framework» | **Cerrada**: Tauri (D1) | 004 | — |
| «por confirmar: sprites de IA o SVG/CSS» | **Cerrada**: sprites PNG (D2) | 002 | — |
| «por confirmar: tres puntos sobre el personaje o en la bandeja» | **Cerrada**: los dos (D3 + D26) | 003 | — |

### 16.3 Lo que se descartó, con su motivo (no es un hueco: es una decisión)

| Frase o idea del requerimiento | Destino | Motivo |
|---|---|---|
| «frecuencia de parpadeo y zanahoria» ajustable por acción | RF-020 (`ritmo` por instancia) | Un control por acción multiplica el panel y permite romper la personalidad aprobada (D17); un solo ritmo escala todo sin tocar los tiempos por frame (§8.3) |
| «posición (recordar o centrar)» como elección | RF-016: siempre recuerda | La app recoloca sola si el monitor desaparece (§8.1); un botón «centrar» es una acción más en el ⋮ sin uso, apuntada como Q-10 |
| Sprites «generados con IA» | Fuera: no es función de la app | El motor reproduce packs; producir el dibujo es trabajo del autor del pack (R-09 vigila la coherencia) |
| SVG/CSS como forma de dibujo | Descartado en D2 | Un SVG/CSS da un icono plano que respira, no la caricatura (§2, ficha 002) |
| Editor de sprites o tienda de packs | §3.2 | Otra app y otro producto |
| Nombre libre por mascota (D18) | Campo `nombre` **visible y editable en el panel ⋮** (Q-10, cerrada el 2026-12-14). La acción «centrar» queda descartada | La acción «centrar» es un botón sin uso en el ⋮; el nombre sí se pidió en D18 |

### 16.4 Contradicciones encontradas y cerradas en este paso

| Qué se contradecía | Quién decía qué | Resolución |
|---|---|---|
| «Salir» desde el ⋮ | RF-032 y la ficha 003 (flujo y CA-003-17) lo daban por hecho; §9.2 y la tabla del ⋮ decían que el ⋮ no tiene nada global | **Salir solo desde la bandeja.** RF-032 y la ficha 003 corregidos; CA-003-17 pasa a comprobar que el ⋮ **no** ofrece nada global |
| «Dos entradas, nada más» en la bandeja | RF-027 lo decía y su propio criterio añadía «Salir» | RF-027: dos entradas propias **más** «Salir» (RF-032) |
| El panel de 280 px no cabe en la ventana | §9.1 y CA-001-2 exigían que el rect fuera el del dibujo; §9.2 ancla un panel de 280 px junto al personaje | La ventana **crece** mientras el panel está abierto y vuelve al rect del dibujo al cerrarlo; CA-001-2 se mide con el panel cerrado |
| «Interactivos: el cuerpo y el ⋮» | RF-014 no mencionaba el panel | RF-014: cuerpo, ⋮ **y el panel abierto** |
| Cálculo de la RAM por mascota | RNF-RAM dividía entre 9; el detalle de PT-11, entre 10 | Una sola fórmula: `(total_10 − total_0) / 10`, coherente con `base + N × por-mascota` (PT-11) |
| 10 mascotas «≤ 400 MB» con 60 + 10 × (20–40) | La suma da 260–460 MB | Se escribe el intervalo real y el objetivo se fija con PT-11 (Q-02); §18 actualizado |
| «Seis ajustes persistidos» cambiando «los seis controles» del ⋮ | El sexto control es «Quitar», que no se cambia | Los valores persistidos son los **controles editables del ⋮ + la posición** (con el `nombre` de Q-10, siete); CA-003-2 y PT-10 lo dicen así |
| `instancias_huerfanas` se usaba pero no existía en el esquema | RF-016, PT-28, R-06 y la ficha 003 la citaban; §8.1 no la declaraba | Añadida al `config.json` de §8.1 (esquema, ejemplo y tabla de validación) y a la de la ficha 003 |
| El ritmo en el manifest de ejemplo | La ficha 002 escribía `rápido` con tilde como valor del JSON | Valores del JSON sin tilde (`lento` · `normal` · `rapido`); la tilde es solo de la etiqueta en pantalla |
| La guía de lectura numeraba mal | `003-como-leer-el-sdd.md` mandaba a «§5 RF → §6 RNF → §15 qué apruebas» | Corregido a §6 RF → §7 RNF → §17 por confirmar → §18 qué apruebas |
| «Qué es» y glosario de la carpeta | `001-decisiones-del-proyecto.md` describía una sola mascota; el glosario no tenía pack, instancia, acción ni proporción | Ambos corregidos: el proyecto es el motor; el glosario gana los cuatro términos |

## 17. Por confirmar y decisiones previas a implementar

| # | Qué falta | Quién decide | Cuándo |
|---|---|---|---|
| **Q-01** | **Nombre definitivo de la app** (D29) — **CERRADA el 2026-12-14 por Jorge: `CompanionPets`**, con `%APPDATA%\CompanionPets\`, `CompanionPets.exe` y la clave del registro | **Jorge** | Cerrada |
| **Q-02** | **Umbrales de RAM** (`base`, `por-mascota`, total con 10) — **CERRADA el 2026-12-14 por Jorge: base ≤ 60 MB con cero mascotas; ≤ 40 MB por mascota; 10 mascotas en reposo ≤ 460 MB.** Es el techo de diseño y queda firme tras la medición PT-11 en pc (que corrige la cifra si hace falta). Se mantiene el criterio de estabilidad ya escrito (no crecer más del 10 % en 8 h) | **Jorge** | Cerrada |
| **Q-03** | Mecanismo de **arranque con Windows** — **CERRADA el 2026-12-14 por Jorge: clave `Run` de HKCU (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`).** Sin permisos de administrador y reversible: al apagarlo se borra la entrada | **Jorge** | Cerrada |
| **Q-04** | **Versiones mínimas** de Node, Rust y WebView2 — **CERRADA el 2026-12-14 por Jorge: Node 22 LTS · Rust estable con toolchain `msvc` · Visual Studio Build Tools 2022 (C++) · WebView2 el que trae Windows 11.** Se fija «última LTS/estable» al instalar en pc | **Jorge** | Cerrada |
| **Q-05** | **Campos desconocidos** del `config.json` — **CERRADA el 2026-12-14 por Jorge: CONSERVAR** (una versión futura que añada un campo no pierde datos). Lo comprueba PT-29 | **Jorge** | Cerrada |
| **Q-06** | **Ruta del proyecto en pc** — **CERRADA el 2026-12-14 por Jorge: `C:\Users\jorge\Documents\PJ\companion-pets`** | **Jorge** | Cerrada |
| **Q-07** | **Umbrales de clic vs. arrastre** y **tolerancia del hit-test** — **CERRADA el 2026-12-14 por Jorge: ≤ 4 px y ≤ 250 ms = clic; tolerancia +4 px sobre la silueta.** Valores de partida, se ajustan midiendo con PT-23 en pc | **Jorge** | Cerrada |
| **Q-08** | **Nombre del archivo del SDD**: sigue arrastrando el slug del plan (`008-convertir-el-sdd-de-una-mascota-bugs-bu.md`). **Cerrada en el paso 013**: se conserva el nombre. Renombrarlo rompe los enlaces de cinco fichas, de `003-como-leer-el-sdd.md`, de `002-requerimiento-desglosado.md` y de la obra de la cadena 001, sin ganar nada; el título del documento ya dice qué es. Es una decisión por defecto y se puede tumbar: si Jorge quiere otro nombre, es un `git mv` más un `grep -rl` de barrido | Jorge (solo si quiere otro nombre) | Cerrada |
| **Q-09** | **Los 20 cm en pantallas pequeñas** — **CERRADA el 2026-12-14 por Jorge: tope proporcional al 70 % del alto útil de la pantalla** (en 1080 px da los 20 cm; en 768 px baja a ~14 cm) | **Jorge** | Cerrada |
| **Q-10** | **Dos campos que el JSON acepta y el panel no ofrece** — **CERRADA el 2026-12-14 por Jorge: SÍ al campo `nombre` por mascota (visible y editable en el panel ⋮); NO a la acción «centrar» (se descarta)** | **Jorge** | Cerrada |

**Cerradas y no se reabren en esta cadena:** D1 (Tauri), D2 (sprites PNG), D17 (parpadeo 3–7 s / 120 ms,
zanahoria 20–60 s / 1–2 s), D19 (ventana por mascota), D20 (dos rutas de packs), D21 (contrato cerrado),
D22 (acciones genéricas), D23 (cm + proporción), D24 (presets + slider), D25 (techo de 10), D26 (bandeja),
D27 (cambio de personaje desde el ⋮), D28 (hablar documentado, no implementado), D30 (monitor + x/y),
D31 (validación de packs de terceros), D32 (arrastrar trae al frente), D33 (`schema_version` desde el día uno),
D29 (nombre de la app: **CompanionPets**, decidido el 2026-12-14).

**Aprobaciones de Jorge del 2026-12-14 (cierre de las ocho incógnitas que quedaron):**
- **Q-02 · RAM:** base ≤ 60 MB con cero mascotas · ≤ 40 MB por mascota · 10 mascotas en reposo ≤ 460 MB (techo de diseño; PT-11 corrige la cifra si hace falta).
- **Q-03 · Arranque con Windows:** clave `Run` de HKCU (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`); sin administrador y reversible.
- **Q-04 · Versiones mínimas:** Node 22 LTS · Rust estable con toolchain `msvc` · Visual Studio Build Tools 2022 (C++) · WebView2 el de Windows 11.
- **Q-05 · Campos desconocidos del `config.json`:** se conservan (PT-29).
- **Q-06 · Ruta del proyecto en pc:** `C:\Users\jorge\Documents\PJ\companion-pets`.
- **Q-07 · Clic vs. arrastre y hit-test:** ≤ 4 px y ≤ 250 ms = clic; tolerancia +4 px sobre la silueta (partida; PT-23 ajusta).
- **Q-09 · 20 cm en pantallas pequeñas:** tope proporcional al 70 % del alto útil (1080 px → 20 cm; 768 px → ~14 cm).
- **Q-10 · Nombre y «centrar»:** SÍ al campo `nombre` visible y editable en el ⋮; NO a la acción «centrar» (descartada).

## 18. Qué revisa y aprueba Jorge

Lo que necesita su firma **antes** de que exista una línea de código. Son seis puntos; el resto es consecuencia
de estos.

1. **El cambio de unidad: la instancia.** Que la configuración sea por mascota (personaje, posición, monitor,
   tamaño, ritmo, opacidad) y global solo el arranque y «añadir mascota». Si él quisiera, por ejemplo, un ritmo
   global que mande sobre todas, es ahora cuando se dice.
2. **El nombre de la app** (Q-01) — **cerrada el 2026-12-14 por Jorge: `CompanionPets`.** Ya no se firma: queda firme.
3. **La personalidad de Bugs, ahora como contenido del pack.** Las cifras no cambian (D17); lo que se aprueba
   es que pasen a estar en un `manifest.json` en lugar de en el código.
4. **El coste de la multiventana (D19).** Una ventana por mascota, con ≤ 40 MB por mascota y un techo de 10:
   ≤ 460 MB en reposo en el peor caso (§7 RNF-RAM; techo de diseño Q-02, cerrado el 2026-12-14). Se
   aprueba el coste **o** se cambia de arquitectura aquí, no después.
5. **El tamaño en cm y su trampa** (Q-09, cerrada el 2026-12-14): 5 / 10 / 20 cm con 20 cm = 70 % del alto de
   una pantalla de 1080 px, tope proporcional al 70 % del alto útil (en 768 px baja a ~14 cm), y el cm cambiando
   al mover la mascota entre monitores de distinta resolución. Es deliberado y hay que firmarlo.
6. **Que «hablar» queda fuera** (D28): se documenta el hueco y no se construye. Si él esperaba algo funcionando
   en la primera entrega, se aclara ahora.

Con esos seis puntos firmados, el SDD se considera aprobado y se pasa a implementar en pc, ficha por ficha.

---

## Fichas de feature

| # | Ficha | Qué cubre | Requisitos |
|---|---|---|---|
| 001 | [ventana-transparente-y-arrastre](features/001-ventana-transparente-y-arrastre.md) | Ventana por instancia, transparente, sin bordes, siempre encima, arrastrable, click-through, posición recordada | RF-012, RF-013, RF-014, RF-015, RF-016, RF-019, RF-033, RF-034 |
| 002 | [animacion-y-sprites](features/002-animacion-y-sprites.md) | Acciones del pack (frames, duración, cada cuánto) con el ritmo de la instancia; personalidad de Bugs | RF-020, RF-022, RF-023, RF-024, RF-025 |
| 003 | [configuracion-y-persistencia](features/003-configuracion-y-persistencia.md) | `config.json` con `instancias[]`, panel ⋮ por mascota, panel global mínimo, tema oscuro medido | RF-007, RF-008, RF-009, RF-010, RF-011, RF-017, RF-018, RF-021, RF-026, RF-027, RF-030, RF-031, RF-032 |
| 004 | [empaquetado-y-arranque](features/004-empaquetado-y-arranque.md) | Build en pc, `.exe`/`.msi`, paquete de packs, arranque con Windows, RAM con 1 y 10 mascotas | RF-028, RF-029, RNF-RAM, RNF-TAMANO, RNF-RENDIMIENTO |
| 005 | [catalogo-de-packs-de-personajes](features/005-catalogo-de-packs-de-personajes.md) | Pack declarativo, descubrimiento, validación y rechazo con motivo, catálogo, Bugs y el burro de Shrek | RF-001, RF-002, RF-003, RF-004, RF-005, RF-006 |
| 006 | [animacion-con-rive](features/006-animacion-con-rive.md) | Animación con Rive: runtime, inputs de la state machine, `rive` en el manifest; implementación en otra vuelta | RF-025, RF-035 |

**Cierre de la trazabilidad (paso 012).** Se recorrieron el encargo de la cadena (§16.1) y el requerimiento en
bruto del chat (§16.2): **55 frases con destino** (24 del encargo, 31 del texto en bruto), **6 descartes con su
motivo** (§16.3) y **11 contradicciones cerradas** (§16.4). Los huecos que aparecieron al recorrer —`Salir`
dentro del ⋮, la ventana que debe crecer para el panel, `instancias_huerfanas` sin declarar en el esquema, la
fórmula de RAM que dividía entre 9 y entre 10, los «seis ajustes» que no eran seis y el ritmo con tilde en el
JSON— quedaron corregidos en los archivos afectados, no anotados. Lo que no se cubre y no es un hueco está en
§3.2 (no-objetivos) y §16.3 (descartes); lo que espera la firma de Jorge, en §17 y §18.

## 19. Cierre de la cadena

**Qué se entregó.** Un SDD completo (§1–§19) y **cinco fichas de feature** con sus criterios de aceptación y
su plan de pruebas. Ninguna línea de código: la cadena termina en la especificación y espera la firma de Jorge
en §18. Lo que sigue es implementar en el nodo `pc`, ficha por ficha.

**Qué se conservó tal cual de la cadena 001.** Aprobado por Jorge y no se reabre:
- La **ventana transparente y el arrastre** (ficha 001): sin bordes, sin sombra, click-through, 1:1 con el cursor.
- El **tema oscuro medido** (RNF-TEMA, contraste 4,5:1 y 3:1), regla del workspace.
- El **empaquetado** (ficha 004): `.exe` portable y `.msi`/NSIS por usuario, sin administrador, sin firma.
- **D17 cerrada**: parpadeo cada 3–7 s con el párpado cerrado 120 ms; zanahoria cada 20–60 s masticada 1–2 s.

Lo que cambió al ampliar el alcance no fue ninguna de esas cosas, sino **dónde viven**: la personalidad de Bugs
pasa de código a `manifest.json`, y los sprites y la ventana pasan de «la mascota» a «cada instancia de un
personaje».

**Qué se corrigió porque el cambio de alcance lo dejó obsoleto.**
- Las fichas pasaron de **cuatro a cinco**: «catálogo de personajes» salió de la configuración y tiene ficha
  propia (005), porque el contrato del pack no es un ajuste sino una frontera de la app.
- `001-decisiones-del-proyecto.md` describía una sola mascota; ahora describe el motor.
- El glosario ganó **pack**, **instancia**, **acción** y **proporción**; sin esos cuatro términos el SDD no se
  puede leer.
- `003-como-leer-el-sdd.md` apuntaba a §5/§6/§15; ahora a §1 → §3 → §6 → §7 → §17 → §18.

**Qué no se hizo, a propósito.** No se renombró el archivo del SDD (Q-08, cerrada en este paso). No se tocó el
texto aprobado de las fichas 001–004 más allá de lo que el cambio de alcance volvía falso. No se creó la vista
previa: la app todavía no arranca.

**Lo que falta para implementar.** Las diez incógnitas de §17 quedaron **cerradas**: Q-08 en el paso 013 y las
otras nueve el 2026-12-14 por Jorge (Q-01 y las ocho de este paso). Con los seis puntos de §18 firmados, el
orden natural de implementación es **005** (el contrato del pack y su validación, que todo lo demás consume) →
**001** (la ventana) → **002** (las acciones) → **003** (la configuración) → **004** (el empaquetado y la
medición de RAM, que confirma el techo de Q-02).
