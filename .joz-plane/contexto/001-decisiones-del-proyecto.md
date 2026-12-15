# Decisiones del proyecto

- **Qué es:** **motor de mascotas de escritorio** para Windows 11. Un catálogo de personajes por **packs declarativos** (carpeta con `manifest.json` + sprites; añadir personaje = añadir carpeta, sin recompilar), **N mascotas a la vez** (cada una una *instancia* con su personaje, posición, tamaño en cm, ritmo y opacidad), un panel ⋮ **por mascota** y un panel global mínimo en la bandeja. Bugs Bunny es el primer pack; el burro de Shrek es la prueba de que el contrato es genérico. Nombre de la app: **CompanionPets** (decidido el 2026-12-14 por Jorge, D29/Q-01).
- **Stack:** Tauri (frontend web + cáscaron Rust). Descartados Electron (~150 MB y RAM alta para algo abierto todo el día), WPF/WinUI (animar sprites cuesta más) y Python/PySide6 (empaquetado y transparencia problemáticos en Windows).
- **Dibujo:** sprites PNG con fondo transparente, animados por tiempos aleatorios; es lo que da la cara de caricatura.
- **Orden de trabajo (10-dic-2026):** primero el SDD con `documentar-requerimiento-sdd`, Jorge lo ajusta y aprueba, y solo después se implementa. Nada de código antes de su visto bueno.
- **Dónde corre cada cosa:** el SDD se documenta en la carpeta del chat en hp; la implementación y las pruebas se ejecutan en el nodo pc (Windows 11).
- **Higiene de código:** separación por responsabilidades (ventana, instancias, catálogo, animación, configuración, arranque) y archivos bajo ~400 líneas (PT-38), para que el proyecto no se vuelva espagueti.

- **D17 · Parpadeo y masticación — CERRADA (2026-12-10) por Jorge:** parpadeo cada 3-7 s con el párpado cerrado 120 ms, y zanahoria cada 20-60 s con masticación de 1-2 s. Ambas cifras son requisito firme, no propuesta.

- **D29 · Nombre definitivo de la app (antes D6) — CERRADA (2026-12-14) por Jorge: CompanionPets.** Con él van `%APPDATA%\CompanionPets\`, `CompanionPets.exe` y la clave del registro de arranque. Cierra Q-01.

- **Q-02 · Umbrales de RAM — CERRADA (2026-12-14) por Jorge:** base ≤ 60 MB con cero mascotas; ≤ 40 MB por mascota; 10 mascotas en reposo ≤ 460 MB. Es el techo de diseño y queda firme tras la medición PT-11 en pc (que corrige la cifra si hace falta); se mantiene el criterio de no crecer más del 10 % en 8 h.
- **Q-03 · Arranque con Windows — CERRADA (2026-12-14) por Jorge:** clave `Run` de HKCU (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`). Sin permisos de administrador y reversible: al apagarlo se borra la entrada.
- **Q-04 · Versiones mínimas — CERRADA (2026-12-14) por Jorge:** Node 22 LTS · Rust estable con toolchain `msvc` · Visual Studio Build Tools 2022 (C++) · WebView2 el que trae Windows 11. Se fija «última LTS/estable» al instalar en pc.
- **Q-05 · Campos desconocidos del `config.json` — CERRADA (2026-12-14) por Jorge: CONSERVAR** (una versión futura que añada un campo no pierde datos). Lo comprueba PT-29.
- **Q-06 · Ruta del proyecto en pc — CERRADA (2026-12-14) por Jorge:** `C:\Users\jorge\Documents\PJ\companion-pets`.
- **Q-07 · Clic vs. arrastre y hit-test — CERRADA (2026-12-14) por Jorge:** ≤ 4 px y ≤ 250 ms = clic; tolerancia +4 px sobre la silueta. Valores de partida, se ajustan midiendo con PT-23 en pc.
- **Q-09 · Los 20 cm en pantallas pequeñas — CERRADA (2026-12-14) por Jorge:** tope proporcional al 70 % del alto útil de la pantalla (en 1080 px da los 20 cm; en 768 px baja a ~14 cm).
- **Q-10 · Nombre por mascota y acción «centrar» — CERRADA (2026-12-14) por Jorge:** SÍ al campo `nombre` por mascota (visible y editable en el panel ⋮); NO a la acción «centrar» (se descarta).
