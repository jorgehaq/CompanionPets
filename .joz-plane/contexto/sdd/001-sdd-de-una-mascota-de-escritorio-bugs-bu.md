# SDD — Mascota de escritorio Bugs Bunny (Windows 11)

> Estado: **redactado** (paso 003). Se ajusta con Jorge y se aprueba antes de implementar.
> Fuente: `.joz-plane/contexto/002-requerimiento-desglosado.md` (actores A1–A13, límites L1–L12, dudas D1–D15)
> y `.joz-plane/contexto/001-decisiones-del-proyecto.md`.
> Alcance de la entrega: **solo especificación**. Ninguna sección de este documento implica código escrito.

## 1. Resumen de una página

Se especifica una app de escritorio para **Windows 11**: un Bugs Bunny de cuerpo entero, quieto y con los
brazos cruzados, que vive encima del resto de ventanas en una ventana **transparente y sin bordes**, se
arrastra con el ratón, parpadea cada 3–7 s y cada 20–60 s se come una zanahoria. Un botón **⋮** abre un
**panel de configuración en tema oscuro** (tamaño, ritmo, opacidad, siempre encima, arranque con Windows,
posición y salir) cuyos valores se guardan en un JSON en `%APPDATA%`.

- **Stack:** Tauri (frontend web + cascarón Rust), ejecutable de 5–10 MB (§9).
- **Animación:** sprite sheet PNG con fondo transparente y temporizadores aleatorios (§9, ficha 002).
- **Salidas de esta fase:** este SDD + 4 fichas de feature + criterios de aceptación verificables.
- **Qué no es:** ni red, ni cuentas, ni nube, ni IA conversacional, ni más personajes (§3.2).
- **Quién lo implementa y lo prueba:** el nodo **pc** (Windows 11). El SDD se escribe en **hp** (§10).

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
- Persistencia en `%APPDATA%\<app>\config.json` con validación, valores por defecto y recuperación ante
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
- **Red, cuentas, nube, sincronización, telemetría, actualizaciones automáticas.** Cero peticiones salientes.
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
| **RF-001** | Pose base: cuerpo entero con brazos cruzados y cara de aburrimiento, mirando al frente. | Al arrancar, el personaje se ve completo, sin recortes, con los brazos cruzados; es la imagen por defecto más del 90 % del tiempo. |
| **RF-002** | Micro-animación de respiración/balanceo de pocos píxeles (±1–2 px), en bucle continuo. | Mirando fijamente 10 s se percibe movimiento sutil; el personaje no se desplaza de su sitio ni cambia de tamaño. |
| **RF-003** | Parpadeo: cada **3–7 s** (intervalo aleatorio dentro del rango), párpado cerrado ~120 ms. | En 60 s de observación se cuentan entre 8 y 20 parpadeos y ninguno con el ojo cerrado más de ~200 ms. |
| **RF-004** | Zanahoria: cada **20–60 s** (aleatorio) saca una zanahoria y la mastica **1–2 s**; después vuelve a la pose base. | En 3 min se cuentan entre 3 y 9 eventos de zanahoria; cada uno dura 1–2 s y termina en la pose base. |
| **RF-005** | Arrastre: clic izquierdo sostenido sobre el cuerpo mueve la ventana; al soltar, se queda donde está. | Arrastrar desde el cuerpo a otra esquina mueve la ventana con el cursor; no hay salto ni desplazamiento relativo. |
| **RF-006** | Memoria de posición: al cerrar y reabrir, aparece en la misma posición (x, y y monitor). | Mover a una zona distinta, cerrar, reabrir → aparece en las mismas coordenadas (±0 px). |
| **RF-007** | Menú **⋮**: botón visible en el personaje que abre el panel de configuración; también accesible si el personaje quedó fuera de pantalla (respaldo en bandeja). | El clic en ⋮ abre el panel en menos de 200 ms; con el personaje fuera de la vista, el panel sigue siendo alcanzable. |
| **RF-008** | Panel de configuración con **todos** estos controles: tamaño, ritmo, opacidad, siempre encima, arranque con Windows, posición (recordar / centrar) y salir. | El panel muestra los siete controles; ninguno falta ni está deshabilitado sin explicación. |
| **RF-009** | Tamaño: escala el personaje entre un mínimo y un máximo, con pasos discretos; afecta al tamaño de la ventana, no a la calidad del sprite. | Mover el control cambia el alto del personaje en vivo, sin deformarlo ni pixelarlo en los valores válidos (rango exacto: **por confirmar**, D8). |
| **RF-010** | Ritmo: **un solo** control (lento / normal / rápido) que escala los rangos de parpadeo y de zanahoria a la vez. | En «rápido» aumentan ambos eventos; en «lento» bajan ambos; el control no desincroniza los valores del rango (§7 `ritmo`). |
| **RF-011** | Opacidad: ajusta la del personaje entre un mínimo útil y 1,0, sin afectar al panel (que siempre es opaco). | Bajar el control hace translúcido al conejo; el panel abierto conserva su opacidad y su legibilidad. |
| **RF-012** | Siempre encima: conmutable. Encendido por defecto. | Con la opción activa, la mascota queda por encima de navegador y editor al solaparse; al apagarla, queda detrás. |
| **RF-013** | Arranque con Windows: al activarlo, la app se lanza al iniciar sesión; al desactivarlo, la entrada desaparece. | Activar → reiniciar sesión → la mascota aparece sola. Desactivar → reiniciar sesión → no aparece, y no queda entrada huérfana. |
| **RF-014** | Posición: «recordar posición» activo = vuelve donde estaba; desactivado = se centra en el monitor principal. | Con la opción apagada, cada arranque la coloca en el centro; con ella encendida, en las coordenadas guardadas. |
| **RF-015** | Salir: cierra la app y su proceso, sin diálogo de confirmación. `Alt+F4` hace lo mismo. | Tras «Salir», el proceso no aparece en el Administrador de tareas y no queda icono en la bandeja. |
| **RF-016** | Ventana transparente, sin bordes, sin barra de título, sin sombra del SO. | El escritorio y las ventanas de detrás se ven a través del área vacía; no hay marco, ni esquinas redondeadas del SO, ni sombra. |
| **RF-017** | Persistencia: toda la configuración y la posición se guardan en `%APPDATA%\<app>\config.json` y se releen al arrancar. | Cambiar cualquier opción, cerrar, reabrir → el valor se mantiene y el JSON en disco lo refleja (§7). |
| **RF-018** | Recuperación: si el JSON está corrupto, ilegible o con valores fuera de rango, la app arranca con valores por defecto, deja copia del archivo malo y sigue funcionando. | Corromper el JSON a mano → reabrir → aparece con valores por defecto, sin error visible y con el respaldo creado. |
| **RF-019** | Una sola instancia: si la app ya corre, un segundo lanzamiento no crea otra mascota (lleva el foco a la existente). | Lanzar dos veces → sigue habiendo un solo proceso y un solo conejo. |
| **RF-020** | Sin escritura en el directorio de instalación: todos los datos de usuario van a `%APPDATA%`; la app no requiere permisos de administrador. | Ejecutada por un usuario estándar funciona completa; no pide UAC ni escribe en `Program Files` (por confirmar en la práctica, §11). |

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

## 7. Modelo de datos — `%APPDATA%\<app>\config.json`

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
- Campos desconocidos se conservan al reescribir (tolerancia a versiones futuras) o se descartan: **(por confirmar)**.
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
  (y abre el panel); si se mueve más, es arrastre. Umbrales a confirmar en la práctica.
- **⋮** en la esquina superior derecha del personaje: visible al pasar el ratón por encima y también con el
  panel abierto. Con el personaje fuera de pantalla, el panel sigue accesible por la **bandeja del sistema**
  (D3; implementación de bandeja: por confirmar).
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

## 10. Empaquetado y ejecución en pc

- **Dónde se documenta y versiona:** nodo **hp**, esta carpeta.
- **Dónde se implementa, compila y prueba:** nodo **pc** (Windows 11 x64), con rutas de pc (L10).
- **Requisitos en pc:** Node.js LTS, Rust (toolchain `msvc`), Visual Studio Build Tools (C++), WebView2
  (viene con Windows 11). Versiones exactas: **(por confirmar al iniciar la implementación)**.
- **Build de release:** `npm run tauri build` → salidas en `src-tauri\target\release\` (`.exe`) y el
  instalador `.msi`/NSIS en `src-tauri\target\release\bundle\`.
- **Instalación:** por usuario, sin administrador (RF-020); datos en `%APPDATA%\<app>\`.
- **Firma:** ninguna. Windows SmartScreen puede avisar la primera ejecución, y el antivirus puede marcar un
  binario recién compilado (L7, §12 R-03).
- **Arranque con Windows:** se activa desde el panel (RF-013) usando el mecanismo de arranque de Tauri. Mecanismo
  concreto (clave `Run` del registro o tarea programada): **(por confirmar, D12)**, con la condición de que
  desactivarlo **revierta** la entrada.
- **Instancia de producción:** es una app de escritorio local, no un servicio. No hay `docker compose`, ni
  puertos, ni `tailscale serve`.

## 11. Plan de pruebas

Todo se ejecuta en **pc**. «Manual» = acción observada por Jorge o por el agente con los ojos; «Comando» =
comando cuya salida se lee. Ninguna prueba está en verde hasta que se corre y se ve su salida.

| ID | Qué prueba | Tipo | Cómo |
|---|---|---|---|
| PT-01 | Transparencia, sin bordes, sin sombra | Manual | Abrir con una ventana detrás; ver el escritorio a través del área vacía |
| PT-02 | Siempre encima | Manual | Solapar el navegador con la mascota, con la opción on y off |
| PT-03 | Arrastre y memoria de posición | Manual + Comando | Mover, cerrar, reabrir; leer `%APPDATA%` con `Get-Content "$env:APPDATA\<app>\config.json"` |
| PT-04 | Parpadeo (3–7 s) | Manual (cronómetro) | Contar parpadeos en 60 s: entre 8 y 20 |
| PT-05 | Zanahoria (20–60 s, 1–2 s) | Manual (cronómetro) | Contar eventos en 3 min: entre 3 y 9 |
| PT-06 | Ritmo escala ambos | Manual | Comparar 60 s en «rápido» vs. «lento» |
| PT-07 | Opacidad del personaje y panel opaco | Manual | Bajar opacidad con el panel abierto |
| PT-08 | Tamaño en vivo y sin deformar | Manual | Recorrer el slider de extremo a extremo |
| PT-09 | Persistencia de todos los campos | Comando | Cambiar cada opción y verificar el JSON con `Get-Content` |
| PT-10 | JSON corrupto | Comando | Escribir basura en el archivo, reabrir, comprobar defaults y que exista `config.json.bak-*` |
| PT-11 | Salir limpio | Comando | Tras «Salir»: `Get-Process -Name <app> -ErrorAction SilentlyContinue` no devuelve nada |
| PT-12 | Arranque con Windows on/off | Manual + Comando | Reiniciar sesión con la opción activa y luego desactivada; revisar la entrada con `Get-ItemProperty HKCU:\Software\Microsoft\Windows\CurrentVersion\Run` (o la tarea programada, según D12) |
| PT-13 | Tamaño del ejecutable | Comando | `Get-Item .\src-tauri\target\release\<app>.exe \| Select-Object Length` → entre 5 y 10 MB |
| PT-14 | Contraste del tema | Comando | Medir los pares de §6 con el medidor de contraste del proyecto (**por confirmar herramienta**); anotar los ratios |
| PT-15 | RAM en reposo | Comando | `Get-Process -Name <app> \| Select-Object WorkingSet64` tras 5 min sin tocar nada; repetir a las 8 h |
| PT-16 | Una sola instancia | Manual + Comando | Lanzar dos veces; `Get-Process` devuelve un solo proceso |
| PT-17 | Sin permisos de administrador | Manual | Ejecutar con usuario estándar: panel completo y JSON escrito |
| PT-18 | Aviso de antivirus/SmartScreen | Manual | Instalar en una sesión limpia y documentar el aviso |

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

| Frase del requerimiento | Se cubre en |
|---|---|
| «ventana transparente sin bordes» | RF-016 · §8.1 · ficha 001 · PT-01 |
| «siempre encima» | RF-012 · §9 ventana · ficha 001 · PT-02 |
| «arrastrable» | RF-005 · §8.1 (clic vs. arrastre) · ficha 001 · PT-03 |
| «conejo quieto con brazos cruzados» | RF-001 · RF-002 · ficha 002 · PT-04 |
| «parpadea (3–7 s)» | RF-003 · §9 animación · ficha 002 · PT-04 |
| «come zanahoria (20–60 s)» | RF-004 · §9 animación · ficha 002 · PT-05 |
| «menú ⋮ con panel de configuración» | RF-007 · RF-008 · §8.2 · ficha 003 · PT-08/PT-09 |
| «tamaño» | RF-009 · §8.2 · ficha 003 |
| «ritmo» | RF-010 · D4/D5 · ficha 003 |
| «opacidad» | RF-011 · D9 · ficha 003 |
| «siempre encima» (opción) | RF-012 · §8.2 |
| «arranque con Windows» | RF-013 · §10 · D12 · ficha 004 · PT-12 |
| «posición» | RF-006 · RF-014 · §7 `posicion` · D7 · ficha 001/003 |
| «salir» | RF-015 · RF-019 · ficha 003 · PT-11 |
| «persistido en %APPDATA%» | RF-017 · RF-018 · §7 · ficha 003 · PT-09/PT-10 |
| «stack recomendado Tauri» | §9 · ficha 004 |
| «ejecutable 5-10 MB» | RNF-TAMANO · PT-13 · ficha 004 |
| «Windows 11» | RNF-PLATAFORMA · L1 · §10 |
| «sin escribir código de la app» | §1 · §3.2 (proceso) · L9 |
| «solo especificación, fichas y criterios» | §5 · §11 · fichas 001–004 |
| «(por confirmar)» | §14 |

## 14. Por confirmar y decisiones previas a implementar

**Ya decidido en este documento** (con su motivo, para no reabrirlo sin causa):

- **D1** Tauri ✔ · **D2** sprite sheet PNG + `steps()` ✔ · **D3** ⋮ sobre el personaje, bandeja como respaldo ✔
- **D4/D5** rangos fijos por defecto y **un solo** control de ritmo ✔ · **D7** se guarda el monitor ✔
- **D9** opacidad mínima 0,3 y panel siempre opaco ✔ · **D10** clic corto abre ⋮ / arrastre mueve ✔
- **D11** Salir y `Alt+F4` cierran sin diálogo ✔ · **D13** siempre encima por defecto ✔ · **D14** solo español ✔

**Sigue abierto — hay que cerrarlo antes de implementar:**

| # | Qué falta | Quién / cuándo |
|---|---|---|
| **D6** | Nombre de la app y carpeta de `%APPDATA%` (el `.msi` lo arrastra) | Jorge, antes de empaquetar |
| **D8** | Rango exacto de tamaño en px y paso del slider (propuesta `80–320`, paso 20) | Jorge, antes de la ficha 003 |
| **D12** | Mecanismo de arranque con Windows (registro `Run` vs. tarea programada) y su reversión | Se decide al implementar la ficha 004 |
| **D15** | Comandos exactos de verificación en pc (`cargo`/`npm run tauri build`, rutas del `.exe`, medición de RAM y contraste) | Agente, al llegar a pc |
| **D16** | Versiones exactas de Node/Rust/WebView2 y si se empaqueta WebView2 | Agente, al iniciar implementación |
| **D17** | Duración exacta del parpadeo cerrado (~120 ms) y de la masticación (1–2 s) | Jorge, al ver el primer sprite |
| **D18** | ¿Los campos desconocidos del JSON se conservan o se descartan? | Agente, al implementar §7 |
| **D19** | Umbral de RAM aceptable para Jorge (propuesta ≤ 100 MB) | Jorge |

---

## Fichas de feature

| # | Ficha | Qué cubre | Requisitos |
|---|---|---|---|
| 001 | [ventana-transparente-y-arrastre](features/001-ventana-transparente-y-arrastre.md) | Ventana sin bordes, transparente, siempre encima, arrastrable, posición recordada, ⋮ como entrada | RF-005, RF-006, RF-007, RF-012, RF-014, RF-016, RF-019 |
| 002 | [animacion-y-sprites](features/002-animacion-y-sprites.md) | Pose base, respiración, parpadeo 3–7 s, zanahoria 20–60 s, sprite sheet y pipeline | RF-001, RF-002, RF-003, RF-004 |
| 003 | [configuracion-y-persistencia](features/003-configuracion-y-persistencia.md) | Panel ⋮ completo, tema oscuro medido, JSON en `%APPDATA%`, validación y defaults | RF-008, RF-009, RF-010, RF-011, RF-017, RF-018, RNF-TEMA |
| 004 | [empaquetado-y-arranque](features/004-empaquetado-y-arranque.md) | Build en pc, `.exe`/`.msi`, tamaño, arranque con Windows, antivirus, RAM | RF-013, RF-015, RF-020, RNF-TAMANO, RNF-RAM, RNF-PLATAFORMA |

> La correspondencia con las acciones A1–A13 y los límites L1–L12 del requerimiento desglosado está en §13.
