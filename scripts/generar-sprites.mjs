// Genera los sprites PNG de los packs sin dependencias externas (solo node:zlib).
// Reproducible desde el repo: `npm run sprites` o `node scripts/generar-sprites.mjs`.
import { deflateSync } from "node:zlib";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const RAIZ = join(dirname(fileURLToPath(import.meta.url)), "..");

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

/* ---------- Colores compartidos ---------- */
const GRIS = [176, 176, 176, 255];
const GRIS_OSCURO = [120, 120, 120, 255];
const BLANCO = [236, 236, 236, 255];
const ROSA = [232, 160, 170, 255];
const NEGRO = [24, 24, 24, 255];
const NARIZ = [214, 126, 132, 255];
const NARANJA = [232, 138, 44, 255];
const VERDE = [78, 156, 78, 255];
const MARRON = [126, 94, 66, 255];
const MARRON_CLARO = [166, 128, 92, 255];
const ZANAHORIA = [238, 132, 40, 255];

/* ---------- Dibujo de Bugs Bunny (silueta estilizada, 260×480) ---------- */

function dibujarBugs({ ojos = "abiertos", boca = "cerrada", zanahoria = null }) {
  const c = new Lienzo(260, 480);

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

  // Ojos
  c.elipse(116, 176, 10, 14, BLANCO);
  c.elipse(144, 176, 10, 14, BLANCO);
  if (ojos === "abiertos") {
    c.elipse(118, 178, 4, 6, NEGRO);
    c.elipse(142, 178, 4, 6, NEGRO);
  } else {
    // Ojo cerrado: párpado gris oscuro en la mitad superior
    c.rect(106, 170, 154, 174, GRIS_OSCURO);
  }

  // Cejas y nariz
  c.rect(106, 162, 122, 165, GRIS_OSCURO);
  c.rect(138, 162, 154, 165, GRIS_OSCURO);
  c.elipse(130, 198, 7, 5, NARIZ);

  // Dientes: rectos si está cerrada; abiertos si mastica
  if (boca === "cerrada") {
    c.rect(124, 214, 136, 230, BLANCO);
  } else {
    c.rect(122, 214, 138, 232, BLANCO);
    c.rect(128, 218, 132, 230, NEGRO);
  }

  // Torso
  c.elipse(130, 300, 58, 96, GRIS);
  c.elipse(130, 316, 36, 70, BLANCO);

  // Brazos (cruzados en base; sujetando la zanahoria si hay)
  if (zanahoria === null) {
    c.elipse(94, 300, 18, 48, GRIS);
    c.elipse(166, 300, 18, 48, GRIS);
    c.rect(96, 326, 164, 344, GRIS_OSCURO);
    c.elipse(130, 336, 16, 12, BLANCO);
  } else {
    c.elipse(92, 310, 18, 44, GRIS);
    c.elipse(168, 310, 18, 44, GRIS);
  }

  // Piernas y pies
  c.elipse(110, 400, 20, 44, GRIS);
  c.elipse(150, 400, 20, 44, GRIS);
  c.elipse(96, 446, 34, 18, GRIS);
  c.elipse(164, 446, 34, 18, GRIS);
  c.elipse(96, 450, 18, 10, BLANCO);
  c.elipse(164, 450, 18, 10, BLANCO);

  // Cola
  c.elipse(186, 372, 16, 14, BLANCO);

  if (zanahoria !== null) {
    // Zanahoria al frente: hoja verde arriba, raíz naranja, bocado según el frame.
    const { mordisco } = zanahoria;
    const altoZ = 120 - mordisco * 8;
    c.rect(120, 250, 140, 250 + altoZ, ZANAHORIA);
    c.elipse(130, 250 + altoZ, 12, 12, ZANAHORIA);
    c.elipse(118, 244, 8, 16, VERDE);
    c.elipse(130, 240, 8, 18, VERDE);
    c.elipse(142, 244, 8, 16, VERDE);
    // Marcas de mordisco: escalón blanco sobre la punta cuando avanza la masticación.
    if (mordisco > 0) {
      c.elipse(130, 250 + altoZ - 6, 16, 10, BLANCO);
    }
  }

  return c;
}

function copiarPose(destino, pose, x0) {
  // Copia el lienzo de una pose al sprite sheet en la columna x0.
  for (let y = 0; y < pose.alto; y++) {
    const origen = y * pose.ancho * 4;
    const destinoFila = (y * destino.ancho + x0) * 4;
    pose.datos.copy(destino.datos, destinoFila, origen, origen + pose.ancho * 4);
  }
}

function escribir(dir, nombre, pngBuf) {
  mkdirSync(dir, { recursive: true });
  const ruta = join(dir, nombre);
  writeFileSync(ruta, pngBuf);
  console.log(`escrito ${ruta} (${pngBuf.length} bytes, ${pngBuf.readUInt32BE(16)}×${pngBuf.readUInt32BE(20)})`);
}

function generarBugs() {
  const sprites = join(RAIZ, "packs", "bugs-bunny", "sprites");

  // base: 1 pose
  escribir(sprites, "base.png", png(260, 480, dibujarBugs({}).datos));

  // parpadeo: 2 frames en fila (520×480): ojos abiertos, ojos cerrados
  const parpadeo = new Lienzo(520, 480);
  copiarPose(parpadeo, dibujarBugs({ ojos: "abiertos" }), 0);
  copiarPose(parpadeo, dibujarBugs({ ojos: "cerrados" }), 260);
  escribir(sprites, "parpadeo.png", png(520, 480, parpadeo.datos));

  // zanahoria: 8 frames en fila (2080×480): masticación progresiva
  const zanahoria = new Lienzo(260 * 8, 480);
  for (let f = 0; f < 8; f++) {
    const pose = dibujarBugs({
      boca: f % 2 === 0 ? "abierta" : "cerrada",
      zanahoria: { mordisco: f },
    });
    copiarPose(zanahoria, pose, f * 260);
  }
  escribir(sprites, "zanahoria.png", png(2080, 480, zanahoria.datos));
}

/* ---------- Dibujo del burro de Shrek (silueta estilizada, 300×480) ---------- */

function dibujarDonkey({ orejas = "arriba", boca = "cerrada", cola = "quieta" }) {
  const c = new Lienzo(300, 480);

  // Cola: a la derecha; oscila en los frames de `cola`
  const colaX = cola === "quieta" ? 246 : cola === "arriba" ? 262 : 274;
  const colaY = cola === "arriba" ? 300 : 330;
  c.rect(220, 318, colaX, 330, MARRON);
  c.elipse(colaX + 6, colaY, 12, 28, GRIS_OSCURO);

  // Cuerpo
  c.elipse(150, 340, 110, 100, GRIS);
  c.elipse(130, 372, 70, 54, MARRON_CLARO);

  // Patas
  c.rect(78, 414, 106, 470, GRIS);
  c.rect(124, 414, 152, 470, GRIS);
  c.rect(176, 414, 204, 470, GRIS);
  c.rect(214, 414, 242, 470, GRIS);
  c.rect(72, 458, 110, 476, NEGRO);
  c.rect(118, 458, 156, 476, NEGRO);
  c.rect(170, 458, 208, 476, NEGRO);
  c.rect(208, 458, 246, 476, NEGRO);

  // Cuello y cabeza
  c.rect(66, 226, 108, 286, GRIS);
  c.elipse(84, 190, 52, 52, GRIS);
  // Hocico alargado a la izquierda
  c.elipse(44, 214, 46, 28, MARRON_CLARO);
  // Nariz
  c.elipse(14, 204, 10, 8, NEGRO);

  // Orejas: arriba (a medias) o caídas; `orejas` mueve la punta
  const puntaArriba = orejas === "arriba" ? "arriba" : "ladeada";
  if (puntaArriba === "arriba") {
    c.elipse(96, 106, 14, 58, GRIS);
    c.elipse(96, 110, 6, 40, ROSA);
    c.elipse(132, 112, 14, 56, GRIS);
    c.elipse(132, 116, 6, 38, ROSA);
  } else {
    c.elipse(108, 160, 48, 14, GRIS);
    c.elipse(124, 190, 44, 14, GRIS);
  }

  // Ojos
  c.elipse(82, 174, 10, 14, BLANCO);
  c.elipse(108, 174, 10, 14, BLANCO);
  if (boca === "gritando") {
    c.elipse(84, 176, 4, 6, NEGRO);
    c.elipse(110, 176, 4, 6, NEGRO);
  } else {
    c.rect(74, 172, 90, 176, GRIS_OSCURO);
    c.rect(100, 172, 116, 176, GRIS_OSCURO);
  }

  // Boca / dentadura: cerrado, abierto o rebuzno (hocico bien abierto)
  if (boca === "cerrada") {
    c.rect(30, 224, 68, 230, NEGRO);
  } else if (boca === "abierta") {
    c.rect(26, 224, 70, 242, NEGRO);
    c.rect(32, 224, 40, 232, BLANCO);
    c.rect(58, 224, 66, 230, BLANCO);
  } else {
    c.rect(18, 220, 74, 258, NEGRO);
    c.rect(26, 220, 36, 232, BLANCO);
    c.rect(56, 220, 66, 232, BLANCO);
    c.rect(36, 248, 58, 256, NARIZ);
  }

  // Crin
  c.rect(112, 148, 136, 236, NEGRO);
  return c;
}

function generarDonkey() {
  const sprites = join(RAIZ, "packs", "shrek-donkey", "sprites");

  // base: 1 pose
  escribir(sprites, "base.png", png(300, 480, dibujarDonkey({}).datos));

  // orejas: 3 frames (900×480)
  const orejas = new Lienzo(300 * 3, 480);
  ["arriba", "ladeada", "arriba"].forEach((estado, f) => {
    copiarPose(orejas, dibujarDonkey({ orejas: estado }), f * 300);
  });
  escribir(sprites, "orejas.png", png(900, 480, orejas.datos));

  // rebuzno: 4 frames (1200×480)
  const rebuzno = new Lienzo(300 * 4, 480);
  ["abierta", "gritando", "gritando", "cerrada"].forEach((estado, f) => {
    copiarPose(rebuzno, dibujarDonkey({ boca: estado }), f * 300);
  });
  escribir(sprites, "rebuzno.png", png(1200, 480, rebuzno.datos));

  // cola: 4 frames (1200×480)
  const cola = new Lienzo(300 * 4, 480);
  ["quieta", "arriba", "quieta", "baja"].forEach((estado, f) => {
    copiarPose(cola, dibujarDonkey({ cola: estado }), f * 300);
  });
  escribir(sprites, "cola.png", png(1200, 480, cola.datos));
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
  escribir(join(RAIZ, "src-tauri", "icons"), "icon.png", png(128, 128, c.datos));
}

// Uso: `node scripts/generar-sprites.mjs [base|icono]`. Sin argumento genera todos los packs y el icono.
function main() {
  const destino = process.argv[2];
  if (destino === "base") {
    escribir(join(RAIZ, "packs", "bugs-bunny", "sprites"), "base.png", png(260, 480, dibujarBugs({}).datos));
    return;
  }
  if (destino === "icono") {
    generarIcono();
    return;
  }
  generarBugs();
  generarDonkey();
  generarIcono();
}

main();
