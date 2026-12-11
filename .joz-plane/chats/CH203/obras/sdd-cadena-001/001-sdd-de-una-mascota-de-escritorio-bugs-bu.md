# SDD — Mascota de escritorio Bugs Bunny (Windows 11)

> **Referencia histórica** (cadena 001). Se movió aquí al empezar el SDD del motor de mascotas
> (`.joz-plane/contexto/sdd/008-convertir-el-sdd-de-una-mascota-bugs-bu.md`). Sus enlaces relativos a
> `../002-…` y `../001-…` apuntan a rutas que ya no existen desde esta carpeta; el contenido y la
> personalidad de Bugs Bunny que describe siguen vigentes y el paso 010 los reutiliza.

> Estado: **cerrado para revisión** (pasos 003, 004, 005 y 006). Espera el ajuste y la aprobación de Jorge;
> no se implementa nada hasta entonces.
> Fuente: `.joz-plane/contexto/002-requerimiento-desglosado.md` (actores A1–A13, límites L1–L12, dudas D1–D15)
> y `.joz-plane/contexto/001-decisiones-del-proyecto.md`.
> Alcance de la entrega: **solo especificación**. Ninguna sección de este documento implica código escrito.

## 0. Índice

| § | Sección | Qué contiene |
|---|---|---|
| 1 | Resumen de una página | Qué se documentó, para qué y qué fichas salieron |
| 2 | Qué es y por qué | Valor de la mascota y las tres decisiones que mandan |
| 3 | Alcance | Dentro / fuera, con el motivo de cada no-objetivo |
| 4 | Actores y casos de uso | CU-01 … CU-06 |
| 5 | Requisitos funcionales | RF-001 … RF-022, cada uno con su criterio |
| 6 | Requisitos no funcionales | RNF-TEMA, RNF-RAM, RNF-ESTRUCTURA, RNF-TAMANO, RNF-PLATAFORMA, RNF-ACCESIBILIDAD |
| 7 | Modelo de datos | `%APPDATA%\BugsBunnyPet\config.json`: campos, defaults, validación, escritura atómica |
| 8 | Interfaces | Ventana del personaje, panel ⋮, comandos IPC |
| 9 | Arquitectura | Decisión Tauri, alternativas descartadas, módulos |
| 10 | Compilación y ejecución en pc | Rutas de pc, requisitos, build, instalación, desinstalación |
| 11 | Plan de pruebas | PT-01 … PT-22, con tipo (comando / manual) |
| 12 | Riesgos | R-01 … R-11 con mitigación |
| 13 | Trazabilidad | Frase del requerimiento → dónde se cubre; huecos cerrados |
| 14 | Por confirmar | Decisiones cerradas y las 10 que faltan antes de implementar |
| 15 | Qué revisa y aprueba Jorge | Qué mirar para aprobar y con qué se sigue |

**Fichas de feature** (el detalle por feature vive en su archivo; el resumen de requisitos está en la tabla al pie):

| # | Ficha | Qué cubre |
|---|---|---|
| 001 | [Ventana transparente y arrastre](features/001-ventana-transparente-y-arrastre.md) | Transparencia, sin bordes, siempre encima, arrastre, posición recordada, entrada ⋮ |
| 002 | [Animación y sprites](features/002-animacion-y-sprites.md) | Pose base, respiración, parpadeo 3–7 s, zanahoria 20–60 s, sprite sheet |
| 003 | [Configuración y persistencia](features/003-configuracion-y-persistencia.md) | Panel ⋮ completo, tema oscuro medido, JSON, validación y defaults |
| 004 | [Empaquetado y arranque](features/004-empaquetado-y-arranque.md) | Build en pc, `.exe`/`.msi`, tamaño, arranque con Windows, RAM, cero red |

**Fuentes previas:** [requerimiento desglosado](../002-requerimiento-desglosado.md) · [decisiones del proyecto](../001-decisiones-del-proyecto.md) · [requerimiento en bruto](<../../chats/CH203/consolidados/001-Mascota Bugs Bunny en Windows.md>).

## 1. Resumen de una página

**Qué se documentó.** La especificación completa de una app de escritorio para **Windows 11**: un Bugs Bunny
de cuerpo entero, quieto y con los brazos cruzados, que vive encima del resto de ventanas en una ventana
**transparente y sin bordes**, se arrastra con el ratón, parpadea cada 3–7 s y cada 20–60 s se come una
zanahoria. Un botón **⋮** abre un **panel de configuración en tema oscuro** (tamaño, ritmo, opacidad, siempre
encima, arranque con Windows, posición y salir) cuyos valores se guardan en un JSON en `%APPDATA%`.

**Para qué.** Para que Jorge apruebe el diseño antes de escribir una línea de código. Esta fase **no
implementa nada** (L9): no hay proyecto Tauri creado, ni sprites generados, ni build. Lo que se entrega son
los requisitos, las fichas y los criterios de aceptación verificables; la implementación empieza cuando Jorge
dé el visto bueno.

**Qué salió.** Un SDD (estas secciones) y **cuatro fichas de feature** — el corte mínimo que cubre el
producto sin una ficha por detalle:

| Ficha | De qué es dueña |
|---|---|
| **001 · Ventana y arrastre** | Que el conejo se vea pintado en el escritorio, se mueva pegado al cursor y vuelva donde estaba |
| **002 · Animación y sprites** | Que se comporte como Bugs Bunny: pose base, respiración, parpadeo y zanahoria |
| **003 · Configuración y persistencia** | El panel ⋮, el tema oscuro medido y el JSON que recuerda los ajustes |
| **004 · Empaquetado y arranque** | Que salga un `.exe` de 5–10 MB, arranque con Windows y no gaste de más |

- **Stack:** Tauri (frontend web + cascarón Rust), ejecutable de 5–10 MB (§9).
- **Animación:** sprite sheet PNG con fondo transparente y temporizadores aleatorios (§9, ficha 002).
- **RNF obligatorios:** tema oscuro con contraste medido (§6 RNF-TEMA), separación por responsabilidades con
  archivos bajo ~400 líneas (§6 RNF-ESTRUCTURA), RAM baja por ser app de fondo todo el día (§6 RNF-RAM).
- **Qué no es:** ni red, ni cuentas, ni nube, ni IA conversacional, ni más personajes (§3.2).
- **Quién lo implementa y lo prueba:** el nodo **pc** (Windows 11), con rutas de pc (§10). El SDD se escribe
  y versiona en **hp** (§10).

**Lo que falta antes de implementar** (detalle y responsables en §14, columnas «Por confirmar»):

- **Diez decisiones abiertas:** D6 (nombre de app y carpeta), D8 (rango de tamaño), D12 (mecanismo de
  arranque con Windows), D15 (comandos de verificación en pc), D16 (versiones de Node/Rust/WebView2),
  D18 (campos desconocidos del JSON), D19 (umbral de RAM),
  D20 (detalle de la bandeja), D21 (atajo de emergencia), D22 (umbrales de clic vs. arrastre).
- **Cuatro criterios que aún no tienen comando** (declarados en §13.12): pose base > 90 %, «sin pixelado»,
  opacidad del panel y contraste del tema. Quedan «manual» o «sin verificar», nunca «verde».


## 2. Qué es y por qué

Una mascota de escritorio es un personaje que ocupa la pantalla sin pedir nada: no abre ventanas, no
notifica, no interrumpe. Su valor no está en la función sino en la **compañía y el ritmo**: pausas largas,
cara de espera, impaciencia contenida. Sin ese ritmo es un monigote que se mueve; con él es Bugs Bunny.

El problema que resuelve es concreto: Jorge quiere un personaje propio en el escritorio de Windows 11 que
se pueda colocar en cualquier parte, que no robe foco ni espacio, y que dure abierto todo el día sin que se
note en la batería ni en la RAM. De ahí salen las tres decisiones que mandan sobre el resto:

1. **Ventana transparente sin bordes y siempre encima.** El personaje se ve como si estuviera pintado en el
   escritorio; no hay marco, ni barra de título, ni fondo.
2. **Consumo bajo y ejecutable pequeño.** Es una app de fondo: Tauri en lugar de Electron (§9).
3. **Configuración mínima y persistente.** Lo que Jorge ajusta una vez no se vuelve a ajustar.

Personalidad (lo que hace que sea él y no un GIF): brazos cruzados, mirada de aburrimiento, respiración de
pocos píxeles, parpadeo seco y una zanahoria de vez en cuando. La zanahoria es el chiste: aparece sin
aviso, se come rápido y desaparece.

## 3. Alcance

### 3.1 Dentro

- Ventana del personaje: transparente, sin decoración, sin sombra del SO, siempre encima (conmutable),
  arrastrable, tamaño escalable y opacidad ajustable.
- Memoria de posición entre ejecuciones, incluido el monitor cuando hay varios.
- Animación del personaje: pose base, respiración/balanceo, parpadeo 3–7 s y zanahoria 20–60 s, con un
  control único de ritmo.
- Menú **⋮** y panel de configuración en tema oscuro con contraste medido.
- Persistencia en `%APPDATA%\BugsBunnyPet\config.json` con validación, valores por defecto y recuperación ante
  archivo corrupto.
- Arranque con Windows conmutable desde el panel (activar y desactivar).
- Salida limpia: «Salir» y `Alt+F4` cierran el proceso entero, sin zombis.
- Empaquetado a `.exe`/`.msi` sin firma digital y ejecución/prueba en el nodo pc.
- Documentación: SDD, 4 fichas de feature y plan de pruebas.

### 3.2 Fuera (no-objetivos)

- **Otros sistemas operativos:** Linux y macOS no se soportan (L1). El código puede quedar portable, pero no
  es un criterio de aceptación.
- **Más personajes, pieles, editor de sprites o tienda.** Un personaje, un set de sprites.
- **IA conversacional o reactiva:** el conejo no responde al escritorio, ni a clics externos, ni a la hora,
  ni a notificaciones. No hay diálogos ni burbujas de texto.
- **Red, cuentas, nube, sincronización, telemetría, actualizaciones automáticas.** Cero peticiones salientes,
  y eso es criterio verificable: RF-021 (ficha 004, CA-004-13).
- **Backend, app móvil, versión web publicada.**
- **Temas claros, i18n o selector de idioma.** Interfaz solo en español.
- **Multi-monitor «avanzado»:** se guarda el monitor de la posición, no hay gestión de escritorios virtuales,
  ni de DPI mixtos más allá de lo que haga Windows (§12 R-05).
- **Firma digital / cuenta de desarrollador:** el binario se distribuye sin firmar (L7).
- **Garantizar estar por encima de apps a pantalla completa exclusiva** (juegos): comportamiento del SO (§12 R-02).

## 4. Actores y casos de uso

| Actor | Qué hace | Qué espera |
|---|---|---|
| **Jorge (usuario único)** | Arranca la app, arrastra la mascota, abre ⋮, ajusta opciones, la cierra | Que el conejo viva en el escritorio sin estorbar y recuerde cómo lo dejó |
| **La mascota** | Objeto animado: pose base, respira, parpadea, come zanahoria | Nada: no negocia ni reacciona |
| **Windows 11** | Pinta la ventana transparente, la mantiene encima, la lanza al iniciar sesión, aloja el JSON | Un proceso discreto y de bajo consumo |
| **Instalador** | Instala el `.exe`/`.msi` y deja el acceso de arranque | Instalación sin firma ni cuenta de desarrollador |

**Casos de uso**

- **CU-01 Arranque en frío.** Jorge abre la app → aparece el conejo en la posición recordada (o centrado) →
  empieza a animarse solo. No hay splash, ni diálogo, ni bienvenida.
- **CU-02 Colocar la mascota.** Jorge la arrastra → la suelta → la posición se guarda al soltar (o al cerrar;
  ver RF-006) → al reiniciar aparece donde la dejó.
- **CU-03 Ajustar el personaje.** Jorge abre ⋮ → mueve tamaño, ritmo u opacidad → ve el cambio en vivo →
  cierra el panel. Cada cambio se persiste.
- **CU-04 Convivencia.** Jorge trabaja en el navegador o el editor con el conejo encima; si estorba, baja la
  opacidad o apaga «siempre encima».
- **CU-05 Despedida.** Jorge abre ⋮ → Salir → el proceso termina (visible en el Administrador de tareas).
- **CU-06 Persistencia rota.** El JSON se corrompe o se edita a mano con basura → la app arranca con valores
  por defecto, guarda copia del archivo malo y no se cuelga.

## 5. Requisitos funcionales (RF-001 …)

Convención: cada RF es una acción **observable**. «Criterio» es lo que se mira; cómo se verifica y si es
comando o manual está en §11.

| ID | Requisito | Criterio de aceptación |
|---|---|---|
| **RF-001** | Pose base: cuerpo entero con brazos cruzados y cara de aburrimiento, mirando al frente. | Al arrancar, el personaje se ve completo, sin recortes, con los brazos cruzados; es la imagen por defecto más del 90 % del tiempo, medido sobre el log de animación (ficha 002, CA-002-01). |
| **RF-002** | Micro-animación de respiración/balanceo de pocos píxeles (±1–2 px), en bucle continuo. Se desactiva si el SO tiene «reducir animaciones» activado; el parpadeo y la zanahoria se mantienen (ficha 002, B-06). | Mirando fijamente 10 s se percibe movimiento sutil; el personaje no se desplaza de su sitio ni cambia de tamaño. Con «reducir animaciones» del SO activo, no hay balanceo y el personaje sigue visible. |
| **RF-003** | Parpadeo: cada **3–7 s** (intervalo aleatorio dentro del rango), párpado cerrado ~120 ms. | En 60 s de observación se cuentan entre 8 y 20 parpadeos y ninguno con el ojo cerrado más de ~200 ms. |
| **RF-004** | Zanahoria: cada **20–60 s** (aleatorio) saca una zanahoria y la mastica **1–2 s**; después vuelve a la pose base. | En 3 min se cuentan entre 3 y 9 eventos de zanahoria; cada uno dura 1–2 s y termina en la pose base. |
| **RF-005** | Arrastre: clic izquierdo sostenido sobre el cuerpo mueve la ventana; al soltar, se queda donde está. | Arrastrar desde el cuerpo a otra esquina mueve la ventana con el cursor; no hay salto ni desplazamiento relativo. |
| **RF-006** | Memoria de posición: con «Recordar posición» activo (valor por defecto), al cerrar y reabrir aparece en la misma posición (x, y y monitor). Con la opción apagada manda RF-014. | Mover a una zona distinta, cerrar, reabrir → aparece en las mismas coordenadas (±0 px). |
| **RF-007** | Menú **⋮**: botón en la esquina superior del personaje (visible al pasar el ratón y siempre con el panel abierto) que abre el panel; un clic corto sobre el cuerpo del conejo también lo abre (§8.1, D10). Si el personaje quedó fuera de pantalla, el panel sigue accesible por la bandeja del sistema (D3; detalle de bandeja, D20). | El clic en ⋮ abre el panel en menos de 200 ms; con el personaje fuera de la vista, el panel sigue siendo alcanzable. |
| **RF-008** | Panel de configuración con **los seis ajustes** —tamaño, ritmo, opacidad, siempre encima, arranque con Windows, recordar posición— y **las dos acciones** —«Centrar ahora» y «Salir»—: ocho controles en total. | El panel muestra los ocho controles; ninguno falta ni está deshabilitado sin explicación. |
| **RF-009** | Tamaño: escala el personaje entre un mínimo y un máximo, con pasos discretos; afecta al tamaño de la ventana, no a la calidad del sprite. | Mover el control cambia el alto del personaje en vivo, sin deformarlo ni pixelarlo en los valores válidos (rango propuesto `80–320` px, paso 20; **por confirmar**, D8). |
| **RF-010** | Ritmo: **un solo** control (lento / normal / rápido) que escala los rangos de parpadeo y de zanahoria a la vez. | En «rápido» aumentan ambos eventos; en «lento» bajan ambos; el control no desincroniza los valores del rango (§7 `ritmo`). |
| **RF-011** | Opacidad: ajusta la del personaje entre un mínimo útil y 1,0, sin afectar al panel (que siempre es opaco). | Bajar el control hace translúcido al conejo; el panel abierto conserva su opacidad y su legibilidad. |
| **RF-012** | Siempre encima: conmutable. Encendido por defecto. | Con la opción activa, la mascota queda por encima de navegador y editor al solaparse; al apagarla, queda detrás. |
| **RF-013** | Arranque con Windows: al activarlo, la app se lanza al iniciar sesión; al desactivarlo, la entrada desaparece. | Activar → reiniciar sesión → la mascota aparece sola. Desactivar → reiniciar sesión → no aparece, y no queda entrada huérfana. |
| **RF-014** | Posición: «recordar posición» activo = vuelve donde estaba; desactivado = se centra en el monitor principal. | Con la opción apagada, cada arranque la coloca en el centro; con ella encendida, en las coordenadas guardadas. |
| **RF-015** | Salir: cierra la app y su proceso, sin diálogo de confirmación. `Alt+F4` hace lo mismo. | Tras «Salir», el proceso no aparece en el Administrador de tareas y no queda icono en la bandeja. |
| **RF-016** | Ventana transparente, sin bordes, sin barra de título, sin sombra del SO. | El escritorio y las ventanas de detrás se ven a través del área vacía; no hay marco, ni esquinas redondeadas del SO, ni sombra. |
| **RF-017** | Persistencia: toda la configuración y la posición se guardan en `%APPDATA%\BugsBunnyPet\config.json` y se releen al arrancar. | Cambiar cualquier opción, cerrar, reabrir → el valor se mantiene y el JSON en disco lo refleja (§7). |
| **RF-018** | Recuperación: si el JSON está corrupto, ilegible o con valores fuera de rango, la app arranca con valores por defecto, deja copia del archivo malo y sigue funcionando. | Corromper el JSON a mano → reabrir → aparece con valores por defecto, sin error visible y con el respaldo creado. |
| **RF-019** | Una sola instancia: si la app ya corre, un segundo lanzamiento no crea otra mascota; la ventana existente se trae al frente **sin robar el foco** (ficha 001, B-06). | Lanzar dos veces → sigue habiendo un solo proceso y un solo conejo. |
| **RF-020** | Sin escritura en el directorio de instalación: todos los datos de usuario van a `%APPDATA%`; la app no requiere permisos de administrador. | Ejecutada por un usuario estándar funciona completa; no pide UAC ni escribe en `Program Files` (verificación manual, ficha 004 CA-004-09). |
| **RF-021** | Cero red: el proceso no abre conexiones salientes (ni telemetría, ni comprobación de actualizaciones, ni fuentes remotas). | `tools\medir.ps1 -Que red -Minutos 5` → cero conexiones salientes del proceso (ficha 004, CA-004-13). |
| **RF-022** | No roba el foco: al arrancar, la ventana aparece sin activarse y el teclado se queda donde Jorge estaba escribiendo. El panel sí toma el foco al abrirse. | Con el Bloc de notas en primer plano, arrancar la app: el proceso con el foco sigue siendo el Bloc de notas (ficha 001, CA-001-12). |

## 6. Requisitos no funcionales

### RNF-TEMA — Tema oscuro con contraste medido (WCAG AA)

Obligatorio por regla del workspace. Tema **oscuro**, claro en todo: personaje, panel, menús, estados vacíos
y de error, foco visible y scrollbar. Nada de `filter: invert()` ni de interruptor de tema.

Tokens propuestos (contraste calculado con la fórmula WCAG 2.1 sobre el fondo base; **a re-medir con
herramienta al implementar**):

| Token | Valor | Uso | Contraste sobre `--fondo` |
|---|---|---|---|
| `--fondo` | `#121212` | Fondo del panel | — |
| `--texto` | `#E8E8E8` | Texto normal | 15,3:1 ✔ (≥ 4,5) |
| `--texto-tenue` | `#A8A8A8` | Etiquetas secundarias | 7,9:1 ✔ (≥ 4,5) |
| `--acento` | `#F5C542` | Zanahoria: valores activos, foco | 11,5:1 ✔ (≥ 4,5) |
| `--error` | `#FF6B6B` | Mensajes de error | 6,8:1 ✔ (≥ 4,5) |
| `--borde` | `#3A3A3A` | Separadores decorativos | 1,65:1 (decorativo, no lleva información) |
| `--borde-control` | `#6E6E6E` | Contorno de controles, anillo de foco | 3,7:1 ✔ (≥ 3 en UI) |

Criterio de aceptación: **4,5:1** mínimo en texto normal, **3:1** en texto grande y en bordes/indicadores de
interfaz; ningún estado (error, aviso, éxito, deshabilitado) se distingue solo por color; el foco de teclado
se ve siempre. Un criterio sin medición no cuenta: la medición se hace con herramienta (§11, PT-14).

### RNF-RAM — Consumo en reposo

Es una app de fondo abierta todo el día. Objetivo: **≤ 100 MB de working set en reposo** (personaje visible,
sin panel abierto), sin crecimiento sostenido en 8 h de uso (proceso estable, sin fugas).
**(por confirmar: el umbral exacto lo fija Jorge; 100 MB es la propuesta de partida.)**

### RNF-ESTRUCTURA — Responsabilidades y ~400 líneas

Cuatro responsabilidades separadas y sin mezclarse: **ventana** (transparencia, arrastre, encima, medidas),
**estado** (configuración vigente y su validación), **animación** (timers, frames, sprite sheet) y
**configuración** (panel y persistencia). Ningún archivo de código pasa de ~400 líneas; si crece, se parte
por responsabilidad antes de seguir. Lógica de negocio (validación, defaults) no vive en el HTML.

### RNF-TAMANO — Ejecutable 5–10 MB

El binario principal compilado en release debe pesar **entre 5 y 10 MB**. El instalador (`.msi`/NSIS) puede
ser mayor. Se acepta depender del **WebView2 Runtime** del sistema (viene con Windows 11) en lugar de
empaquetarlo; si no estuviera, el instalador debe avisar y ofrecer instalarlo **(por confirmar estrategia)**.

### RNF-PLATAFORMA — Solo Windows 11

Objetivo único: **Windows 11 x64**. Se compila y se prueba en el nodo **pc**. Windows 10 no es objetivo
(puede funcionar, no se prueba). Linux/macOS fuera de alcance (L1).

### RNF-ACCESIBILIDAD — Foco y teclado del panel

El panel se maneja con teclado: `Tab` recorre los controles en orden lógico, el foco es visible (anillo de
2 px con `--acento` o `--borde-control`), `Esc` cierra el panel y devuelve el foco al personaje. Todo control
tiene etiqueta textual (no solo icono).

## 7. Modelo de datos — `%APPDATA%\BugsBunnyPet\config.json`

Un único archivo. Sin base de datos, sin telemetría, sin red. **Nombre exacto de la carpeta: por confirmar**
(D6); en este documento se usa `BugsBunnyPet` como marcador.

```json
{
  "version": 1,
  "posicion": { "x": 120, "y": 640, "monitor": "\\\\.\\DISPLAY1" },
  "tamano": 160,
  "opacidad": 1.0,
  "siempre_encima": true,
  "arranque_con_windows": false,
  "ritmo": "normal",
  "recordar_posicion": true
}
```

| Campo | Tipo | Defecto | Válido | Si llega inválido |
|---|---|---|---|---|
| `version` | entero | `1` | `1` | Se ignora; si es mayor que el soportado, se avisa y se usan defaults |
| `posicion.x`, `posicion.y` | entero (px de pantalla) | centro del monitor principal | dentro de algún monitor conectado | Se sustituye por el centro (evita mascota fuera de pantalla) |
| `posicion.monitor` | string (id del monitor) | monitor principal | id existente | Si ese monitor ya no está, se recoloca en el principal conservando x/y relativos |
| `tamano` | entero (alto en px) | `160` | rango a confirmar (D8), propuesta `80–320` | Se recorta al extremo más cercano |
| `opacidad` | número | `1.0` | `0.3–1.0`, paso `0.05` | Se recorta a `0.3–1.0` |
| `siempre_encima` | booleano | `true` | `true`/`false` | No booleano → defecto |
| `arranque_con_windows` | booleano | `false` | `true`/`false` | No booleano → defecto **y** se reconcilia con la entrada real del SO |
| `ritmo` | enum | `"normal"` | `"lento"`/`"normal"`/`"rapido"` | Valor desconocido → `"normal"` |
| `recordar_posicion` | booleano | `true` | `true`/`false` | No booleano → defecto |

**Reglas de escritura**

- Escritura **atómica**: se escribe `config.json.tmp` y se renombra sobre el definitivo (nunca un JSON a medias).
- Se escribe al cambiar cualquier valor en el panel y al soltar el arrastre; no se escribe en cada frame.
- Campos desconocidos se conservan al reescribir (tolerancia a versiones futuras) o se descartan: **(por confirmar, D18)**. Mientras D18 no se cierre, la implementación conserva.
- **Archivo corrupto:** no se borra. Se renombra a `config.json.bak-<timestamp>`, se generan valores por
  defecto y se sigue (RF-018).
- **Sin permisos de escritura en `%APPDATA%`:** la app funciona en memoria durante esa sesión y avisa una vez
  en el panel; no se cierra.
- El archivo **no contiene rutas de instalación, ni credenciales, ni datos personales**.

## 8. Interfaces

### 8.1 Ventana del personaje

- Superficie del tamaño del sprite escalado (ancho proporcional al alto), **fondo transparente**.
- Toda la silueta del conejo es **zona de arrastre** (D10).
- **Clic vs. arrastre:** si el botón se suelta con ≤ 4 px de desplazamiento y en ≤ 250 ms, se considera clic
  y abre el panel; si se mueve más, es arrastre. Umbrales a confirmar en la práctica.
- **⋮** en la esquina superior derecha del personaje: visible al pasar el ratón por encima y siempre con el
  panel abierto. Abre el panel igual que el clic corto.
- **Con el personaje fuera de pantalla**, el panel se alcanza por la **bandeja del sistema** (D3; detalle
  de la bandeja, por confirmar, D20) y, como último recurso, por el atajo `Ctrl+Alt+B` (propuesta, D21).
- El clic sobre un píxel **transparente** del PNG no captura: pasa a la ventana de detrás. Consecuencia:
  solo el cuerpo del conejo y el ⋮ son interactivos; el resto de la ventana es invisible a los clics.
- No hay barra de título, ni botón de cerrar, ni menú contextual del sistema.

### 8.2 Panel de configuración

Panel compacto (propuesta: 280 px de ancho) anclado junto al personaje, fondo `--fondo`, todos los controles
visibles sin scroll a 100 % de escala.

| Control | Tipo | Rango / valores | Efecto |
|---|---|---|---|
| Tamaño | slider | `80–320` px (D8) | Escala el personaje en vivo |
| Ritmo | segmentado | Lento · Normal · Rápido | Escala parpadeo y zanahoria (RF-010) |
| Opacidad | slider | `0.3–1.0`, paso `0.05` | Opacidad del personaje |
| Siempre encima | interruptor | on/off | `alwaysOnTop` |
| Arrancar con Windows | interruptor | on/off | Alta/baja del arranque automático |
| Recordar posición | interruptor | on/off | Memoria vs. centrado |
| Centrar ahora | botón | — | Recoloca en el centro del monitor principal |
| Salir | botón | — | Cierra la app (RF-015) |

Estados: normal, hover, activo, foco, deshabilitado y **error** (p. ej. no se pudo guardar) con texto en
`--error`. Sin estados vacíos posibles (el panel siempre tiene valores).

### 8.3 IPC frontend ↔ cascarón (sin API de red)

No hay API HTTP ni sockets. La comunicación es por comandos Tauri internos:

| Comando | Entrada | Salida |
|---|---|---|
| `get_config` | — | objeto de configuración vigente |
| `set_config` | objeto parcial | configuración aplicada y validada |
| `set_always_on_top` | booleano | estado aplicado |
| `set_window_size` | alto en px | tamaño aplicado |
| `set_opacity` | número 0.3–1.0 | opacidad aplicada |
| `center_window` | — | posición aplicada |
| `set_autostart` | booleano | estado real del arranque |
| `quit` | — | cierra el proceso |

## 9. Arquitectura

**Decisión: Tauri** (frontend web + cascarón Rust). La ventana transparente, sin decoración y siempre encima
son opciones de configuración de ventana casi de fábrica; el binario queda en el rango de 5–10 MB y el
proceso en reposo no arrastra un Chromium completo.

**Alternativas descartadas**

| Alternativa | Motivo del descarte |
|---|---|
| **Electron** | ~150 MB de distribución y RAM alta para algo abierto todo el día; incumple RNF-TAMANO y presiona RNF-RAM. Es la más fácil de generar con IA, pero el coste se paga todos los días. |
| **.NET WPF / WinUI 3** | Nativo y de consumo mínimo, pero animar sprites y pintar transparencia cuesta bastante más código para el mismo resultado; el equipo de trabajo (Jorge + agentes) rinde mejor en web. |
| **Python + PySide6** | Rápido de escribir, pero empaquetar a `.exe` engorda y la transparencia por ventana en Windows da problemas conocidos. |

**Capas y módulos** (nombres tentativos; se fijan al implementar)

| Módulo | Responsabilidad | Lado |
|---|---|---|
| `main` | Arranque, creación de la ventana, instancia única | Rust |
| `ventana` | Transparencia, sin bordes, `alwaysOnTop`, arrastre, tamaño, centrado, multi-monitor | Rust |
| `config` | Lectura/escritura atómica del JSON, validación, defaults, respaldo de corrupto | Rust |
| `comandos` | Puente IPC (§8.3) | Rust |
| `arranque` | Alta/baja del arranque con Windows | Rust |
| `estado` | Configuración vigente en el frontend, única fuente de verdad de la UI | Web |
| `animacion` | Temporizadores de parpadeo/zanahoria/respiración y cambio de frame | Web |
| `panel` | Panel ⋮: controles, estados, foco, tema | Web |
| `estilos` | Tokens del tema oscuro (§6 RNF-TEMA) | Web |
| `bandeja` | Icono en la bandeja del sistema y atajo de emergencia: recuperar el panel si el personaje quedó fuera de pantalla (RF-007, D20, D21) | Rust |

**Animación (decisión).** Un **sprite sheet PNG** con fondo transparente (poses: base, parpadeo, zanahoria,
respiración) animado con CSS `steps()` y disparado por temporizadores aleatorios. Alternativas descartadas:
SVG/CSS dibujado (ligero, pero es un icono que respira, no Bugs Bunny) y vídeo/Lottie (más peso, menos
control del frame exacto y peor transparencia). Detalle en la ficha 002.

**Persistencia (decisión).** JSON en `%APPDATA%` (RF-017). Descartados: `localStorage` del WebView (se pierde
al limpiar el perfil y no es inspeccionable) y el Registro de Windows (mal sitio para configuración de
usuario, difícil de depurar).

**Posición (decisión).** Se guardan x, y **y el monitor** (D7). Descartado: solo coordenadas absolutas —
al desconectar la pantalla secundaria la mascota reaparece fuera de la vista.

**Primera instancia (decisión).** Una sola instancia (RF-019). Descartado: permitir varias — multiplica
procesos y confunde qué ventana manda en la configuración.

## 10. Compilación y pruebas en pc (rutas de Windows)

Este SDD se escribe y se versiona en **hp** (Linux). La implementación, la compilación y **todas** las
pruebas de §11 corren en el nodo **pc** (Windows 11 x64), porque el producto es un binario de Windows y no se
puede compilar ni verificar desde hp. Las rutas de esta sección son las de **pc**, en formato Windows.

**Dónde va el proyecto en pc** (a confirmar con Jorge al arrancar, ver D6/D15):

| Qué | Ruta en pc |
|---|---|
| Repositorio del proyecto | `C:\Users\jorge\Documents\joz-nodos-config\…` está reservado para la SSoT; el código va a una carpeta de proyectos en pc **(por confirmar, D15)** |
| Código del frontend | `<proyecto>\src\` |
| Cascarón Rust | `<proyecto>\src-tauri\` |
| Configuración de Tauri | `<proyecto>\src-tauri\tauri.conf.json` |
| Salida del build | `<proyecto>\src-tauri\target\release\BugsBunnyPet.exe` |
| Instalador | `<proyecto>\src-tauri\target\release\bundle\msi\` y `…\bundle\nsis\` |
| Datos de usuario | `%APPDATA%\BugsBunnyPet\config.json` (nombre a confirmar, D6) |
| Herramienta de medición | `<proyecto>\tools\medir.ps1` (se escribe en la primera tarea de implementación) |

**Requisitos en pc:** Node.js LTS, Rust (toolchain `msvc`), Visual Studio Build Tools (C++), WebView2
(viene con Windows 11). Versiones exactas: **(por confirmar, D16)**.

**Comandos de referencia en pc** (PowerShell, desde la raíz del proyecto):

```powershell
npm install                       # dependencias del frontend
npm run tauri dev                 # desarrollo con recarga en caliente
npm run tauri build               # release → src-tauri\target\release\
Get-Item .\src-tauri\target\release\BugsBunnyPet.exe | Select-Object Length
Get-Content "$env:APPDATA\BugsBunnyPet\config.json"
Get-Process -Name BugsBunnyPet | Select-Object WorkingSet64
powershell -File .\tools\medir.ps1 -Que red -Minutos 5
```

**Instalación:** por usuario, sin administrador (RF-020); datos en `%APPDATA%\BugsBunnyPet\`.
**Firma:** ninguna. Windows SmartScreen puede avisar la primera ejecución y el antivirus puede marcar un
binario recién compilado (L7, §12 R-03).
**Arranque con Windows:** se activa desde el panel (RF-013). Mecanismo concreto (clave `Run` del registro o
tarea programada): **(por confirmar, D12)**, con la condición de que desactivarlo **revierta** la entrada.
**Desinstalación:** se quita el programa y la entrada de arranque; el JSON de `%APPDATA%` **se conserva** y se
dice en el README (ficha 004 CA-004-14, PT-22).
**Instancia de producción:** es una app de escritorio local, no un servicio. No hay `docker compose`, ni
puertos, ni `tailscale serve`.

## 11. Plan de pruebas

Todo se ejecuta en **pc**. «Manual» = acción observada por Jorge o por el agente con los ojos; «Comando» =
comando cuya salida se lee. Ninguna prueba está en verde hasta que se corre y se ve su salida.

| ID | Qué prueba | Tipo | Cómo |
|---|---|---|---|
| PT-01 | Transparencia, sin bordes, sin sombra | Manual | Abrir con una ventana detrás; ver el escritorio a través del área vacía |
| PT-02 | Siempre encima | Manual | Solapar el navegador con la mascota, con la opción on y off |
| PT-03 | Arrastre y memoria de posición | Manual + Comando | Mover, cerrar, reabrir; leer `%APPDATA%` con `Get-Content "$env:APPDATA\BugsBunnyPet\config.json"` |
| PT-04 | Parpadeo (3–7 s) | Manual (cronómetro) | Contar parpadeos en 60 s: entre 8 y 20 |
| PT-05 | Zanahoria (20–60 s, 1–2 s) | Manual (cronómetro) | Contar eventos en 3 min: entre 3 y 9 |
| PT-06 | Ritmo escala ambos | Manual | Comparar 60 s en «rápido» vs. «lento» |
| PT-07 | Opacidad del personaje y panel opaco | Manual | Bajar opacidad con el panel abierto |
| PT-08 | Tamaño en vivo y sin deformar | Manual | Recorrer el slider de extremo a extremo |
| PT-09 | Persistencia de todos los campos | Comando | Cambiar cada opción y verificar el JSON con `Get-Content` |
| PT-10 | JSON corrupto | Comando | Escribir basura en el archivo, reabrir, comprobar defaults y que exista `config.json.bak-*` |
| PT-11 | Salir limpio | Comando | Tras «Salir»: `Get-Process -Name BugsBunnyPet -ErrorAction SilentlyContinue` no devuelve nada |
| PT-12 | Arranque con Windows on/off | Manual + Comando | Reiniciar sesión con la opción activa y luego desactivada; revisar la entrada con `Get-ItemProperty HKCU:\Software\Microsoft\Windows\CurrentVersion\Run` (o la tarea programada, según D12) |
| PT-13 | Tamaño del ejecutable | Comando | `Get-Item .\src-tauri\target\release\BugsBunnyPet.exe \| Select-Object Length` → entre 5 y 10 MB |
| PT-14 | Contraste del tema | Comando | Medir los pares de §6 con el medidor de contraste del proyecto (**por confirmar herramienta**); anotar los ratios |
| PT-15 | RAM en reposo | Comando | `Get-Process -Name BugsBunnyPet \| Select-Object WorkingSet64` tras 5 min sin tocar nada; repetir a las 8 h |
| PT-16 | Una sola instancia | Manual + Comando | Lanzar dos veces; `Get-Process` devuelve un solo proceso |
| PT-17 | Sin permisos de administrador | Manual | Ejecutar con usuario estándar: panel completo y JSON escrito |
| PT-18 | Aviso de antivirus/SmartScreen | Manual | Instalar en una sesión limpia y documentar el aviso |
| PT-19 | Cero peticiones de red | Comando | `tools\medir.ps1 -Que red -Minutos 5` → cero conexiones salientes del proceso (RF-021) |
| PT-20 | No roba el foco al arrancar | Comando | Con el Bloc de notas en primer plano, arrancar y comprobar el proceso con el foco (RF-022) |
| PT-21 | Bandeja y atajo de emergencia | Manual | Mover la mascota fuera de pantalla y recuperar el panel por bandeja y por `Ctrl+Alt+B` (ficha 001, B-10) |
| PT-22 | Desinstalación sin residuos | Comando + Manual | Desinstalar; comprobar que la entrada de arranque se va y `%APPDATA%` se conserva (ficha 004, CA-004-14) |

Checklist de cierre por ficha: cada criterio de §5 y de las fichas aparece aquí con su PT y su resultado
(código de salida o línea de salida). Lo que no se pueda probar queda «sin verificar», nunca «verde».

## 12. Riesgos

| ID | Riesgo | Prob. | Impacto | Mitigación |
|---|---|---|---|---|
| **R-01** | La transparencia se ve negra o con borde fantasma según drivers/tarjeta gráfica | Media | Alto | Probar en pc desde el primer día con un rectángulo de prueba; si falla, ventana con recorte por región o color clave como plan B |
| **R-02** | «Siempre encima» no gana a apps a pantalla completa exclusiva (juegos, vídeo) | Alta | Bajo | Aceptado como límite del SO (L8); documentarlo en el panel o en el README |
| **R-03** | Antivirus/SmartScreen marca el `.exe` sin firmar | Media | Medio | Documentar el aviso (PT-18); no prometer instalación silenciosa |
| **R-04** | El JSON se corrompe o se edita a mano y la app no arranca | Media | Alto | Escritura atómica, validación con defaults, respaldo del archivo malo (RF-018, §7) |
| **R-05** | Multi-monitor: DPI distinto por pantalla descoloca o deforma al conejo | Media | Medio | Guardar monitor + x/y; probar con dos pantallas de DPI distinto; si no se puede probar, marcar «sin verificar» |
| **R-06** | RAM por encima del objetivo por el WebView | Media | Medio | Medir en reposo (PT-15) antes de dar por bueno el stack; si se pasa, revisar timers (animación por CSS, no por JS a 60 fps) |
| **R-07** | Ejecutable por encima de 10 MB | Baja | Medio | Build release con optimización; no empaquetar WebView2; medir con PT-13 |
| **R-08** | Los sprites generados con IA no son coherentes entre poses (el conejo «salta» al parpadear) | Media | Alto | Un solo set generado a la vez, mismas dimensiones y anclaje fijo; revisar el sprite sheet antes de animar (ficha 002) |
| **R-09** | La mascota queda fuera de pantalla tras desconectar un monitor y no hay cómo recuperarla | Media | Alto | Validar posición al arrancar y recolocar en el principal; respaldo en bandeja (RF-007) |
| **R-10** | La app pide foco al mostrar el panel y roba el teclado mientras Jorge escribe | Baja | Medio | Ventana sin foco al arrancar; el panel toma foco solo al abrirse |
| **R-11** | El arranque con Windows deja entrada huérfana si se desinstala | Media | Bajo | Baja de la entrada al desinstalar y al desactivar (RF-013, D12) |

## 13. Trazabilidad: frase del requerimiento → dónde se cubre

Recorrido **frase por frase** del requerimiento en bruto (`.joz-plane/chats/CH203/consolidados/001-Mascota Bugs Bunny en Windows.md`)
y del encargo del plan. Cada línea dice dónde queda cubierta: sección del SDD, ficha y prueba. «Fuera» dice
el motivo. Ninguna frase queda sin destino.

### 13.1 Enunciado del requerimiento

| Frase del requerimiento | Se cubre en |
|---|---|
| «app de escritorio en Windows 11» | §3.1 · RNF-PLATAFORMA · ficha 004 |
| «un Bugs Bunny de cuerpo entero» | RF-001 · §9 animación · ficha 002 |
| «parado con los brazos cruzados» | RF-001 · ficha 002 (pose base del sprite sheet) |
| «arrastrable por la pantalla» | RF-005 · §8.1 · ficha 001 · PT-03 |
| «parpadea y come zanahoria de vez en cuando» | RF-003 · RF-004 · ficha 002 |
| «menú de configuración en tres puntos» | RF-007 · RF-008 · §8.2 · ficha 003 |

### 13.2 Qué hace

| Frase del requerimiento | Se cubre en |
|---|---|
| «se queda quieto con los brazos cruzados y cara de aburrimiento» | RF-001 · ficha 002 |
| «respira y se balancea unos píxeles» | RF-002 · ficha 002 · PT-002-06 |
| «parpadea cada 3–7 s» | RF-003 · ficha 002 (ritmo normal) · PT-04 |
| «unos 120 ms» (ojo cerrado) | RF-003 · D17 · ficha 002 CA-002-04 |
| «cada 20–60 s se lleva una zanahoria a la boca» | RF-004 · ficha 002 · PT-05 |
| «mastica 1–2 s» | RF-004 · D17 · ficha 002 CA-002-05 |
| «se arrastra con clic izquierdo» | RF-005 · §8.1 · ficha 001 CA-001-05 |
| «se suelta en cualquier parte» | RF-005 · ficha 001 CA-001-05 |
| «recuerda dónde quedó» | RF-006 · RF-014 · §7 `posicion` · ficha 001 CA-001-06 |
| «vive siempre encima del resto de ventanas» | RF-012 · D13 · ficha 001 CA-001-03 |
| «sin bordes ni barra de título» | RF-016 · §8.1 · ficha 001 CA-001-02 |

### 13.3 Opciones técnicas

| Frase del requerimiento | Se cubre en |
|---|---|
| «Tauri (recomendada)» | §9 · D1 · ficha 004 |
| «frontend HTML/CSS/JS, cascarón Rust» | §9 capas · RNF-ESTRUCTURA |
| «ventana transparente y always-on-top casi de fábrica» | §9 · ficha 001 |
| «ejecutable de 5–10 MB» | RNF-TAMANO · ficha 004 · PT-13 |
| «Electron: ~150 MB y RAM alta» | §9 alternativas descartadas |
| «.NET WPF / WinUI: animar sprites cuesta más código» | §9 alternativas descartadas |
| «Python + PySide6: empaquetar engorda y la transparencia da guerra» | §9 alternativas descartadas |

### 13.4 Cómo se dibuja el conejo

| Frase del requerimiento | Se cubre en |
|---|---|
| «sprites PNG generados con IA, fondo transparente» | D2 · §9 animación · ficha 002 (requisito del recurso) |
| «poses de idle, parpadeo, brazos cruzados, morder zanahoria, mirada de aburrimiento» | ficha 002 (poses mínimas) |
| «se anima cambiando de imagen por tiempos aleatorios» | RF-003 · RF-004 · ficha 002 flujo 3–6 |
| «SVG/CSS dibujado: es un icono que respira» | §9 animación, alternativa descartada |
| «sprite sheet + CSS steps» | D2 · §9 animación · ficha 002 flujo 6 |
| «no hay bucle de JS a 60 fps» (consecuencia de RNF-RAM) | RNF-RAM · R-06 · ficha 002 CA-002-10 |

### 13.5 Personalidad

| Frase del requerimiento | Se cubre en |
|---|---|
| «lo que lo hace Bugs Bunny es el ritmo: pausas largas» | §2 · RF-001 (pose base > 90 % del tiempo) · ficha 002 |
| «impaciencia contenida» | §2 · RF-002 · ficha 002 (respiración) |
| «sin eso es un monigote que se mueve» | §2 · ficha 002 (criterio de pose base) |

### 13.6 Configuración (tres puntos)

| Frase del requerimiento | Se cubre en |
|---|---|
| «⋮ en una esquina del personaje» | RF-007 · §8.1 · D3 · ficha 003 flujo A |
| «o en la bandeja del sistema» | RF-007 · §9 módulo `bandeja` · D20 · ficha 001 B-10 |
| «tamaño del conejo» | RF-009 · §8.2 · D8 · ficha 003 CA-003-14 |
| «frecuencia de parpadeo y zanahoria» | RF-010 · D4/D5 · ficha 002 rangos por ritmo |
| «opacidad» | RF-011 · D9 · ficha 003 CA-003-13 |
| «siempre-encima» (como opción) | RF-012 · §8.2 · ficha 001 CA-001-04 |
| «arrancar con Windows» | RF-013 · §10 · D12 · ficha 004 CA-004-06/07/08 |
| «posición (recordar o centrar)» | RF-006 · RF-014 · §8.2 «Centrar ahora» · ficha 001 CA-001-07 |
| «salir» | RF-015 · ficha 003 CA-003-15 · ficha 004 CA-004-10 |
| «todo se guarda en un .json en %APPDATA%» | RF-017 · RF-018 · §7 · ficha 003 |

### 13.7 Cómo se haría (orden de implementación)

| Frase del requerimiento | Se cubre en |
|---|---|
| «1. ventana transparente, sin bordes, siempre encima, con un rectángulo de prueba arrastrable» | ficha 001 (flujo A–C) · R-01 (riesgo de transparencia) |
| «2. sprites del conejo: idle y parpadeo» | ficha 002 (sprite sheet) |
| «3. zanahoria, arrastre con memoria de posición y los tres puntos con su panel» | fichas 002, 001 y 003 (en ese orden) |
| «4. empaquetar a .exe/.msi y probar que arranca con Windows» | ficha 004 flujos C–E · CA-004-01 y CA-004-07 |

> Este orden es **contexto de implementación**, no requisito verificable: el orden real de las tareas lo
> fija el plan de ejecución. Queda cubierto como secuencia en las cuatro fichas.

### 13.8 Límites

| Frase del requerimiento | Se cubre en |
|---|---|
| «sin firma digital no hace falta cuenta de desarrollador» | §3.2 · L7 · ficha 004 · R-03 |
| «no queda por encima de algunas apps a pantalla completa (juegos)» | R-02 · L8 · ficha 001 B-08 · PT-001-12 |
| «con navegador o editor, sin problema» | RF-012 · ficha 001 CA-001-03 |
| «un ejecutable recién compilado y sin firmar puede dar aviso del antivirus» | R-03 · ficha 004 CA-004-15 · PT-18 |

### 13.9 Por confirmar del texto en bruto

| Frase del requerimiento | Se cubre en |
|---|---|
| «Framework: Tauri o Electron» | **cerrado** → D1, Tauri (§9) |
| «Sprites de IA o SVG/CSS» | **cerrado** → D2, sprite sheet PNG + `steps()` (§9) |
| «Tres puntos sobre el personaje o en la bandeja del sistema» | **cerrado** → D3, ⋮ sobre el personaje con bandeja de respaldo (§8.1) |

### 13.10 Encargo del plan (lo que pide esta cadena)

| Frase del encargo | Se cubre en |
|---|---|
| «ventana transparente sin bordes, siempre encima y arrastrable» | RF-005, RF-012, RF-016 · ficha 001 |
| «conejo quieto con brazos cruzados» | RF-001 · ficha 002 |
| «parpadea (3-7 s)» | RF-003 · ficha 002 |
| «come zanahoria (20-60 s)» | RF-004 · ficha 002 |
| «menú ⋮ con panel de configuración» | RF-007, RF-008 · ficha 003 |
| «tamaño, ritmo, opacidad, siempre encima, arranque con Windows, posición, salir» | RF-009 a RF-015 · §8.2 · ficha 003 CA-003-01 |
| «persistido en %APPDATA%» | RF-017, RF-018 · §7 · ficha 003 |
| «stack recomendado Tauri (frontend web + cáscaron Rust, ejecutable 5-10 MB)» | §9 · RNF-TAMANO · ficha 004 |
| «sin escribir código de la app: solo especificación, fichas y criterios de aceptación» | §1 (entrega solo documentación) · ficha al pie de este documento · §11 |
| «detecta huecos, frases sin destino, contradicciones y requisitos sin criterio» | §13.11 (registro de esta pasada) |

### 13.11 Huecos y contradicciones cerrados en esta pasada

Cada fila es algo que estaba abierto o en contradicción, y dónde quedó resuelto.

| # | Qué pasaba | Dónde se corrigió |
|---|---|---|
| **H-01** | «El ⋮ en una esquina **o** en la bandeja» convivía con «control ⋮ sobre el personaje» y con «bandeja de respaldo» sin decir cuál es cuál; el módulo de bandeja no existía en §9 | RF-007 y §8.1 con las dos vías explícitas; módulo `bandeja` añadido a §9; decisión de detalle abierta como **D20** |
| **H-02** | §8.1 decía que un clic corto abre el panel, pero RF-007 no lo mencionaba y la ficha 001 sí: la regla vivía en un solo sitio | Regla en §8.1, reflejada en RF-007 y en ficha 001 flujo B |
| **H-03** | El número de controles del panel aparecía como «siete» (RF-008), «siete + Salir» (ficha 003) y «ocho» (tabla de §8.2 y CA-003-01) | RF-008 fija **6 ajustes + 2 acciones = 8 controles**; ficha 003 alineada |
| **H-04** | RF-006 («vuelve donde estaba») y RF-014 («desactivado = centra») se contradecían sin decir quién manda | RF-006 ahora dice «con Recordar posición activo» y remite a RF-014 |
| **H-05** | El atajo `Ctrl+Alt+B` aparecía en la ficha 001 (B-10) como si estuviera decidido; no estaba en el SDD ni tenía criterio | §8.1 lo nombra como propuesta y queda abierto como **D21** con criterio en PT-21 |
| **H-06** | «Cero red» era no-objetivo en §3.2 pero tenía criterio (CA-004-13) sin requisito que lo respaldara | Nuevo **RF-021** con su criterio |
| **H-07** | «No roba el foco al arrancar» solo existía en la ficha 001 (CA-001-12) y en R-10; no había RF | Nuevo **RF-022** con su criterio y PT-20 |
| **H-08** | El requisito «B-06 del SO: reducir animaciones» de la ficha 002 no tenía reflejo en ningún RF | RF-002 incorpora la excepción de accesibilidad |
| **H-09** | «Sin escribir código» estaba en §3.2 del desglosado como límite L9, pero la tabla de trazabilidad lo mandaba a §1 · §3.2 del SDD, donde no estaba | §1 declara la entrega como solo documentación |
| **H-10** | Rango de tamaño `80–320` se citaba como decidido en RF-009 («por confirmar») y en §8.2 sin marca | RF-009 lo etiqueta como propuesta y remite a D8 |
| **H-11** | D18 («campos desconocidos: conservar o descartar») aparecía como decisión abierta, pero §7 ya afirmaba «se conservan» como regla | §7 dice que se conserva **mientras D18 no se cierre**, y remite a la decisión |
| **H-12** | La desinstalación y el estado de `%APPDATA%` tras desinstalar solo estaban en la ficha 004 | §10 los recoge y PT-22 los prueba |
| **H-13** | §11 usaba `<app>` como marcador y las fichas usan `BugsBunnyPet`; dos nombres para lo mismo | Se unifica en `BugsBunnyPet` como marcador de D6 en todo el SDD |
| **H-14** | Ni el SDD ni las fichas decían qué archivos deja la app en `%APPDATA%` además del JSON (los respaldos) | §7 y ficha 003 lo fijan: `config.json` + `config.json.bak-<ts>`; CA-003-05 comprueba que el respaldo se crea |

### 13.12 Requisitos que quedan con criterio parcial (declarado, no oculto)

| Requisito | Qué parte no tiene comando todavía | Por qué |
|---|---|---|
| RF-001 | «pose base más del 90 % del tiempo» se calcula sobre el log de animación, que solo existe en build de desarrollo | El log es de dev (ficha 002); en release la comprobación es visual |
| RF-009 | «sin pixelado notable» es juicio visual | No hay umbral objetivo sin fijar el DPI objetivo (D8) |
| RF-011 / CA-003-13 | La opacidad del panel se mide con el medidor; si el medidor aún no existe, es manual | `tools\medir.ps1` se escribe en la primera tarea de implementación |
| RNF-TEMA | Ratios hex ya calculados; la medición con herramienta llega con el medidor | CA-003-09 queda «sin verificar» hasta que exista |

Un requisito sin comando corrido es **«sin verificar»** o **«manual»**, nunca «verde».

## 14. Por confirmar y decisiones previas a implementar

**Ya decidido en este documento** (con su motivo, para no reabrirlo sin causa):

- **D1** Tauri ✔ · **D2** sprite sheet PNG + `steps()` ✔ · **D3** ⋮ sobre el personaje, bandeja como respaldo ✔
- **D4/D5** rangos fijos por defecto y **un solo** control de ritmo ✔ · **D7** se guarda el monitor ✔
- **D9** opacidad mínima 0,3 y panel siempre opaco ✔ · **D10** clic corto abre ⋮ / arrastre mueve ✔
  (los **umbrales** px/ms de ese clic quedan abiertos como D22)
- **D11** Salir y `Alt+F4` cierran sin diálogo ✔ · **D13** siempre encima por defecto ✔ · **D14** solo español ✔

**Sigue abierto — hay que cerrarlo antes de implementar:**

| # | Qué falta | Quién / cuándo |
|---|---|---|
| **D6** | Nombre de la app y carpeta de `%APPDATA%` (el `.msi` lo arrastra) | Jorge, antes de empaquetar |
| **D8** | Rango exacto de tamaño en px y paso del slider (propuesta `80–320`, paso 20) | Jorge, antes de la ficha 003 |
| **D12** | Mecanismo de arranque con Windows (registro `Run` vs. tarea programada) y su reversión | Se decide al implementar la ficha 004 |
| **D15** | Comandos exactos de verificación en pc (`cargo`/`npm run tauri build`, rutas del `.exe`, medición de RAM y contraste) | Agente, al llegar a pc |
| **D16** | Versiones exactas de Node/Rust/WebView2 y si se empaqueta WebView2 | Agente, al iniciar implementación |
| **D17** | ~~Duración del parpadeo cerrado y de la masticación~~ **CERRADA (2026-12-10):** párpado cerrado 120 ms dentro de un intervalo de 3–7 s; masticación de 1–2 s, con zanahoria cada 20–60 s | Jorge, aprobada el 2026-12-10 |
| **D18** | ¿Los campos desconocidos del JSON se conservan o se descartan? Mientras esté abierta, se conservan | Agente, al implementar §7 |
| **D19** | Umbral de RAM aceptable para Jorge (propuesta ≤ 100 MB) | Jorge |
| **D20** | Detalle de la bandeja del sistema: ¿solo abre el panel, o también ofrece Salir y Centrar? ¿Icono propio o el del `⋮`? | Jorge, antes de la ficha 001 |
| **D21** | ¿Se implementa el atajo de emergencia `Ctrl+Alt+B` o basta con la bandeja? (si se queda, hay que registrar el atajo global) | Jorge, antes de la ficha 001 |
| **D22** | Umbrales de clic vs. arrastre (≤ 4 px, ≤ 250 ms) | Jorge, al primer uso real (ficha 001 B-04) |

---

## 15. Qué revisa y aprueba Jorge

La cadena termina aquí. No se escribe código, no se crea el proyecto Tauri y no se generan sprites hasta
que Jorge apruebe. Lo que conviene mirar, en este orden:

1. **§3.2 Alcance fuera** — que no falte nada que él esperaba y que nada de lo listado le sobre.
2. **§5 Requisitos funcionales** — sobre todo los rangos: parpadeo 3–7 s (RF-003), zanahoria 20–60 s (RF-004)
   y tamaño 80–320 px (RF-009, D8). Son cifras de partida, no medidas.
3. **§8.2 Panel** — que los ocho controles sean los que quiere y ninguno más.
4. **§6 RNF-TEMA** — los hex propuestos del tema oscuro.
5. **§14** — las diez decisiones abiertas; las que él tenga claras se cierran aquí y el resto se cierra al
   implementar, en el punto indicado.

Aprobado el SDD, el siguiente paso es crear el plan de implementación con las cuatro fichas como unidad de
trabajo, empezando por la 001 (ventana), que es la que tiene el riesgo R-01 (transparencia) y conviene
validar en pc el primer día.

---

## Fichas de feature

| # | Ficha | Qué cubre | Requisitos |
|---|---|---|---|
| 001 | [ventana-transparente-y-arrastre](features/001-ventana-transparente-y-arrastre.md) | Ventana sin bordes, transparente, siempre encima, arrastrable, posición recordada, ⋮ como entrada | RF-005, RF-006, RF-007, RF-012, RF-014, RF-016, RF-019, RF-022 |
| 002 | [animacion-y-sprites](features/002-animacion-y-sprites.md) | Pose base, respiración, parpadeo 3–7 s, zanahoria 20–60 s, sprite sheet y pipeline | RF-001, RF-002, RF-003, RF-004 |
| 003 | [configuracion-y-persistencia](features/003-configuracion-y-persistencia.md) | Panel ⋮ completo, tema oscuro medido, JSON en `%APPDATA%`, validación y defaults | RF-008, RF-009, RF-010, RF-011, RF-017, RF-018, RNF-TEMA, RNF-ACCESIBILIDAD |
| 004 | [empaquetado-y-arranque](features/004-empaquetado-y-arranque.md) | Build en pc, `.exe`/`.msi`, tamaño, arranque con Windows, antivirus, RAM, cero red | RF-013, RF-015, RF-020, RF-021, RNF-TAMANO, RNF-RAM, RNF-PLATAFORMA, RNF-ESTRUCTURA |

> La correspondencia frase por frase, con los huecos cerrados en el paso 005, está en §13.
> Las acciones A1–A13 y los límites L1–L12 del requerimiento desglosado están mapeados en §13.10 y §3.
