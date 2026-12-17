import "./estilos.css";
import { estadoDemo, puentePanelDemo, rutaSpriteDemo } from "./demo";
import { MotorAnimacion } from "./animacion";
import { crearRegistroEventos } from "./eventos";
import { conectarGesto, puenteDemo, type PuenteInstancia } from "./instancia";
import { conectarHitTest } from "./hit-test";
import { crearPanel, type PuentePanel } from "./panel";
import type { EstadoCascaron, Instancia, PackManifest, PanelDto, Ritmo } from "./tipos";

interface VentanaTauri {
  __TAURI_INTERNALS__?: unknown;
}

const esTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in (window as VentanaTauri);
// Handler vivo de `onResized`: se sustituye en cada montaje para no capturar estado obsoleto.
let alRedimensionar: (() => void) | null = null;
let resizedSuscrito = false;
let resizedSuscribiendo = false;

// Reenvío de la consola al archivo de log: en producción no hay devtools y el fallo del panel
// solo se ve por aquí (comando `log_ui` del cascarón).
const orig = { log: console.log, info: console.info, warn: console.warn, error: console.error, debug: console.debug };
const logUi = (nivel: string, args: unknown[]): void => {
  if (!esTauri) return;
  const mensaje = args
    .map((a) => (typeof a === "string" ? a : a instanceof Error ? a.message : JSON.stringify(a)))
    .join(" ");
  invocar("log_ui", { nivel, mensaje }).catch(() => {});
};
console.log = (...args: unknown[]) => { orig.log(...args); logUi("info", args); };
console.info = (...args: unknown[]) => { orig.info(...args); logUi("info", args); };
console.warn = (...args: unknown[]) => { orig.warn(...args); logUi("warn", args); };
console.error = (...args: unknown[]) => { orig.error(...args); logUi("error", args); };
console.debug = (...args: unknown[]) => { orig.debug(...args); logUi("debug", args); };

// Altura útil de pantalla simbólica en modo demo para escalar por proporción_alto (§8.4).
const ALTO_UTIL_DEMO = 1080;
const TOPE_ALTO = 0.7; // Q-09: 70 % del alto útil como máximo

// La ventana `principal` de tauri.conf.json es solo cascarón: la página real es la de cada instancia.
async function etiquetaVentana(): Promise<string> {
  if (!esTauri) return "demo";
  const { getCurrentWindow } = await import("@tauri-apps/api/window");
  return getCurrentWindow().label;
}

interface EtiquetaResuelta {
  tipo: "mascota" | "panel";
  id: string;
}

function idDeEtiqueta(etiqueta: string): EtiquetaResuelta | null {
  if (etiqueta.startsWith("mascota-")) return { tipo: "mascota", id: etiqueta.slice("mascota-".length) };
  if (etiqueta.startsWith("panel-")) return { tipo: "panel", id: etiqueta.slice("panel-".length) };
  return null; // `principal` y cualquier otra ventana no pintan nada
}

async function invocar<T>(comando: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(comando, args);
}

async function obtenerEstado(): Promise<EstadoCascaron> {
  if (!esTauri) return estadoDemo();
  return invocar<EstadoCascaron>("get_estado");
}

function accionBase(pack: PackManifest) {
  const base = pack.acciones.find((a) => a.es_base);
  if (!base) throw new Error(`el pack ${pack.id} no declara acción base`);
  return base;
}

function packDe(packId: string, packs: PackManifest[]): PackManifest {
  const pack = packs.find((p) => p.id === packId);
  if (!pack) throw new Error(`pack desconocido: ${packId}`);
  return pack;
}

function nombreVisible(inst: Instancia, pack: PackManifest): string {
  return inst.nombre ?? pack.nombre;
}

/** Píxeles del dibujo: en Tauri el alto del dibujo es el de la ventana, salvo con el panel abierto,
 *  que la ventana crece para el panel y el dibujo mantiene su medida propia (la del DTO). */
function medidasSprite(inst: Instancia, pack: PackManifest, dibujo: PanelDto | null): { ancho: number; alto: number } {
  const ratio = pack.tamano_nativo_px.base / pack.tamano_nativo_px.alto;
  if (esTauri && dibujo) return { ancho: dibujo.ancho, alto: dibujo.alto };
  const alto = esTauri
    ? document.documentElement.clientHeight || window.innerHeight
    : Math.round(Math.min(inst.proporcion_alto * ALTO_UTIL_DEMO, TOPE_ALTO * ALTO_UTIL_DEMO));
  return { ancho: Math.round(alto * ratio), alto };
}

function medidaReducida(): boolean {
  return typeof window.matchMedia === "function" && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

/** `convertFileSrc` de Tauri se captura en el primer import; en demo, la ruta servida por Vite. */
let convertFileSrc: ((ruta: string) => string) | null = null;
async function cargarConvertFileSrc(): Promise<void> {
  if (!esTauri || convertFileSrc) return;
  const core = await import("@tauri-apps/api/core");
  convertFileSrc = (ruta: string) => core.convertFileSrc(ruta);
}

function urlPack(pack: PackManifest, relativa: string): string {
  if (!esTauri) return rutaSpriteDemo(pack.id, relativa);
  const base = (pack.ruta ?? `packs/${pack.id}`).replace(/\\/g, "/");
  return convertFileSrc ? convertFileSrc(`${base}/${relativa}`) : `${base}/${relativa}`;
}

interface Montaje {
  motor: MotorAnimacion;
  cuerpo: HTMLElement;
}

function puentePanelTauri(id: string): PuentePanel {
  return {
    setNombre: (nombre) => invocar<Instancia>("set_nombre", { id, nombre }),
    setPersonaje: (personaje) => invocar<Instancia>("set_personaje", { id, personaje }),
    // El cascarón declara `rename_all = "snake_case"`: el argumento viaja como `tamano_cm`.
    setTamanoCm: (tamano_cm) =>
      invocar<{ tamano_cm: number; proporcion_alto: number }>("set_tamano_cm", { id, tamano_cm }),
    setRitmo: (ritmo: Ritmo) => invocar<Instancia>("set_ritmo", { id, ritmo }),
    setOpacidad: (opacidad) => invocar<Instancia>("set_opacidad", { id, opacidad }),
    setSiempreEncima: (encima) => invocar<Instancia>("set_siempre_encima", { id, encima }),
    quitar: async () => void (await invocar("quitar_instancia", { id })),
  };
}

/** Ventana `mascota-{id}`: solo el dibujo; el panel vive en su propia ventana (`panel-{id}`). */
async function montar(raiz: HTMLElement, instInicial: Instancia, packs: PackManifest[]): Promise<Montaje> {
  let actual = instInicial;
  let pack = packDe(actual.personaje, packs);

  const mascota = document.createElement("div");
  mascota.className = "mascota";
  mascota.style.setProperty("--opacidad-mascota", String(actual.opacidad));

  const cuerpo = document.createElement("div");
  cuerpo.className = "cuerpo";
  cuerpo.tabIndex = -1; // Esc devuelve el foco al personaje (RNF-ACCESIBILIDAD).
  cuerpo.dataset.instancia = actual.id;

  const sprite = document.createElement("div");
  sprite.className = "sprite-vista respira";
  sprite.setAttribute("role", "img");
  cuerpo.appendChild(sprite);
  mascota.appendChild(cuerpo);
  raiz.appendChild(mascota);

  const ajustarDibujo = (): void => {
    const { ancho, alto } = medidasSprite(actual, pack, null);
    sprite.style.setProperty("--ancho-pose", `${ancho}px`);
    sprite.style.setProperty("--alto-pose", `${alto}px`);
    sprite.style.width = `${ancho}px`;
    sprite.style.height = `${alto}px`;
    sprite.setAttribute("aria-label", nombreVisible(actual, pack));
    mascota.style.setProperty("--opacidad-mascota", String(actual.opacidad));
  };
  ajustarDibujo();

  const registro = crearRegistroEventos(cuerpo);
  let motor!: MotorAnimacion;
  let publicarPronto: number | null = null;
  const publicarRuntime = (): void => {
    if (!esTauri || publicarPronto !== null) return;
    publicarPronto = window.setTimeout(() => {
      publicarPronto = null;
      const est = motor.estado();
      void invocar("informar_runtime", {
        id: actual.id,
        datos: {
          accion_actual: est.accionActual,
          eventos: registro.contadores(),
          respiracion: est.respiracion,
          panel: null,
          rect_ventana: null,
          rect_dibujo: null,
          // Opacidad aplicada de verdad (computed style): el sprite la lleva, el panel siempre 1,0.
          opacidad_sprite: parseFloat(getComputedStyle(sprite).opacity) || 1,
          opacidad_panel: 1,
        },
      }).catch(() => {});
    }, 150);
  };
  motor = new MotorAnimacion(pack, sprite, actual.ritmo, medidaReducida(), {
    resolverUrl: (rel) => urlPack(pack, rel),
    alEvento: (accion) => {
      registro.registrar(accion);
      publicarRuntime();
    },
  });
  cuerpo.dataset.respiracion = motor.estado().respiracion ? "on" : "off";

  // En Tauri el dibujo se mide con el alto de la ventana: al redimensionar (cambiar cm), reescala.
  alRedimensionar = () => {
    ajustarDibujo();
    const m = medidasSprite(actual, pack, null);
    motor.setTamano(m.ancho, m.alto);
  };
  if (esTauri && !resizedSuscrito && !resizedSuscribiendo) {
    resizedSuscribiendo = true;
    void (async () => {
      const { getCurrentWindow } = await import("@tauri-apps/api/window");
      await getCurrentWindow().onResized(() => alRedimensionar?.());
      resizedSuscrito = true;
      resizedSuscribiendo = false;
    })();
  }

  const alAplicar = (nueva: Instancia): void => {
    // Se compara contra el pack montado, no contra `actual.personaje`: si no, un objeto mutado
    // en sitio (puente demo) daría el cambio por hecho sin recargar el sprite.
    const cambioPersonaje = nueva.personaje !== pack.id;
    actual = nueva;
    if (cambioPersonaje) {
      pack = packDe(nueva.personaje, packs);
      ajustarDibujo();
      motor.cambiarPersonaje(pack);
    } else {
      ajustarDibujo();
      const { ancho, alto } = medidasSprite(actual, pack, null);
      motor.setTamano(ancho, alto);
    }
    motor.setRitmo(actual.ritmo);
    motor.setReducido(medidaReducida());
    cuerpo.dataset.respiracion = motor.estado().respiracion ? "on" : "off";
  };

  const alQuitar = (): void => {
    motor.destruir();
    mascota.remove();
    if (raiz.querySelectorAll(".mascota").length === 0) {
      const vacio = document.createElement("p");
      vacio.className = "panel-nota";
      vacio.textContent = "Sin mascotas: añade una desde la bandeja.";
      raiz.appendChild(vacio);
    }
  };

  // El panel es otra ventana: el muñeco solo pide alternarlo y nunca cambia de tamaño ni de sitio.
  const alternarPanel = (): void => {
    console.info("[panel] clic -> alternar_panel", actual.id);
    void invocar<PanelDto>("alternar_panel", { id: actual.id })
      .then((r) => console.info("[panel] alternar_panel devolvió", JSON.stringify(r)))
      .catch((e) => console.error("alternar_panel", e));
  };

  const puenteInstancia: PuenteInstancia = esTauri
    ? {
        abrirPanel: () => invocar<PanelDto>("alternar_panel", { id: actual.id }),
        cerrarPanel: () => invocar<PanelDto>("alternar_panel", { id: actual.id }),
        setPosicion: async (x, y, monitor) => invocar<Instancia>("set_posicion", { id: actual.id, x, y, monitor }),
        iniciarArrastre: async () => void (await invocar("iniciar_arrastre", { id: actual.id })),
        soltarArrastre: async () => void (await invocar("soltar_arrastre", { id: actual.id })),
        poseActual: async () => {
          const { getCurrentWindow, currentMonitor } = await import("@tauri-apps/api/window");
          const ventana = getCurrentWindow();
          const pos = await ventana.outerPosition();
          const escala = await ventana.scaleFactor();
          const monitor = await currentMonitor();
          return { x: Math.round(pos.x / escala), y: Math.round(pos.y / escala), monitor: monitor?.name ?? "" };
        },
      }
    : puenteDemo(actual);

  // `conectarGesto` llama al puente al hacer clic (alterna el panel); en demo el panel aún no existe.
  let alClicPanel: () => void = () => {};
  conectarGesto(cuerpo, puenteInstancia, () => alClicPanel());
  cuerpo.addEventListener("contextmenu", (ev) => {
    ev.preventDefault();
    if (esTauri) alternarPanel();
  });
  const consulta = esTauri ? (x: number, y: number) => invocar<boolean>("hit_test", { id: actual.id, x, y }) : null;
  conectarHitTest(cuerpo, consulta);

  // «Reducir animaciones» de Windows (prefers-reduced-motion) apaga solo la respiración (RF-024).
  if (typeof window.matchMedia === "function") {
    const mq = window.matchMedia("(prefers-reduced-motion: reduce)");
    mq.addEventListener?.("change", (ev) => motor.setReducido(ev.matches));
  }

  publicarRuntime();

  if (esTauri) return { motor, cuerpo };

  // --- Modo demo (navegador): el panel sigue montado inline, sin cascarón ---
  const panel: ReturnType<typeof crearPanel> = crearPanel(mascota, {
    instancia: actual,
    packs,
    urlMiniatura: (p) => urlPack(p, p.miniatura ?? accionBase(p).sprite),
    puente: puentePanelDemo(actual),
    alAplicar,
    alQuitar,
    alCambiar: () => publicarRuntime(),
    alCerrar: () => cuerpo.focus(),
  });
  alClicPanel = () => panel.abrir();
  cuerpo.addEventListener("contextmenu", (ev) => {
    ev.preventDefault();
    if (panel.estaAbierto()) panel.cerrar();
    else panel.abrir();
  });
  return { motor, cuerpo };
}

/** Ventana `panel-{id}`: monta el panel como único contenido y ajusta a su ventana al tamaño real. */
function iniciarPanelSuelto(id: string, estado: EstadoCascaron): void {
  const app = document.getElementById("app");
  if (!app) return;
  app.replaceChildren();

  const host = document.createElement("div");
  host.className = "ventana-panel";
  app.appendChild(host);

  const inst = estado.config.instancias.find((i) => i.id === id);
  if (!inst) {
    const vacio = document.createElement("p");
    vacio.className = "panel-nota";
    vacio.textContent = "Sin mascotas: añade una desde la bandeja.";
    host.appendChild(vacio);
    return;
  }

  const packs = estado.packs_validos;
  let cerrado = false;
  const medir = (): { ancho: number; alto: number } | null => {
    if (cerrado) return null;
    const r = panel.elemento.getBoundingClientRect();
    const ancho = Math.round(r.width);
    const alto = Math.round(r.height);
    if (ancho > 0 && alto > 0) {
      void invocar<PanelDto>("ajustar_panel_alto", { id, ancho, alto }).catch(() => {});
      return { ancho, alto };
    }
    return null;
  };

  const panel: ReturnType<typeof crearPanel> = crearPanel(host, {
    instancia: inst,
    packs,
    urlMiniatura: (p) => urlPack(p, p.miniatura ?? accionBase(p).sprite),
    puente: puentePanelTauri(id),
    alAplicar: () => {},
    alQuitar: () => {},
    alCambiar: () => {},
    alCerrar: () => {
      cerrado = true;
      void invocar("cerrar_panel", { id }).catch(() => {});
    },
    alMedir: medir,
  });
  // Reuso: Rust reabre esta ventana viva con `eval`, sin recrear WebView2.
  const w = window as unknown as { __abrirPanel?: () => void };
  w.__abrirPanel = () => {
    cerrado = false; // reabrir tras un cierre con Esc/X no debe silenciar la medida
    panel.abrir();
    medir();
  };
  panel.abrir();
  console.info("[panel] montado id=", id, "medida=", JSON.stringify(medir()));
}

async function pintar(estado: EstadoCascaron, etiqueta: string): Promise<void> {
  await cargarConvertFileSrc();
  const app = document.getElementById("app");
  if (!app) return;
  app.replaceChildren();

  const resuelta = idDeEtiqueta(etiqueta);
  if (esTauri && resuelta?.tipo === "panel") {
    iniciarPanelSuelto(resuelta.id, estado);
    return;
  }

  const raiz = document.createElement("div");
  raiz.className = esTauri ? "ventana-instancia" : "demo-escritorio";
  app.appendChild(raiz);

  // Cada ventana es UNA instancia (D19): se busca la suya; en demo, la primera.
  const inst = resuelta ? estado.config.instancias.find((i) => i.id === resuelta.id) : estado.config.instancias[0];
  if (!inst) {
    const vacio = document.createElement("p");
    vacio.className = "panel-nota";
    vacio.textContent = "Sin mascotas: añade una desde la bandeja.";
    raiz.appendChild(vacio);
    return;
  }

  const { cuerpo } = await montar(raiz, inst, estado.packs_validos);
  if (!esTauri) {
    // En demo, `data-eventos` y `data-respiracion` ya viven en el cuerpo de la mascota.
    raiz.dataset.eventos = cuerpo.dataset.eventos ?? "{}";
  }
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
    const etiqueta = await etiquetaVentana();
    if (esTauri && idDeEtiqueta(etiqueta) === null) return; // ventana `principal` oculta de arranque
    const estado = await obtenerEstado();
    await pintar(estado, etiqueta);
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
