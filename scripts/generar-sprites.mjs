// Genera los sprites PNG del pack de fábrica sin dependencias externas (solo node:zlib).
// Reproducible desde el repo: `npm run sprites` o `node scripts/generar-sprites.mjs`.
import { deflateSync } from "node:zlib";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const RAIZ = join(dirname(fileURLToPath(import.meta.url)), "..");
const PACK = join(RAIZ, "packs", "bugs-bunny");
const SPRITES = join(PACK, "sprites");

const ANCHO_POSE = 260;
const ALTO = 480;

/* ---------- Codificador PNG mínimo (RGBA, 8 bits, sin filtros) ---------- */

const TABLA_CRC = (() => {
  const tabla = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    tabla[n] = c >>> 0;
  }
  return tabla;
})();

function crc32(buf) {
  let c = 0xffffffff;
  for (let i = 0; i < buf.length; i++) c = TABLA_CRC[(c ^ buf[i]) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

function chunk(tipo, datos) {
  const largo = Buffer.alloc(4);
  largo.writeUInt32BE(datos.length, 0);
  const cuerpo = Buffer.concat([Buffer.from(tipo, "ascii"), datos]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(cuerpo), 0);
  return Buffer.concat([largo, cuerpo, crc]);
}

function png(ancho, alto, rgba) {
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(ancho, 0);
  ihdr.writeUInt32BE(alto, 4);
  ihdr[8] = 8; // profundidad
  ihdr[9] = 6; // color: RGBA
  ihdr[10] = 0;
  ihdr[11] = 0;
  ihdr[12] = 0;

  // Cada fila lleva su byte de filtro (0 = sin filtro).
  const filas = Buffer.alloc((ancho * 4 + 1) * alto);
  for (let y = 0; y < alto; y++) {
    filas[y * (ancho * 4 + 1)] = 0;
    rgba.copy(filas, y * (ancho * 4 + 1) + 1, y * ancho * 4, (y + 1) * ancho * 4);
  }
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk("IHDR", ihdr),
    chunk("IDAT", deflateSync(filas, { level: 9 })),
    chunk("IEND", Buffer.alloc(0)),
  ]);
}

/* ---------- Lienzo RGBA con primitivas ---------- */

class Lienzo {
  constructor(ancho, alto) {
    this.ancho = ancho;
    this.alto = alto;
    this.datos = Buffer.alloc(ancho * alto * 4); // todo 0 → alfa 0 (fondo transparente real)
  }

  pintar(x, y, [r, g, b, a = 255]) {
    const px = Math.round(x);
    const py = Math.round(y);
    if (px < 0 || py < 0 || px >= this.ancho || py >= this.alto) return;
    const i = (py * this.ancho + px) * 4;
    const fa = a / 255;
    const da = this.datos[i + 3] / 255;
    const oa = fa + da * (1 - fa);
    if (oa === 0) return;
    this.datos[i] = Math.round((r * fa + this.datos[i] * da * (1 - fa)) / oa);
    this.datos[i + 1] = Math.round((g * fa + this.datos[i + 1] * da * (1 - fa)) / oa);
    this.datos[i + 2] = Math.round((b * fa + this.datos[i + 2] * da * (1 - fa)) / oa);
    this.datos[i + 3] = Math.round(oa * 255);
  }

  elipse(cx, cy, rx, ry, color) {
    for (let y = Math.floor(cy - ry); y <= Math.ceil(cy + ry); y++) {
      for (let x = Math.floor(cx - rx); x <= Math.ceil(cx + rx); x++) {
        const dx = (x - cx) / rx;
        const dy = (y - cy) / ry;
        if (dx * dx + dy * dy <= 1) this.pintar(x, y, color);
      }
    }
  }

  rect(x0, y0, x1, y1, color) {
    for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) this.pintar(x, y, color);
  }
}

/* ---------- Dibujo de Bugs Bunny (silueta estilizada, 260×480) ---------- */

const GRIS = [176, 176, 176, 255];
const GRIS_OSCURO = [120, 120, 120, 255];
const BLANCO = [236, 236, 236, 255];
const ROSA = [232, 160, 170, 255];
const NEGRO = [24, 24, 24, 255];
const NARIZ = [214, 126, 132, 255];

function dibujarBugs() {
  const c = new Lienzo(ANCHO_POSE, ALTO);

  // Orejas largas
  c.elipse(112, 92, 18, 76, GRIS);
  c.elipse(148, 92, 18, 76, GRIS);
  c.elipse(112, 96, 9, 58, ROSA);
  c.elipse(148, 96, 9, 58, ROSA);

  // Cabeza
  c.elipse(130, 190, 48, 44, GRIS);

  // Hocico y mejillas
  c.elipse(114, 206, 24, 20, BLANCO);
  c.elipse(146, 206, 24, 20, BLANCO);

  // Ojos (abiertos en la pose base)
  c.elipse(116, 176, 10, 14, BLANCO);
  c.elipse(144, 176, 10, 14, BLANCO);
  c.elipse(118, 178, 4, 6, NEGRO);
  c.elipse(142, 178, 4, 6, NEGRO);

  // Cejas y nariz
  c.rect(106, 162, 122, 165, GRIS_OSCURO);
  c.rect(138, 162, 154, 165, GRIS_OSCURO);
  c.elipse(130, 198, 7, 5, NARIZ);

  // Dientes
  c.rect(124, 214, 136, 230, BLANCO);

  // Torso
  c.elipse(130, 300, 58, 96, GRIS);
  c.elipse(130, 316, 36, 70, BLANCO);

  // Brazos cruzados
  c.elipse(94, 300, 18, 48, GRIS);
  c.elipse(166, 300, 18, 48, GRIS);
  c.rect(96, 326, 164, 344, GRIS_OSCURO);
  c.elipse(130, 336, 16, 12, BLANCO);

  // Piernas y pies
  c.elipse(110, 400, 20, 44, GRIS);
  c.elipse(150, 400, 20, 44, GRIS);
  c.elipse(96, 446, 34, 18, GRIS);
  c.elipse(164, 446, 34, 18, GRIS);
  c.elipse(96, 450, 18, 10, BLANCO);
  c.elipse(164, 450, 18, 10, BLANCO);

  // Cola
  c.elipse(186, 372, 16, 14, BLANCO);

  return c;
}

function escribir(nombre, pngBuf) {
  mkdirSync(SPRITES, { recursive: true });
  const ruta = join(SPRITES, nombre);
  writeFileSync(ruta, pngBuf);
  console.log(`escrito ${ruta} (${pngBuf.length} bytes)`);
}

// Icono de la app/bandeja (128×128), para `bundle.icon` de tauri.conf.json.
function generarIcono() {
  const c = new Lienzo(128, 128);
  c.elipse(64, 64, 58, 58, [245, 197, 66, 255]);
  c.elipse(44, 34, 10, 30, GRIS);
  c.elipse(84, 34, 10, 30, GRIS);
  c.elipse(64, 78, 34, 30, GRIS);
  c.elipse(54, 74, 5, 7, NEGRO);
  c.elipse(74, 74, 5, 7, NEGRO);
  c.elipse(64, 88, 6, 4, NARIZ);
  const dir = join(RAIZ, "src-tauri", "icons");
  mkdirSync(dir, { recursive: true });
  const ruta = join(dir, "icon.png");
  const buf = png(128, 128, c.datos);
  writeFileSync(ruta, buf);
  console.log(`escrito ${ruta} (${buf.length} bytes)`);
}

// Lote 1: solo la pose base (una fila, 1 frame). Parpadeo y zanahoria se generan en el lote 2.
function main() {
  const destino = process.argv[2];
  const c = dibujarBugs();
  if (destino !== "icono") {
    escribir("base.png", png(ANCHO_POSE, ALTO, c.datos));
  }
  if (destino === "base") return;
  generarIcono();
}

main();
