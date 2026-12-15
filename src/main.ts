import "./estilos.css";
import { estadoDemo, rutaSpriteDemo } from "./demo";
import type { Accion, EstadoCascaron, Instancia, PackManifest } from "./tipos";

interface VentanaTauri {
  __TAURI_INTERNALS__?: unknown;
}

const esTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in (window as VentanaTauri);

// Altura útil de pantalla simbólica en modo demo para escalar por proporción_alto (§8.4).
const ALTO_UTIL_DEMO = 1080;
const TOPE_ALTO = 0.7; // Q-09: 70 % del alto útil como máximo

async function obtenerEstado(): Promise<EstadoCascaron> {
  if (!esTauri) return estadoDemo();
  // Import diferido: el bundle de navegador (modo demo) no toca la API de Tauri.
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<EstadoCascaron>("get_estado");
}

function accionBase(pack: PackManifest): Accion {
  const base = pack.acciones.find((a) => a.es_base);
  if (!base) throw new Error(`el pack ${pack.id} no declara acción base`);
  return base;
}

function packDe(packId: string, estado: EstadoCascaron): PackManifest {
  const pack = estado.packs_validos.find((p) => p.id === packId);
  if (!pack) throw new Error(`pack desconocido: ${packId}`);
  return pack;
}

function urlSprite(pack: PackManifest, sprite: string): string {
  // En demo el pack vive bajo ./packs/ servido por Vite; en Tauri lo resolverá el lote 2.
  void pack;
  return rutaSpriteDemo(sprite);
}

function escaparHtml(texto: string): string {
  return texto
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function nombreVisible(inst: Instancia, pack: PackManifest): string {
  return inst.nombre ?? pack.nombre;
}

function altoPx(inst: Instancia): number {
  const util = esTauri ? window.innerHeight : ALTO_UTIL_DEMO;
  const alto = inst.proporcion_alto * util;
  return Math.round(Math.min(alto, TOPE_ALTO * util));
}

function montarMascota(inst: Instancia, pack: PackManifest): HTMLElement {
  const base = accionBase(pack);
  const alto = altoPx(inst);
  const anchoPose = Math.round(alto * (pack.tamano_nativo_px.base / pack.tamano_nativo_px.alto));
  const anchoTotal = anchoPose * base.frames;

  const mascota = document.createElement("div");
  mascota.className = "mascota";
  mascota.style.setProperty("--opacidad-mascota", String(inst.opacidad));

  const sprite = document.createElement("div");
  sprite.className = "sprite-vista respira";
  sprite.setAttribute("role", "img");
  sprite.setAttribute("aria-label", nombreVisible(inst, pack));
  sprite.style.width = `${anchoPose}px`;
  sprite.style.height = `${alto}px`;
  sprite.style.backgroundImage = `url("${urlSprite(pack, base.sprite)}")`;
  sprite.style.backgroundSize = `${anchoTotal}px ${alto}px`;
  if (pack.personalidad.respiracion.activa) {
    sprite.style.setProperty("--respira-periodo", `${pack.personalidad.respiracion.periodo_s}s`);
    sprite.style.setProperty("--respira-amplitud", `${pack.personalidad.respiracion.amplitud_px}px`);
  } else {
    sprite.classList.remove("respira");
  }

  mascota.appendChild(sprite);
  mascota.appendChild(botonPanel(inst, pack));
  mascota.appendChild(panel(inst, pack));
  return mascota;
}

function botonPanel(inst: Instancia, pack: PackManifest): HTMLButtonElement {
  const boton = document.createElement("button");
  boton.type = "button";
  boton.className = "boton-panel";
  boton.setAttribute("aria-label", `Abrir panel de ${nombreVisible(inst, pack)}`);
  boton.setAttribute("aria-expanded", "false");
  boton.setAttribute("aria-controls", `panel-${inst.id}`);
  boton.textContent = "⋮";
  return boton;
}

function panel(inst: Instancia, pack: PackManifest): HTMLElement {
  const el = document.createElement("section");
  el.className = "panel";
  el.id = `panel-${inst.id}`;
  el.setAttribute("aria-label", `Panel de ${nombreVisible(inst, pack)}`);
  el.hidden = true;
  el.innerHTML = `
    <div class="panel-cabecera">
      <h1 class="panel-titulo">${escaparHtml(nombreVisible(inst, pack))}</h1>
      <button type="button" class="panel-cerrar" aria-label="Cerrar panel">Esc</button>
    </div>
    <div class="panel-fila">
      <span class="panel-etiqueta">Personaje</span>
      <span class="panel-valor">${escaparHtml(pack.nombre)} (${escaparHtml(pack.id)})</span>
    </div>
    <div class="panel-fila">
      <span class="panel-etiqueta">Tamaño</span>
      <span class="panel-valor">${inst.tamano_cm} cm · ${Math.round(inst.proporcion_alto * 100)} %</span>
    </div>
    <div class="panel-fila">
      <span class="panel-etiqueta">Ritmo</span>
      <span class="panel-valor">${escaparHtml(inst.ritmo)}</span>
    </div>
    <div class="panel-fila">
      <span class="panel-etiqueta">Opacidad</span>
      <span class="panel-valor">${inst.opacidad.toFixed(2)}</span>
    </div>
    <p class="panel-nota">Controles editables y persistencia: lotes 2–3.</p>
  `;
  return el;
}

function conectarPanel(mascota: HTMLElement): void {
  const boton = mascota.querySelector<HTMLButtonElement>(".boton-panel");
  const panelEl = mascota.querySelector<HTMLElement>(".panel");
  const cerrar = mascota.querySelector<HTMLButtonElement>(".panel-cerrar");
  if (!boton || !panelEl || !cerrar) return;

  const abrir = (abierto: boolean): void => {
    panelEl.hidden = !abierto;
    boton.setAttribute("aria-expanded", String(abierto));
    boton.setAttribute("aria-label", abierto ? "Cerrar panel" : "Abrir panel");
    if (abierto) cerrar.focus();
    else boton.focus();
  };

  boton.addEventListener("click", () => abrir(panelEl.hidden));
  cerrar.addEventListener("click", () => abrir(false));
  document.addEventListener("keydown", (ev) => {
    if (ev.key === "Escape" && !panelEl.hidden) abrir(false);
  });
}

function pintar(estado: EstadoCascaron): void {
  const app = document.getElementById("app");
  if (!app) return;
  app.replaceChildren();

  const raiz = document.createElement("div");
  raiz.className = esTauri ? "ventana-instancia" : "demo-escritorio";
  app.appendChild(raiz);

  const inst = estado.config.instancias[0];
  if (!inst) {
    const vacio = document.createElement("p");
    vacio.className = "panel-nota";
    vacio.textContent = "Sin mascotas: añade una desde la bandeja.";
    raiz.appendChild(vacio);
    return;
  }

  const pack = packDe(inst.personaje, estado);
  const mascota = montarMascota(inst, pack);
  conectarPanel(mascota);
  raiz.appendChild(mascota);
}

async function arrancar(): Promise<void> {
  const app = document.getElementById("app");
  if (app) {
    const cargando = document.createElement("span");
    cargando.className = "cargando";
    cargando.textContent = "preparando";
    app.appendChild(cargando);
  }
  try {
    const estado = await obtenerEstado();
    pintar(estado);
  } catch (err) {
    if (!app) return;
    app.replaceChildren();
    const p = document.createElement("p");
    p.className = "panel-error";
    p.textContent = `No se pudo leer el estado de la app: ${err instanceof Error ? err.message : String(err)}. Cierra y vuelve a abrir CompanionPets.`;
    app.appendChild(p);
  }
}

void arrancar();
