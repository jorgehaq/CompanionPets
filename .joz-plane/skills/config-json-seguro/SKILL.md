---
name: config-json-seguro
description: Leer, validar, migrar y escribir %APPDATA%\CompanionPets\config.json de forma atómica sin perder campos desconocidos. Léela antes de tocar config, persistencia, validación del JSON o los paneles.
---

# config.json seguro

Un solo archivo, `%APPDATA%\CompanionPets\config.json`, con `schema_version` siempre (D33). Forma y tabla de
validación completas: ficha 003 y §8.1 del SDD.

## Forma

```json
{
  "schema_version": 1,
  "arranque_con_windows": false,
  "instancias": [ { "id": "uuid", "nombre": "Bugs", "personaje": "bugs-bunny",
    "x": 120, "y": 640, "monitor": "\\\\.\\DISPLAY1", "tamano_cm": 10,
    "proporcion_alto": 0.35, "ritmo": "normal", "opacidad": 1.0, "siempre_encima": true } ],
  "instancias_huerfanas": []
}
```

## Reglas de lectura

- **Validación al leer, fila a fila**: campo fuera de rango se recorta (`tamano_cm` 5–20 paso 1, `opacidad`
  0,3–1,0 paso 0,05, `proporcion_alto` 0,05–0,95); `ritmo` desconocido → `"normal"`; `nombre` ≤ 40 caracteres,
  vacío → `null`; `id` vacío o duplicado → uuid nuevo; más de 10 instancias → se recortan las sobrantes (aviso).
- `personaje` inexistente → la fila va a `instancias_huerfanas` con su `x`/`y`/`monitor`; vuelve al reaparecer el pack.
- `schema_version` mayor que el soportado: avisar una vez y usar defaults **sin sobrescribir** el archivo.
- **Migración**: si el JSON no trae `instancias` (o `schema_version` ausente) se completa con los defaults
  (una instancia del pack de fábrica centrada) y se respalda `.bak-<timestamp>` antes de migrar (R-13).
- JSON corrupto o ilegible: renombrar a `config.json.bak-<timestamp>`, arrancar con defaults, sin error visible.
- Sin permisos de escritura: seguir en memoria esa sesión y avisar **una vez** en el panel global.

## Reglas de escritura

- **Atómica**: escribir `config.json.tmp` y renombrar sobre el definitivo; nunca un JSON a medias.
- **Agrupada** ≈ 300 ms para sliders y arrastres; nunca en cada frame. Escribir al cambiar un valor, al soltar
  un arrastre, al añadir/quitar y al salir. Sin cambios no se escribe (fecha de modificación intacta).
- **Conservar campos desconocidos** al reescribir (Q-05, lo comprueba PT-29): no reconstruir el objeto desde
  cero; fusionar sobre lo leído.
- Se guardan `tamano_cm` **y** `proporcion_alto` (§8.4: `px = proporcion_alto × alto_util; cm = px × 2,54 / 96`).
  10 cm en 1080 px útiles = 378 px = proporción 0,35.
- El cascarón (Rust, módulo `config`) es la única fuente de verdad: el frontend manda intención y pinta el valor
  aplicado (§9.4). La validación es función pura: entra JSON, sale veredicto.

Leer la ficha 003 (paneles ⋮/bandeja, tema oscuro, criterios CA-003-*) antes de modificarla.
