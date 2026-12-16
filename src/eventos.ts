// Contadores de eventos de animación por instancia: `data-eventos` en el nodo raíz (DOM)
// y envío agrupado al cascarón por IPC para `tools\medir.ps1 -Que eventos`.

export interface RegistroEventos {
  registrar(accion: string): void;
  contadores(): Record<string, number>;
}

export type EnviarEvento = (accion: string, total: number) => void;

/** Contadores por acción; el DOM lleva el JSON vigente y el cascarón recibe el total al agrupar. */
export function crearRegistroEventos(raiz: HTMLElement, enviar?: EnviarEvento): RegistroEventos {
  const cuentas: Record<string, number> = {};
  const pendientes = new Map<string, number>();
  let temporizador: number | null = null;

  const volcar = (): void => {
    temporizador = null;
    for (const [accion, total] of pendientes) {
      try {
        enviar?.(accion, total);
      } catch {
        // Un fallo de IPC no detiene la animación; el contador sigue en memoria.
      }
    }
    pendientes.clear();
  };

  const registrar = (accion: string): void => {
    cuentas[accion] = (cuentas[accion] ?? 0) + 1;
    raiz.dataset.eventos = JSON.stringify(cuentas);
    if (!enviar) return;
    pendientes.set(accion, cuentas[accion]);
    if (temporizador === null) temporizador = window.setTimeout(volcar, 250);
  };

  return {
    registrar,
    contadores: () => ({ ...cuentas }),
  };
}
