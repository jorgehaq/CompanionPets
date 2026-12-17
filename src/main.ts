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

// Altura útil de pantalla simbólica en modo demo para escalar por proporción_alto (§8.4).
const ALTO_UTIL_DEMO = 1080;
const TOPE_ALTO = 0.7; // Q-09: 70 % del alto útil como máximo

// La ventana `principal` de tauri.conf.json es solo cascarón: la página real es la de cada instancia.
async function etiquetaVentana(): Promise<string> {
  if (!esTauri) return "demo";
  const { getCurrentWindow } = await import("@tauri-apps/api/window");
  return getCurrentWindow().label;
}

function idDeEtiqueta(etiqueta: string): string | null {
  return etiqueta.startsWith("mascota-") ? etiqueta.slice("mascota-".length) : null;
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
    ? window.innerHeight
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

  // Medida del dibujo que devuelve `abrir_panel` mientras el panel está abierto (null cerrado).
  let dibujoPanel: PanelDto | null = null;

  const ajustarDibujo = (): void => {
    const { ancho, alto } = medidasSprite(actual, pack, dibujoPanel);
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
      const panelEst = panel?.estado();
      void invocar("informar_runtime", {
        id: actual.id,
        datos: {
          accion_actual: est.accionActual,
          eventos: registro.contadores(),
          respiracion: est.respiracion,
          panel: panelEst ? { abierto: panelEst.abierto, controles: panelEst.controles } : null,
          rect_ventana: null,
          rect_dibujo: null,
          // Opacidad aplicada de verdad (computed style): el sprite la lleva, el panel siempre 1,0.
          opacidad_sprite: parseFloat(getComputedStyle(sprite).opacity) || 1,
          opacidad_panel: panel ? parseFloat(getComputedStyle(panel.elemento).opacity) || 1 : 1,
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
      const { ancho, alto } = medidasSprite(actual, pack, dibujoPanel);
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

  const aplicarPanel = (dto: PanelDto): void => {
    if (dto.abierto) {
      dibujoPanel = dto;
      raiz.setAttribute("data-panel-lado", dto.lado);
      raiz.setAttribute("data-panel-vertical", dto.vertical);
    } else {
      dibujoPanel = null;
      raiz.removeAttribute("data-panel-lado");
      raiz.removeAttribute("data-panel-vertical");
    }
    ajustarDibujo();
    motor.setTamano(dto.ancho, dto.alto);
  };

  type PuenteInstanciaConPanel = PuenteInstancia & { ajustarPanelAlto(alto: number): Promise<void> };
  const puentes: { instancia: PuenteInstanciaConPanel; panel: PuentePanel } = !esTauri
    ? { instancia: { ...puenteDemo(actual), ajustarPanelAlto: async () => {} }, panel: puentePanelDemo(actual) }
    : {
        instancia: {
          abrirPanel: async () => {
            const dto = await invocar<PanelDto>("abrir_panel", { id: actual.id });
            aplicarPanel(dto);
            return dto;
          },
          cerrarPanel: async () => {
            const dto = await invocar<PanelDto>("cerrar_panel", { id: actual.id });
            aplicarPanel(dto);
            return dto;
          },
          ajustarPanelAlto: async (alto) => {
            await invocar<PanelDto>("ajustar_panel_alto", { id: actual.id, alto });
          },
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
        },
        panel: {
          setNombre: (nombre) => invocar<Instancia>("set_nombre", { id: actual.id, nombre }),
          setPersonaje: (personaje) => invocar<Instancia>("set_personaje", { id: actual.id, personaje }),
          // El cascarón declara `rename_all = "snake_case"`: el argumento viaja como `tamano_cm`.
          setTamanoCm: (tamano_cm) =>
            invocar<{ tamano_cm: number; proporcion_alto: number }>("set_tamano_cm", { id: actual.id, tamano_cm }),
          setRitmo: (ritmo: Ritmo) => invocar<Instancia>("set_ritmo", { id: actual.id, ritmo }),
          setOpacidad: (opacidad) => invocar<Instancia>("set_opacidad", { id: actual.id, opacidad }),
          setSiempreEncima: (encima) => invocar<Instancia>("set_siempre_encima", { id: actual.id, encima }),
          quitar: async () => void (await invocar("quitar_instancia", { id: actual.id })),
        },
      };

  // El alto real del panel visible fija el de la ventana: así no hay scroll ni recorte.
  const medirPanel = (): void => {
    if (!esTauri || !panel || !panel.estaAbierto()) return;
    const alto = Math.round(panel.elemento.getBoundingClientRect().height);
    if (alto > 0) void puentes.instancia.ajustarPanelAlto(alto).catch(() => {});
  };

  const panel: ReturnType<typeof crearPanel> = crearPanel(mascota, {
    instancia: actual,
    packs,
    urlMiniatura: (p) => urlPack(p, p.miniatura ?? accionBase(p).sprite),
    puente: puentes.panel,
    alAplicar: (nueva) => {
      alAplicar(nueva);
      // Con el panel abierto, el cascarón pudo cambiar el tamaño; refresca su medida del dibujo.
      if (esTauri && dibujoPanel) medirPanel();
    },
    alQuitar,
    alCambiar: () => publicarRuntime(),
    alCerrar: () => {
      cuerpo.focus();
      void puentes.instancia.cerrarPanel().catch(() => {});
    },
    alMedir: medirPanel,
  });

  const abrirPanel = (): void => {
    // Oculto → medir alto real → el cascarón decide ubicación y redimensiona una vez → mostrar.
    panel.abrir({ oculto: true });
    const alto = Math.max(1, Math.round(panel.elemento.getBoundingClientRect().height));
    void (async () => {
      await puentes.instancia.abrirPanel();
      await puentes.instancia.ajustarPanelAlto(alto);
      panel.mostrar();
    })().catch(() => {});
  };
  cuerpo.addEventListener("contextmenu", (ev) => {
    ev.preventDefault();
    if (panel.estaAbierto()) panel.cerrar();
    else abrirPanel();
  });

  // `conectarGesto` ya llama al puente al hacer clic; aquí solo se pinta el panel.
  conectarGesto(cuerpo, puentes.instancia, () => panel.abrir());
  const consulta = esTauri ? (x: number, y: number) => invocar<boolean>("hit_test", { id: actual.id, x, y }) : null;
  conectarHitTest(cuerpo, consulta);

  // «Reducir animaciones» de Windows (prefers-reduced-motion) apaga solo la respiración (RF-024).
  if (typeof window.matchMedia === "function") {
    const mq = window.matchMedia("(prefers-reduced-motion: reduce)");
    mq.addEventListener?.("change", (ev) => motor.setReducido(ev.matches));
  }

  publicarRuntime();
  return { motor, cuerpo };
}

async function pintar(estado: EstadoCascaron, etiqueta: string): Promise<void> {
  await cargarConvertFileSrc();
  const app = document.getElementById("app");
  if (!app) return;
  app.replaceChildren();

  const raiz = document.createElement("div");
  raiz.className = esTauri ? "ventana-instancia" : "demo-escritorio";
  app.appendChild(raiz);

  const id = idDeEtiqueta(etiqueta);
  // Cada ventana es UNA instancia (D19): se busca la suya; en demo, la primera.
  const inst = id ? estado.config.instancias.find((i) => i.id === id) : estado.config.instancias[0];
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
