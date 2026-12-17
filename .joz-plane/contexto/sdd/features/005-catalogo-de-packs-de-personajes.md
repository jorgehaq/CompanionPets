# Feature 005 — Catálogo de packs de personajes

> Estado: **redactada** (paso 011). Entorno de prueba: nodo **pc**, Windows 11 x64.
> Alcance: el pack como carpeta declarativa (`manifest.json` + sprites + acciones + personalidad),
> descubrimiento en las dos rutas, validación y rechazo con motivo, catálogo en el panel global, pack de
> Bugs Bunny incluido y el burro de Shrek como prueba de que el contrato es genérico.
> Requisitos: RF-001, RF-002, RF-003, RF-004, RF-005, RF-006 (§6.1 del SDD) · D20, D21, D22, D31 · RNF-ROBUSTEZ.

## Objetivo

Que añadir un personaje sea **copiar una carpeta**, no tocar el código. El pack es un contrato cerrado y
versionado: JSON y PNG, sin ejecutables, sin scripts, sin rutas que salgan de la carpeta. El motor lo descubre,
lo valida contra ese contrato y publica un catálogo; lo que no cumple **se descarta con su motivo escrito** y
nunca impide arrancar. Bugs Bunny es el primer pack de fábrica y el burro de Shrek existe para demostrar que el
contrato sirve para personajes que el autor de la app no imaginó.

## Actores

| Actor | Qué hace aquí | Qué espera |
|---|---|---|
| **Jorge (autor de packs, en el futuro)** | Crea una carpeta con `manifest.json` + sprites y la deja caer en su carpeta de usuario | Que funcione sin recompilar y que un error suyo se le diga con un motivo, no con una pantalla en blanco |
| **El motor (Rust, módulos `packs` y `comandos`)** | Enumera las dos rutas, lee, valida, resuelve colisiones y publica válidos + descartados | Validación **pura**: entra JSON, sale veredicto con motivo |
| **Jorge (usuario)** | Ve el catálogo en la bandeja y en el ⋮ de una mascota, elige personaje | Que la lista sea corta, con nombre y miniatura, sin packs fantasma |
| **El pack** | Declara identidad, tamaño nativo, pivote, acciones y personalidad | Que se le respete tal cual y no se ejecute nada de él |

## Flujo principal

1. **Descubrir** (RF-001, D20): enumerar `packs\` **junto al ejecutable** (fábrica) y
   `%APPDATA%\CompanionPets\packs\` (usuario). Una subcarpeta = un pack candidato.
2. **Leer** cada `manifest.json` como JSON puro. Sin `manifest.json` → `PK-01`; si no parsea → `PK-04`.
3. **Validar** contra el contrato de §11.2: `format_version`, `id` con formato, campos obligatorios, tipos,
   rangos, exactamente una acción base, sprites existentes **dentro** de la carpeta, coherencia de frames y
   duraciones. Cualquier clave de ejecución o ruta absoluta → `PK-04`.
4. **Resolver colisiones** de `id` entre las dos rutas: gana la de **usuario** y se avisa de que el de fábrica
   quedó tapado (`PK-06` solo si el tapado no es el de fábrica).
5. **Publicar el catálogo**: lista de válidos (`id`, `nombre`, miniatura de su acción base, ruta de origen) y
   lista de descartados con su código `PK-0x` y su texto para Jorge. Un descarte **nunca** bloquea el arranque.
6. **Ofrecer el catálogo** (RF-003): en la bandeja ▸ «Añadir mascota» y en el selector de personaje del ⋮.
   Los packs descartados **no aparecen** en la lista.
7. **Instanciar**: elegir un pack crea una instancia con los valores por defecto (ficha 003). Si el pack pide
   un `tipo` de acción desconocido, el pack **sí** se instancia: se ignora esa acción y se avisa (RF-006).
8. **Reproducir** (RF-005): el motor reproduce cualquier acción declarada —frames, duración por frame,
   intervalo entre disparos, veces— sin conocer su nombre ni su tipo. Detalle en la ficha 002.
9. **Recargar**: añadir, quitar o editar un pack en disco y refrescar el catálogo (reabrir la app) lo refleja,
   sin recompilar y sin reiniciar el equipo.

## Contrato del pack (manifest.json)

Una carpeta con esta forma (§11.1 del SDD); el nombre de la carpeta es libre, el **`id` manda**:

```
packs/bugs-bunny/
├── manifest.json
└── sprites/
    ├── base.png
    ├── parpadeo.png
    └── zanahoria.png
```

**Reglas de la carpeta:** `sprite` son rutas **relativas a la carpeta del pack** y no pueden salir de ella; se
admiten `.json`, `.png` y, si el manifest declara `rive`, el `.riv` referenciado (los `.json` que no sean el
manifest se ignoran); nada de ejecutables, scripts, `.url` ni accesos directos. **El motor no ejecuta código de
un pack** (RF-004).

| Campo | Tipo | Obligatorio | Validación | Si falla |
|---|---|---|---|---|
| `format_version` | entero | **sí** | `1` (el soportado) | Falta o no es entero → rechazo `PK-02`; mayor que 1 → `PK-03` |
| `id` | string | **sí** | `^[a-z0-9][a-z0-9-]{1,40}$`, único entre válidos | Formato inválido o repetido → `PK-05` / `PK-06` |
| `nombre` | string | **sí** | 1–40 caracteres | Vacío → `PK-05` |
| `autor` | string | no | ≤ 60 caracteres | Se muestra tal cual o vacío |
| `descripcion` | string | no | ≤ 200 caracteres | Se ignora |
| `tamano_nativo_px` | `{alto, base}` | **sí** | enteros > 0, los dos | Falta o ≤ 0 → `PK-05`: sin tamaño nativo el cm miente |
| `pivote` | `{x, y}` | **sí** | decimales 0–1 | Fuera de rango → se recorta y se avisa; ausente → `{x: 0.5, y: 1.0}` |
| `acciones` | lista | **sí** | 1–20 entradas; exactamente **una** `es_base: true` | Ninguna base → la primera se toma como base y se avisa; más de una → `PK-09` |
| `acciones[].id` | string | **sí** | slug único dentro del pack | Repetido → `PK-05` |
| `acciones[].tipo` | string | no | libre (`loop`, `puntual` u otro) | Desconocido → se ignora la acción y se avisa (`PK-10`); el pack sigue |
| `acciones[].es_base` | booleano | **sí** | exactamente una `true` | Ver arriba (`PK-09`) |
| `acciones[].sprite` | string | **sí** | ruta relativa, `.png`, existente, dentro de la carpeta | No existe o sale de la carpeta → `PK-07` |
| `acciones[].frames` | entero | **sí** | ≥ 1 | ≤ 0 → `PK-08` |
| `acciones[].duracion_frame_ms` | entero | **sí** | ≥ 0; `0` solo si `frames: 1` | ≤ 0 con varios frames → `PK-08` |
| `acciones[].cada_min_s` / `cada_max_s` | decimal | solo si `tipo: "puntual"` | ≥ 0 y `cada_max_s ≥ cada_min_s` | Invertidos → `PK-09`; ausentes en una puntual → se trata como `loop` y se avisa |
| `acciones[].veces` | entero | no | ≥ 1, defecto `1` | ≤ 0 → se usa `1` y se avisa |
| `personalidad.pose_base` | string | **sí** | `id` de una acción del propio pack | No existe → se usa la marcada `es_base` |
| `personalidad.respiracion` | `{activa, amplitud_px, periodo_s}` | no | `amplitud_px` 0–4, `periodo_s` 2–10 | Fuera de rango → se recorta; ausente → `{activa:true, amplitud_px:2, periodo_s:4}` |
| `rive` | `{archivo, state_machine}` | no | `archivo` es ruta relativa a la carpeta del pack, sin `..`, debe existir y terminar en `.riv`; `state_machine` nombre de la máquina | Inválido o ausente el archivo → rechazo `PK-11` (por implementar); **sin `rive` el pack funciona igual que hoy** (solo sprites) |
| **claves de ejecución** (`script`, `exec`, `command`, `bat`, `ps1`) o rutas absolutas | — | — | prohibidas | **rechazo `PK-04`** (RF-004) |

## Validación, errores y rechazo con motivo

Once códigos, y **ninguno impide arrancar** (RNF-ROBUSTEZ). Texto exacto en §11.3 del SDD.

| Código | Qué pasó | Texto para Jorge |
|---|---|---|
| `PK-01` | La carpeta no tiene `manifest.json` | «pack descartado: <carpeta> — no tiene manifest.json» |
| `PK-02` | Falta `format_version` o no es entero | «pack descartado: <carpeta> — manifest sin format_version» |
| `PK-03` | `format_version` mayor que el soportado | «pack descartado: <carpeta> — hecho para una versión más nueva de la app» |
| `PK-04` | JSON inválido, o claves de ejecución / rutas absolutas | «pack descartado: <carpeta> — manifest ilegible o no permitido» |
| `PK-05` | Falta un campo obligatorio o un `id` no es válido | «pack descartado: <carpeta> — le falta <campo>» |
| `PK-06` | `id` repetido y no es el de usuario | «pack descartado: <carpeta> — el personaje <id> ya existe en <otra ruta>» |
| `PK-07` | Un `sprite` no existe o apunta fuera de la carpeta | «pack descartado: <carpeta> — falta el sprite <ruta>» |
| `PK-08` | `frames` / `duracion_frame_ms` incompatibles | «pack descartado: <carpeta> — la acción <id> no tiene frames válidos» |
| `PK-09` | Base, `personalidad` o rangos incoherentes | «pack descartado» o «aviso», según el caso, con el campo |
| `PK-10` | Acción de tipo desconocido | «personaje <nombre>: acción <id> ignorada (tipo <tipo> desconocido)» — **el pack sigue** |
| `PK-11` | El campo `rive` es inválido o el `.riv` no existe | «pack descartado: <carpeta> — el modelo Rive <ruta> no existe o no es válido» — **por implementar, no implementado** |

`PK-01`…`PK-09` y `PK-11` descartan el **pack**; `PK-10` descarta solo la **acción**. La validación es una función
**pura** (entra JSON, sale veredicto con motivo): por eso se puede probar sin abrir ventanas ni pantalla.

**El campo `rive` (opcional, por implementar, no implementado).** Un pack puede declarar
`"rive": { "archivo": "bugs.riv", "state_machine": "principal" }` para añadir un modelo Rive (ficha 006). Hoy el
motor lo ignora: sin `rive` el pack funciona igual que siempre; con `rive`, si `archivo` no es una ruta relativa
sin `..`, no existe o no termina en `.riv`, se rechaza con `PK-11` en la vuelta en que se implemente.

## Casos borde y errores

| Caso | Qué tiene que pasar |
|---|---|
| Mismo `id` en fábrica y en usuario | Gana el de usuario; el catálogo muestra **una** entrada de ese personaje y se avisa de que el de fábrica quedó tapado |
| `manifest.json` roto (JSON inválido) | `PK-04`; la app arranca, el resto de packs cargan, el panel global lo dice |
| Manifest con `"script": "run.bat"` | `PK-04`: el motor no ejecuta código, se rechaza aunque el resto sea perfecto (RF-004) |
| `sprite: "..\\..\\otro\\base.png"` | `PK-07`: la ruta sale de la carpeta del pack |
| Dos acciones con `es_base: true` | `PK-09`: pack rechazado |
| Ninguna acción base | La primera se toma como base y se avisa; el pack **sí** se carga |
| Acción `tipo: "speak"` (desconocida hoy) | `PK-10`: el pack se carga, esa acción se ignora y el resto se anima (RF-006, §12 del SDD) |
| Sprite con frames pero sin alto igual al resto | `tools\medir.ps1 -Que sprites` lo detecta; si el pack pasa la validación, la animación «salta» (R-09). Se rechaza en revisión del pack, no en el motor |
| Carpeta de pack vacía o con solo `.txt` | `PK-01`: no hay manifest |
| Pack borrado mientras la app corre | La instancia sigue con los sprites ya cargados; al reabrir, el `personaje` no existe → fila a `instancias_huerfanas` (ficha 003) |
| Un `.json` extra dentro de la carpeta que no es el manifest | Se ignora: no se valida ni se lista |
| El burro pide `cola` como `loop` continua | Se reproduce: `loop` que no es base se queda en marcha mientras la instancia está en la base (ficha 002) |

## Criterios de aceptación verificables

| ID | Criterio | Cómo se comprueba | Verde si |
|---|---|---|---|
| **CA-005-1** | El pack de fábrica existe y cumple el contrato | `powershell -File .\tools\medir.ps1 -Que validar-packs` | Imprime `bugs-bunny` como **válido** y cero descartados en `packs\` |
| **CA-005-2** | Un pack válido de usuario se descubre y se lista | Copiar una carpeta de pack válida a `%APPDATA%\CompanionPets\packs\`, reabrir y `powershell -File .\tools\medir.ps1 -Que packs` | El `id` copiado aparece en el catálogo con su `nombre` y su miniatura |
| **CA-005-3** | Prioridad del pack de usuario | Copiar a `%APPDATA%\CompanionPets\packs\bugs-bunny\` un manifest con el mismo `id`, reabrir y `powershell -File .\tools\medir.ps1 -Que packs -Id bugs-bunny` | Imprime **una** entrada de `bugs-bunny` y su `ruta` es la de usuario |
| **CA-005-4** | Un pack roto no tumba la app | Copiar una carpeta con `manifest.json` inválido a `%APPDATA%\…\packs\`, reabrir y `Get-Process -Name CompanionPets` | El proceso responde, el catálogo no lo muestra y el panel global muestra el código `PK-0x` con el motivo |
| **CA-005-5** | Rechazo con el motivo exacto por cada código | Copiar cinco packs de prueba (uno por `PK-01`, `PK-02`, `PK-04`, `PK-05`, `PK-07`) y `powershell -File .\tools\medir.ps1 -Que descartes` | Una línea por pack, con su `<carpeta>` y el texto de §11.3; ninguna sin motivo |
| **CA-005-6** | Un pack no puede ejecutar código | Copiar un manifest con `"script": "run.bat"` y `"sprite": "..\\base.png"` y `powershell -File .\tools\medir.ps1 -Que descartes` | Ambas carpetas descartadas con `PK-04` y `PK-07`; ningún proceso hijo se lanza |
| **CA-005-7** | Acciones genéricas sin tocar el motor | `powershell -File .\tools\medir.ps1 -Que eventos -Instancia <id burro> -Segundos 180` | Eventos de `orejas`, `rebuzno` y `cola` (nombres del pack), dentro de sus rangos; cero cambios de código (`git status` sin cambios en `src-tauri`) |
| **CA-005-8** | Acción desconocida se ignora y se avisa | Copiar el pack de prueba con `tipo: "speak"`, reabrir y `powershell -File .\tools\medir.ps1 -Que descartes -Acciones` | El pack figura como válido y aparece «acción <id> ignorada» con el `tipo` |
| **CA-005-9** | El catálogo no muestra descartados | `powershell -File .\tools\medir.ps1 -Que catalogo` | Los `id` descartados **no** aparecen en la lista de la bandeja ni en el selector del ⋮ |
| **CA-005-10** | El contrato es genérico (prueba del burro) | Con el pack de Bugs sin tocar: copiar el burro, instanciarlo, cambiarle el tamaño en cm y quitarlo, luego `git status --short src-tauri src` | Ninguna modificación de código; el burro se lista, se anima, se redimensiona y se quita como cualquier mascota |
| **CA-005-11** | La validación es pura y testeable sin abrir la app | `npm run test -- packs` (o el runner que se fije al implementar) | La batería del módulo `packs` imprime casos y **pasa**; no abre ventanas |
| **CA-005-12** | El campo `rive` se valida y el `.riv` inválido descarta el pack | `powershell -File .\tools\medir.ps1 -Que descartes` con un pack que declara `rive.archivo` inexistente o fuera de la carpeta | **Por implementar, no implementado**: debe imprimir `PK-11` y no listar el pack; hoy el campo `rive` se ignora y el pack se lista igual |

## Plan de pruebas

| Prueba | Qué cubre | Tipo | Cómo |
|---|---|---|---|
| **PT-06** | Acciones propias de otro pack sin tocar código | comando + manual | Copiar el pack del burro a `packs\`, reabrir → se lista; `tools\medir.ps1 -Que eventos -Segundos 180` y observación de `orejas`, `rebuzno`, `cola` (CA-005-7, CA-005-10) |
| **PT-07** | Pack roto no tumba la app | comando | Carpeta con manifest inválido → `Get-Process -Name CompanionPets` responde y el panel global muestra `PK-0x` (CA-005-4, CA-005-5, CA-005-6) |
| **PT-32** | Prioridad usuario sobre fábrica | comando | Duplicar `bugs-bunny` en la carpeta de usuario y `tools\medir.ps1 -Que packs -Id bugs-bunny` (CA-005-3) |
| **PT-33** | Los once códigos `PK-*` con su texto | comando | Batería de packs de prueba, uno por código; `tools\medir.ps1 -Que descartes` imprime una línea por caso (CA-005-5, CA-005-12 para `PK-11`) |
| **PT-34** | Catálogo sin descartados y con miniatura | comando + manual | `tools\medir.ps1 -Que catalogo` y abrir «Añadir mascota» en la bandeja (CA-005-9) |
| **PT-25** | Sprite sheets coherentes entre poses (R-09) | comando | `tools\medir.ps1 -Que sprites -Pack packs\bugs-bunny` (ficha 002, CA-002-10): un pack que no lo cumpla se corrige antes de entrar al catálogo |

**Regla de cierre de esta ficha:** cada `PK-*` se prueba con un pack de prueba real y se anota la salida del
comando. Lo que exija mirar la bandeja va como **manual**. Ningún CA «verde» sin haberlo corrido en pc.

---
Depende de: [002](002-animacion-y-sprites.md) (reproducir acciones), [003](003-configuracion-y-persistencia.md)
(instanciar y persistir el `personaje`), [004](004-empaquetado-y-arranque.md) (`packs\` junto al `.exe`).
