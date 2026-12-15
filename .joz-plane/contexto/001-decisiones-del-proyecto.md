# Decisiones del proyecto

- **Qué es:** **motor de mascotas de escritorio** para Windows 11. Un catálogo de personajes por **packs declarativos** (carpeta con `manifest.json` + sprites; añadir personaje = añadir carpeta, sin recompilar), **N mascotas a la vez** (cada una una *instancia* con su personaje, posición, tamaño en cm, ritmo y opacidad), un panel ⋮ **por mascota** y un panel global mínimo en la bandeja. Bugs Bunny es el primer pack; el burro de Shrek es la prueba de que el contrato es genérico. Nombre de la app: **CompanionPets** (decidido el 2026-12-14 por Jorge, D29/Q-01).
- **Stack:** Tauri (frontend web + cáscaron Rust). Descartados Electron (~150 MB y RAM alta para algo abierto todo el día), WPF/WinUI (animar sprites cuesta más) y Python/PySide6 (empaquetado y transparencia problemáticos en Windows).
- **Dibujo:** sprites PNG con fondo transparente, animados por tiempos aleatorios; es lo que da la cara de caricatura.
- **Orden de trabajo (10-dic-2026):** primero el SDD con `documentar-requerimiento-sdd`, Jorge lo ajusta y aprueba, y solo después se implementa. Nada de código antes de su visto bueno.
- **Dónde corre cada cosa:** el SDD se documenta en la carpeta del chat en hp; la implementación y las pruebas se ejecutan en el nodo pc (Windows 11).
- **Higiene de código:** separación por responsabilidades (ventana, instancias, catálogo, animación, configuración, arranque) y archivos bajo ~400 líneas (PT-38), para que el proyecto no se vuelva espagueti.

- **D17 · Parpadeo y masticación — CERRADA (2026-12-10) por Jorge:** parpadeo cada 3-7 s con el párpado cerrado 120 ms, y zanahoria cada 20-60 s con masticación de 1-2 s. Ambas cifras son requisito firme, no propuesta.

- **D29 · Nombre definitivo de la app (antes D6) — CERRADA (2026-12-14) por Jorge: CompanionPets.** Con él van `%APPDATA%\CompanionPets\`, `CompanionPets.exe` y la clave del registro de arranque. Cierra Q-01.
