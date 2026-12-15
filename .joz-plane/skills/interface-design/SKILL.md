---
name: interface-design
description: Antes de crear o modificar CUALQUIER componente de UI, pantalla, CSS o estilo visual.
---

# Diseño de interfaz

Reglas duras. No son sugerencias: si el código que vas a escribir las incumple, está mal.

> Alcance: la escala y los tokens de abajo son los del PANEL DE JOZ-PLANE. En la app de un proyecto mandan su
> dirección visual (`diseno/brief.md` en su carpeta de contexto) y sus propios tokens: de aquí valen las reglas 2 a 6,
> no los números ni la paleta. Sin brief, la app no copia la escala de JOZ-PLANE: escribe el suyo antes.

## 1. Una sola escala tipográfica

Dos familias y nada más: `--sans` para texto, `--mono` para código, rutas, cifras e
identificadores. Los tamaños salen de la escala, nunca de un número inventado:

    --fs-xs    11      etiquetas, contadores, metadatos
    --fs-sm    12.5    cuerpo denso: filas, listas, formularios
    --fs-base  13.5    cuerpo normal
    --fs-md    15      títulos de sección
    --fs-lg    17      título de una pantalla

La jerarquía se construye con **peso y espacio**, no mezclando tamaños. Tres tamaños distintos
dentro del mismo componente es el error más frecuente y el que más lo abarata visualmente.

## 2. El color nunca viaja solo

Un estado no puede distinguirse ÚNICAMENTE por color. Cada indicador lleva su palabra o su
símbolo: `falla (código 1)`, no un punto rojo; `+412` y `−412`, no verde y rojo a secas.
Vale para daltonismo, para capturas en blanco y negro y para pantallas malas.

## 3. Los cinco estados, siempre

Ningún componente se da por terminado sin resolver: **cargando** (nunca la palabra
"Cargando…" si cabe un indicador discreto), **vacío** (una frase que diga qué falta, no una
caja en blanco), **error** (en español, con qué hacer, no el texto crudo de la librería),
**foco** visible con teclado, y **deshabilitado** con el motivo en el `title`.

## 4. Densidad y espacio

El espacio es la herramienta principal de jerarquía. Antes de añadir una línea, un borde o un
color, prueba con más espacio. Un panel con seis bordes distintos no está organizado: está
troceado.

## 5. Acciones de segundo plano

Lo que no es la acción principal va atenuado (opacidad ~.35) y se ilumina al pasar el ratón o
al recibir foco. Dos acciones con el mismo peso visual obligan a leer las dos.

## 6. Antes de dar por hecho un cambio visual

Mide, no adivines: extrae `getBoundingClientRect()` o `getComputedStyle()` con un script y
mira las cifras. "Se ve un poco ancho" no es un diagnóstico.
