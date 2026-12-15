# El stack Tauri (Node y Rust)

Una app de escritorio con la cara en web y el cuerpo en Rust: Rust abre y controla la ventana, la web pinta lo que se ve.

## Qué es cada pieza

- **Tauri**: el framework que une las dos mitades. No es un lenguaje.
- **Rust**: el cascarón nativo — ventana transparente, siempre encima, arrastre, disco, bandeja, arranque con Windows.
- **Web (HTML/CSS/TS)**: lo que Jorge ve y toca: el personaje, la animación, el panel ⋮.
- **Node**: solo construcción (`npm`, Vite). No entra en el `.exe` ni corre en el equipo de Jorge.
- **WebView2**: el motor de pintado, ya instalado en Windows 11. Es lo que evita cargar un Chromium (Electron).

## Qué es Rust de verdad

Compilado, sin recolector de basura y sin runtime. El compilador comprueba la propiedad de la memoria y no deja compilar con dos dueños del mismo dato. Resultado: binarios pequeños, arranque inmediato, consumo bajo y estable. No es «backend» ni «CPU»: es un lenguaje de sistemas que sirve para las dos cosas y también para escritorio.

## Dónde se nota en la app

- Añadir un personaje **no recompila**: es una carpeta de sprites con su `manifest.json`.
- Recompilar solo hace falta al tocar el cascarón: permisos de ventana, un comando nuevo de disco.
- El 90 % del código real es TypeScript; el Rust es la plantilla y algún comando suelto.

## Trampas

- Rust tiene curva de aprendizaje; asusta más de lo que pesa en este proyecto.
- La app depende de WebView2 (de serie en Windows 11, no siempre en Windows 10 viejo).
- «Rust reemplaza a Node» es falso: aquí Node construye y Rust ejecuta.
