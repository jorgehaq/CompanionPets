# Resumen: Motor de mascotas de escritorio para Windows 11 (SDD en JOZ-PLANE)

## Objetivo
Documentar (sin escribir código) el SDD de una app de escritorio para Windows 11: un **motor de mascotas** con catálogo de personajes por packs declarativos (`manifest.json` + sprites), N instancias en pantalla, configuración y tamaño independientes por mascota (pequeño 5 cm · mediano 10 cm · grande hasta 20 cm) desde un panel ⋮, y extensible a funciones futuras (p. ej. mensajes hablados por IA). Bugs Bunny es la primera mascota; la app no puede llevar nombre de personaje. Jorge ajusta el SDD y lo aprueba antes de que exista implementación.

## Estado Actual
- SDD ampliado al motor de mascotas: **SDD principal 008** (§0–§19, ~107 KB), **5 fichas** (ventana y arrastre · animación y sprites · configuración y persistencia · empaquetado · **catálogo de packs**, nueva) y **catálogo por `manifest.json`**. Verificación limpia: 0 marcas «por completar», 0 enlaces ni anclas rotas, las 5 fichas resueltas en disco.
- Se conservó tal cual lo ya aprobado: ventana transparente, arrastre, tema oscuro, empaquetado y **D17** (parpadeo 3–7 s con párpado cerrado 120 ms; zanahoria cada 20–60 s masticada 1–2 s), ya como requisito firme en decisiones, desglose, §14 del SDD y ficha 002.
- La unidad es la **instancia de un personaje**; un personaje es un **pack** (`characters/<id>/manifest.json` + `sprites/`, ruta por slug), no código: añadir personaje = añadir carpeta, sin recompilar. Las acciones típicas (parpadeo, zanahoria, mirar-reloj) y el **pivote** son entradas del manifest.
- Explicado a Jorge: **`config.json`** (`%APPDATA%\CompanionPets\config.json`) es un archivo único con un **array `instancias`** — un elemento por mascota (id, personaje, posición, tamaño, ritmo, opacidad, siempreEncima) y los ajustes globales al lado. Un solo proceso `CompanionPets.exe`; una instancia se quita del array, no abre ni cierra procesos. Guardar = reescribir el array completo.
- Explicado el **slug**: nombre corto y único del personaje (minúsculas, números y guiones; `bugs-bunny`), es la carpeta del pack y el valor de `personaje` en `config.json`; el nombre visible bonito va aparte en `manifest.json`. Dos rutas de packs en **D20**: junto al `.exe` (de fábrica) y `%APPDATA%\CompanionPets\packs\` (los del usuario; si coincide, gana el del usuario).
- Explicado **click-through** (el clic atraviesa la ventana donde no hay dibujo; es el riesgo **R-01**) y **TTS** (texto-a-voz: aparece solo como lo que NO entra; la idea de «hablar por IA» queda como punto de extensión sin implementar).
- **§17 «Por confirmar y decisiones previas a implementar»** tiene **10 incógnitas (Q-01…Q-10)**, con quién decide y cuándo; **Q-08 ya cerrada**. Tras ella va **§18 «Qué revisa y aprueba Jorge»** (seis puntos con su firma).
- **Nombre**: Jorge descartó `BugsBunnyPet` porque la app debe servir para cualquier personaje. En la documentación está escrito el provisional **`CompanionPets`**; no está confirmado.
- No hay una línea de código de la app: la cadena acaba en el SDD y **espera §18 y el cierre de §17**. Mandan antes de implementar: **Q-01** (renombrar luego obliga a migrar carpeta y arranque), **Q-09** (20 cm en monitor de 1080 px ≈ 70 % del alto) y **Q-10** (dos campos que el JSON acepta y el panel no ofrece).
- `contexto/` tiene la guía `003-como-leer-el-sdd.md` (orden de lectura) y un `glosario.md` con «sprite», «sprite sheet», **«pivote»** (ancla del sprite, fracción x/y de 0 a 1, `{0.5,1}` = centro de los pies) y **«slug»**.
- Consolidados de CH203 actualizados: **002 «Leer un SDD de JOZ-PLANE»** al día con el SDD 008 («Resumen de la cadena» antes del índice, § nuevas, 5 fichas) y nuevo **003 «El stack Tauri (Node y Rust)»**.
- Explicado el stack: Tauri = cascarón **Rust** (ventana, always-on-top, arrastre, disco, bandeja, arranque) + interfaz web en WebView2; **Node solo construye** (npm/Vite) y no va en el `.exe`; WebView2 viene con Windows 11. Explicado también TypeScript: tipa el DOM y el contrato de `manifest.json`/`config.json`; el TS se compila y corre en el WebView, no en Node; no valida datos en ejecución (eso es la validación del catálogo, ficha 005).
- Sospechas (sin confirmar): ninguna.

## Decisiones Tomadas
- 2026-12-10 · Stack: Tauri (frontend web + cascarón Rust). Descartados Electron (~150 MB y RAM alta), .NET WPF/WinUI (animar sprites cuesta más código) y Python/PySide6 (empaquetado y transparencia problemáticos en Windows).
- 2026-12-10 · Dibujo del conejo: sprites PNG con fondo transparente animados por tiempos aleatorios, no SVG/CSS (queda icono, no caricatura).
- 2026-12-10 · Orden de trabajo: primero el SDD, Jorge lo ajusta y aprueba, y solo después se implementa. El SDD se documenta en hp; implementación y pruebas en el nodo pc (Windows 11).
- 2026-12-10 · Higiene de código: separación por responsabilidades (ventana / estado / animación / configuración) y archivos bajo ~400 líneas.
- 2026-12-10 · RNF obligatorios: tema oscuro con contraste WCAG AA (4,5:1 / 3:1), estructura por responsabilidades y RAM baja (objetivo de reposo a redefinir por número de mascotas, no la cifra de una sola).
- 2026-12-10 · 5 fichas; «catálogo de personajes» es frontera propia (el contrato del pack), no un ajuste de la configuración.
- 2026-12-10 · Orden de implementación cuando se apruebe: 005 (contrato del pack) → 001 (ventana) → 002 (acciones) → 003 (configuración) → 004 (empaquetado y medición de RAM, que fija Q-02).
- 2026-12-10 · Un criterio de aceptación sin comando que lo mida no se da por aprobado: queda «manual» o «sin verificar», nunca en verde.
- 2026-12-10 · D17 cerrada con cifras firmes: parpadeo 3–7 s / párpado cerrado 120 ms; zanahoria 20–60 s / masticación 1–2 s.
- 2026-12-10 · Alcance = motor: N instancias, configuración y panel ⋮ **por mascota** (personaje, tamaño, ritmo, opacidad, quitar) más un ajuste global mínimo. Personalidad de Bugs Bunny = la aprobada (brazos cruzados, parpadeo, zanahoria, respiración). Extensión futura de «hablar por IA» se documenta como punto de extensión sin implementarla.
- 2026-12-10 · Tamaño por mascota: al usuario en cm (5 / 10 / hasta 20) y guardado como proporción de la altura de pantalla con equivalencia en cm (el DPI y el EDID del monitor no son fiables).
- 2026-12-10 · Nombre de la app fuera de «BugsBunnyPet»; provisional `CompanionPets` en toda la documentación (pendiente de confirmar).
- 2026-12-14 · El consolidado de lectura de SDD se actualiza cuando cambia la numeración del SDD principal.

## Pendientes
- [ ] Confirmar o cambiar el nombre de la app (**Q-01**): hoy `CompanionPets` / `%APPDATA%\CompanionPets\` / `CompanionPets.exe`.
- [ ] Cerrar las incógnitas abiertas de §17 (Q-01…Q-10, sin Q-08 que ya está cerrada), en especial **Q-09** (20 cm en 1080 px) y **Q-10** (dos campos del JSON sin control en el panel). Se ofreció a Jorge sacarlas con la opción recomendada en cada una.
- [ ] Dar el visto bueno en §18 y pasar a implementación (005 → 001 → 002 → 003 → 004).
- [ ] Revisar/confirmar en el SDD 008 el camino elegido para varias mascotas (una ventana por mascota vs. una ventana a pantalla completa con click-through).
- [ ] Decidir si se añade al consolidado 003 la sección «TypeScript, HTML y CSS» que se ofreció a Jorge.
- [ ] Decidir si se escriben los comandos de los 4 criterios manuales (pose base >90 %, «sin pixelado», opacidad del panel, contraste del tema) en `tools\medir.ps1`.

## Próximo Paso
Que Jorge cierre Q-01, Q-09 y Q-10 — o pida las abiertas de §17 con la opción recomendada en cada una — y dé el visto bueno de §18; con eso el SDD queda listo y se pasa a implementación por la ficha 005.

## Bloqueos
Ninguno.
