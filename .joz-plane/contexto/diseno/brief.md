# Brief visual — CompanionPets

Una mascota de escritorio, no un dashboard: la pantalla es el personaje sobre el escritorio real de Windows.
Todo lo demás (el ⋮ de una mascota, la bandeja) es interfaz mínima y oscura. Nada de filtros ni interruptor de tema.

## Paleta (tokens en `src/tema.css`)

| Token | Valor | Uso | Contraste sobre `--fondo` |
|---|---|---|---|
| `--fondo` | `#121212` | Fondo de los paneles | — |
| `--texto` | `#E8E8E8` | Texto normal | 15,3:1 (≥ 4,5 ✔) |
| `--texto-tenue` | `#A8A8A8` | Etiquetas secundarias | 7,9:1 ✔ |
| `--acento` | `#F5C542` | Valor activo, foco | 11,5:1 ✔ |
| `--error` | `#FF6B6B` | Mensajes de error y packs descartados | 6,8:1 ✔ |
| `--borde` | `#3A3A3A` | Separadores decorativos | 1,65:1 (decorativo, sin información) |
| `--borde-control` | `#6E6E6E` | Contorno de controles, anillo de foco | 3,7:1 (≥ 3 en UI ✔) |

Reglas: todo estado lleva texto o símbolo además del color (nunca rojo solo); el foco de teclado se dibuja con
`outline: 2px solid var(--acento); outline-offset: 2px`; `color-scheme: dark` en `:root`.

## Escala tipográfica (propia de esta app, no la de JOZ-PLANE)

Dos familias y nada más: `--sans` para texto (Segoe UI / system-ui) y `--mono` para cifras y rutas.
Cuatro tamaños, el cuerpo de 13 px y el título de sección de 15 px; la jerarquía se hace con peso y espacio.

    --fs-xs    11px   etiquetas, metadatos
    --fs-sm    12px   cuerpo denso de panel
    --fs-base  13px   cuerpo normal
    --fs-lg    15px   título (nombre de la mascota, cabecera del panel)

## Superficie de la ventana de instancia

- El fondo del documento es **transparente**; solo el sprite pinta píxeles (PNG con alfa).
- El rect de la ventana es el del dibujo escalado; el ⋮ vive en la esquina superior derecha del personaje.
- El panel ⋮ mide **280 px** de ancho, fondo `--fondo`, borde superior `--borde`, radios 8 px; **Ubicación del panel**: al lado derecho si hay hueco; si no al izquierdo; centrado en altura con el dibujo; nunca en esquina ni encima un lado y debajo otro; acotado al área de trabajo del monitor.
- Densidad: 12 px de padding en el panel, 8 px entre controles, 4 px dentro de cada fila. Sin scroll a 100 %.

## Estados (obligatorios en todo componente)

- **Cargando**: un indicador discreto (`.cargando`, tres puntos animados con CSS), nunca la palabra «Cargando…».
- **Vacío**: una frase que dice qué falta («Sin mascotas: añade una desde la bandeja»).
- **Error**: en español, dice qué pasó y qué hacer, en `--error` y con el símbolo `!` delante.
- **Foco**: visible con teclado en todo control interactivo y en el botón ⋮.
- **Deshabilitado**: atenuado con `title` que explica el motivo.

## Briografía de la primera pantalla (lote 1)

En modo demo (navegador) la pantalla muestra el sprite base de Bugs Bunny sobre una franja de escritorio
simbólica (cuadrícula tenue `#1E1E1E`/`#242424`), con el ⋮ visible y el botón … en la esquina. El panel ⋮
se muestra cerrado por defecto; el botón ⋮ lo abre y cierra (Esc también). El panel del lote 1 enseña el
nombre, el personaje y el tamaño de la instancia en modo solo lectura; los 7 controles editables y la
persistencia llegan en los lotes 2–3.
