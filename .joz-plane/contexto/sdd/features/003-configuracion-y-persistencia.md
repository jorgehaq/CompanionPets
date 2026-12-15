# Feature 003 — Configuración y persistencia

> Estado: **redactada** (paso 011). Entorno de prueba: nodo **pc**, Windows 11 x64.
> Alcance: N instancias en un `config.json` versionado, panel ⋮ **por mascota**, panel global mínimo en la
> bandeja y tema oscuro con contraste medido.
> Requisitos: RF-007, RF-008, RF-009, RF-010, RF-011, RF-017, RF-018, RF-021, RF-026, RF-027, RF-030, RF-031,
> RF-032 (§6.2, §6.3, §6.5 del SDD) · RNF-TEMA · D9, D18, D24, D26, D27, D33.

## Objetivo

Que Jorge pueda **poblar el escritorio y ajustarlo sin abrir un archivo**: añadir mascotas desde la bandeja,
cambiar el personaje, el tamaño en cm, el ritmo y la opacidad desde el ⋮ de cada una, quitarla — y que todo
eso siga ahí la próxima vez que arranque el equipo. Que la app sobreviva a un JSON corrupto o a un disco sin
permisos sin perder lo que sí se puede conservar, y que todo lo que se pinte esté en **tema oscuro con
contraste medido**, también los estados de error.

## Actores

| Actor | Qué hace aquí | Qué espera |
|---|---|---|
| **Jorge** | Añade, ajusta, quita, sale | Que el ajuste se aplique en vivo y no se pierda |
| **La instancia** | Es el objeto que se configura: personaje, posición, monitor, `tamano_cm`, `ritmo`, `opacidad`, `siempre_encima` | Que el cascarón sea la única fuente de verdad |
| **El cascarón (Rust, módulos `config` e `instancias`)** | Valida rangos, recorta, escribe atómico, migra, respalda el corrupto | Recibir la intención del frontend y devolver el valor aplicado (§9.4) |
| **La bandeja (Rust, módulo `bandeja`)** | Menú global: Añadir mascota · Arrancar con Windows · Salir; y los avisos | Ser la única puerta cuando no queda ninguna mascota (D26) |

## Flujo principal

1. **Arranque.** `config` lee `%APPDATA%\CompanionPets\config.json`. Si no existe, genera defaults (una
   instancia del pack de fábrica en el centro). Si está corrupto, lo renombra a `config.json.bak-<timestamp>` y
   sigue con defaults (RF-031).
2. **Validación fila a fila** con la tabla del §8.1 del SDD: cada campo fuera de rango se **recorta**, cada
   `personaje` inexistente deja la instancia en `instancias_huerfanas`, cada `id` duplicado se regenera, y más
   de 10 instancias se recortan al final avisando.
3. **Alta de instancia.** Desde la bandeja ▸ «Añadir mascota» ▸ elegir personaje (RF-009). Se crea con los
   valores por defecto (10 cm, `normal`, opacidad 1,0, siempre encima) en una posición libre que no tape
   exactamente a otra. Con 10 instancias la entrada aparece **deshabilitada con el motivo escrito** (RF-007).
4. **Abrir el ⋮.** Clic corto sobre el cuerpo o botón ⋮ (ficha 001). El panel se ancla junto a **esa**
   instancia, toma el foco y muestra los siete controles de §9.2 (incluye el campo `nombre`, Q-10 cerrada el 2026-12-14).
5. **Cambiar un control.** El frontend manda la intención por IPC (`set_nombre`, `set_personaje`, `set_tamano_cm`,
   `set_ritmo`, `set_opacidad`, `set_siempre_encima`); el cascarón valida, aplica y **devuelve el valor
   aplicado**; el frontend pinta ese valor, no el que pidió.
6. **Escribir.** Toda escritura va con retardo agrupado de ≈ 300 ms, en `config.json.tmp` y renombrado sobre el
   definitivo. Nunca en cada frame, nunca un JSON a medias (RF-030).
7. **Cambiar de personaje** (D27): conserva posición, monitor, tamaño y opacidad; el ritmo y las acciones pasan
   a las del pack nuevo (RF-010, ficha 002).
8. **Tamaño en cm** (RF-017, D23, D24): slider 5–20 en pasos de 1 cm con presets 5 · 10 · 20 marcados; el
   máximo real es el 70 % del alto útil de la pantalla (Q-09, cerrada el 2026-12-14: en 1080 px da los 20 cm; en
   768 px baja a ~14 cm). Se guardan `tamano_cm` **y** `proporcion_alto`; el ⋮ anuncia el cm resultante, también
   tras cambiar de monitor (RF-018).
9. **Quitar una mascota** (RF-011): el panel pide confirmación **dentro del propio panel** (no un diálogo del
   SO), cierra la ventana, borra su fila y no toca a las demás. Si era la última, la app **sigue viva** con la
   bandeja (D26).
10. **Salir** (RF-032): solo desde la bandeja, que es la puerta global (§9.2 del SDD: el ⋮ no ofrece ajustes
    globales). Cierra el proceso entero sin confirmación.
11. **Sin permisos de escritura**: la sesión funciona en memoria y se avisa **una vez** en el panel global.

## Modelo de datos

`%APPDATA%\CompanionPets\config.json` — un solo archivo, **siempre con `schema_version`** (D33). Forma y
validación completas en §8.1 del SDD; aquí, el resumen operativo:

| Campo | Tipo | Defecto | Válido | Si llega inválido |
|---|---|---|---|---|
| `schema_version` | entero | `1` | `1` | Mayor que el soportado → avisa una vez y usa defaults **sin sobrescribir** el archivo |
| `arranque_con_windows` | booleano | `false` | `true`/`false` | No booleano → defecto, y se **reconcilia con la entrada real del SO** |
| `instancias` | lista | una del pack de fábrica, centrada | 0…10 objetos | No es lista → defecto. Más de 10 → se recortan al final (se avisa) |
| `instancias_huerfanas` | lista, misma forma que `instancias[]` | `[]` | 0…N objetos | No es lista → se ignora. Filas cuyo `personaje` no existe hoy, con su `x`/`y`/`monitor` intactos; al volver el pack, la fila regresa a `instancias[]` (PT-28) |
| `instancias[].id` | uuid | se genera | único, no vacío | Duplicado o vacío → uuid nuevo para la segunda y siguientes |
| `instancias[].nombre` | string o `null` | `null` | ≤ 40 caracteres | Se recorta; vacío → `null` (se muestra el `nombre` del pack) |
| `instancias[].personaje` | string (`pack.id`) | `bugs-bunny` | un pack válido | Pack inexistente → la instancia no se crea; su fila va a `instancias_huerfanas` **con su posición** |
| `instancias[].x`, `.y` | entero (px de pantalla) | centro del primario | dentro de un monitor conectado | Fuera de rango → se recoloca en el centro del monitor |
| `instancias[].monitor` | string (id del monitor) | primario | id existente | Ausente → se recoloca en el primario **conservando la posición original** (D30) |
| `instancias[].tamano_cm` | decimal | `10` | `5–20`, paso `1` | Se recorta al extremo más cercano |
| `instancias[].proporcion_alto` | decimal | derivado de `tamano_cm` | `0,05–0,95` | Fuera de rango → se recalcula desde `tamano_cm` |
| `instancias[].ritmo` | enum | `"normal"` | `lento`/`normal`/`rapido` | Desconocido → `"normal"` |
| `instancias[].opacidad` | decimal | `1.0` | `0,3–1,0`, paso `0,05` | Se recorta |
| `instancias[].siempre_encima` | booleano | `true` | `true`/`false` | No booleano → defecto |

**Reglas de escritura:** atómica (`.tmp` + rename) · agrupada ≈ 300 ms · se escribe al cambiar un valor, al
soltar un arrastre, al añadir o quitar y al salir · **campos desconocidos se conservan** al reescribir
(tolerancia a versiones futuras, Q-05 cerrada el 2026-12-14; lo comprueba PT-29) · el archivo corrupto no se
borra: se respalda.

## Panel ⋮ por mascota y panel global

**Panel ⋮ (RF-026)** — compacto (~280 px), anclado junto al personaje de **esa** instancia, fondo `--fondo`,
todos los controles visibles sin scroll a 100 % de escala:

| Control | Tipo | Rango / valores | Efecto |
|---|---|---|---|
| Nombre | campo de texto | libre, ≤ 40 caracteres; vacío → `null` | Nombre visible de esa mascota (Q-10, cerrada el 2026-12-14: **sí** al `nombre` visible y editable en el ⋮); vacío muestra el `nombre` del pack |
| Personaje | selector con miniatura | todos los packs válidos | Cambia dibujo y acciones; conserva posición, tamaño y opacidad (D27) |
| Tamaño | slider + presets **5 · 10 · 20** | 5–20 cm, paso 1 cm | Escala en vivo; el valor se anuncia **en cm**, no solo como posición del slider |
| Ritmo | segmentado | Lento · Normal · Rápido | Escala los intervalos de las acciones de esa mascota (ficha 002) |
| Opacidad | slider | 0,3–1,0, paso 0,05 | Solo el personaje; el panel **no** cambia |
| Siempre encima | interruptor | on/off | `alwaysOnTop` de esa ventana (ficha 001) |
| Quitar esta mascota | botón destructivo | — | Confirmación dentro del panel; cierra la instancia y borra su fila |

Cada control con sus estados normal, hover, activo, foco, deshabilitado y error («no se pudo guardar», en
`--error`). **El ⋮ no tiene** arrancar con Windows, añadir mascota ni salir: eso es global. La acción «centrar»
está **descartada** (Q-10, cerrada el 2026-12-14): no se añade al ⋮.

**Panel global (RF-027, D26)** — bandeja del sistema, exactamente tres entradas:

| Entrada | Efecto |
|---|---|
| **Añadir mascota** | Submenú con los packs válidos (nombre + miniatura). Con 10 instancias, deshabilitada **con el motivo escrito** |
| **Arrancar con Windows** | Interruptor del inicio de sesión (ficha 004, RF-028) |
| **Salir** | Cierra toda la app (RF-032) |

La bandeja es además donde se **avisa** lo que no cabe en un panel de mascota: packs descartados con su motivo
(`PK-0x`), acciones ignoradas, techo alcanzado, instancia huérfana y errores de escritura del JSON.

## Tema oscuro (RNF-TEMA)

Obligatorio por regla del workspace, y oscuro **entero**: paneles, menús, estados vacíos y de error, foco
visible y scrollbar. Nada de `filter: invert()` ni de interruptor de tema. Tokens de partida (§7 del SDD):

| Token | Valor | Uso | Contraste sobre `--fondo` `#121212` |
|---|---|---|---|
| `--texto` | `#E8E8E8` | Texto normal | 15,3:1 ✔ (≥ 4,5) |
| `--texto-tenue` | `#A8A8A8` | Etiquetas secundarias | 7,9:1 ✔ (≥ 4,5) |
| `--acento` | `#F5C542` | Valores activos, foco | 11,5:1 ✔ (≥ 4,5) |
| `--error` | `#FF6B6B` | Errores y packs descartados | 6,8:1 ✔ (≥ 4,5) |
| `--borde-control` | `#6E6E6E` | Contornos y anillo de foco | 3,7:1 ✔ (≥ 3 en UI) |
| `--borde` | `#3A3A3A` | Separadores decorativos | 1,65:1 (no lleva información) |

**Criterio:** mínimo **4,5:1** en texto normal y **3:1** en texto grande y controles; ningún estado (error,
aviso, éxito, deshabilitado, pack descartado) se distingue **solo** por color; el foco se ve siempre. Los hex
son de partida y se **re-miden con herramienta** al implementar (PT-14): un criterio sin medición no cuenta.

## Casos borde y errores

| Caso | Qué tiene que pasar |
|---|---|
| JSON corrupto o ilegible | Se renombra a `config.json.bak-<timestamp>`, se arranca con defaults y **no se muestra error** al usuario; existe ≥ 1 `.bak-*` (RF-031) |
| `schema_version` mayor que el soportado | Se avisa una vez y se usan defaults **sin sobrescribir** el archivo: no se destruye lo que no se entiende |
| Sin permisos de escritura en `%APPDATA%` | La sesión funciona en memoria; se avisa **una vez** en el panel global; el resto de la app funciona |
| 11.ª mascota | No se crea; el panel global dice el motivo y la entrada «Añadir mascota» está deshabilitada con texto (RF-007) |
| Quitar la mascota del medio | Las demás conservan su configuración y su posición; ningún ajuste «se corre» a la de al lado (RF-008) |
| Quitar la última mascota | La app sigue viva y queda la bandeja (RF-011, D26) |
| Instancia con un `personaje` que ya no existe | No se crea; su fila se conserva en `instancias_huerfanas` para no perder la posición si el pack vuelve |
| Id duplicado en el JSON | Se genera uuid nuevo para la segunda y siguientes; la primera conserva el suyo |
| Slider movido de golpe (100 cambios) | Se escribe **una vez** con el último valor, no cien veces |
| Cambio de personaje a un pack descartado | Se rechaza y se avisa; la instancia sigue con el personaje anterior |
| Nombre de instancia de 60 caracteres | Se recorta a 40 y se guarda así |

## Criterios de aceptación verificables

| ID | Criterio | Cómo se comprueba | Verde si |
|---|---|---|---|
| **CA-003-1** | El JSON tiene la forma y el `schema_version` | `Get-Content "$env:APPDATA\CompanionPets\config.json" \| ConvertFrom-Json \| Select-Object schema_version` | Imprime `1` |
| **CA-003-2** | Persistencia de los ajustes por mascota | Cambiar los seis controles del ⋮ (incluido el `nombre`) y mover la mascota, «Salir», relanzar y `Get-Content "$env:APPDATA\CompanionPets\config.json"` | El JSON refleja **siete** valores (nombre, personaje, tamaño, ritmo, opacidad, siempre encima y posición) y la app los muestra igual al reabrir. «Quitar» es otro control del panel, pero no se persiste: ejecuta |
| **CA-003-3** | No escribe sin cambios | `(Get-Item "$env:APPDATA\CompanionPets\config.json").LastWriteTime` dos veces separadas 60 s sin tocar nada | La fecha impresa es **la misma** |
| **CA-003-4** | Escritura atómica | `Get-ChildItem "$env:APPDATA\CompanionPets\" -Filter "*.tmp"` durante un arrastre | Nunca queda un `.tmp` huérfano tras el renombrado; el JSON parsea siempre |
| **CA-003-5** | Techo de 10 instancias | Añadir 11 desde la bandeja y luego `(Get-Content "$env:APPDATA\CompanionPets\config.json" \| ConvertFrom-Json).instancias.Count` | Imprime `10`, y el panel global dice el motivo |
| **CA-003-6** | Quitar la del medio no corre las demás | Anotar personaje/tamaño/posición de tres instancias, quitar la segunda y `Get-Content …\| ConvertFrom-Json \| Select -Expand instancias` | Las dos restantes conservan **todos** sus valores |
| **CA-003-7** | Quitar la última deja la app viva | Quitar todas y luego `Get-Process -Name CompanionPets` | El proceso responde y el icono de la bandeja sigue ahí |
| **CA-003-8** | El panel tiene los siete controles y los de nadie más | Manual + `powershell -File .\tools\medir.ps1 -Que panel -Instancia <id>` | Imprime los siete controles con etiqueta textual; no aparece ningún ajuste de otra mascota |
| **CA-003-9** | La bandeja tiene exactamente tres entradas | Abrir el icono de bandeja y luego `powershell -File .\tools\medir.ps1 -Que bandeja` | Imprime «Añadir mascota», «Arrancar con Windows», «Salir» y nada más |
| **CA-003-10** | Tamaño en cm con la cifra de §8.4 | Poner 10 cm y correr `powershell -File .\tools\medir.ps1 -Que alto -Instancia <id>` | Imprime **378 ± 2 px** en pantalla de 1080 px útiles; al recalcular el cm da 10 ± 0,1 |
| **CA-003-11** | La proporción sobrevive al cambio de monitor | Mover la mascota de 1080 a 1440 px útiles y `Get-Content "$env:APPDATA\CompanionPets\config.json"` | `proporcion_alto` es la misma; `tamano_cm` se recalculó y el ⋮ muestra el cm resultante |
| **CA-003-12** | La opacidad no afecta al panel | Bajar la opacidad a 0,35 y `powershell -File .\tools\medir.ps1 -Que alpha -Instancia <id> -Panel abierto` | El personaje queda translúcido (alfa ≈ 0,35) y el panel conserva alfa 1,0 |
| **CA-003-13** | JSON corrupto se respalda y se recupera | `Set-Content "$env:APPDATA\CompanionPets\config.json" "basura{"` → reabrir → `Get-ChildItem "$env:APPDATA\CompanionPets\*.bak-*"` | Existe ≥ 1 `.bak-*` y el JSON nuevo parsea con `ConvertFrom-Json` |
| **CA-003-14** | Contraste del tema oscuro medido | `powershell -File .\tools\medir.ps1 -Que contraste` sobre los dos paneles | Todo texto ≥ **4,5:1**, texto grande y controles ≥ **3:1**, y `solo-color=0` en todos los estados |
| **CA-003-15** | Foco visible, teclado y etiquetas | `powershell -File .\tools\medir.ps1 -Que foco` + manual | Anillo visible en cada control, orden igual a §9.2; manual: `Tab` recorre los siete y `Esc` cierra devolviendo el foco al personaje |
| **CA-003-16** | El tamaño se anuncia como número | Manual + `powershell -File .\tools\medir.ps1 -Que panel -Instancia <id>` | El valor «10 cm» aparece como texto, no solo como posición del slider |
| **CA-003-17** | Salir solo desde la bandeja; el ⋮ no tiene nada global | `powershell -File .\tools\medir.ps1 -Que panel -Instancia <id>` y luego «Salir» desde la bandeja + `Get-Process -Name CompanionPets -ErrorAction SilentlyContinue` | El panel no lista «Salir», «Añadir mascota» ni «Arrancar con Windows»; tras «Salir» desde la bandeja el comando no devuelve nada |

## Plan de pruebas

| Prueba | Qué cubre | Tipo | Cómo |
|---|---|---|---|
| **PT-08** | Techo de 10 instancias | comando + manual | Añadir 11 → `.instancias.Count` = `10` y motivo en el panel global (CA-003-5) |
| **PT-09** | Conversión cm ↔ proporción con cifra | comando | 10 cm → `tools\medir.ps1 -Que alto` = 378 ± 2 px; recalcular → 10 ± 0,1 (CA-003-10, CA-003-11) |
| **PT-10** | Persistencia y escritura atómica | comando | Seis ajustes del ⋮ (incluido `nombre`) + posición, reinicio, JSON con los siete valores; 60 s sin tocar → fecha sin cambios (CA-003-2, CA-003-3, CA-003-4) |
| **PT-14** | Contraste del tema oscuro | comando | `tools\medir.ps1 -Que contraste` → 4,5:1 / 3:1 y `solo-color=0` (CA-003-14) |
| **PT-15** | Foco, teclado y etiquetas | comando + manual | `tools\medir.ps1 -Que foco` + `Tab`/`Esc` (CA-003-15, CA-003-16) |
| **PT-20** | JSON corrupto se respalda y se recupera | comando | `Set-Content config.json "basura{"` → reabrir → `.bak-*` y JSON válido (CA-003-13) |
| **PT-28** | Instancia huérfana conserva su posición | comando | Renombrar la carpeta de un pack usado, reabrir, `Get-Content config.json` → fila en `instancias_huerfanas` con su `x`/`y`; restaurar la carpeta y reabrir → vuelve |
| **PT-29** | Campos desconocidos se conservan (Q-05) | comando | Añadir a mano `"campo_futuro": 1` en una instancia, cambiar el tamaño desde el ⋮ y releer el JSON → `campo_futuro` sigue ahí. Comprueba la decisión cerrada el 2026-12-14: **conservar** |

**Regla de cierre de esta ficha:** los CAs de contraste, foco y cm son **comando** y se pega su salida; los de
aspecto (que el panel se vea y no tape otra mascota) son **manual**. Nada «verde» sin haberlo corrido en pc.
