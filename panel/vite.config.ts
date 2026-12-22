import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

// El panel pide /v1 a su propia dirección y Vite lo reenvía: el servidor no necesita CORS.
export default defineConfig({
  plugins: [react()],
  server: {
    port: 5173,
    strictPort: true,
    proxy: { '/v1': 'http://localhost:8080' },
  },
});
