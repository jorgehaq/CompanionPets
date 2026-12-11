# Feature 003 — Configuración y persistencia

> Estado: **redactada** (paso 004). Se aprueba junto con el SDD antes de implementar.
> Requisitos: RF-008, RF-009, RF-010, RF-011, RF-017, RF-018, RNF-TEMA, RNF-ACCESIBILIDAD · acciones A7, A8, A11 · límite L6 · decisiones D6, D8, D9, D14, D18.
> SDD: §6 (RNF-TEMA), §7 (modelo de datos), §8.2 (panel), §11 (PT-07 a PT-10, PT-14).
> Entorno de prueba: nodo **pc**, Windows 11 x64.

## Objetivo

Que Jorge ajuste al conejo **una vez** y no lo vuelva a ajustar: un panel **⋮** en tema oscuro con
**seis ajustes** (tamaño, ritmo, opacidad, siempre encima, arranque con Windows, recordar posición) y
**dos acciones** («Centrar ahora» y «Salir»), donde cada cambio se ve en vivo y queda escrito en
`%APPDATA%\BugsBunnyPet\config.json` de forma atómica. Si el archivo se corrompe o se edita a mano, la
app no se cuelga: arranca con valores por defecto, guarda copia del archivo malo y sigue.

## Actores

| Actor | Qué hace | Qué espera |
|---|---|---|
| **Jorge (usuario único)** | Abre ⋮, mueve controles, cierra el panel; edita el JSON a mano algún día | Que el cambio se aplique al instante y se recuerde; que un JSON roto no lo deje sin mascota |
| **Módulo `panel`** (web) | Pinta los controles, estados, foco y tema | Que el tema oscuro sea el único tema y cumpla contraste |
| **Módulo `config`** (Rust) | Lee, valida, aplica defaults y escribe el JSON de forma atómica | Que nunca quede un archivo a medias; una sola fuente de verdad |
| **Windows 11** | Aloja `%APPDATA%` y el arranque automático | Que la app funcione con un usuario estándar, sin UAC |
| **`%APPDATA%` del usuario** | Guarda el JSON y los respaldos | Archivos pequeños, inspeccionables, sin datos personales |

## Flujo principal

**A. Abrir el panel**

1. Jorge hace clic en el **⋮** del personaje (o clic corto sobre el cuerpo, ficha 001) o el icono de
   bandeja.
2. El panel se ancla junto al personaje (propuesta: 280 px de ancho), se abre en tema oscuro y toma el
   foco del teclado. Los ocho controles (6 ajustes + 2 acciones) se ven sin scroll a 100 % de escala.
3. El panel muestra los valores vigentes, no los de fábrica: se hidrata con `get_config`.

**B. Cambiar un valor**

4. Jorge mueve un control. La UI aplica el cambio **en vivo** (sin botón «Aplicar») llamando al comando
   IPC correspondiente (`set_window_size`, `set_opacity`, `set_always_on_top`, `set_config`).
5. El módulo `config` valida el valor: si está fuera de rango se recorta al extremo más cercano y
   devuelve el valor realmente aplicado. La UI pinta **ese** valor, no el que se pidió.
6. Se escribe el JSON de forma **atómica**: `config.json.tmp` → `Move-Item -Force` sobre el definitivo.
7. Si la escritura falla (sin permisos, disco lleno), el valor se queda aplicado en memoria durante la
   sesión y el panel muestra un error en `--error` una sola vez. La app no se cierra.

**C. Cerrar el panel**

8. `Esc`, clic fuera o el ⋮ otra vez: el panel se cierra y el foco vuelve al personaje. Los valores ya
   estaban guardados; cerrar no escribe nada nuevo.

**D. Arrancar**

9. La app lee el JSON. Si no existe → valores por defecto y se escribe uno nuevo.
10. Si existe y es válido → se usa campo a campo, con validación individual (un campo malo no invalida
    el resto).
11. Si el JSON está corrupto o no es JSON → se renombra a `config.json.bak-<timestamp>`, se generan
    valores por defecto y se escribe un JSON nuevo. Sin diálogo de error.
12. Si `arranque_con_windows` no coincide con la entrada real del sistema (ficha 004), se reconcilia a
    favor del sistema y se actualiza el JSON: nunca se muestra «encendido» cuando no lo está.

**E. Salir**

13. «Salir» o `Alt+F4`: se cierra el proceso entero, sin diálogo y sin dejar icono en la bandeja. La
    escritura pendiente se completa antes de cerrar.

## Modelo de datos

Un único archivo `%APPDATA%\BugsBunnyPet\config.json` (D6 por confirmar), con los campos, tipos y
reglas de validación de §7 del SDD. Resumen de la validación:

| Campo | Válido | Si llega inválido |
|---|---|---|
| `version` | `1` | Se ignora; si es mayor que la soportada, se avisa y se usan defaults |
| `posicion.x/y` | enteros dentro de algún monitor | Centro del monitor principal |
| `posicion.monitor` | id existente | Recoloca en el principal, conserva proporción x/y |
| `tamano` | entero `80–320` (D8) | Se recorta al extremo más cercano |
| `opacidad` | `0.3–1.0`, paso `0.05` | Se recorta a `0.3–1.0` |
| `siempre_encima` | booleano | Defecto `true` |
| `arranque_con_windows` | booleano | Defecto `false` **y** se reconcilia con el SO |
| `ritmo` | `"lento"` / `"normal"` / `"rapido"` | `"normal"` |
| `recordar_posicion` | booleano | Defecto `true` |

**Reglas de escritura:** atómica (tmp + rename); al cambiar cualquier valor y al soltar el arrastre; no
se escribe por frame; sin rutas de instalación, credenciales ni datos personales. Los campos
desconocidos se conservan al reescribir (D18, propuesta; si Jorge prefiere descartarlos, se cambia aquí
y en el código a la vez).

## Tema oscuro (RNF-TEMA)

Tokens en `src/estilos/tema.css`, usados por todos los componentes; nada de `filter: invert()` ni
interruptor de tema:

| Token | Valor | Uso | Mínimo exigido |
|---|---|---|---|
| `--fondo` | `#121212` | Fondo del panel | — |
| `--texto` | `#E8E8E8` | Texto normal | 4,5:1 |
| `--texto-tenue` | `#A8A8A8` | Etiquetas secundarias | 4,5:1 |
| `--acento` | `#F5C542` | Valores activos, foco | 4,5:1 (texto) / 3:1 (UI) |
| `--error` | `#FF6B6B` | Mensajes de error | 4,5:1 |
| `--borde` | `#3A3A3A` | Separadores decorativos | No informa: exento |
| `--borde-control` | `#6E6E6E` | Contorno de controles, anillo de foco | 3:1 |

El tema es **uno solo** y cubre panel, menús, estados de error, estados deshabilitados, foco visible y
`scrollbar` (que se estiliza con `scrollbar-color`; si no se puede, se acepta el del SO pero se
documenta). Ningún estado se distingue **solo** por color: el error lleva texto, el deshabilitado baja
la opacidad y cambia el cursor, el foco lleva anillo de 2 px.

## Casos borde y errores

| # | Caso | Comportamiento esperado |
|---|---|---|
| B-01 | JSON corrupto (basura, truncado) | Se renombra a `config.json.bak-<ts>`, defaults, se escribe uno nuevo, sin diálogo |
| B-02 | JSON válido con un campo fuera de rango | Se recorta ese campo; el resto se respeta |
| B-03 | Campo con tipo equivocado (`"tamano": "grande"`) | Defecto para ese campo; el resto se respeta |
| B-04 | `version` mayor que la soportada | Se avisa en el panel y se usan defaults; no se destruye el archivo del usuario |
| B-05 | Archivo de solo lectura o sin permisos | La app funciona en memoria, avisa una vez en el panel, no se cierra |
| B-06 | Disco lleno a mitad de escritura | El tmp falla; el JSON anterior queda intacto (por eso se escribe fuera y se renombra) |
| B-07 | Dos escrituras seguidas muy rápidas (arrastrar el slider) | Se agrupan: se escribe una vez al soltar, no 40 veces por segundo |
| B-08 | Jorge edita el JSON con la app abierta | La app no recarga en caliente; el valor se aplica al siguiente arranque. Se documenta en el README |
| B-09 | `arranque_con_windows` dice `true` y la entrada del SO no existe | Se reconcilia a `false` y se guarda; el interruptor se pinta apagado |
| B-10 | Opacidad al mínimo (0,3) con el panel abierto | El personaje se ve translúcido; el panel sigue opaco y legible |
| B-11 | Tamaño al mínimo (80) | Los controles siguen visibles; el ⋮ sigue siendo alcanzable |
| B-12 | Se pulsa «Salir» con una escritura en curso | Se espera a que termine (≤ 100 ms) antes de cerrar el proceso |
| B-13 | Panel abierto y se arrastra el personaje | El panel se mueve con él o se cierra; nunca queda descolgado (ficha 001, B-09) |

## Criterios de aceptación verificables

Medidor único `tools\medir.ps1` (ficha 001). Los criterios sobre el JSON se leen con `Get-Content` y
`ConvertFrom-Json`; no hace falta herramienta nueva para eso.

| ID | Criterio | Comando / acción | Verde cuando |
|---|---|---|---|
| **CA-003-01** | Todos los controles del panel presentes | `tools\medir.ps1 -Que panel -Ventana BugsBunnyPet` | Salida con los 8 controles esperados: `tamano, ritmo, opacidad, siempre_encima, arranque, recordar, centrar, salir` → `faltan=0` |
| **CA-003-02** | El JSON se crea al primer arranque | `Test-Path "$env:APPDATA\BugsBunnyPet\config.json"` | `True`, y el objeto tiene las 8 claves de §7 |
| **CA-003-03** | Cada cambio se persiste | Cambiar cada control; `$c = Get-Content "$env:APPDATA\BugsBunnyPet\config.json" \| ConvertFrom-Json; $c.tamano` | El valor en disco == el valor mostrado, para los 6 ajustes que se guardan (las 2 acciones, Centrar y Salir, no son campos del JSON; «Centrar ahora» altera `posicion`) |
| **CA-003-04** | Escritura atómica (nunca JSON a medias) | `tools\medir.ps1 -Que atomico -Segundos 30` (lee el JSON en bucle mientras se mueven sliders) | Cero lecturas con JSON inválido; cero `config.json.tmp` huérfanos al final |
| **CA-003-05** | JSON corrupto se respalda y se recupera | `Set-Content "$env:APPDATA\BugsBunnyPet\config.json" "basura{"` → reabrir → `Get-ChildItem "$env:APPDATA\BugsBunnyPet\config.json.bak-*"` | Existe ≥ 1 `.bak-*`; el JSON nuevo es válido con defaults; la app abrió |
| **CA-003-06** | Un campo fuera de rango se recorta | Poner `"tamano": 9999`, reabrir, leer el JSON | En disco y en pantalla `320` |
| **CA-003-07** | Un tipo equivocado cae a defecto y no rompe el resto | Poner `"opacidad": "mucho"` con `"ritmo": "lento"` | Opacidad = 1.0; ritmo sigue `"lento"` |
| **CA-003-08** | Ritmo inválido cae a `normal` | Poner `"ritmo": "turbo"`, reabrir, leer | `"normal"` |
| **CA-003-09** | Contraste WCAG AA medido | `tools\medir.ps1 -Que contraste -Tokens src\estilos\tema.css` | Todos los pares texto/fondo ≥ 4,5:1 y los de UI ≥ 3:1; salida con el ratio de cada par |
| **CA-003-10** | Ningún estado se distingue solo por color | `tools\medir.ps1 -Que estados -Ventana BugsBunnyPet` | Cada estado (error, deshabilitado, foco) tiene además texto o forma: `solo-color=0` |
| **CA-003-11** | Foco de teclado visible y en orden lógico | `Tab` por los 8 controles; `tools\medir.ps1 -Que foco -Ventana BugsBunnyPet` | Anillo visible en cada control; orden igual al de la tabla de §8.2 |
| **CA-003-12** | `Esc` cierra el panel y devuelve el foco | Pulsar `Esc` con el panel abierto | El panel desaparece y el proceso con el foco es la ventana del personaje |
| **CA-003-13** | El panel es opaco aunque el personaje no | Opacidad del personaje a 0,3 con el panel abierto; `tools\medir.ps1 -Que opacidad-panel -Ventana BugsBunnyPet` | Opacidad del panel = 1.0; texto del panel legible (contraste ≥ 4,5:1) |
| **CA-003-14** | Tamaño en vivo, sin deformar | `tools\medir.ps1 -Que tamano -De 80 -A 320` | Alto del personaje sigue al control; relación ancho/alto constante (±1 %); sin pixelado notable en los pasos válidos |
| **CA-003-15** | Salir cierra el proceso entero | «Salir»; `Get-Process -Name BugsBunnyPet -ErrorAction SilentlyContinue` | No devuelve nada (código de salida del comando vacío en la salida) |
| **CA-003-16** | `Alt+F4` hace lo mismo | `Alt+F4` con el panel abierto; mismo `Get-Process` | No devuelve nada |
| **CA-003-17** | Sin permisos de escritura no se cae | Marcar el JSON como solo lectura (`attrib +R`), cambiar un valor | La app sigue viva, el panel muestra el aviso de error una vez, el valor se aplica en memoria |
| **CA-003-18** | No hay campos sensibles en el JSON | `Select-String -Path "$env:APPDATA\BugsBunnyPet\config.json" -Pattern "token\|password\|secret\|C:\\"` | Sin coincidencias |

## Plan de pruebas

| ID | Qué prueba | Tipo | Cómo | Cubre |
|---|---|---|---|---|
| PT-003-01 | Recorrido completo del panel | Comando | `medir.ps1 -Que panel` + mover cada control | CA-003-01/03, PT-08/PT-09 |
| PT-003-02 | Persistencia campo por campo | Comando | Cambiar, cerrar, reabrir, leer JSON | CA-003-02/03, PT-09 |
| PT-003-03 | Estrés de escritura | Comando | `-Que atomico -Segundos 30` moviendo sliders | CA-003-04, B-07 |
| PT-003-04 | Corrupción y respaldo | Comando | Basura en el JSON + reabrir + listar `.bak-*` | CA-003-05, PT-10, RF-018 |
| PT-003-05 | Valores fuera de rango y tipos malos | Comando | Reescribir el JSON a mano con tres casos | CA-003-06/07/08, B-02/B-03 |
| PT-003-06 | Contraste del tema | Comando | `-Que contraste` sobre los tokens | CA-003-09, PT-14 |
| PT-003-07 | Estados no dependientes del color | Comando + Manual | `-Que estados` y revisión visual de error/deshabilitado | CA-003-10, RNF-TEMA |
| PT-003-08 | Teclado y foco | Comando + Manual | `Tab` × 8, `Esc` | CA-003-11/12, RNF-ACCESIBILIDAD |
| PT-003-09 | Opacidad del personaje vs. panel | Comando | `-Que opacidad-panel` a 0,3 | CA-003-13, PT-07, D9 |
| PT-003-10 | Escalado del personaje | Comando | `-Que tamano -De 80 -A 320` | CA-003-14, PT-08 |
| PT-003-11 | Salida limpia | Comando | «Salir» y `Alt+F4` + `Get-Process` | CA-003-15/16, PT-11 |
| PT-003-12 | Usuario estándar sin permisos | Manual | Cuenta sin privilegios: recorrer el panel y ver el JSON escrito | CA-003-17, RF-020 |
| PT-003-13 | JSON sin secretos ni rutas | Comando | `Select-String` de patrones sensibles | CA-003-18 |

## Pendientes que bloquean

- **D6** nombre de app y carpeta (afecta a todas las rutas de comando de esta ficha).
- **D8** rango y paso del tamaño (`80–320`, paso 20 es propuesta).
- **D18** campos desconocidos: conservar o descartar.
- **D19** umbral de RAM no bloquea esta ficha, pero sí la de empaquetado.
- La herramienta de contraste (PT-14) queda fijada por `tools\medir.ps1 -Que contraste`; hasta que
  exista, CA-003-09 está **sin verificar**.
