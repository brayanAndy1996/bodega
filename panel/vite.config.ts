import react from '@vitejs/plugin-react';
import { defineConfig } from 'vitest/config';

import { cabeceras } from './cabeceras';

// El panel pide /v1 a su propia dirección y Vite lo reenvía: el servidor no necesita CORS.
export default defineConfig({
  plugins: [react()],
  server: {
    port: 5173,
    strictPort: true,
    proxy: { '/v1': 'http://localhost:8080' },
  },
  // Con `npm run panel` no van: Vite necesita código dentro de la página.
  preview: { headers: cabeceras },
  test: {
    // Una página simulada. Con `globals`, lo que dibuja una prueba se quita antes de la siguiente.
    environment: 'jsdom',
    globals: true,
  },
});
