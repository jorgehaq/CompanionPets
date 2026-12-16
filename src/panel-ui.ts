// Construcción DOM del panel ⋮ (ficha 003, §9.2): los siete controles en orden, sus etiquetas
// y el pintado de valores. La lógica de intención/estado vive en `panel.ts`.

import type { IdControl } from "./panel-tipos";

export interface RefsPanel {
  seccion: HTMLElement;
  titulo: HTMLElement;
  cerrarBtn: HTMLButtonElement;
  errorEl: HTMLParagraphElement;
  inputNombre: HTMLInputElement;
  selectPersonaje: HTMLSelectElement;
  miniatura: HTMLImageElement;
  sliderTamano: HTMLInputElement;
  salidaTamano: HTMLOutputElement;
  botonesPreset: HTMLButtonElement[];
  botonesRitmo: HTMLButtonElement[];
  sliderOpacidad: HTMLInputElement;
  salidaOpacidad: HTMLOutputElement;
  interruptor: HTMLButtonElement;
  btnQuitar: HTMLButtonElement;
  confirmacion: HTMLElement;
  pregunta: HTMLParagraphElement;
  btnConfirmar: HTMLButtonElement;
  btnCancelar: HTMLButtonElement;
}

export interface DatosPintado {
  id: string;
  titulo: string;
  nombre: string | null;
  nombrePack: string;
  personajeId: string;
  packs: { id: string; nombre: string }[];
  miniaturaUrl: string;
  tamanoCm: number;
  ritmo: string;
  opacidad: number;
  siempreEncima: boolean;
}

const RITMOS: { valor: string; etiqueta: string }[] = [
  { valor: "lento", etiqueta: "Lento" },
  { valor: "normal", etiqueta: "Normal" },
  { valor: "rapido", etiqueta: "Rápido" },
];
export const PRESETS_CM = [5, 10, 20];
export const RITMOS_PANEL = RITMOS;

export function formatoCm(cm: number): string {
  return `${Math.round(cm)} cm`;
}

export function formatoOpacidad(op: number): string {
  return op.toFixed(2);
}

export function construirPanel(uid: string, etiquetaFila: (id: IdControl, etiqueta: string) => HTMLElement): RefsPanel {
  const seccion = document.createElement("section");
  seccion.className = "panel";
  seccion.id = `panel-${uid}`;
  seccion.setAttribute("role", "dialog");
  seccion.hidden = true;

  const fila = (id: IdControl, etiqueta: string): HTMLElement => {
    const cont = etiquetaFila(id, etiqueta);
    seccion.appendChild(cont);
    return cont;
  };

  const cabecera = document.createElement("div");
  cabecera.className = "panel-cabecera";
  const titulo = document.createElement("h1");
  titulo.className = "panel-titulo";
  const cerrarBtn = document.createElement("button");
  cerrarBtn.type = "button";
  cerrarBtn.className = "panel-cerrar";
  cerrarBtn.setAttribute("aria-label", "Cerrar panel (Esc)");
  cerrarBtn.textContent = "Esc";
  cabecera.append(titulo, cerrarBtn);
  seccion.appendChild(cabecera);

  const errorEl = document.createElement("p");
  errorEl.className = "panel-error";
  errorEl.setAttribute("role", "alert");
  errorEl.hidden = true;
  seccion.appendChild(errorEl);

  // 1 · Nombre (campo de texto, ≤ 40 caracteres; vacío → null muestra el nombre del pack)
  const fNombre = fila("nombre", "Nombre");
  const inputNombre = document.createElement("input");
  inputNombre.type = "text";
  inputNombre.maxLength = 40;
  inputNombre.className = "panel-campo";
  inputNombre.id = `ctl-${uid}-nombre`;
  inputNombre.setAttribute("aria-labelledby", `lbl-${uid}-nombre`);
  fNombre.appendChild(inputNombre);

  // 2 · Personaje (selector con miniatura de los packs válidos)
  const fPersonaje = fila("personaje", "Personaje");
  const selectPersonaje = document.createElement("select");
  selectPersonaje.className = "panel-select";
  selectPersonaje.id = `ctl-${uid}-personaje`;
  selectPersonaje.setAttribute("aria-labelledby", `lbl-${uid}-personaje`);
  const miniatura = document.createElement("img");
  miniatura.className = "panel-miniatura";
  miniatura.alt = "";
  miniatura.setAttribute("aria-hidden", "true");
  fPersonaje.append(selectPersonaje, miniatura);

  // 3 · Tamaño (slider 5–20 paso 1 + presets 5·10·20; el valor se anuncia en cm como texto)
  const fTamano = fila("tamano_cm", "Tamaño");
  const salidaTamano = document.createElement("output");
  salidaTamano.className = "panel-valor";
  salidaTamano.setAttribute("for", `ctl-${uid}-tamano`);
  fTamano.appendChild(salidaTamano);
  const sliderTamano = document.createElement("input");
  sliderTamano.type = "range";
  sliderTamano.min = "5";
  sliderTamano.max = "20";
  sliderTamano.step = "1";
  sliderTamano.id = `ctl-${uid}-tamano`;
  sliderTamano.className = "panel-slider";
  sliderTamano.setAttribute("aria-labelledby", `lbl-${uid}-tamano`);
  fTamano.appendChild(sliderTamano);
  const presets = document.createElement("div");
  presets.className = "panel-presets";
  const botonesPreset: HTMLButtonElement[] = [];
  for (const cm of PRESETS_CM) {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "panel-preset";
    b.textContent = `${cm} cm`;
    b.dataset.cm = String(cm);
    presets.appendChild(b);
    botonesPreset.push(b);
  }
  fTamano.appendChild(presets);

  // 4 · Ritmo (segmentado Lento · Normal · Rápido)
  const fRitmo = fila("ritmo", "Ritmo");
  const grupo = document.createElement("div");
  grupo.className = "panel-segmentado";
  grupo.setAttribute("role", "radiogroup");
  grupo.setAttribute("aria-labelledby", `lbl-${uid}-ritmo`);
  const botonesRitmo: HTMLButtonElement[] = [];
  for (const r of RITMOS) {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "panel-ritmo";
    b.setAttribute("role", "radio");
    b.dataset.ritmo = r.valor;
    b.textContent = r.etiqueta;
    grupo.appendChild(b);
    botonesRitmo.push(b);
  }
  fRitmo.appendChild(grupo);

  // 5 · Opacidad (slider 0,3–1,0 paso 0,05; solo el personaje, nunca el panel)
  const fOpacidad = fila("opacidad", "Opacidad");
  const salidaOpacidad = document.createElement("output");
  salidaOpacidad.className = "panel-valor";
  salidaOpacidad.setAttribute("for", `ctl-${uid}-opacidad`);
  fOpacidad.appendChild(salidaOpacidad);
  const sliderOpacidad = document.createElement("input");
  sliderOpacidad.type = "range";
  sliderOpacidad.min = "0.3";
  sliderOpacidad.max = "1";
  sliderOpacidad.step = "0.05";
  sliderOpacidad.id = `ctl-${uid}-opacidad`;
  sliderOpacidad.className = "panel-slider";
  sliderOpacidad.setAttribute("aria-labelledby", `lbl-${uid}-opacidad`);
  fOpacidad.appendChild(sliderOpacidad);

  // 6 · Siempre encima (interruptor con texto de estado, no solo color)
  const fEncima = fila("siempre_encima", "Siempre encima");
  const interruptor = document.createElement("button");
  interruptor.type = "button";
  interruptor.className = "panel-interruptor";
  interruptor.setAttribute("role", "switch");
  interruptor.setAttribute("aria-labelledby", `lbl-${uid}-encima`);
  fEncima.appendChild(interruptor);

  // 7 · Quitar esta mascota (confirmación DENTRO del panel: dos botones Quitar / Cancelar)
  const fQuitar = fila("quitar", "Quitar esta mascota");
  const btnQuitar = document.createElement("button");
  btnQuitar.type = "button";
  btnQuitar.className = "panel-peligro";
  btnQuitar.setAttribute("aria-labelledby", `lbl-${uid}-quitar`);
  btnQuitar.textContent = "Quitar esta mascota";
  const confirmacion = document.createElement("div");
  confirmacion.className = "panel-confirmacion";
  confirmacion.hidden = true;
  const pregunta = document.createElement("p");
  pregunta.className = "panel-confirmacion-texto";
  const acciones = document.createElement("div");
  acciones.className = "panel-confirmacion-acciones";
  const btnConfirmar = document.createElement("button");
  btnConfirmar.type = "button";
  btnConfirmar.className = "panel-peligro";
  btnConfirmar.textContent = "Quitar";
  const btnCancelar = document.createElement("button");
  btnCancelar.type = "button";
  btnCancelar.textContent = "Cancelar";
  acciones.append(btnConfirmar, btnCancelar);
  confirmacion.append(pregunta, acciones);
  fQuitar.append(btnQuitar, confirmacion);

  return {
    seccion,
    titulo,
    cerrarBtn,
    errorEl,
    inputNombre,
    selectPersonaje,
    miniatura,
    sliderTamano,
    salidaTamano,
    botonesPreset,
    botonesRitmo,
    sliderOpacidad,
    salidaOpacidad,
    interruptor,
    btnQuitar,
    confirmacion,
    pregunta,
    btnConfirmar,
    btnCancelar,
  };
}

/** Pinta el estado que devolvió el cascarón (nunca el que pidió el frontend). */
export function pintarPanel(r: RefsPanel, d: DatosPintado): void {
  r.titulo.textContent = d.titulo;
  r.pregunta.textContent = `¿Quitar ${d.titulo}? Se borra su fila y no se toca ninguna otra.`;
  r.btnQuitar.setAttribute("aria-label", `Quitar ${d.titulo}`);
  r.inputNombre.placeholder = d.nombrePack;
  if (document.activeElement !== r.inputNombre) r.inputNombre.value = d.nombre ?? "";

  const opciones = r.selectPersonaje.options;
  if (opciones.length !== d.packs.length) {
    r.selectPersonaje.replaceChildren();
    for (const p of d.packs) {
      const opt = document.createElement("option");
      opt.value = p.id;
      opt.textContent = `${p.nombre} (${p.id})`;
      r.selectPersonaje.appendChild(opt);
    }
  }
  r.selectPersonaje.value = d.personajeId;
  r.miniatura.src = d.miniaturaUrl;

  r.salidaTamano.textContent = formatoCm(d.tamanoCm);
  r.sliderTamano.value = String(Math.round(d.tamanoCm));
  r.sliderTamano.setAttribute("aria-valuetext", formatoCm(d.tamanoCm));
  for (const b of r.botonesPreset) {
    b.setAttribute("aria-pressed", String(Number(b.dataset.cm) === Math.round(d.tamanoCm)));
  }

  for (const b of r.botonesRitmo) {
    const r_ = RITMOS.find((x) => x.valor === b.dataset.ritmo);
    const activo = b.dataset.ritmo === d.ritmo;
    b.setAttribute("aria-checked", String(activo));
    b.setAttribute("aria-label", `${r_?.etiqueta ?? ""}${activo ? " (activo)" : ""}`);
    b.title = activo ? `${r_?.etiqueta}: activo` : `Poner ritmo ${r_?.etiqueta}`;
  }

  r.salidaOpacidad.textContent = formatoOpacidad(d.opacidad);
  r.sliderOpacidad.value = String(d.opacidad);
  r.sliderOpacidad.setAttribute("aria-valuetext", formatoOpacidad(d.opacidad));

  r.interruptor.setAttribute("aria-checked", String(d.siempreEncima));
  r.interruptor.textContent = d.siempreEncima ? "Activado" : "Desactivado";
  r.interruptor.title = d.siempreEncima ? "La mascota queda encima" : "La mascota queda detrás";
}
