# CompanionPets

## Qué es
App de escritorio para Windows 11 que muestra un motor de mascotas: personajes definidos por packs declarativos (`manifest.json` + sprites PNG), varias instancias en pantalla, cada una con su personaje, posición, monitor, tamaño, ritmo y opacidad, con panel ⋮ por mascota y ajustes globales mínimos. Bugs Bunny es el pack de fábrica; el burro de Shrek es la prueba del contrato.

## Objetivo
Que añadir un personaje sea añadir una carpeta, sin recompilar y sin tocar el motor; con un consumo de RAM acotado por número de mascotas (Q-02), ventana transparente siempre encima y arrastrable, y sin usar la red.

## Stack
Tauri 2 (Rust con toolchain `msvc` como cascarón + interfaz HTML/CSS/TypeScript pintada por WebView2 de Windows 11). Node 22 LTS y Vite solo para construir. Nada de backend, servidor, `localhost` ni internet. Electron, WPF/WinUI y Python/PySide6 descartados.

## Cómo se ejecuta y se prueba
En hp (typecheck y pruebas puras):
```bash
npm run build
npm run test -- packs
npm run test:pure
node scripts/medir-ui.mjs --solo todo
```
En pc (la app real, «CompanionPets.exe», §13 del SDD), en `C:\Users\jorge\Documents\PJ\companion-pets`:
```powershell
npm install
npm run tauri build
Get-Item .\src-tauri\target\release\CompanionPets.exe | Select-Object Length
powershell -File .\tools\medir.ps1
powershell -File .\tools\medir.ps1 -Que ram -Mascotas 10
```

## Estructura
- `src/` — frontend: vista y animación (`animacion.ts`, `animacion-frames.ts`), `hit-test.ts`, `instancia.ts`, `panel*.ts`, `tema.css`/`estilos.css`, `main.ts`, `demo.ts`.
- `src-tauri/` — cascarón: `packs.rs`, `ventana.rs`, `config.rs`, `instancias.rs`, `comandos.rs`, `bandeja.rs`, `tauri.conf.json`, `crates/` (packs-core) y `icons/`.
- `packs/` — packs de fábrica (`bugs-bunny`, `shrek-donkey`); `packs-prueba/` — 11 packs deliberadamente inválidos (PK-01…PK-10, script).
- `scripts/` — `generar-sprites.mjs`, `test-packs.mjs`, `test-pure.mjs`, `medir-ui.mjs`, `copiar-packs.mjs`; `tools/medir.ps1`.
- `.joz-plane/contexto/` — SDD `sdd/008-…md` y fichas 001–005, `001-decisiones-del-proyecto.md`, `002-requerimiento-desglosado.md`, `003-como-leer-el-sdd.md`, `glosario.md`, `diseno/brief.md`, `planes/` (índice, 3 lotes, informe de pruebas, trazabilidad-021).
- `CLAUDE.md` y `README.md` en la raíz.

## Decisiones
- Tauri y no Electron (RAM y tamaño); sprites PNG con fondo transparente, no SVG/CSS.
- La unidad de configuración es la instancia; el `config.json` vive en `%APPDATA%\CompanionPets\`.
- Una ventana por mascota (D19): ≤ 60 MB base, ≤ 40 MB por mascota, 10 mascotas ≤ 460 MB (Q-02, a confirmar con PT-11 en pc).
- Nombre `CompanionPets` (Q-01); arranque con `Run` de HKCU (Q-03); conservar campos desconocidos del JSON (Q-05); 70 % del alto útil como tope de tamaño (Q-09).
- La documentación se escribe en hp; el código quedó implementado en hp (cadena 021, 65 CA trazados en `trazabilidad-021.md`), pero lo que exige Windows (`tauri build`, `.exe`, `medir.ps1`) se mide en pc, `C:\Users\jorge\Documents\PJ\companion-pets`, rama `dev`.
- 16-dic: pc con Rust 1.100.1 `msvc` (rustup por usuario), VS Build Tools 2022 (C++), Node 24.18.1 (última LTS al instalar, Q-04) y WebView2 159.
- Tema oscuro con contraste medido (RNF-TEMA); dirección visual en `.joz-plane/contexto/diseno/brief.md`.
