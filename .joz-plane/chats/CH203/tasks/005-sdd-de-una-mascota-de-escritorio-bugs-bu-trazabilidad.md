---
node: hp
cwd: .
depends_on: 004
plan_id: 001-sdd-de-una-mascota-de-escritorio-bugs-bu
plan_step: trazabilidad
plan_total: 6
modo: documentar-requerimiento-sdd
timeout: 2700
---

# 005: Trazabilidad y huecos

Recorre SDD de una mascota de escritorio Bugs Bunny para Windows 11 — ventana transparente sin bordes, siempre encima y arrastrable; conejo quieto con brazos cruzados que parpadea (3-7 s) y come zanahoria (20-60 s); menú ⋮ con panel de configuración (tamaño, ritmo, opacidad, siempre encima, arranque con Windows, posición, salir) persistido en %APPDATA%; stack recomendado Tauri (frontend web + cáscaron Rust, ejecutable 5-10 MB); sin escribir código de la app: solo especificación, fichas y criterios de aceptación. frase por frase e indica dónde queda cubierta cada una (sección del SDD o ficha de feature) o que queda fuera y por qué. Detecta huecos, frases sin destino, contradicciones entre documentos y requisitos sin criterio de aceptación, y corrígelos en los archivos afectados. Añade al final del SDD la tabla «frase del requerimiento → dónde se cubre». Terminado cuando la tabla existe (`grep -c "frase del requerimiento" .joz-plane/contexto/sdd/*.md` ≥ 1), ninguna frase queda sin destino y no hay contradicciones abiertas.
