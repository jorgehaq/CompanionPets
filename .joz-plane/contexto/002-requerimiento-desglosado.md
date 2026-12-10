# Requerimiento desglosado — Mascota Bugs Bunny (Windows 11)

Documento de trabajo del paso 001 del plan `001-sdd-de-una-mascota-de-escritorio-bugs-bu`.
No es el SDD: fija qué se pide, qué falta decidir, el índice del SDD y la lista de features.
Fuentes: el requerimiento en bruto (ver `.joz-plane/chats/CH203/consolidados/001-Mascota Bugs Bunny en Windows.md`),
`.joz-plane/contexto/001-decisiones-del-proyecto.md` y las reglas del workspace.

Alcance de esta entrega: **solo documentación**. No se escribe código de la app, no se crea proyecto
Tauri, no se generan sprites. La cadena termina en el SDD y espera aprobación de Jorge.

---

## 1. Qué se pide

### 1.1 Actores

| Actor | Qué hace | Qué espera |
|---|---|---|
| **Jorge (usuario único)** | Arranca la app, arrastra la mascota, abre el menú ⋮, ajusta opciones, la cierra | Que el conejo viva en el escritorio sin estorbar, recordando cómo lo dejó |
| **La mascota (Bugs Bunny)** | Se queda quieto con los brazos cruzados, parpadea, come zanahoria, respira/se balancea | Nada: es el objeto animado, no negocia |
| **Windows 11 (SO anfitrión)** | Pinta la ventana transparente, la mantiene encima, la lanza al iniciar sesión, guarda el JSON en `%APPDATA%` | Un proceso discreto y de bajo consumo |
| **El instalador / empaquetado** | Instala el `.exe`/`.msi`, crea el acceso de arranque | Instalación sin cuenta de desarrollador ni firma digital |

No hay actores secundarios (sin red, sin cuentas, sin servidor, sin multiusuario).

### 1.2 Acciones

**De la mascota (automáticas, en bucle):**
- A1. Mantenerse quieta con los brazos cruzados y cara de aburrimiento (pose base).
- A2. Micro-movimiento de respiración / balanceo de pocos píxeles.
- A3. Parpadear cada **3–7 s**, con el párpado cerrado unos ~120 ms (sugerido en el consolidado; cifra a confirmar).
- A4. Cada **20–60 s**, sacar una zanahoria y masticarla 1–2 s (idem: valor propuesto, a confirmar).

**Del usuario sobre la mascota:**
- A5. Arrastrar la mascota con clic izquierdo y soltarla en cualquier punto de la pantalla.
- A6. Que la posición quede recordada entre ejecuciones.
- A7. Abrir el menú **⋮** (sobre el personaje o en la bandeja del sistema).
- A8. Cambiar: tamaño del conejo, ritmo de animaciones, opacidad, siempre encima, arranque con Windows, posición (recordar o centrar), salir.

**De la app:**
- A9. Ventana transparente, sin bordes ni barra de título, sin fondo opaco ni sombra del SO.
- A10. Ventana siempre encima del resto (configurable).
- A11. Persistir toda la configuración y la posición en un JSON en `%APPDATA%`.
- A12. Arrancar con Windows cuando el usuario lo active.
- A13. Cerrarse del todo desde «salir» (sin proceso zombi).

### 1.3 Datos

Un único archivo de configuración, JSON, en `%APPDATA%\<app>\config.json` (nombre exacto de carpeta: por confirmar).
Campos mínimos deducibles:

| Campo | Tipo | Origen |
|---|---|---|
| `posicion_x`, `posicion_y` | entero (px, coordenadas de pantalla) | A5 + A6 |
| `tamano` | entero o factor de escala | A8 |
| `opacidad` | 0.0–1.0 | A8 |
| `siempre_encima` | booleano | A8 + A10 |
| `arranque_con_windows` | booleano | A8 + A12 |
| `ritmo_parpadeo` / `ritmo_zanahoria` | rango en segundos o factor de velocidad | A8 + A3 + A4 |
| `recordar_posicion` | booleano (recordar vs. centrar al arrancar) | A8 |

Datos que **no** existen: telemetría, red, cuentas, base de datos, logs de usuario.

### 1.4 Límites (restricciones y no-objetivos)

**Técnicos y de plataforma:**
- L1. **Windows 11** exclusivamente. Linux/macOS fuera de alcance.
- L2. Stack recomendado: **Tauri** (frontend web + cáscaron Rust), ejecutable resultante de **5–10 MB**. Alternativas descartadas y su motivo quedan en el SDD.
- L3. La ventana debe ser transparente, sin bordes, sin decoración del SO y con `alwaysOnTop` conmutable.
- L4. Consumo de RAM objetivo bajo: es una app de fondo abierta todo el día (RNF obligatorio).
- L5. Separación por responsabilidades — ventana / estado / animación / configuración — y archivos bajo ~400 líneas.
- L6. Panel de configuración en **tema oscuro** con contraste medido (WCAG AA: 4,5:1 texto normal, 3:1 texto grande y controles). Es regla del workspace, no del texto bruto, y es RNF obligatorio.
- L7. Sin firma digital: no hay cuenta de desarrollador ni certificado; el `.exe`/`.msi` se distribuye tal cual y puede dar aviso de antivirus la primera vez.
- L8. No queda por encima de algunas apps a pantalla completa (juegos); con navegador o editor, sí.

**De proceso (esta entrega):**
- L9. **Sin código de la app.** Solo especificación, fichas y criterios de aceptación.
- L10. El SDD se redacta en **hp** (esta carpeta); la implementación y las pruebas futuras corren en el nodo **pc** (Windows 11), con rutas de pc.
- L11. Corto: **3–4 fichas de feature como máximo**, no una por detalle.
- L12. Lo que no se deduzca del texto se marca «(por confirmar)»; no se inventa.

**No-objetivos explícitos:**
- No es una mascota multiusuario, con cuentas, nube ni sincronización.
- No hay IA conversacional ni respuestas a eventos del escritorio (el conejo no reacciona a nada externo).
- No hay editor de sprites, ni tienda de pieles, ni más personajes.
- No hay soporte multi-monitor avanzado especificado (ver duda D7).
- No hay app móvil, ni web publicada, ni backend.

---

## 2. Decisiones abiertas (numeradas)

Lo que el texto no resuelve y hay que cerrar **antes de implementar**. Cada una lleva opciones y mi recomendación.

| # | Decisión | Opciones | Recomendación |
|---|---|---|---|
| **D1** | Stack: Tauri confirmado o se reconsidera Electron | Tauri / Electron / .NET / Python | **Tauri**: es lo recomendado por el requerimiento y el tamaño (5–10 MB) es requisito de facto |
| **D2** | Origen de los sprites | PNG generados con IA / SVG-CSS dibujado / sprite sheet + CSS `steps()` | **Sprite sheet PNG** con poses + `steps()`: es lo que da caricatura y lo más limpio de animar |
| **D3** | Dónde vive el menú ⋮ | Sobre el personaje / bandeja del sistema / ambos | **Sobre el personaje**, con bandeja como respaldo si el conejo queda fuera de pantalla |
| **D4** | Valores exactos de animación | Parpadeo 3–7 s y 120 ms cerrado; zanahoria 20–60 s y 1–2 s masticando. ¿Son fijos o configurables? | Fijos por defecto en el rango, con un único control de «ritmo» (lento/normal/rápido) en el panel |
| **D5** | Qué significa «ritmo» en el panel | ¿Multiplica los rangos de parpadeo y zanahoria, o se ajustan por separado? | **Un solo control** que escala ambos rangos; menos UI y menos que entender |
| **D6** | Nombre de la app y de la carpeta en `%APPDATA%` | p. ej. `BugsBunnyPet`, `bugs-pet`, otro | Uno corto y estable; se decide antes de empaquetar porque el `.msi` lo arrastra |
| **D7** | Multi-monitor | Soportar posición en pantalla secundaria / solo primaria | **Soportar las dos**, recordando el monitor junto con x/y; si no, la mascota «desaparece» al desconectar una pantalla |
| **D8** | Tamaño del conejo | Rango de escala permitido (px de alto mín–máx) | Definir mínimo y máximo en px y paso de escala; evita un conejo de 4 px o de 2000 |
| **D9** | Opacidad | Rango útil (p. ej. 0,3–1,0) y si afecta también al panel | Mínimo 0,3 (por debajo es un fantasma inusable) y el panel **siempre opaco** para que se lea |
| **D10** | Comportamiento del arrastre frente al clic | ¿Arrastrar mueve y un clic sin mover abre el ⋮? ¿Hay zona de agarre? | Clic corto sin desplazamiento abre el ⋮; arrastre mueve. Zona de agarre = todo el cuerpo |
| **D11** | «Salir» y cierre | ¿Salir del menú cierra siempre? ¿La X del teclado (`Alt+F4`), qué hace? | Salir cierra sin diálogo; `Alt+F4` hace lo mismo. Sin minimizar a bandeja salvo que se pida |
| **D12** | Arranque con Windows | ¿Entrada en el Registro `Run` o carpeta `Startup`? ¿Se revierte al desactivar? | La vía que use Tauri de fábrica para arranque automático; al desactivar, se quita la entrada |
| **D13** | Escritorio vs. por encima de todo | ¿Siempre encima por defecto, o «pegado al escritorio» (por debajo de las ventanas)? | **Siempre encima por defecto** (es lo que pide el texto), con la opción de apagarlo |
| **D14** | Idiomas y textos | ¿Solo español? ¿El panel tiene tooltips? | Solo español, textos cortos; sin i18n |
| **D15** | Verificación en pc | ¿Cómo se comprueba cada criterio en Windows sin código todavía? ¿Qué comandos? | El plan de pruebas de cada ficha declara la acción manual concreta y, cuando exista build, el comando de pc (`cargo tauri build`) |

> Las dudas D1–D3 son las que ya venían marcadas «por confirmar» en el consolidado. D4–D15 salen de leer el texto al detalle.

---

## 3. Índice de secciones del SDD

Archivo: `.joz-plane/contexto/sdd/001-sdd-de-una-mascota-de-escritorio-bugs-bu.md`

1. **Resumen de una página** — qué se documenta, para qué, qué features salen
2. **Qué es y por qué** — la mascota, la personalidad (ritmo, pausas), el problema que resuelve
3. **Alcance** — 3.1 Dentro · 3.2 Fuera (no-objetivos)
4. **Actores y casos de uso** — usuario único, la mascota, el SO anfitrión
5. **Requisitos funcionales** — RF-001 en adelante, uno por acción observable, cada uno con su criterio de aceptación
6. **Requisitos no funcionales** — RNF-TEMA (oscuro, contraste WCAG AA) · RNF-RAM (consumo en reposo) · RNF-ESTRUCTURA (responsabilidades y ~400 líneas) · RNF-TAMANO (ejecutable 5–10 MB) · RNF-PLATAFORMA (solo Windows 11)
7. **Modelo de datos** — el JSON de `%APPDATA%`: campos, tipos, valores por defecto, validación, qué pasa si está corrupto
8. **Interfaces** — ventana del personaje (zona de arrastre, ⋮) y panel de configuración (controles, estados, foco); no hay API de red
9. **Arquitectura** — Tauri: frontend web + cáscaron Rust; módulos ventana / estado / animación / configuración; alternativa descartada (Electron) y motivo
10. **Empaquetado y ejecución en pc** — build en el nodo pc (Windows 11), rutas, `.exe`/`.msi`, arranque con Windows, aviso de antivirus
11. **Plan de pruebas** — cómo se verifica cada criterio, qué es manual y qué es comando
12. **Riesgos** — transparencia y click-through en Windows, always-on-top frente a apps a pantalla completa, aviso de antivirus, deriva del JSON, consumo en reposo
13. **Trazabilidad: frase del requerimiento → dónde se cubre** — tabla obligatoria del paso 005
14. **Por confirmar y decisiones previas a implementar** — las D1–D15 que sigan abiertas

Fichas de feature (enlazadas desde el índice):

- `features/001-ventana-transparente-y-arrastre.md`
- `features/002-animacion-y-sprites.md`
- `features/003-configuracion-y-persistencia.md`
- `features/004-empaquetado-y-arranque.md`

Cada ficha lleva las mismas secciones: objetivo · actores · flujo principal · casos borde y errores · criterios de aceptación verificables · plan de pruebas.

---

## 4. Lista de features (4 fichas, el máximo que fija el plan)

| # | Slug | Qué cubre | Requisitos que arrastra |
|---|---|---|---|
| 001 | `ventana-transparente-y-arrastre` | Ventana sin bordes, transparente, siempre encima, arrastrable, posición recordada, ⋮ como punto de entrada | A5, A6, A9, A10, A11 (posición), A13 |
| 002 | `animacion-y-sprites` | Pose base con brazos cruzados, respiración, parpadeo 3–7 s, zanahoria 20–60 s, sprite sheet y su pipeline | A1, A2, A3, A4 |
| 003 | `configuracion-y-persistencia` | Panel ⋮ completo (tamaño, ritmo, opacidad, siempre encima, arranque, posición, salir), tema oscuro medido, JSON en `%APPDATA%`, validación y valores por defecto | A7, A8, A11, L6 |
| 004 | `empaquetado-y-arranque` | Build en pc, `.exe`/`.msi`, tamaño 5–10 MB, arranque con Windows, comportamiento del antivirus, RAM en reposo | A12, L1, L2, L4, L7, L10 |

**Por qué 4 y no más:** el plan lo fija; además cada ficha agrupa por responsabilidad, no por detalle. El tamaño, la opacidad y el ritmo son campos del panel, no features.

---

## Huecos detectados en esta pasada

> **Cerrado en el paso 005:** cada hueco de esta lista tiene su destino en el SDD §13 (tabla frase →
> dónde se cubre) y el registro de contradicciones y frases sin destino está en §13.11. Esta lista se deja
> como estaba para conservar el rastro de lo que se detectó al desglosar.

- El texto bruto **no dice** el nombre comercial de la app ni la carpeta de `%APPDATA%` (D6).
- **No dice** qué pasa con el conejo en multi-monitor (D7), ni los rangos de tamaño y opacidad (D8, D9).
- Sí dice que se arrastra y se recuerda la posición, pero **no** cómo se distingue arrastrar de abrir el ⋮ (D10).
- El requerimiento menciona «arranque con Windows» sin decir el mecanismo (D12).
- El tema oscuro, el contraste medido, el techo de ~400 líneas y la separación por responsabilidades **no vienen del texto**: son reglas del workspace y entran como RNF obligatorios.
