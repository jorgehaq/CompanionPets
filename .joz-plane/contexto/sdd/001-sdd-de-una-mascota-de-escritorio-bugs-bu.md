# SDD — Mascota de escritorio Bugs Bunny (Windows 11)

> Estado: **esqueleto**. Cada sección lleva (por completar) hasta que se redacte en el paso 003.
> Fuente: `.joz-plane/contexto/002-requerimiento-desglosado.md` (actores, acciones, datos, límites, dudas D1–D15).

## 1. Resumen de una página

(por completar)

## 2. Qué es y por qué

(por completar)

## 3. Alcance

### 3.1 Dentro

(por completar)

### 3.2 Fuera (no-objetivos)

(por completar)

## 4. Actores y casos de uso

(por completar)

## 5. Requisitos funcionales (RF-001 …)

(por completar)

## 6. Requisitos no funcionales

### RNF-TEMA — Tema oscuro con contraste medido (WCAG AA)

(por completar)

### RNF-RAM — Consumo en reposo

(por completar)

### RNF-ESTRUCTURA — Responsabilidades y ~400 líneas

(por completar)

### RNF-TAMANO — Ejecutable 5–10 MB

(por completar)

### RNF-PLATAFORMA — Solo Windows 11

(por completar)

## 7. Modelo de datos — `%APPDATA%\<app>\config.json`

(por completar)

## 8. Interfaces

(por completar)

## 9. Arquitectura

(por completar)

## 10. Empaquetado y ejecución en pc

(por completar)

## 11. Plan de pruebas

(por completar)

## 12. Riesgos

(por completar)

## 13. Trazabilidad: frase del requerimiento → dónde se cubre

(por completar)

## 14. Por confirmar y decisiones previas a implementar

(por completar)

---

## Fichas de feature

| # | Ficha | Qué cubre | Requisitos |
|---|---|---|---|
| 001 | [ventana-transparente-y-arrastre](features/001-ventana-transparente-y-arrastre.md) | Ventana sin bordes, transparente, siempre encima, arrastrable, posición recordada, ⋮ como entrada | A5, A6, A9, A10, A11 (posición), A13 |
| 002 | [animacion-y-sprites](features/002-animacion-y-sprites.md) | Pose base, respiración, parpadeo 3–7 s, zanahoria 20–60 s, sprite sheet y pipeline | A1, A2, A3, A4 |
| 003 | [configuracion-y-persistencia](features/003-configuracion-y-persistencia.md) | Panel ⋮ completo, tema oscuro medido, JSON en `%APPDATA%`, validación y defaults | A7, A8, A11, L6 |
| 004 | [empaquetado-y-arranque](features/004-empaquetado-y-arranque.md) | Build en pc, `.exe`/`.msi`, tamaño, arranque con Windows, antivirus, RAM | A12, L1, L2, L4, L7, L10 |
