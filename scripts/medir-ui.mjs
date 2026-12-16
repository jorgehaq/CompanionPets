// Medidor único del frontend en navegador (modo demo, sin Tauri).
// Uso: node scripts/medir-ui.mjs [--url http://127.0.0.1:5399/] [--solo panel|contraste|foco|ritmo|reducido|opacidad]
// Si no se pasa --url, levanta Vite en un puerto propio y lo mata al terminar.
import { createRequire } from "node:module";
import { spawn } from "node:child_process";
import { existsSync, readdirSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const RAIZ = join(dirname(fileURLToPath(import.meta.url)), "..");
const arg = (k, def) => { const i = process.argv.indexOf(k); return i >= 0 ? process.argv[i + 1] : def; };
const solo = arg("--solo", "todo");

function cargarPlaywright() {
  for (const base of [join(RAIZ, "node_modules"), join(process.env.HOME ?? "", ".npm", "_npx")]) {
    if (!existsSync(base)) continue;
    const dirs = base.endsWith("_npx") ? readdirSync(base).map((d) => join(base, d)) : [base];
    for (const d of dirs) {
      try { return createRequire(join(d, "x.js"))("playwright"); } catch { /* siguiente */ }
    }
  }
  try { return createRequire("/home/jorgehaq_hp/.npm/_npx/e41f203b7505f1fb/")("playwright"); } catch { return null; }
}

function exeChromium() {
  const raiz = join(process.env.HOME ?? "", ".cache", "ms-playwright");
  if (!existsSync(raiz)) return undefined;
  for (const d of readdirSync(raiz).filter((x) => x.startsWith("chromium"))) {
    for (const sub of ["chrome-headless-shell-linux64/chrome-headless-shell", "chrome-linux/chrome"]) {
      const p = join(raiz, d, sub);
      if (existsSync(p)) return p;
    }
  }
  return undefined;
}

async function servir() {
  const dada = arg("--url", null);
  if (dada) return { url: dada, cerrar: () => {} };
  const port = Number(arg("--puerto", "5399"));
  const vite = spawn("npx", ["vite", "--port", String(port), "--host", "127.0.0.1"], { cwd: RAIZ, stdio: "ignore" });
  for (let i = 0; i < 40; i++) {
    try { if ((await fetch(`http://127.0.0.1:${port}/`)).ok) break; } catch { /* esperando */ }
    await new Promise((r) => setTimeout(r, 250));
  }
  return { url: `http://127.0.0.1:${port}/`, cerrar: () => vite.kill() };
}

async function main() {
  const pw = cargarPlaywright();
  if (!pw) { console.error("medir-ui: falta playwright"); process.exit(2); }
  const srv = await servir();
  const b = await pw.chromium.launch({ executablePath: exeChromium() });
  const p = await b.newPage({ viewport: { width: 1280, height: 900 } });
  const errores = [];
  p.on("pageerror", (e) => errores.push(String(e)));
  p.on("console", (m) => { if (m.type() === "error") errores.push(m.text()); });
  await p.goto(srv.url, { waitUntil: "networkidle" });
  await p.waitForTimeout(400);
  await p.addStyleTag({ content: ".demo-escritorio{padding:0!important;display:block!important}.mascota{position:absolute;left:20px;top:100px}.panel{top:8px!important;left:320px!important;right:auto!important}" });
  const out = { url: srv.url };

  if (solo === "todo" || solo === "panel") {
    await p.locator(".boton-panel").click();
    await p.waitForTimeout(100);
    out.panelVisible = await p.locator(".panel").isVisible();
    out.controles = await p.locator(".panel-fila").evaluateAll((els) => els.map((e) => e.dataset.control));
    out.etiquetas = await p.locator(".panel-fila > label").allTextContents();
    out.tamanoTexto = await p.locator('.panel-fila[data-control="tamano_cm"] output').textContent();
    await p.keyboard.press("Escape");
    out.panelTrasEsc = await p.locator(".panel").isVisible();
    out.focoTrasEsc = await p.evaluate(() => document.activeElement?.className ?? null);
    out.mascotas = await p.locator(".mascota").count();
  }

  if (solo === "todo" || solo === "foco") {
    await p.locator(".boton-panel").click();
    await p.waitForTimeout(60);
    const focos = [];
    for (let i = 0; i < 8; i++) {
      focos.push(await p.evaluate(() => {
        const a = document.activeElement;
        const cs = a ? getComputedStyle(a) : null;
        return { el: a ? (a.id || a.className || a.tagName) : null, outline: cs ? cs.outlineStyle + " " + cs.outlineColor : null };
      }));
      await p.keyboard.press("Tab");
    }
    out.foco = focos;
    await p.keyboard.press("Escape");
  }

  if (solo === "todo" || solo === "contraste") {
    await p.locator(".boton-panel").click();
    await p.waitForTimeout(60);
    out.contraste = await p.evaluate(() => {
      const parse = (s) => (s.match(/\d+/g) ?? []).slice(0, 3).map(Number);
      const l = (c) => { c /= 255; return c <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4); };
      const L = ([r, g, bl]) => 0.2126 * l(r) + 0.7152 * l(g) + 0.0722 * l(bl);
      const cr = (a, b) => (Math.max(L(a), L(b)) + 0.05) / (Math.min(L(a), L(b)) + 0.05);
      const panel = document.querySelector(".panel");
      const fondo = parse(getComputedStyle(panel).backgroundColor);
      const filas = [];
      for (const sel of [".panel-titulo", ".panel-etiqueta", ".panel-valor", ".panel-campo", ".panel-select", ".panel-ritmo", ".panel-interruptor", ".panel-peligro", ".panel-cerrar", ".boton-panel"]) {
        const el = document.querySelector(sel);
        if (!el) continue;
        const cs = getComputedStyle(el);
        const bg = cs.backgroundColor === "rgba(0, 0, 0, 0)" ? fondo : parse(cs.backgroundColor);
        filas.push({ sel, color: cs.color, fondo: "rgb(" + bg.join(",") + ")", ratio: Math.round(cr(parse(cs.color), bg) * 100) / 100, fs: parseFloat(cs.fontSize), bold: Number(cs.fontWeight) >= 700 });
      }
      return filas;
    });
    await p.locator(".panel-cerrar").click();
  }

  if (solo === "todo" || solo === "opacidad") {
    await p.locator(".boton-panel").click();
    const sl = p.locator('.panel-fila[data-control="opacidad"] input');
    await sl.fill("0.35");
    await sl.dispatchEvent("change");
    await p.waitForTimeout(120);
    out.opacidad = await p.evaluate(() => ({
      sprite: getComputedStyle(document.querySelector(".sprite-vista")).opacity,
      panel: getComputedStyle(document.querySelector(".panel")).opacity,
    }));
    await sl.fill("1");
    await sl.dispatchEvent("change");
    await p.locator(".panel-cerrar").click();
  }

  if (solo === "todo" || solo === "reducido") {
    await p.emulateMedia({ reducedMotion: "reduce" });
    await p.reload({ waitUntil: "networkidle" });
    await p.waitForTimeout(400);
    out.reducido = {
      respiracion: await p.locator(".cuerpo").getAttribute("data-respiracion"),
      animacion: await p.evaluate(() => getComputedStyle(document.querySelector(".sprite-vista")).animationName),
    };
    await p.emulateMedia({ reducedMotion: "no-preference" });
    await p.reload({ waitUntil: "networkidle" });
    await p.waitForTimeout(400);
    out.respiraNormal = {
      respiracion: await p.locator(".cuerpo").getAttribute("data-respiracion"),
      animacion: await p.evaluate(() => getComputedStyle(document.querySelector(".sprite-vista")).animationName),
    };
  }

  if (solo === "todo" || solo === "ritmo") {
    out.ritmo = {};
    for (const ritmo of ["rapido", "normal", "lento"]) {
      await p.reload({ waitUntil: "networkidle" });
      await p.waitForTimeout(300);
      await p.locator(".boton-panel").click();
      await p.locator(`.panel-ritmo[data-ritmo="${ritmo}"]`).click();
      await p.waitForTimeout(100);
      await p.locator(".panel-cerrar").click();
      const t0 = Date.now();
      const ev0 = JSON.parse((await p.locator(".cuerpo").getAttribute("data-eventos")) || "{}");
      await p.waitForTimeout(4000);
      const ev1 = JSON.parse((await p.locator(".cuerpo").getAttribute("data-eventos")) || "{}");
      out.ritmo[ritmo] = { seg: Math.round((Date.now() - t0) / 100) / 10, delta: Object.fromEntries(Object.entries(ev1).map(([k, v]) => [k, v - (ev0[k] ?? 0)])) };
    }
  }

  if (solo === "verificacion") {
    // Regresión del parche `esAccionPuntual`: en demo el manifest crudo no trae `es_puntual`;
    // si el motor no lo deriva, parpadeo se dispara cada 240 ms (bug medido: 4 en 1 s).
    await p.reload({ waitUntil: "networkidle" });
    await p.waitForTimeout(300);
    const ev0 = JSON.parse((await p.locator(".cuerpo").getAttribute("data-eventos")) || "{}");
    await p.waitForTimeout(2000);
    const ev1 = JSON.parse((await p.locator(".cuerpo").getAttribute("data-eventos")) || "{}");
    const parpadeos = (ev1.parpadeo ?? 0) - (ev0.parpadeo ?? 0);
    out.verificacion = {
      parpadeos_2s_normal: parpadeos,
      ok: parpadeos <= 1 && (ev1.zanahoria ?? 0) - (ev0.zanahoria ?? 0) <= 1,
      controles: await p.locator(".panel-fila").count(),
    };
  }

  out.errores = errores;
  console.log(JSON.stringify(out, null, 1));
  await b.close();
  srv.cerrar();
}
main();
