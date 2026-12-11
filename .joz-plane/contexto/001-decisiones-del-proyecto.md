# Decisiones del proyecto

- **Qué es:** mascota de escritorio para Windows 11 con un Bugs Bunny arrastrable, siempre encima, que parpadea y come zanahoria, con panel ⋮ de configuración.
- **Stack:** Tauri (frontend web + cáscaron Rust). Descartados Electron (~150 MB y RAM alta para algo abierto todo el día), WPF/WinUI (animar sprites cuesta más) y Python/PySide6 (empaquetado y transparencia problemáticos en Windows).
- **Dibujo:** sprites PNG con fondo transparente, animados por tiempos aleatorios; es lo que da la cara de caricatura.
- **Orden de trabajo (10-dic-2026):** primero el SDD con `documentar-requerimiento-sdd`, Jorge lo ajusta y aprueba, y solo después se implementa. Nada de código antes de su visto bueno.
- **Dónde corre cada cosa:** el SDD se documenta en la carpeta del chat en hp; la implementación y las pruebas se ejecutan en el nodo pc (Windows 11).
- **Higiene de código:** separación por responsabilidades (ventana, estado, animación, configuración) y archivos bajo ~400 líneas, para que el proyecto no se vuelva espagueti.

- **D17 · Parpadeo y masticación — CERRADA (2026-12-10) por Jorge:** parpadeo cada 3-7 s con el párpado cerrado 120 ms, y zanahoria cada 20-60 s con masticación de 1-2 s. Ambas cifras son requisito firme, no propuesta.
