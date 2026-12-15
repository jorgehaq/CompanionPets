---
name: probador-windows
description: Cómo se prueba CompanionPets en el nodo pc — tools\medir.ps1, RAM por proceso, hit-test, arranque con Windows y criterios CA/PT. Léela antes de correr o escribir pruebas.
---

# Probador en Windows (nodo pc)

Todo se prueba en **pc** (Windows 11 x64). Nada se da por verde sin correr el comando y pegar la salida;
lo que se mira a ojo va como **manual**; lo que no se coopera se marca «sin verificar» (§14 del SDD).

## Herramienta única

`tools\medir.ps1` (en la raíz del proyecto en pc) recibe `-Que` y sirve para todas las fichas. Comandos por
`-Que`: `pixel`, `rect`, `clic-fondo`, `clic-cuerpo`, `arrastre`, `clic-vs-arrastre`, `posiciones`, `zorder`,
`foco`, `panel`, `bandeja`, `alto`, `alpha`, `contraste`, `ram`, `cpu`, `red`, `eventos`, `respiracion`,
`sprites`, `validar-packs`, `packs`, `descartes`, `catalogo`, `instancias`.

## RAM (Q-02, ficha 004)

- Sumar `WorkingSet64` de **todos** los procesos `CompanionPets*` y de los hijos de render WebView2; 30 s de
  reposo entre puntos.
- Umbrales: **base ≤ 60 MB** (0 mascotas) · **≤ 40 MB por mascota** `(total_10 − total_0) / 10` ·
  **10 mascotas ≤ 460 MB**. Sin crecer más del 10 % en 8 h.
- `powershell -File .\tools\medir.ps1 -Que ram -Mascotas 0|1|10` · `Get-Process -Name CompanionPets | Select-Object WorkingSet64`.
- CPU en reposo con 10: `Get-Counter '\Process(CompanionPets*)\% Processor Time' -SampleInterval 1 -MaxSamples 60`
  → media ≤ 3 %.

## Hit-test, clic y arrastre (Q-07, ficha 001)

- ≤ 4 px y ≤ 250 ms al soltar = **clic** (abre el ⋮); más movimiento = **arrastre** 1:1 sin cambiar tamaño.
- Tolerancia del hit-test: **+4 px** alrededor de la silueta; zonas transparentes dejan pasar el clic.
- `-Que clic-vs-arrastre`, `-Que arrastre -Dx 200 -Dy 120`, `-Que clic-fondo`, `-Que clic-cuerpo`.
- PT-23 es manual: se ajusta el umbral si falla en los bordes.

## Arranque con Windows (Q-03)

- Clave `Run` de HKCU: `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`; sin administrador.
- Activar → `Get-ItemProperty HKCU:\Software\Microsoft\Windows\CurrentVersion\Run` muestra la entrada con la
  ruta del `.exe`. Desactivar → la entrada **se borra** (no queda huérfana en `Run` ni en el Programador).
- PT-19 manual: activar, reiniciar sesión, aparece; desactivar, reiniciar, no aparece.

## Otras comprobaciones

- Instancia única: dos lanzamientos → `(Get-Process -Name CompanionPets).Count` = `1`.
- Salir no deja zombis: `Get-Process -Name CompanionPets -ErrorAction SilentlyContinue` vacío.
- Cero red: `-Que red -Minutos 5`. Contraste del tema oscuro: `-Que contraste` (≥ 4,5:1 texto, ≥ 3:1 controles,
  `solo-color=0`). ~400 líneas por archivo: PT-38 (`Get-ChildItem .\src,.\src-tauri\src -Recurse`).
- Leer la ficha 004 y §14 del SDD para la tabla completa PT-01…PT-39.
