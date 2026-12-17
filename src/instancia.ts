// Gestos del cuerpo de la mascota (ficha 001, CA-001-5/6): clic corto abre el ⋮; moverse arrastra.
// El arrastre lo mueve el cascarón (`iniciar_arrastre` → sonda); al soltar se persiste x/y/monitor con `set_posicion`.

import type { Instancia, PanelDto } from "./tipos";

export const UMBRAL_CLIC_PX = 4;
export const UMBRAL_CLIC_MS = 250;

export interface PoseVentana {
  x: number;
  y: number;
  monitor: string;
}

/** Lo que `instancia.ts` necesita del cascarón; en modo demo se sustituye por una versión local. */
export interface PuenteInstancia {
  abrirPanel(): Promise<PanelDto | null>;
  cerrarPanel(): Promise<PanelDto | null>;
  setPosicion(x: number, y: number, monitor: string): Promise<Instancia>;
  iniciarArrastre(): Promise<void>;
  soltarArrastre(): Promise<void>;
  poseActual(): Promise<PoseVentana>;
}

export interface Gesto {
  inicioX: number;
  inicioY: number;
  inicioMs: number;
  arrastrando: boolean;
}

/** Clic = soltar con ≤ 4 px de desplazamiento y ≤ 250 ms (Q-07). */
export function esClic(gesto: Gesto, x: number, y: number, ahora: number): boolean {
  return Math.hypot(x - gesto.inicioX, y - gesto.inicioY) <= UMBRAL_CLIC_PX && ahora - gesto.inicioMs <= UMBRAL_CLIC_MS;
}

/** Decisión al soltar: «arrastre» si ya se arrastró, «clic» si cumple el umbral, «mover» si no. */
export function decidirAlSoltar(gesto: Gesto, x: number, y: number, ahora: number): "arrastre" | "clic" | "mover" {
  if (gesto.arrastrando) return "arrastre";
  if (esClic(gesto, x, y, ahora)) return "clic";
  if (Math.hypot(x - gesto.inicioX, y - gesto.inicioY) > UMBRAL_CLIC_PX) return "mover";
  return "arrastre";
}

/** Conecta los gestos sobre la superficie del cuerpo (no el panel) y alterna `arrastrando` para el CSS. */
export function conectarGesto(
  superficie: HTMLElement,
  puente: PuenteInstancia,
  alAbrirPanel: () => void
): () => void {
  let gesto: Gesto | null = null;

  const iniciarArrastre = async (actual: Gesto): Promise<void> => {
    if (actual.arrastrando) return;
    actual.arrastrando = true;
    superficie.classList.add("arrastrando");
    try {
      await puente.iniciarArrastre();
    } catch {
      actual.arrastrando = false;
      superficie.classList.remove("arrastrando");
    }
  };

  const alBajar = (ev: PointerEvent): void => {
    if (ev.button !== 0) return;
    gesto = { inicioX: ev.clientX, inicioY: ev.clientY, inicioMs: performance.now(), arrastrando: false };
    superficie.setPointerCapture?.(ev.pointerId);
  };

  const alMover = (ev: PointerEvent): void => {
    if (!gesto || gesto.arrastrando) return;
    const dx = ev.clientX - gesto.inicioX;
    const dy = ev.clientY - gesto.inicioY;
    // Más de 4 px de movimiento es arrastre, sin esperar a conocer el tiempo total (Q-07 +4 px).
    if (Math.hypot(dx, dy) > UMBRAL_CLIC_PX) void iniciarArrastre(gesto);
  };

  const alSoltar = async (ev: PointerEvent): Promise<void> => {
    if (!gesto) return;
    const actual = gesto;
    gesto = null;
    superficie.classList.remove("arrastrando");
    superficie.releasePointerCapture?.(ev.pointerId);
    const decision = decidirAlSoltar(actual, ev.clientX, ev.clientY, performance.now());
    if (decision === "arrastre") {
      await puente.soltarArrastre().catch(() => {});
      try {
        const pose = await puente.poseActual();
        await puente.setPosicion(pose.x, pose.y, pose.monitor);
      } catch {
        // Un fallo al persistir no rompe la sesión: la posición queda en memoria (§8.1).
      }
      return;
    }
    if (decision === "clic") {
      await puente.abrirPanel();
      alAbrirPanel();
    }
  };

  const alCancelar = (): void => {
    const era = gesto?.arrastrando === true;
    gesto = null;
    superficie.classList.remove("arrastrando");
    if (era) void puente.soltarArrastre().catch(() => {});
  };

  superficie.addEventListener("pointerdown", alBajar);
  superficie.addEventListener("pointermove", alMover);
  superficie.addEventListener("pointerup", (ev) => void alSoltar(ev));
  superficie.addEventListener("pointercancel", alCancelar);

  return () => {
    superficie.removeEventListener("pointerdown", alBajar);
    superficie.removeEventListener("pointermove", alMover);
    superficie.removeEventListener("pointercancel", alCancelar);
  };
}

/** Puente local para el modo demo en navegador (sin Tauri). */
export function puenteDemo(inst: Instancia): PuenteInstancia {
  return {
    abrirPanel: async () => null,
    cerrarPanel: async () => null,
    setPosicion: async (x, y, monitor) => ({ ...inst, x, y, monitor }),
    iniciarArrastre: async () => {},
    soltarArrastre: async () => {},
    poseActual: async () => ({ x: inst.x, y: inst.y, monitor: inst.monitor }),
  };
}
