# SDD — Motor de mascotas de escritorio para Windows 11 (CompanionPets)

> Estado: **esqueleto** (paso 009). Las secciones tienen encabezado y marca «por completar»; el cuerpo se
> redacta en el paso 010 y las fichas en el 011. No se implementa nada hasta que Jorge apruebe.
> Nombre provisional de la app: **CompanionPets** (D29, sin confirmar). `%APPDATA%\CompanionPets\`,
> ejecutable `CompanionPets.exe`. Si Jorge elige otro, se cambia en una sola pasada y ese barrido es trabajo
> del paso 010: aquí no se nombra ninguna ruta definitiva.
> Fuentes: [requerimiento desglosado](../002-requerimiento-desglosado.md) (actores, acciones M/U/W/P, dudas
> D1–D33) y [decisiones del proyecto](../001-decisiones-del-proyecto.md).
> La especificación anterior de la cadena 001 («una mascota Bugs Bunny») **no se pierde**: vive como
> referencia en [`../../chats/CH203/obras/sdd-cadena-001/`](../../chats/CH203/obras/sdd-cadena-001/).

## 0. Índice

### 0.1 Secciones del SDD

| § | Sección | Qué entra | Estado |
|---|---|---|---|
| 1 | [Resumen de una página](#1-resumen-de-una-página) | Qué es el motor, para qué y qué fichas salen | por completar |
| 2 | [Qué es y por qué](#2-qué-es-y-por-qué) | De una mascota fija a un motor con catálogo; la personalidad como dato | por completar |
| 3 | [Alcance](#3-alcance) | 3.1 dentro · 3.2 fuera, con el motivo de cada no-objetivo | por completar |
| 4 | [Actores y casos de uso](#4-actores-y-casos-de-uso) | Jorge, instancia, motor, autor de packs, Windows | por completar |
| 5 | [Conceptos y vocabulario](#5-conceptos-y-vocabulario) | personaje · pack · instancia · acción · tamaño en cm · proporción | por completar |
| 6 | [Requisitos funcionales](#6-requisitos-funcionales) | RF-001 …: packs, instancias, tamaño en cm, panel por mascota, panel global, persistencia, click-through | por completar |
| 7 | [Requisitos no funcionales](#7-requisitos-no-funcionales) | RNF-TEMA · RNF-RAM por número de mascotas · RNF-ESTRUCTURA · RNF-TAMANO · RNF-PLATAFORMA · RNF-ACCESIBILIDAD · RNF-RENDIMIENTO | por completar |
| 8 | [Modelo de datos](#8-modelo-de-datos) | `config.json` versionado con `instancias[]` · `manifest.json` del pack · conversión cm ↔ proporción (D23) | por completar |
| 9 | [Interfaces](#9-interfaces) | ventana por mascota · panel ⋮ por mascota · panel global de bandeja · IPC. Sin API de red | por completar |
| 10 | [Arquitectura](#10-arquitectura) | multiventana (D19) · carga y validación de packs · motor de acciones · puntos de extensión · módulos | por completar |
| 11 | [Catálogo de personajes y contrato del pack](#11-catálogo-de-personajes-y-contrato-del-pack) | `manifest.json` campo a campo, validación, errores, pack de Bugs, el burro de Shrek como prueba | por completar |
| 12 | [Extensión futura «hablar»](#12-extensión-futura-hablar) | contrato de la acción `speak` y el puerto `ProveedorDeVoz`; qué NO se construye (D28) | por completar |
| 13 | [Empaquetado y ejecución en pc](#13-empaquetado-y-ejecución-en-pc) | build en pc, `.exe`/`.msi`, paquete de packs, arranque con Windows, antivirus | por completar |
| 14 | [Plan de pruebas](#14-plan-de-pruebas) | qué es comando, qué es acción manual y cómo se mide la RAM por mascota | por completar |
| 15 | [Riesgos](#15-riesgos) | click-through y ventanas transparentes · RAM con N ventanas · always-on-top · packs mal formados · nombre a medio camino | por completar |
| 16 | [Trazabilidad](#16-trazabilidad-frase-del-requerimiento--dónde-se-cubre) | frase del requerimiento → dónde se cubre | por completar |
| 17 | [Por confirmar](#17-por-confirmar-y-decisiones-previas-a-implementar) | las D que sigan abiertas al cierre | por completar |
| 18 | [Qué revisa y aprueba Jorge](#18-qué-revisa-y-aprueba-jorge) | las decisiones que él debe firmar | por completar |

Lo que **no** aparece en el índice: base de datos, API HTTP, autenticación, tienda de packs, TTS.

### 0.2 Fichas de feature (5)

| # | Ficha | Qué cubre |
|---|---|---|
| 001 | [ventana-transparente-y-arrastre](features/001-ventana-transparente-y-arrastre.md) | Una ventana transparente **por instancia**, sin bordes, siempre encima conmutable, arrastrable, click-through, posición recordada por instancia y monitor |
| 002 | [animacion-y-sprites](features/002-animacion-y-sprites.md) | El motor reproduce las **acciones declaradas en el pack** con el ritmo de la instancia; personalidad de Bugs intacta |
| 003 | [configuracion-y-persistencia](features/003-configuracion-y-persistencia.md) | N instancias en un `config.json` versionado · panel ⋮ **por mascota** · panel global mínimo · tema oscuro medido |
| 004 | [empaquetado-y-arranque](features/004-empaquetado-y-arranque.md) | Build en pc, `.exe`/`.msi`, paquete de packs, arranque con Windows, antivirus, RAM con 1 y con 10 mascotas |
| 005 | [catalogo-de-packs-de-personajes](features/005-catalogo-de-packs-de-personajes.md) | El pack como carpeta declarativa, descubrimiento en las dos rutas, validación y rechazo con motivo, catálogo, pack de Bugs y el burro de Shrek |

### 0.3 Fuentes

- [Requerimiento desglosado](../002-requerimiento-desglosado.md) · [Decisiones del proyecto](../001-decisiones-del-proyecto.md) · [Cómo leer el SDD](../003-como-leer-el-sdd.md) · [Glosario](../glosario.md).
- Requerimiento en bruto: `../../chats/CH203/consolidados/001-Mascota Bugs Bunny en Windows.md`.
- Especificación anterior (cadena 001): [`../../chats/CH203/obras/sdd-cadena-001/`](../../chats/CH203/obras/sdd-cadena-001/).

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

## 5. Conceptos y vocabulario

(por completar)

## 6. Requisitos funcionales

(por completar)

## 7. Requisitos no funcionales

(por completar)

## 8. Modelo de datos

(por completar)

## 9. Interfaces

(por completar)

## 10. Arquitectura

(por completar)

## 11. Catálogo de personajes y contrato del pack

(por completar)

## 12. Extensión futura «hablar»

(por completar)

## 13. Empaquetado y ejecución en pc

(por completar)

## 14. Plan de pruebas

(por completar)

## 15. Riesgos

(por completar)

## 16. Trazabilidad: frase del requerimiento → dónde se cubre

(por completar)

## 17. Por confirmar y decisiones previas a implementar

(por completar)

## 18. Qué revisa y aprueba Jorge

(por completar)

---

## Fichas de feature

| # | Ficha | Qué cubre | Requisitos |
|---|---|---|---|
| 001 | [ventana-transparente-y-arrastre](features/001-ventana-transparente-y-arrastre.md) | Ventana por instancia, transparente, sin bordes, siempre encima, arrastrable, click-through, posición recordada | (por completar) |
| 002 | [animacion-y-sprites](features/002-animacion-y-sprites.md) | Acciones del pack (frames, duración, cada cuánto) con el ritmo de la instancia; personalidad de Bugs | (por completar) |
| 003 | [configuracion-y-persistencia](features/003-configuracion-y-persistencia.md) | `config.json` con `instancias[]`, panel ⋮ por mascota, panel global mínimo, tema oscuro medido | (por completar) |
| 004 | [empaquetado-y-arranque](features/004-empaquetado-y-arranque.md) | Build en pc, `.exe`/`.msi`, paquete de packs, arranque con Windows, RAM con 1 y 10 mascotas | (por completar) |
| 005 | [catalogo-de-packs-de-personajes](features/005-catalogo-de-packs-de-personajes.md) | Pack declarativo, descubrimiento, validación y rechazo con motivo, catálogo, Bugs y el burro de Shrek | (por completar) |
