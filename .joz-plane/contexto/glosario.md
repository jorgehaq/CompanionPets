- **Sprite / sprites PNG**: imagen de una pose del personaje con fondo transparente; la app las cambia por tiempos para animar sin gastar CPU — .joz-plane/contexto/001-decisiones-del-proyecto.md:5
- **Sprite sheet**: un solo PNG con todas las poses en fila, que la app va recortando — .joz-plane/contexto/sdd/features/002-animacion-y-sprites.md
- **Personaje**: el dibujo animado en sí (Bugs Bunny, el burro de Shrek). Es **contenido**, no código; su definición completa vive en un pack — §5 del SDD
- **Pack**: la carpeta que define un personaje: `manifest.json` + sprites. Copiar una carpeta = añadir un personaje, sin recompilar. El pack no guarda posiciones ni tamaños: eso es del usuario — §11 del SDD
- **`manifest.json`**: el contrato del pack, versionado con `format_version`: identidad, tamaño nativo, pivote, `acciones[]` y `personalidad`. Sin él, o con scripts, el pack se descarta con motivo — §11.2 del SDD
- **Instancia**: una mascota concreta en pantalla = un personaje **más** su estado (posición, monitor, tamaño, ritmo, opacidad, siempre encima). Es la unidad de configuración y de persistencia; una fila de `instancias[]` en `config.json` — §8.1 del SDD
- **Acción**: una animación del pack con su disparador: qué frames, cuánto dura cada uno, cada cuánto se repite y cuántas veces. El `tipo` es informativo; los nombres los pone el pack — §6.1 (RF-005) y §11.2 del SDD
- **Proporción de alto**: cómo se guarda el tamaño por dentro: fracción (0–1) de la altura útil de pantalla. Es lo que evita que la mascota se salga al cambiar de monitor; el cm que ve Jorge se recalcula desde ella — §8.4 del SDD

- **Pivote**: punto del sprite que sirve de ancla para arrastrar y escalar la mascota; se declara como fracción (x, y de 0 a 1) del tamaño del dibujo — .joz-plane/contexto/002-requerimiento-desglosado.md:69

- **Slug**: nombre corto y único de un personaje (minúsculas y guiones, p. ej. `bugs-bunny`); es la carpeta de su pack y el valor de `personaje` en `config.json` — .joz-plane/contexto/002-requerimiento-desglosado.md:92
