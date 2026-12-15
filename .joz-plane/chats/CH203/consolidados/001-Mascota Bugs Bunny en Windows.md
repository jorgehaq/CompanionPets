# Mascota Bugs Bunny en Windows

Una app de escritorio en Windows 11: un Bugs Bunny de cuerpo entero, parado con los brazos cruzados, arrastrable por la pantalla, que parpadea y come zanahoria de vez en cuando, con un menú de configuración en tres puntos.

## Qué hace

- Se queda quieto con los brazos cruzados y cara de aburrimiento; respira y se balancea unos píxeles.
- Parpadea cada 3–7 s (unos 120 ms).
- Cada 20–60 s se lleva una zanahoria a la boca y mastica 1–2 s.
- Se arrastra con clic izquierdo y se suelta en cualquier parte; recuerda dónde quedó.
- Vive siempre encima del resto de ventanas, sin bordes ni barra de título.

## Stack decidido

- **Tauri** (decidido, ya no está por confirmar): frontend HTML/CSS/TypeScript, cascarón Rust. Ventana transparente y always-on-top casi de fábrica, ejecutable de 5–10 MB. Rust es el cascarón nativo (ventana, arrastre, disco, bandeja y arranque) y WebView2 —el motor que ya trae Windows 11— pinta la interfaz. Node solo construye: no se distribuye.
- **Descartadas:** Electron (~150 MB y RAM alta para algo abierto todo el día), .NET WPF/WinUI 3 (animar sprites cuesta más código) y Python + PySide6 (empaquetar engorda y la transparencia da guerra).

## Cómo se dibuja el conejo

- **Sprites PNG generados con IA** (fondo transparente): poses de idle, parpadeo, brazos cruzados, morder zanahoria, mirada de aburrimiento. Se anima cambiando de imagen por tiempos aleatorios. Es lo que da la caricatura.
- **SVG/CSS dibujado**: silueta plana, muy ligera, pero es un icono que respira, no Bugs Bunny.
- **Sprite sheet + CSS steps**: todas las poses en una fila y se reproduce por frames; la forma más limpia del parpadeo y la zanahoria.

## Personalidad

Lo que lo hace Bugs Bunny es el ritmo: pausas largas, cara de espera, impaciencia contenida. Sin eso es un monigote que se mueve.

## Configuración (tres puntos)

Un `⋮` en una esquina del personaje (o en la bandeja del sistema) abre un panel pequeño con: tamaño del conejo · frecuencia de parpadeo y zanahoria · opacidad y siempre-encima · arrancar con Windows · posición (recordar o centrar) · salir. Todo se guarda en un `.json` en `%APPDATA%`.

## Cómo se haría

1. Ventana transparente, sin bordes, siempre encima, con un rectángulo de prueba arrastrable.
2. Sprites del conejo: idle y parpadeo.
3. Zanahoria, arrastre con memoria de posición y los tres puntos con su panel.
4. Empaquetar a `.exe`/`.msi` y probar que arranca con Windows.

## Límites

- Sin firma digital no hace falta cuenta de desarrollador: ejecutable propio y listo.
- No queda por encima de algunas apps a pantalla completa (juegos); con navegador o editor, sin problema.
- Un ejecutable recién compilado y sin firmar puede dar aviso del antivirus la primera vez.

## Por confirmar

Nada. Las decisiones que quedaban en esta sección están cerradas: sprites PNG con fondo transparente (no SVG/CSS) y un `⋮` por mascota más un panel global mínimo (no bandeja del sistema).
