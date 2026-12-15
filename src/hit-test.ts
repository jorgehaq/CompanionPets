// Respaldo del hit-test por alfa en el frontend (ficha 001, RF-014): en Tauri, cada `mousemove`
// informa el punto local al cascarón; el cascarón decide si el punto es interactivo con la máscara
// del PNG base y alterna `set_ignore_cursor_events`. En demo (sin Tauri) el cuerpo es siempre
// interactivo para poder probar el ⋮ en el navegador.

export interface RespuestaHitTest {
  interactivo: boolean;
}

export type ConsultaHitTest = (x: number, y: number) => Promise<boolean>;

export function conectarHitTest(superficie: HTMLElement, consulta: ConsultaHitTest | null): () => void {
  if (!consulta) {
    // Modo demo: nada que informar al cascarón.
    return () => {};
  }
  let ultimo = "";
  const alMover = (ev: PointerEvent): void => {
    const rect = superficie.getBoundingClientRect();
    const x = Math.round(ev.clientX - rect.left);
    const y = Math.round(ev.clientY - rect.top);
    const clave = `${x},${y}`;
    if (clave === ultimo) return;
    ultimo = clave;
    void consulta(x, y).catch(() => {});
  };
  const alSalir = (): void => {
    ultimo = "";
  };
  superficie.addEventListener("pointermove", alMover);
  superficie.addEventListener("pointerleave", alSalir);
  return () => {
    superficie.removeEventListener("pointermove", alMover);
    superficie.removeEventListener("pointerleave", alSalir);
  };
}
