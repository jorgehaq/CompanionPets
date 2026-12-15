# Feature 004 — Empaquetado y arranque

> Estado: **redactada** (paso 011). Entorno de prueba: nodo **pc**, Windows 11 x64.
> Alcance: build en pc, `.exe`/`.msi`, paquete de packs junto al ejecutable, nombre definitivo, arranque con
> Windows, aviso de antivirus y RAM medida con 1 y con 10 mascotas.
> Requisitos: RF-028, RF-029 (§6.5 del SDD) · RNF-RAM · RNF-TAMANO · RNF-RENDIMIENTO · D25, D29.
> Esta ficha **no se puede cerrar desde hp**: el producto es un binario de Windows (§13 del SDD).

## Objetivo

Que la mascota **exista como programa de Windows**: un `.exe` que se instala por usuario sin administrador, que
arranca con la sesión si Jorge lo pide, que trae sus packs dentro, que no abre una sola conexión de red, que
pesa lo que se prometió y que, al desinstalarlo, no deja basura ni se lleva por delante la configuración del
usuario. Y que su consumo en reposo esté **medido con 1 y con 10 mascotas**, no supuesto.

El nombre (D29/Q-01) **quedó cerrado el 2026-12-14 por Jorge: `CompanionPets`**. Renombrar después obligaría a migrar la carpeta de `%APPDATA%`
y la entrada del registro.

## Actores

| Actor | Qué hace aquí | Qué espera |
|---|---|---|
| **Jorge** | Compila en pc, instala, activa el arranque con Windows, desinstala | Nada raro: un `.exe` que se ejecuta y no se cuelga al reabrir sesión |
| **El entorno de pc** | Node 22 LTS, Rust estable `msvc`, Visual Studio Build Tools 2022 (C++), WebView2 | Versiones cerradas el 2026-12-14 por Jorge (Q-04) |
| **Tauri (`bundle`)** | Produce `.msi` y NSIS, copia `packs\` junto al `.exe` | Que la firma ausente no rompa la instalación |
| **El SO (arranque, SmartScreen, antivirus)** | Lanza la app al iniciar sesión, avisa la primera vez del `.exe` sin firmar, puede marcarlo recién compilado | Que la app no dependa de permisos de administrador |

## Flujo principal

1. **Preparar pc**: Node 22 LTS, Rust estable con toolchain `msvc`, Visual Studio Build Tools 2022 (C++);
   WebView2 es el que trae Windows 11. Cerrado el 2026-12-14 por Jorge (Q-04); se fija «última LTS/estable»
   al instalar en pc.
2. **Dependencias**: `npm install` en la raíz del proyecto.
3. **Desarrollo**: `npm run tauri dev` (recarga en caliente). Aquí se corren las fichas 001–003.
4. **Nombre de la app** (Q-01/D29, **cerrado el 2026-12-14 por Jorge: `CompanionPets`**): arrastra
   `%APPDATA%\CompanionPets\`, `CompanionPets.exe` y la clave del registro.
5. **Build de release**: `npm run tauri build` → `src-tauri\target\release\CompanionPets.exe`.
6. **Empaquetar los packs**: `packs\` viaja en el instalador, junto al `.exe`, con el pack de fábrica
   `packs\bugs-bunny\`. Los packs de `%APPDATA%\CompanionPets\packs\` **no se tocan** al instalar ni al
   actualizar (D20).
7. **Medir el binario**: `Get-Item .\src-tauri\target\release\CompanionPets.exe | Select-Object Length` → entre
   5 y 10 MB (RNF-TAMANO). El instalador (`.msi`/NSIS) puede ser mayor.
8. **Instalar** por usuario, sin administrador. SmartScreen puede avisar la primera ejecución por no ir firmado;
   el antivirus puede marcar el binario recién compilado (R-03). El aviso exacto se documenta en el README.
9. **Arranque con Windows** (RF-028): interruptor del panel global. Mecanismo cerrado el 2026-12-14 por Jorge
   (Q-03): clave `Run` de HKCU (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`), sin permisos de
   administrador y reversible; al apagarlo se **borra** la entrada.
10. **Medir RAM y CPU** con 0, 1 y 10 mascotas (PT-11, PT-12) y **confirmar la terna** en §7 del SDD. El techo
    de diseño ya está cerrado (Q-02, 2026-12-14): base ≤ 60 MB, ≤ 40 MB por mascota, 10 mascotas ≤ 460 MB; PT-11
    corrige la cifra si hace falta y se mantiene el criterio de no crecer más del 10 % en 8 h.
11. **Desinstalar**: quita el programa y la entrada de arranque; `config.json` y los packs de usuario en
    `%APPDATA%` **se conservan** y así se dice en el README.

## Casos borde y errores

| Caso | Qué tiene que pasar |
|---|---|
| WebView2 Runtime ausente | El instalador **avisa y ofrece instalarlo**; no se empaqueta el runtime (~100 MB) para mantener el binario en 5–10 MB (RNF-TAMANO) |
| SmartScreen en la primera ejecución | Es esperado y se documenta: «Más información ▸ Ejecutar de todas formas». No se promete instalación silenciosa (R-03, PT-21) |
| Antivirus marca el `.exe` recién compilado | Se documenta; el binario no se firma en esta cadena |
| Se desactiva el arranque con Windows | **No queda entrada huérfana** en `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (R-11, PT-19) |
| Se renombra la app después de empaquetar | **Cerrado el 2026-12-14 por Jorge: `CompanionPets`** (D29/Q-01, antes de empaquetar; R-10) |
| Se desinstala con mascotas puestas | `config.json` y `packs\` del usuario sobreviven; al reinstalar, las mascotas vuelven |
| El usuario mueve el `.exe` de carpeta | Los packs de fábrica se buscan **junto al ejecutable**; mover solo el `.exe` sin `packs\` deja solo los packs de usuario. El README lo dice |
| Dos lanzamientos del `.exe` | Sigue habiendo un solo proceso y las mismas mascotas (RF-033, ficha 001) |
| Actualización sobre una instalación existente | Los packs de usuario y `config.json` no se tocan; los de fábrica se reemplazan |
| RAM con 10 mascotas por encima de lo aceptable | Es el riesgo central R-04: se **reabre D19** (ventana única) con la medición delante, no se cambia la arquitectura por la espalda |
| Sin permisos para escribir el registro | El interruptor de arranque falla **visible**: se enciende, se avisa y se vuelve a apagar solo (estado reconciliado con el SO) |

## Criterios de aceptación verificables

| ID | Criterio | Cómo se comprueba | Verde si |
|---|---|---|---|
| **CA-004-1** | El build de release compila y produce el `.exe` | `npm run tauri build` → `Get-Item .\src-tauri\target\release\CompanionPets.exe` | El comando termina sin error y el archivo existe |
| **CA-004-2** | El ejecutable pesa entre 5 y 10 MB | `(Get-Item .\src-tauri\target\release\CompanionPets.exe).Length / 1MB` | Imprime un valor entre `5` y `10` |
| **CA-004-3** | Existe instalador | `Get-ChildItem .\src-tauri\target\release\bundle -Recurse -Include *.msi,*.exe` | Lista ≥ 1 `.msi` y ≥ 1 instalador NSIS |
| **CA-004-4** | Los packs de fábrica viajan junto al `.exe` | `Get-ChildItem .\src-tauri\target\release\packs -Directory` | Lista al menos `bugs-bunny`, con su `manifest.json` y sus `sprites\` |
| **CA-004-5** | Arranque con Windows reversible | Activar → `Get-ItemProperty HKCU:\Software\Microsoft\Windows\CurrentVersion\Run` (anota la entrada); desactivar → repetir el comando | Tras activar, la entrada existe con la ruta del `.exe`; tras desactivar, **no existe** ni en `Run` ni en el Programador de tareas (PT-19) |
| **CA-004-6** | Cero red | `powershell -File .\tools\medir.ps1 -Que red -Minutos 5` | Imprime cero conexiones salientes del proceso y de sus hijos WebView2 (RF-029) |
| **CA-004-7** | RAM con 0, 1 y 10 mascotas | `powershell -File .\tools\medir.ps1 -Que ram -Mascotas 0`, `-Mascotas 1` y `-Mascotas 10` | Imprime la suma de `WorkingSet64` de todos los procesos `CompanionPets*`; la terna `base` / `total_1` / `total_10` queda escrita en §7 del SDD con fecha y pantalla |
| **CA-004-8** | CPU en reposo con 10 mascotas | `Get-Counter '\Process(CompanionPets*)\% Processor Time' -SampleInterval 1 -MaxSamples 60` | Media ≤ **3 %** (RNF-RENDIMIENTO) |
| **CA-004-9** | Sin crecimiento sostenido en 8 h | `powershell -File .\tools\medir.ps1 -Que ram -Mascotas 10 -Horas 8` (o dos mediciones separadas 8 h) | La RAM final no supera la inicial en más del 10 % |
| **CA-004-10** | Desinstalar conserva la configuración y no deja entrada | Desinstalar desde «Aplicaciones instaladas» → `Test-Path "$env:APPDATA\CompanionPets\config.json"` y el comando de CA-004-5 | Imprime `True` para el JSON y no queda entrada de arranque (PT-22) |
| **CA-004-11** | El aviso de SmartScreen está documentado | `Select-String -Path .\README.md -Pattern "SmartScreen"` | Devuelve ≥ 1 línea con el aviso y cómo continuar |
| **CA-004-12** | El nombre definitivo está en un solo sitio | `Select-String -Path .\src-tauri\tauri.conf.json,.\package.json -Pattern "CompanionPets"` | Aparece el nombre acordado en la config de Tauri y en el `package.json`; no quedan restos de `BugsBunnyPet` |

## Plan de pruebas

| Prueba | Qué cubre | Tipo | Cómo |
|---|---|---|---|
| **PT-11** | **RAM por número de mascotas** | comando | `tools\medir.ps1 -Que ram -Mascotas 0/1/10`, 30 s de reposo entre puntos, sumando `WorkingSet64` de **todos** los procesos `CompanionPets*` y de los hijos de WebView2. Se anota `base`, `total_1`, `total_10` y `por-mascota ≈ (total_10 − total_0) / 10` en §7 con fecha y pantalla (CA-004-7) |
| **PT-12** | CPU en reposo con 10 mascotas | comando | `Get-Counter '\Process(CompanionPets*)\% Processor Time'` 60 s → media ≤ 3 % (CA-004-8) |
| **PT-13** | Ejecutable 5–10 MB | comando | `.Length / 1MB` entre 5 y 10 (CA-004-2) |
| **PT-16** | Cero red | comando | `tools\medir.ps1 -Que red -Minutos 5` → cero conexiones salientes (CA-004-6) |
| **PT-17** | Salir no deja zombis | comando | `Get-Process -Name CompanionPets` vacío tras «Salir» (ficha 001, CA-001-14) |
| **PT-18** | Instancia única | comando | Doble lanzamiento → `(Get-Process -Name CompanionPets).Count` = `1` (ficha 001) |
| **PT-19** | Arranque con Windows reversible | **manual** | Activar → reiniciar sesión → aparece. Desactivar → reiniciar sesión → no aparece y no queda entrada (CA-004-5) |
| **PT-21** | Aviso de antivirus/SmartScreen | **manual** | Instalar en pc limpio y anotar el texto exacto del aviso la primera vez; se escribe en el README (CA-004-11) |
| **PT-22** | Desinstalar conserva la configuración | **manual** | Desinstalar → no queda entrada de arranque; `%APPDATA%\CompanionPets\config.json` sigue existiendo (CA-004-10) |
| **PT-30** | Reinstalar sobre una instalación con mascotas | comando | Instalar con 3 mascotas puestas y `Get-Content "$env:APPDATA\CompanionPets\config.json"` → las 3 siguen ahí, con sus posiciones |
| **PT-31** | El `.exe` movido de carpeta sigue arrancando | manual | Copiar el `.exe` + `packs\` a otra carpeta y ejecutarlo: arranca con el pack de fábrica. Copiar solo el `.exe`: arranca con los packs de usuario y avisa del de fábrica |

**Regla de cierre de esta ficha:** ni `CA-004-1` ni ninguno de los de arriba se pueden dar por verdes desde hp:
se corren en **pc** y se pega la salida. Los umbrales de RAM (Q-02) y el mecanismo de arranque (Q-03) quedaron
**cerrados el 2026-12-14** por Jorge; PT-11 y PT-19 los confirman aquí en pc.

---
Depende de: [001](001-ventana-transparente-y-arrastre.md) (ventanas y proceso), [003](003-configuracion-y-persistencia.md)
(`config.json` y panel global), [005](005-catalogo-de-packs-de-personajes.md) (`packs\` junto al ejecutable).
