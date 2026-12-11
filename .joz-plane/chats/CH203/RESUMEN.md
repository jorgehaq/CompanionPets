# Resumen: Mascota Bugs Bunny para Windows 11 (SDD en JOZ-PLANE)

## Objetivo
Documentar (sin escribir código) el SDD de una mascota de escritorio para Windows 11: un Bugs Bunny de cuerpo entero, con brazos cruzados, arrastrable, siempre encima, que parpadea y come zanahoria, con panel de configuración ⋮. Jorge ajusta el SDD y lo aprueba antes de que exista implementación.

## Estado Actual
- El SDD está escrito, trazado y cerrado por el paso 013: **Resumen de la cadena** al principio, índice con §1–§19, 0 marcas «por completar» y **5 fichas** enlazadas en el índice (§0.2, la tabla final y §19). Cierre de la cadena en §19.
- El alcance ya no es «una mascota»: es un **motor** con catálogo de personajes por packs declarativos y N instancias. La unidad es la **instancia**; un personaje es un **pack** (`manifest.json` + PNG), no código.
- No hay una línea de código de la app: la cadena acaba en el SDD y espera aprobación de Jorge (§18) y las incógnitas de §17.
- **D17 cerrada entera** por Jorge (2026-12-10): parpadeo cada 3–7 s con el párpado cerrado 120 ms; zanahoria cada 20–60 s masticada 1–2 s. Dejan de ser propuestas y pasan a requisito firme.
- Añadida a `contexto/` la guía `003-como-leer-el-sdd.md` (orden de lectura) y un `glosario.md` con «sprite», «sprite sheet» (imagen de una pose con alfa que la app cambia por tiempos; el sheet trae todas las poses en fila y se recorta). Se descartó SVG/CSS: queda un icono, no la caricatura.
- Orden de lectura fijado: `001-decisiones-del-proyecto.md` → `002-requerimiento-desglosado.md` → `sdd/001-sdd-…md` → `sdd/features/001…004`. Dentro del SDD: §0 índice → §1 resumen → §3 alcance → §5 RF → §6 RNF → §9 arquitectura → §14 por confirmar → §15 qué apruebas; §7, §8, §10–§13 son de consulta.
- Explicado el resultado del stack: Tauri produce `.exe` portable y instalador `.msi`/NSIS; instalación por usuario sin administrador; SmartScreen avisa la primera vez por no ir firmado; al desinstalar se conserva `config.json` en `%APPDATA%`; no es servicio, ni abre puertos, ni usa red.
- Sospechas (sin confirmar): ninguna.

## Decisiones Tomadas
- 2026-12-10 · Stack: Tauri (frontend web + cascarón Rust). Descartados Electron (~150 MB y RAM alta para algo abierto todo el día), .NET WPF/WinUI (animar sprites cuesta más código) y Python/PySide6 (empaquetado y transparencia problemáticos en Windows).
- 2026-12-10 · Dibujo del conejo: sprites PNG con fondo transparente animados por tiempos aleatorios, no SVG/CSS.
- 2026-12-10 · Orden de trabajo: primero el SDD, Jorge lo ajusta y aprueba, y solo después se implementa.
- 2026-12-10 · Dónde corre cada cosa: el SDD se documenta en la carpeta del chat en hp; la implementación y las pruebas se ejecutan en el nodo pc (Windows 11).
- 2026-12-10 · Higiene de código: separación por responsabilidades (ventana / estado / animación / configuración) y archivos bajo ~400 líneas.
- 2026-12-10 · RNF obligatorios: tema oscuro con contraste WCAG AA (4,5:1 / 3:1), estructura por responsabilidades y RAM baja (≤ 100 MB en reposo, prueba PT-15).
- 2026-12-10 · El SDD debe ser corto: **5 fichas** (ventana y arrastre · animación y sprites · configuración y persistencia · empaquetado · catálogo de packs). La quinta entró al ampliar el alcance al motor: el contrato del pack es una frontera propia, no un ajuste de la configuración.
- 2026-12-10 · Orden de implementación cuando se apruebe: 005 (contrato del pack) → 001 (ventana) → 002 (acciones) → 003 (configuración) → 004 (empaquetado y medición de RAM, que fija Q-02).
- 2026-12-10 · Un criterio de aceptación sin comando que lo mida no se da por aprobado: queda «manual» o «sin verificar», nunca en verde.
- 2026-12-10 · D17 cerrada con cifras firmes: parpadeo 3–7 s / párpado cerrado 120 ms; zanahoria 20–60 s / masticación 1–2 s.

## Pendientes
- [ ] Confirmar el nombre de carpeta propuesto para `%APPDATA%`: `BugsBunnyPet` (mismo nombre que `.exe` e instalador, sin espacios; `config.json` y respaldos `config.json.bak-<timestamp>`). Es la D6.
- [ ] Verificar que las cifras firmes de D17 quedaron aplicadas en `001-decisiones-del-proyecto.md`, `002-requerimiento-desglosado.md`, §14 del SDD y la ficha 002.
- [ ] Si se aprueba `BugsBunnyPet`, aplicarlo a `001-decisiones`, `002-desglose`, §7 del SDD y ficha 003.
- [ ] Cerrar las decisiones que siguen abiertas en §14: D6 · D8 rango de tamaño · D12 arranque con Windows · D15 carpeta y comandos en pc · D16 versiones Node/Rust/WebView2 · D18 campos desconocidos del JSON · D19 umbral de RAM · D20 bandeja del sistema · D21 atajo de emergencia · D22 umbrales clic vs. arrastre.
- [ ] Decidir si se escriben los comandos de los 4 criterios manuales (pose base >90 %, «sin pixelado», opacidad del panel, contraste del tema) en `tools\medir.ps1`.
- [ ] Dar el visto bueno para implementar, empezando por la ficha 001 (ventana y transparencia, riesgo R-01) validada en pc el primer día.
- [ ] Resolver D20 y D12 antes de implementar: son las dos que cambian arquitectura.

## Próximo Paso
Que Jorge confirme o cambie el nombre de carpeta `BugsBunnyPet` (D6) y cierre D20 y D12; con eso el SDD queda listo para su aprobación y el paso a implementación.

## Bloqueos
Ninguno.
