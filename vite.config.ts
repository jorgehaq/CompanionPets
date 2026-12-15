import { defineConfig } from "vite";

// El puerto lo decide quien lanza (--port de Vite o PORT); 1420 es el que espera `tauri dev`.
const puerto = process.env.PORT ? Number(process.env.PORT) : 1420;

export default defineConfig({
  // Rutas relativas: en producción el .exe carga dist/ desde la raíz del recurso tauri://localhost.
  base: "./",
  clearScreen: false,
  server: {
    host: "0.0.0.0",
    port: puerto,
    strictPort: false,
  },
});
