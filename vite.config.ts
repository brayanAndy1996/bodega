import { fileURLToPath } from 'node:url';
import react from '@vitejs/plugin-react';
import { VitePWA } from 'vite-plugin-pwa';
import { defineConfig } from 'vitest/config';

const empty = fileURLToPath(new URL('./src/lib/empty.ts', import.meta.url));

export default defineConfig({
  resolve: { alias: { html2canvas: empty, dompurify: empty, canvg: empty } },
  plugins: [
    react(),
    VitePWA({
      // «prompt»: la versión nueva espera a que el usuario la acepte, para no
      // recargar la app en medio de una venta.
      registerType: 'prompt',
      includeAssets: ['icono.svg', 'apple-touch-icon.png'],
      manifest: {
        name: 'Mi Bodega',
        short_name: 'Mi Bodega',
        description: 'Ventas, stock, precios y fiados de tu bodega con la cámara del celular.',
        lang: 'es',
        start_url: './',
        scope: './',
        display: 'standalone',
        orientation: 'portrait',
        background_color: '#ffffff',
        theme_color: '#0a6b45',
        icons: [
          { src: 'icono-192.png', sizes: '192x192', type: 'image/png' },
          { src: 'icono-512.png', sizes: '512x512', type: 'image/png' },
          { src: 'icono-maskable-512.png', sizes: '512x512', type: 'image/png', purpose: 'maskable' },
        ],
      },
      workbox: {
        // El lector (.wasm) y el generador de PDF también deben funcionar sin internet.
        globPatterns: ['**/*.{js,css,html,svg,png,woff2,wasm}'],
        maximumFileSizeToCacheInBytes: 4 * 1024 * 1024,
      },
    }),
  ],
  test: { include: ['tests/**/*.test.ts'] },
});
