# Feature 004 — Empaquetado y arranque

> Estado: **redactada** (paso 004). Se aprueba junto con el SDD antes de implementar.
> Requisitos: RF-013, RF-015, RF-019, RF-020, RF-021, RNF-TAMANO, RNF-RAM, RNF-PLATAFORMA, RNF-ESTRUCTURA · acciones A12 · límites L1, L2, L4, L7, L10 · decisiones D12, D16, D19.
> SDD: §10 (empaquetado y ejecución en pc), §11 (PT-11 a PT-18), R-03, R-06, R-07, R-11.
> Entorno de build y prueba: nodo **pc**, Windows 11 x64. El código se documenta y versiona en **hp**.

## Objetivo

Convertir el proyecto en un **ejecutable que Jorge instala y usa**: `.exe` de **5–10 MB** sin firma
digital, instalador `.msi`/NSIS por usuario (sin administrador), proceso que no pasa de **≤ 100 MB de
RAM en reposo** (D19, propuesta), que arranca solo al iniciar sesión si el interruptor está encendido y
que se cierra limpio, sin zombis ni entradas huérfanas. Nada de red, ni de auto-actualización, ni de
telemetría.

## Actores

| Actor | Qué hace | Qué espera |
|---|---|---|
| **Jorge (usuario único)** | Compila, instala, activa el arranque automático, desinstala | Un `.exe` que abre en un clic y no pide permisos ni cuenta |
| **Nodo pc** (Windows 11) | Compila (Node + Rust + MSVC) y ejecuta | Que la cadena de build funcione de una y quede documentada |
| **Windows SmartScreen / antivirus** | Evalúa el binario sin firma | Que el aviso sea entendible y esté documentado |
| **Registro de Windows o Programador de tareas** | Aloja la entrada de arranque | Que activar y desactivar sea reversible (D12) |
| **Instalador (NSIS / WiX)** | Instala por usuario y crea el acceso | Que no toque `Program Files` ni pida UAC |

## Flujo principal

**A. Preparar el nodo pc (una vez)**

1. Instalar Node.js LTS, Rust con toolchain `msvc`, Visual Studio Build Tools (C++) y comprobar
   WebView2 (viene con Windows 11). Versiones exactas: **D16, se fijan al empezar** y se anotan en
   `README.md`.
2. Clonar el proyecto en pc con las rutas propias de pc (L10). El repositorio vive en hp; pc es donde se
   compila y se prueba.

**B. Build de desarrollo**

3. `npm install` y `npm run tauri dev` levantan la app con recarga. Es el modo de trabajo diario.
4. En desarrollo existe la instrumentación de animación (ficha 002, CA-002-11).

**C. Build de release**

5. `npm run tauri build` → `.exe` en `src-tauri\target\release\` y el instalador en
   `src-tauri\target\release\bundle\`.
6. Se mide el tamaño del `.exe` (PT-13): debe quedar entre 5 y 10 MB. Si se pasa, se revisa qué se
   empaquetó (R-07).
7. Se comprueba que en release **no** se escribe el log de animación (CA-002-11).

**D. Instalar**

8. Se ejecuta el instalador en una sesión de usuario estándar: instalación por usuario, sin UAC, sin
   escribir en `Program Files` (RF-020).
9. Primer arranque: aparece el conejo, se crea `%APPDATA%\BugsBunnyPet\config.json` (ficha 003).
10. Si SmartScreen o el antivirus avisan, se documenta el aviso en `README.md` y no se promete
    instalación silenciosa (R-03, L7).

**E. Arranque con Windows**

11. Jorge enciende el interruptor «Arrancar con Windows» en el panel. El cascarón da de alta la entrada
    con el mecanismo que se fije en **D12** (clave `Run` de `HKCU` o tarea programada) y guarda
    `arranque_con_windows: true`.
12. Al iniciar sesión, la app se lanza sola, sin foco (ficha 001, CA-001-12) y con la posición
    recordada.
13. Al apagar el interruptor, la entrada **desaparece** (no queda huérfana). Al desinstalar, también.

**F. Consumo en reposo**

14. Con el personaje visible y el panel cerrado, se mide el working set a los 5 min y a las 8 h
    (PT-15). Objetivo ≤ 100 MB y sin crecimiento sostenido.

**G. Cerrar y desinstalar**

15. «Salir» o `Alt+F4` cierran el proceso entero (CA-003-15/16). No queda icono en la bandeja ni
    proceso zombi.
16. Desinstalar: se quita el programa y la entrada de arranque. El JSON de `%APPDATA%` **se conserva**
    (es configuración del usuario, no del instalador), y se dice en el README.

## Casos borde y errores

| # | Caso | Comportamiento esperado |
|---|---|---|
| B-01 | WebView2 no está instalado | El instalador avisa y ofrece instalarlo o enlaza al runtime. No instala una app que no va a arrancar (D16) |
| B-02 | SmartScreen bloquea el `.exe` sin firma | Se documenta el aviso y cómo continuar; no se promete instalación silenciosa (R-03) |
| B-03 | Antivirus marca el binario recién compilado | Se documenta; se reintenta el build en release limpio antes de dar por bueno |
| B-04 | El `.exe` pasa de 10 MB | Se revisa el empaquetado (WebView2, recursos, perfil de release) antes de aceptarlo (R-07) |
| B-05 | El arranque automático se activa y luego se desinstala sin apagarlo | El desinstalador borra la entrada; si no, se documenta el borrado manual (R-11) |
| B-06 | La entrada de arranque apunta a una ruta que ya no existe (reinstalación en otra carpeta) | Al arrancar, la app reconcilia: reescribe la entrada con su ruta real o la marca como apagada |
| B-07 | Dos instancias tras el arranque automático + clic del usuario | Una sola instancia (RF-019): la segunda lleva el foco a la existente; `Get-Process` devuelve 1 |
| B-08 | RAM por encima de 100 MB | Se investiga el WebView y los timers (R-06) antes de bajar el objetivo; no se «redondea» el número |
| B-09 | Build en pc tras un pull de hp falla por dependencias | Se documenta la versión exacta de Node/Rust que funciona; `npm ci` en lugar de `npm install` |
| B-10 | UAC aparece al instalar | Es un fallo de configuración del instalador (debe ser por usuario, RF-020); se corrige, no se documenta como aceptable |
| B-11 | Se lanza con una sesión de escritorio remoto o sin WebView2 disponible | La app avisa con un mensaje claro y se cierra; no cuelga en negro |

## Criterios de aceptación verificables

Todos con comando de PowerShell en **pc**; no se marcan verdes sin su salida. Los comandos que dependen
del nombre final de la app usan `BugsBunnyPet` como marcador (D6).

| ID | Criterio | Comando | Verde cuando |
|---|---|---|---|
| **CA-004-01** | El build de release termina | `npm run tauri build` | Código de salida 0; existen el `.exe` y el instalador en `src-tauri\target\release\` |
| **CA-004-02** | Ejecutable entre 5 y 10 MB | `(Get-Item .\src-tauri\target\release\BugsBunnyPet.exe).Length / 1MB` | Valor entre `5` y `10` (mismo comando que PT-13) |
| **CA-004-03** | El instalador existe y es por usuario | `Get-ChildItem .\src-tauri\target\release\bundle -Recurse -Include *.msi,*.exe \| Select-Object FullName` | Lista al menos un instalador; la instalación no pide UAC (se comprueba en CA-004-09) |
| **CA-004-04** | Arranca en release sin instrumentación | Usar 5 min → `Test-Path "$env:TEMP\bugsbunny-anim.log"` | `False` (ficha 002, CA-002-11) |
| **CA-004-05** | RAM en reposo | `tools\medir.ps1 -Que ram -Minutos 5` (y a las 8 h) | Working set ≤ 100 MB (D19) y sin crecimiento > 10 % entre las dos medidas |
| **CA-004-06** | Arranque con Windows: alta | Encender el interruptor; `Get-ItemProperty HKCU:\Software\Microsoft\Windows\CurrentVersion\Run` (o `Get-ScheduledTask` si D12 elige la tarea) | Aparece la entrada apuntando al `.exe` real |
| **CA-004-07** | Arranque con Windows: efecto tras reinicio de sesión | Cerrar sesión y volver a entrar | La mascota aparece sola, en la posición recordada, sin robar el foco |
| **CA-004-08** | Arranque con Windows: baja sin huérfanas | Apagar el interruptor; mismo comando de CA-004-06 | La entrada ya no aparece; el JSON dice `"arranque_con_windows": false` |
| **CA-004-09** | Instalación por usuario, sin administrador | Instalar con una cuenta estándar y abrir la app completa | Sin UAC; nada escrito en `C:\Program Files`; el panel funciona y el JSON se crea |
| **CA-004-10** | Salida limpia | «Salir»; `Get-Process -Name BugsBunnyPet -ErrorAction SilentlyContinue` | No devuelve nada; tampoco queda icono en la bandeja |
| **CA-004-11** | `Alt+F4` cierra igual | `Alt+F4`; mismo comando | No devuelve nada |
| **CA-004-12** | Una sola instancia | Lanzar dos veces; `(Get-Process -Name BugsBunnyPet).Count` | `1` |
| **CA-004-13** | Cero peticiones de red | `tools\medir.ps1 -Que red -Minutos 5` (conexiones del proceso) | Cero conexiones salientes del proceso |
| **CA-004-14** | Desinstalar deja limpio sin perder la configuración | `winget uninstall BugsBunnyPet` o el desinstalador del `.msi`, luego revisar entrada y `%APPDATA%` | Entrada de arranque eliminada; `%APPDATA%\BugsBunnyPet\config.json` sigue existiendo |
| **CA-004-15** | Aviso de SmartScreen documentado | Instalar en una sesión limpia y anotar el aviso en `README.md` | El README describe el aviso y cómo continuar (sin prometer instalación silenciosa) |
| **CA-004-16** | Ningún archivo del proyecto pasa de ~400 líneas | `Get-ChildItem -Recurse -Include *.rs,*.ts,*.js,*.css,*.html src,src-tauri\src \| Where-Object { (Get-Content $_).Count -gt 400 }` | Sin resultados |

## Plan de pruebas

| ID | Qué prueba | Tipo | Cómo | Cubre |
|---|---|---|---|---|
| PT-004-01 | Build de release | Comando | `npm run tauri build` y revisar salidas | CA-004-01, PT-13 |
| PT-004-02 | Tamaño del ejecutable | Comando | `Get-Item … \| Select-Object Length` | CA-004-02, RNF-TAMANO, R-07 |
| PT-004-03 | RAM a los 5 min y a las 8 h | Comando | `medir.ps1 -Que ram -Minutos 5` y luego `-Minutos 480` | CA-004-05, PT-15, RNF-RAM, R-06 |
| PT-004-04 | Arranque automático on/off y tras reinicio | Comando + Manual | Interruptor + registro/tarea + cerrar sesión | CA-004-06/07/08, PT-12, D12 |
| PT-004-05 | Instalación en usuario estándar | Manual | Cuenta sin privilegios; verificar UAC y `Program Files` | CA-004-09, RF-020, PT-17 |
| PT-004-06 | Salida limpia y una sola instancia | Comando | «Salir», `Alt+F4`, doble lanzamiento + `Get-Process` | CA-004-10/11/12, PT-11, PT-16 |
| PT-004-07 | Cero red | Comando | `medir.ps1 -Que red` con `netstat`/`Get-NetTCPConnection` por PID | CA-004-13 |
| PT-004-08 | Desinstalación | Comando + Manual | Desinstalar y revisar entrada y `%APPDATA%` | CA-004-14, B-05, R-11 |
| PT-004-09 | SmartScreen y antivirus | Manual | Instalar en sesión limpia y documentar | CA-004-15, PT-18, R-03 |
| PT-004-10 | Sin WebView2 | Manual | Probar en una VM sin el runtime | B-01, D16 |
| PT-004-11 | Tamaño de archivos de código | Comando | Listado con `Where-Object`.Count > 400 | CA-004-16, RNF-ESTRUCTURA |

## Pendientes que bloquean

- **D6** nombre de la app: el `.msi` lo arrastra; hay que cerrarlo antes del primer build.
- **D12** mecanismo de arranque (registro `Run` vs. tarea programada) y su reversión: se decide al
  implementar esta ficha; los comandos de CA-004-06/08 cambian según la elección.
- **D16** versiones exactas de Node/Rust/WebView2 y si se empaqueta el runtime.
- **D19** umbral de RAM aceptable (propuesta ≤ 100 MB).
- **D15** comandos exactos de verificación en pc: se fijan al llegar a pc y se sustituyen aquí.
- Nada de esta ficha puede correr en **hp** (Linux): todos sus criterios se ejecutan en **pc**. Hasta
  entonces quedan **sin verificar**.
