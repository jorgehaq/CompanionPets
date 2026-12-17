// Panel ⋮ por mascota (ficha 003, §9.2): intención por IPC y pintado del valor que devuelve el
// cascarón. Ningún ajuste global vive aquí; el DOM se construye en `panel-ui.ts`.

import { construirPanel, pintarPanel, RITMOS_PANEL, type RefsPanel } from "./panel-ui";
import { CONTROLES_PANEL, type EstadoPanel, type IdControl } from "./panel-tipos";
import type { Instancia, PackManifest, Ritmo } from "./tipos";

export { CONTROLES_PANEL } from "./panel-tipos";
export type { ControlPanel, EstadoPanel, IdControl } from "./panel-tipos";

export interface PuentePanel {
  setNombre(nombre: string | null): Promise<Instancia>;
  setPersonaje(personaje: string): Promise<Instancia>;
  setTamanoCm(tamanoCm: number): Promise<{ tamano_cm: number; proporcion_alto: number }>;
  setRitmo(ritmo: Ritmo): Promise<Instancia>;
  setOpacidad(opacidad: number): Promise<Instancia>;
  setSiempreEncima(encima: boolean): Promise<Instancia>;
  quitar(): Promise<void>;
}

export interface OpcionesPanel {
  instancia: Instancia;
  packs: PackManifest[];
  urlMiniatura: (pack: PackManifest) => string;
  puente: PuentePanel;
  alAplicar: (inst: Instancia) => void;
  alQuitar: () => void;
  alCambiar: (estado: EstadoPanel) => void;
  alCerrar: () => void;
  /** Avisa tras un cambio de tamaño visible del panel (abrir/cerrar, error, confirmación). */
  alMedir?: () => void;
}

export interface Panel {
  elemento: HTMLElement;
  abrir(op?: { oculto?: boolean }): void;
  mostrar(): void;
  cerrar(): void;
  estaAbierto(): boolean;
  estado(): EstadoPanel;
  actualizar(inst: Instancia, pack: PackManifest): void;
}

export function crearPanel(host: HTMLElement, op: OpcionesPanel): Panel {
  let inst = op.instancia;
  let pack = op.packs.find((p) => p.id === inst.personaje) ?? op.packs[0];
  let abierto = false;
  const uid = inst.id;

  const etiquetaFila = (id: IdControl, etiqueta: string): HTMLElement => {
    const cont = document.createElement("div");
    cont.className = "panel-fila";
    cont.dataset.control = id;
    const label = document.createElement("label");
    label.className = "panel-etiqueta";
    label.id = `lbl-${uid}-${id === "tamano_cm" ? "tamano" : id === "siempre_encima" ? "encima" : id}`;
    label.textContent = etiqueta;
    cont.appendChild(label);
    return cont;
  };

  const r: RefsPanel = construirPanel(uid, etiquetaFila);

  const pintar = (): void => {
    pintarPanel(r, {
      id: uid,
      titulo: inst.nombre ?? pack.nombre,
      nombre: inst.nombre,
      nombrePack: pack.nombre,
      personajeId: pack.id,
      packs: op.packs.map((p) => ({ id: p.id, nombre: p.nombre })),
      miniaturaUrl: op.urlMiniatura(pack),
      tamanoCm: inst.tamano_cm,
      ritmo: inst.ritmo,
      opacidad: inst.opacidad,
      siempreEncima: inst.siempre_encima,
    });
  };

  const mostrarError = (mensaje: string): void => {
    r.errorEl.textContent = `! ${mensaje}`;
    r.errorEl.hidden = false;
    op.alMedir?.();
  };
  const limpiarError = (): void => {
    r.errorEl.hidden = true;
    r.errorEl.textContent = "";
    op.alMedir?.();
  };

  const estado = (): EstadoPanel => {
    const controles = CONTROLES_PANEL.map((c) => {
      switch (c.id) {
        case "nombre":
          return { id: c.id, etiqueta: c.etiqueta, tipo: "texto", valor: r.inputNombre.value, texto: r.inputNombre.value.trim() || pack.nombre };
        case "personaje":
          return {
            id: c.id,
            etiqueta: c.etiqueta,
            tipo: "selector",
            valor: r.selectPersonaje.value,
            texto: r.selectPersonaje.options[r.selectPersonaje.selectedIndex]?.textContent ?? pack.nombre,
          };
        case "tamano_cm":
          return { id: c.id, etiqueta: c.etiqueta, tipo: "slider+presets", valor: String(inst.tamano_cm), texto: r.salidaTamano.textContent ?? "" };
        case "ritmo": {
          const etiquetaActiva = RITMOS_PANEL.find((x) => x.valor === inst.ritmo)?.etiqueta ?? "Normal";
          return { id: c.id, etiqueta: c.etiqueta, tipo: "segmentado", valor: inst.ritmo, texto: `${etiquetaActiva} (activo)` };
        }
        case "opacidad":
          return { id: c.id, etiqueta: c.etiqueta, tipo: "slider", valor: inst.opacidad.toFixed(2), texto: r.salidaOpacidad.textContent ?? "" };
        case "siempre_encima":
          return { id: c.id, etiqueta: c.etiqueta, tipo: "interruptor", valor: String(inst.siempre_encima), texto: r.interruptor.textContent ?? "" };
        case "quitar":
          return { id: c.id, etiqueta: c.etiqueta, tipo: "boton", valor: "", texto: "Quitar esta mascota" };
      }
    });
    return { abierto, controles };
  };

  const aplicarInstancia = (nueva: Instancia, packNuevo?: PackManifest): void => {
    inst = nueva;
    if (packNuevo) pack = packNuevo;
    pintar();
    op.alAplicar(inst);
    op.alCambiar(estado());
    op.alMedir?.();
  };

  const conError = async (accion: () => Promise<void>, que: string): Promise<void> => {
    try {
      await accion();
      limpiarError();
    } catch (err) {
      const motivo = err instanceof Error ? err.message : String(err);
      mostrarError(`No se pudo guardar ${que}: ${motivo}. Inténtalo de nuevo.`);
    }
  };

  const aplicarNombre = (valor: string): Promise<void> => {
    const limpio = valor.trim().slice(0, 40);
    return conError(async () => {
      const nueva = await op.puente.setNombre(limpio === "" ? null : limpio);
      aplicarInstancia(nueva);
      r.inputNombre.value = nueva.nombre ?? "";
    }, "el nombre");
  };

  const aplicarPersonaje = (valor: string): Promise<void> =>
    conError(async () => {
      const nueva = await op.puente.setPersonaje(valor);
      aplicarInstancia(nueva, op.packs.find((p) => p.id === nueva.personaje) ?? pack);
    }, "el personaje");

  const aplicarTamano = (cm: number): Promise<void> =>
    conError(async () => {
      const res = await op.puente.setTamanoCm(cm);
      aplicarInstancia({ ...inst, tamano_cm: res.tamano_cm, proporcion_alto: res.proporcion_alto });
    }, "el tamaño");

  const aplicarRitmo = (ritmo: Ritmo): Promise<void> =>
    conError(async () => {
      const nueva = await op.puente.setRitmo(ritmo);
      aplicarInstancia(nueva);
    }, "el ritmo");

  const aplicarOpacidad = (opacidad: number): Promise<void> =>
    conError(async () => {
      const nueva = await op.puente.setOpacidad(opacidad);
      aplicarInstancia(nueva);
    }, "la opacidad");

  const aplicarEncima = (encima: boolean): Promise<void> =>
    conError(async () => {
      const nueva = await op.puente.setSiempreEncima(encima);
      aplicarInstancia(nueva);
    }, "«Siempre encima»");

  // ---------- Eventos ----------

  r.inputNombre.addEventListener("change", () => void aplicarNombre(r.inputNombre.value));
  r.inputNombre.addEventListener("keydown", (ev) => {
    if (ev.key === "Enter") {
      ev.preventDefault();
      void aplicarNombre(r.inputNombre.value);
    }
  });
  r.selectPersonaje.addEventListener("change", () => void aplicarPersonaje(r.selectPersonaje.value));
  for (const b of r.botonesPreset) {
    b.addEventListener("click", () => void aplicarTamano(Number(b.dataset.cm)));
  }
  r.sliderTamano.addEventListener("input", () => {
    r.salidaTamano.textContent = `${r.sliderTamano.value} cm`;
  });
  r.sliderTamano.addEventListener("change", () => void aplicarTamano(Number(r.sliderTamano.value)));
  for (const b of r.botonesRitmo) {
    b.addEventListener("click", () => void aplicarRitmo(b.dataset.ritmo as Ritmo));
  }
  r.sliderOpacidad.addEventListener("input", () => {
    r.salidaOpacidad.textContent = Number(r.sliderOpacidad.value).toFixed(2);
  });
  r.sliderOpacidad.addEventListener("change", () => void aplicarOpacidad(Number(r.sliderOpacidad.value)));
  r.interruptor.addEventListener("click", () => void aplicarEncima(!inst.siempre_encima));
  r.btnQuitar.addEventListener("click", () => {
    r.confirmacion.hidden = false;
    op.alMedir?.();
    r.btnConfirmar.focus();
  });
  r.btnCancelar.addEventListener("click", () => {
    r.confirmacion.hidden = true;
    op.alMedir?.();
    r.btnQuitar.focus();
  });
  r.btnConfirmar.addEventListener("click", () => {
    void conError(async () => {
      await op.puente.quitar();
      op.alQuitar();
    }, "la mascota");
  });
  r.cerrarBtn.addEventListener("click", () => cerrar());

  // ---------- Visibilidad y foco ----------

  // `oculto`: monta el panel para medirlo antes de que el cascarón redimensione (un solo redraw).
  const abrir = (opc?: { oculto?: boolean }): void => {
    if (abierto) return;
    abierto = true;
    if (opc?.oculto) r.seccion.classList.add("preparando");
    r.seccion.hidden = false;
    host.classList.add("panel-abierto");
    limpiarError();
    pintar();
    op.alCambiar(estado());
    if (!opc?.oculto) {
      op.alMedir?.();
      r.inputNombre.focus();
    }
  };

  const mostrar = (): void => {
    r.seccion.classList.remove("preparando");
    r.inputNombre.focus();
  };

  const cerrar = (): void => {
    if (!abierto) return;
    abierto = false;
    r.seccion.hidden = true;
    r.confirmacion.hidden = true;
    host.classList.remove("panel-abierto");
    op.alCambiar(estado());
    op.alCerrar();
    op.alMedir?.();
  };

  // `Esc` cierra la confirmación si está abierta; si no, el panel y devuelve el foco al personaje.
  r.seccion.addEventListener("keydown", (ev) => {
    if (ev.key !== "Escape") return;
    ev.stopPropagation();
    if (!r.confirmacion.hidden) {
      r.confirmacion.hidden = true;
      r.btnQuitar.focus();
      return;
    }
    cerrar();
  });

  pintar();
  host.appendChild(r.seccion);

  return {
    elemento: r.seccion,
    abrir,
    mostrar,
    cerrar,
    estaAbierto: () => abierto,
    estado,
    actualizar: (nueva: Instancia, nuevoPack: PackManifest) => {
      inst = nueva;
      pack = nuevoPack;
      pintar();
    },
  };
}
