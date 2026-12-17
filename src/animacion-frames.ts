// Avance de frames de un sprite sheet: una fila de N poses, una pose a la vez.
// Usa Web Animations con `steps()`; sin bucle continuo de cuadros (RF-025, CA-002-8).

export interface OpcionesFrames {
  frames: number;
  duracionFrameMs: number;
  veces: number;
  anchoPose: number;
  altoPose: number;
}

/** Duración total de la acción: frames × duración por frame × veces (los ms por frame no se escalan). */
export function duracionAccion(op: OpcionesFrames): number {
  return op.frames * op.duracionFrameMs * Math.max(1, op.veces);
}

/** Desplaza el fondo por pasos de un frame (salta de pose sin interpolar) durante toda la acción. */
export function animarFrames(el: HTMLElement, op: OpcionesFrames, iteraciones: number = Math.max(1, op.veces)): Animation | null {
  if (op.frames <= 1 || op.duracionFrameMs <= 0) return null;
  if (typeof el.animate !== "function") return null;
  const salto = op.anchoPose * op.frames;
  return el.animate(
    [{ backgroundPositionX: "0px" }, { backgroundPositionX: `-${salto}px` }],
    {
      duration: op.frames * op.duracionFrameMs,
      iterations: iteraciones,
      easing: `steps(${op.frames}, jump-end)`,
      // Sin retener el último fotograma: caería una pose fuera del sheet (fondo vacío).
      fill: "none",
    }
  );
}
