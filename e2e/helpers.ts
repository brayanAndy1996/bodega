import { expect, type Page } from '@playwright/test';
import { barRuns, encodeBars } from '../src/lib/bars';

/** Cámara de mentira: un video en el que se pone o se quita un código de barras. */
export async function fakeCamera(page: Page) {
  await page.addInitScript(() => {
    const canvas = document.createElement('canvas');
    canvas.width = 1280;
    canvas.height = 720;
    const ctx = canvas.getContext('2d')!;
    let runs: [number, number][] = [];
    const draw = () => {
      ctx.fillStyle = '#7b756c';
      ctx.fillRect(0, 0, 1280, 720);
      if (runs.length) {
        const [start, size] = runs.at(-1)!;
        const left = 640 - (start + size) * 2;
        ctx.fillStyle = '#f5f2ea';
        ctx.fillRect(left - 50, 250, (start + size) * 4 + 100, 220);
        ctx.fillStyle = '#1c1a17';
        for (const [x, w] of runs) ctx.fillRect(left + x * 4, 270, w * 4, 170);
      }
      requestAnimationFrame(draw);
    };
    Object.assign(window, { showBars: (next: [number, number][]) => { runs = next; } });
    navigator.mediaDevices.getUserMedia = async () => {
      draw();
      return canvas.captureStream(30);
    };
  });
}

export async function show(page: Page, code: string | null) {
  await page.evaluate((runs) => (window as unknown as { showBars: (r: [number, number][]) => void }).showBars(runs), code ? barRuns(encodeBars(code)) : []);
}

/** Pasa un producto por la cámara y lo retira. */
export async function scan(page: Page, code: string) {
  await expect(page.getByText('Apunta al código de barras')).toBeVisible();
  await show(page, code);
}

export async function start(page: Page) {
  await page.route('https://world.openfoodfacts.org/**', (route) => {
    const known = route.request().url().includes('7751271021975');
    return route.fulfill({
      status: known ? 200 : 404,
      json: known ? { product: { product_name: 'Leche evaporada Gloria', brands: 'Gloria', quantity: '400g' } } : { status: 0 },
    });
  });
  await page.goto('/');
  await page.getByLabel('¿Cómo se llama tu bodega?').fill('Bodega Rosita');
  await page.getByRole('button', { name: 'Empezar' }).click();
  await expect(page.getByRole('heading', { name: 'Bodega Rosita' })).toBeVisible();
}

export const tab = (page: Page, name: string) =>
  page.getByRole('navigation', { name: 'Secciones' }).getByRole('button', { name }).click();

export interface NewProduct { code?: string; name: string; price: string; cost?: string; stock?: string; kg?: boolean; expiry?: string }

export async function addProduct(page: Page, p: NewProduct) {
  await tab(page, 'Productos');
  await page.getByRole('button', { name: 'Agregar producto' }).click();
  if (p.code) await page.getByLabel('Código de barras').fill(p.code);
  await page.getByLabel('Nombre').fill(p.name);
  if (p.kg) await page.getByRole('button', { name: 'Por kilo' }).click();
  await page.getByLabel(/^Precio por/).fill(p.price);
  if (p.cost) await page.getByLabel('Te costó').fill(p.cost);
  if (p.stock) await page.getByLabel('¿Cuánto tienes ahora?').fill(p.stock);
  if (p.expiry) {
    await page.getByText('Avisos (opcional)').click();
    await page.getByLabel('Fecha de vencimiento').fill(p.expiry);
  }
  await page.getByRole('button', { name: 'Guardar' }).click();
  await expect(page.getByRole('heading', { name: p.name })).toBeVisible();
}
