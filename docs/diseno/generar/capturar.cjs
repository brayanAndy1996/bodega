// Captura las pantallas de fuente/ en pantallas/. Uso: node capturar.cjs [nombre…]; sin nombres, todas.
const { chromium } = require('playwright');
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');

const base = path.resolve(__dirname, '..');
const poppins = path.resolve(base, '../../node_modules/@fontsource/poppins/files');
const letra = [400, 500, 600, 700]
  .map((p) => `@font-face{font-family:Poppins;font-weight:${p};src:url(data:font/woff2;base64,${fs.readFileSync(`${poppins}/poppins-latin-${p}-normal.woff2`).toString('base64')})}`)
  .join('');
const pedidas = process.argv.slice(2);
const nombres = pedidas.length ? pedidas : fs.readdirSync(`${base}/fuente`).map((f) => f.replace('.html', ''));

(async () => {
  const navegador = await chromium.launch();
  await Promise.all(nombres.map(async (nombre) => {
    const pagina = await navegador.newPage({ viewport: nombre.endsWith('-360x640') ? { width: 360, height: 640 } : nombre.endsWith('-1280x800') ? { width: 1280, height: 800 } : { width: 390, height: 844 }, deviceScaleFactor: 2 });
    await pagina.route('https://fonts.googleapis.com/**', (r) => r.fulfill({ contentType: 'text/css', body: letra }));
    await pagina.goto(pathToFileURL(`${base}/fuente/${nombre}.html`).href);
    await pagina.evaluate(() => document.fonts.ready);
    await pagina.screenshot({ path: `${base}/pantallas/${nombre}.jpg`, type: 'jpeg', quality: 86 });
  }));
  await navegador.close();
  console.log(`${nombres.length} pantallas`);
})();
