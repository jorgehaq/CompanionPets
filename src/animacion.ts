// Motor de acciones genéricas por instancia (ficha 002): el pack declara, el motor reproduce.
// Temporizadores `setTimeout` aleatorios; frames por Web Animations/CSS; respiración por CSS.

import { animarFrames, duracionAccion } from "./animacion-frames";
import type { Accion, PackManifest, Ritmo } from "./tipos";

// Decisión #14 del índice: el ritmo escala solo los intervalos, nunca la duración por frame.
export const FACTOR_RITMO: Record<Ritmo, number> = { lento: 2, normal: 1, rapido: 0.5 };

export interface EstadoAnimacion {
  accionActual: string;
  eventos: Record<string, number>;
  respiracion: boolean;
}

export interface OpcionesMotor {
  /** URL final del sprite relativo a la carpeta del pack (Tauri usa convertFileSrc; demo usa ./packs/). */
  resolverUrl: (sprite: string) => string;
  /** Aviso de cada disparo de acción (para `eventos.ts` y `medir.ps1 -Que eventos`). */
  alEvento?: (accion: string) => void;
}

interface CapaLoop {
  accion: Accion;
  el: HTMLDivElement;
}

function aleatorio(min: number, max: number): number {
  return min + Math.random() * Math.max(0, max - min);
}

/** Puntual = `tipo: "puntual"` con ambos rangos; sin el flag (manifest crudo en demo) se deriva igual que `packs-core`. */
export function esAccionPuntual(accion: Accion): boolean {
  if (typeof accion.es_puntual === "boolean") return accion.es_puntual;
  return accion.tipo === "puntual" && accion.cada_min_s != null && accion.cada_max_s != null;
}

export class MotorAnimacion {
  private manifest: PackManifest;
  private raiz: HTMLElement;
  private ritmo: Ritmo;
  private reducido: boolean;
  private opciones: OpcionesMotor;
  private base!: Accion;
  private capaBase: HTMLDivElement | null = null;
  private capasLoop: CapaLoop[] = [];
  private precargadas: HTMLImageElement[] = [];
  private temporizadores = new Map<string, number>();
  private cicloLoop = new Map<string, number>();
  private timerFin: number | null = null;
  private cola: Accion[] = [];
  private enCurso: string | null = null;
  private eventos: Record<string, number> = {};
  private animaciones: Animation[] = [];
  private oculto = false;
  private anchoPose = 0;
  private altoPose = 0;
  private alVisibilidad: () => void;

  constructor(manifest: PackManifest, raiz: HTMLElement, ritmo: Ritmo, reducido: boolean, opciones: OpcionesMotor) {
    this.manifest = manifest;
    this.raiz = raiz;
    this.ritmo = ritmo;
    this.reducido = reducido;
    this.opciones = opciones;
    this.alVisibilidad = () => this.visibilidadCambio();
    document.addEventListener("visibilitychange", this.alVisibilidad);
    this.leerTamano();
    this.iniciar();
  }

  // ---------- Ciclo de vida ----------

  private leerTamano(): void {
    const ancho = parseFloat(this.raiz.style.getPropertyValue("--ancho-pose"));
    const alto = parseFloat(this.raiz.style.getPropertyValue("--alto-pose"));
    this.anchoPose = Number.isFinite(ancho) && ancho > 0 ? ancho : this.raiz.clientWidth || 160;
    this.altoPose = Number.isFinite(alto) && alto > 0 ? alto : this.raiz.clientHeight || 300;
  }

  private iniciar(): void {
    const base = this.manifest.acciones.find((a) => a.es_base) ?? this.manifest.acciones[0];
    if (!base) throw new Error(`el pack ${this.manifest.id} no declara acciones`);
    this.base = base;

    const res = this.manifest.personalidad?.respiracion;
    if (res) {
      this.raiz.style.setProperty("--respira-periodo", `${res.periodo_s}s`);
      this.raiz.style.setProperty("--respira-amplitud", `${res.amplitud_px}px`);
    }
    this.aplicarRespiracion();

    this.capaBase = document.createElement("div");
    this.capaBase.className = "capa capa-base";
    this.raiz.appendChild(this.capaBase);

    // `loop` que no es base: capa superpuesta que corre mientras la instancia está en base.
    for (const accion of this.manifest.acciones) {
      if (accion.es_base || esAccionPuntual(accion)) continue;
      const el = document.createElement("div");
      el.className = "capa capa-loop";
      el.hidden = true;
      this.aplicarFondo(el, accion);
      this.raiz.appendChild(el);
      this.capasLoop.push({ accion, el });
    }

    // Precarga de sprites: el cambio a parpadeo.png no debe pintar un frame vacío.
    for (const a of this.manifest.acciones) {
      const img = new Image();
      img.src = this.urlDe(a.sprite);
      img.decode?.().catch(() => {});
      this.precargadas.push(img);
    }
    this.mostrarBase();
    for (const a of this.manifest.acciones) {
      if (esAccionPuntual(a) && !a.es_base) this.programar(a);
    }
    for (const capa of this.capasLoop) this.programarCicloLoop(capa.accion);
  }

  private urlDe(sprite: string): string {
    return this.opciones.resolverUrl(sprite);
  }

  private aplicarFondo(el: HTMLElement, accion: Accion): void {
    el.style.width = `${this.anchoPose}px`;
    el.style.height = `${this.altoPose}px`;
    el.style.backgroundImage = `url("${this.urlDe(accion.sprite)}")`;
    el.style.backgroundSize = `${this.anchoPose * Math.max(1, accion.frames)}px ${this.altoPose}px`;
    el.style.backgroundPosition = "0 0";
  }

  // ---------- Base, respiración y loops ----------

  private respiracionActiva(): boolean {
    return !this.reducido && this.manifest.personalidad?.respiracion?.activa !== false;
  }

  private aplicarRespiracion(): void {
    this.raiz.dataset.respiracion = this.respiracionActiva() ? "on" : "off";
  }

  private cancelarAnimaciones(): void {
    for (const a of this.animaciones) {
      try {
        a.cancel();
      } catch {
        // ya terminada
      }
    }
    this.animaciones = [];
  }

  private mostrarBase(): void {
    this.enCurso = null;
    this.cancelarAnimaciones();
    if (!this.capaBase) return;
    this.aplicarFondo(this.capaBase, this.base);
    if (this.base.frames > 1 && this.base.duracion_frame_ms > 0) {
      this.animarCiclo(this.capaBase, this.base);
    }
    for (const capa of this.capasLoop) {
      capa.el.hidden = false;
      this.aplicarFondo(capa.el, capa.accion);
      if (capa.accion.frames > 1 && capa.accion.duracion_frame_ms > 0) this.animarCiclo(capa.el, capa.accion);
    }
  }

  private animarCiclo(el: HTMLElement, accion: Accion): void {
    const anim = animarFrames(
      el,
      { frames: accion.frames, duracionFrameMs: accion.duracion_frame_ms, veces: 1, anchoPose: this.anchoPose, altoPose: this.altoPose },
      Infinity
    );
    if (anim) this.animaciones.push(anim);
  }

  private programarCicloLoop(accion: Accion): void {
    if (accion.frames <= 1 || accion.duracion_frame_ms <= 0) return;
    const periodo = accion.frames * accion.duracion_frame_ms;
    const disparar = (): void => {
      if (this.oculto) return;
      this.registrarEvento(accion.id);
      this.cicloLoop.set(accion.id, window.setTimeout(disparar, periodo));
    };
    this.cicloLoop.set(accion.id, window.setTimeout(disparar, periodo));
  }

  // ---------- Acciones puntuales ----------

  private programar(accion: Accion): void {
    const previo = this.temporizadores.get(accion.id);
    if (previo !== undefined) window.clearTimeout(previo);
    const min = Math.min(accion.cada_min_s ?? 0, accion.cada_max_s ?? accion.cada_min_s ?? 0);
    const max = Math.max(accion.cada_min_s ?? 0, accion.cada_max_s ?? accion.cada_min_s ?? 0);
    const segundos = aleatorio(min, max) * FACTOR_RITMO[this.ritmo];
    const id = window.setTimeout(() => {
      this.temporizadores.delete(accion.id);
      if (this.oculto) {
        this.programar(accion);
        return;
      }
      if (this.enCurso) {
        this.cola.push(accion);
        return;
      }
      this.iniciarAccion(accion);
    }, Math.max(1, Math.round(segundos * 1000)));
    this.temporizadores.set(accion.id, id);
  }

  private registrarEvento(accionId: string): void {
    this.eventos[accionId] = (this.eventos[accionId] ?? 0) + 1;
    try {
      this.opciones.alEvento?.(accionId);
    } catch {
      // el contador interno ya quedó actualizado
    }
  }

  private iniciarAccion(accion: Accion): void {
    this.enCurso = accion.id;
    this.registrarEvento(accion.id);
    for (const capa of this.capasLoop) capa.el.hidden = true;
    this.cancelarAnimaciones();
    if (!this.capaBase) return;
    this.aplicarFondo(this.capaBase, accion);
    const op = {
      frames: accion.frames,
      duracionFrameMs: accion.duracion_frame_ms,
      veces: Math.max(1, accion.veces ?? 1),
      anchoPose: this.anchoPose,
      altoPose: this.altoPose,
    };
    const anim = animarFrames(this.capaBase, op);
    if (anim) this.animaciones.push(anim);
    this.timerFin = window.setTimeout(() => this.terminarAccion(accion), Math.max(1, duracionAccion(op)));
  }

  private terminarAccion(accion: Accion): void {
    this.timerFin = null;
    if (this.oculto) return;
    this.mostrarBase();
    const siguiente = this.cola.shift();
    if (siguiente) this.iniciarAccion(siguiente);
    this.programar(accion);
  }

  private limpiarTemporizadores(): void {
    for (const id of this.temporizadores.values()) window.clearTimeout(id);
    this.temporizadores.clear();
    for (const id of this.cicloLoop.values()) window.clearTimeout(id);
    this.cicloLoop.clear();
    if (this.timerFin !== null) window.clearTimeout(this.timerFin);
    this.timerFin = null;
  }

  private reprogramarTodo(): void {
    for (const a of this.manifest.acciones) {
      if (esAccionPuntual(a) && !a.es_base && a.id !== this.enCurso) this.programar(a);
    }
  }

  private visibilidadCambio(): void {
    if (document.hidden) {
      // Al ocultarse no se acumulan disparos: se cancela todo y se reprograma al volver.
      this.oculto = true;
      this.limpiarTemporizadores();
      this.cola = [];
      this.mostrarBase();
      return;
    }
    this.oculto = false;
    this.mostrarBase();
    for (const capa of this.capasLoop) this.programarCicloLoop(capa.accion);
    this.reprogramarTodo();
  }

  // ---------- API pública ----------

  /** Cambia el ritmo de ESTA instancia: cancela y reprograma solo sus temporizadores. */
  setRitmo(ritmo: Ritmo): void {
    this.ritmo = ritmo;
    if (this.oculto) return;
    for (const id of this.temporizadores.values()) window.clearTimeout(id);
    this.temporizadores.clear();
    this.cola = [];
    this.reprogramarTodo();
  }

  /** Cambia de personaje: descarta la acción en curso y reprograma con el pack nuevo. */
  cambiarPersonaje(manifest: PackManifest): void {
    this.limpiarTemporizadores();
    this.cancelarAnimaciones();
    this.cola = [];
    for (const capa of this.capasLoop) capa.el.remove();
    this.capasLoop = [];
    this.capaBase?.remove();
    this.capaBase = null;
    this.manifest = manifest;
    this.leerTamano();
    this.iniciar();
  }

  /** Escala el dibujo al nuevo tamaño en píxeles sin reiniciar los temporizadores. */
  setTamano(anchoPose: number, altoPose: number): void {
    this.anchoPose = anchoPose;
    this.altoPose = altoPose;
    if (this.capaBase) this.mostrarBase();
  }

  /** «Reducir animaciones» apaga solo la respiración; parpadeo y zanahoria siguen (RF-024). */
  setReducido(activo: boolean): void {
    this.reducido = activo;
    this.aplicarRespiracion();
  }

  estado(): EstadoAnimacion {
    return {
      accionActual: this.enCurso ?? this.base.id,
      eventos: { ...this.eventos },
      respiracion: this.respiracionActiva(),
    };
  }

  /** Cancela todos los temporizadores y animaciones CSS de la instancia (quitar mascota). */
  destruir(): void {
    this.oculto = true;
    this.limpiarTemporizadores();
    this.cancelarAnimaciones();
    this.cola = [];
    document.removeEventListener("visibilitychange", this.alVisibilidad);
    for (const capa of this.capasLoop) capa.el.remove();
    this.capasLoop = [];
    this.capaBase?.remove();
    this.capaBase = null;
    delete this.raiz.dataset.respiracion;
  }
}
