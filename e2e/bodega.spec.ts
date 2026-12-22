import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import { addProduct, fakeCamera, scan, show, start, tab } from './helpers';

const LECHE = '7751271021975';
const GASEOSA = '7750182000017';

test('registra un producto escaneándolo, con el nombre sugerido', async ({ page }) => {
  await fakeCamera(page);
  await start(page);
  await tab(page, 'Productos');
  await page.getByRole('button', { name: 'Agregar producto' }).click();
  await page.getByRole('button', { name: 'Escanear código' }).click();
  await scan(page, LECHE);
  await expect(page.getByLabel('Código de barras')).toHaveValue(LECHE);
  await expect(page.getByLabel('Nombre')).toHaveValue('Leche evaporada Gloria 400g');
  await page.getByLabel('Precio por unidad').fill('4,50');
  await page.getByLabel('Te costó').fill('3.80');
  await expect(page.getByText('Ganas S/ 0.70 por unidad')).toBeVisible();
  await page.getByLabel('¿Cuánto tienes ahora?').fill('24');
  await page.getByRole('button', { name: 'Guardar' }).click();
  await expect(page.getByText('24en stock')).toBeVisible();
  await expect(page.getByRole('img', { name: `Código de barras ${LECHE}` })).toBeVisible();
});

test('la sugerencia de nombre no se mezcla con lo que se está escribiendo', async ({ page }) => {
  await start(page);
  let answer = () => {};
  const waiting = new Promise<void>((resolve) => { answer = resolve; });
  await page.route('https://world.openfoodfacts.org/**', async (route) => {
    await waiting;
    await route.fulfill({ json: { product: { product_name: 'Leche evaporada Gloria' } } });
  });
  await tab(page, 'Productos');
  await page.getByRole('button', { name: 'Agregar producto' }).click();
  await page.getByLabel('Código de barras').fill(LECHE);
  const name = page.getByLabel('Nombre');
  await name.focus();
  answer();
  const offer = page.getByRole('button', { name: 'Usar «Leche evaporada Gloria»' });
  await expect(offer).toBeVisible();
  await expect(name).toHaveValue('');
  await offer.click();
  await expect(name).toHaveValue('Leche evaporada Gloria');
});

test('vende escaneando, da vuelto y descuenta el stock', async ({ page }) => {
  await fakeCamera(page);
  await start(page);
  await addProduct(page, { code: LECHE, name: 'Leche Gloria', price: '4.50', stock: '10' });
  await tab(page, 'Vender');
  await page.getByRole('button', { name: 'Escanear', exact: true }).click();
  await scan(page, LECHE);
  const qty = page.getByLabel('Cantidad de Leche Gloria');
  await expect(qty).toHaveText('1');
  // Sigue delante de la cámara: no debe sumarse otra vez.
  await page.waitForTimeout(2500);
  await expect(qty).toHaveText('1');
  await show(page, null);
  await page.waitForTimeout(1300);
  await show(page, LECHE);
  await expect(qty).toHaveText('2');

  await page.getByRole('button', { name: 'Cobrar' }).click();
  await page.getByRole('button', { name: 'S/ 20', exact: true }).click();
  await expect(page.locator('.total-bar')).toContainText('VueltoS/ 11.00');
  await page.getByRole('button', { name: 'Confirmar venta' }).click();
  await expect(page.getByText('Dale de vuelto S/ 11.00')).toBeVisible();
  await page.getByRole('button', { name: 'Nueva venta' }).click();
  await expect(page.getByRole('button', { name: 'Cobrar' })).toBeHidden();
  await tab(page, 'Productos');
  await expect(page.getByRole('button', { name: /Leche Gloria/ })).toContainText('Quedan 8');
});

test('un código desconocido se registra sin perder la venta', async ({ page }) => {
  await fakeCamera(page);
  await start(page);
  await addProduct(page, { name: 'Pan francés', price: '0.30', stock: '50' });
  await tab(page, 'Vender');
  await page.getByRole('button', { name: /Pan francés/ }).click();
  await page.getByRole('button', { name: 'Escanear', exact: true }).click();
  await scan(page, GASEOSA);
  await page.getByRole('button', { name: 'Registrarlo ahora' }).click();
  await expect(page.getByLabel('Código de barras')).toHaveValue(GASEOSA);
  await page.getByLabel('Nombre').fill('Gaseosa 500 ml');
  await page.getByLabel('Precio por unidad').fill('2.50');
  await page.getByRole('button', { name: 'Guardar' }).click();
  await expect(page.getByLabel('Productos en esta venta')).toContainText('Gaseosa 500 ml');
  await expect(page.locator('.total-bar')).toContainText('S/ 2.80');
});

test('crea código y etiquetas para un producto que no tiene', async ({ page }) => {
  await start(page);
  await addProduct(page, { name: 'Huevo suelto', price: '0.70', stock: '30' });
  const label = await page.getByRole('img', { name: /Código de barras 200/ }).getAttribute('aria-label');
  expect(label).toMatch(/200\d{10}$/);
  await page.getByRole('button', { name: 'Imprimir etiqueta' }).click();
  await page.getByRole('textbox', { name: 'Etiquetas de Huevo suelto' }).fill('30');
  await page.getByRole('button', { name: 'Crear 30 etiquetas' }).click();
  const download = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Guardar PDF' }).click();
  const pdf = readFileSync(await (await download).path());
  expect(pdf.subarray(0, 5).toString()).toBe('%PDF-');
  expect(pdf.toString('latin1').match(/\/Type \/Page\b/g)).toHaveLength(2);
});

test('vende por kilo o por monto', async ({ page }) => {
  await start(page);
  await addProduct(page, { name: 'Azúcar rubia', price: '4.20', stock: '20', kg: true });
  await tab(page, 'Vender');
  await page.getByRole('button', { name: /Azúcar rubia/ }).click();
  await page.getByRole('button', { name: '½ kg' }).click();
  await expect(page.getByLabel('o monto')).toHaveValue('2.10');
  await page.getByLabel('o monto').fill('2');
  await expect(page.getByLabel('Peso')).toHaveValue('0.476');
  await page.getByRole('button', { name: 'Agregar', exact: true }).click();
  await expect(page.locator('.total-bar')).toContainText('S/ 2.00');
});

test('anota un fiado y recibe el pago', async ({ page }) => {
  await start(page);
  await addProduct(page, { name: 'Arroz 1 kg', price: '5', stock: '10' });
  await tab(page, 'Vender');
  await page.getByRole('button', { name: /Arroz/ }).click();
  await page.getByRole('button', { name: 'Cobrar' }).click();
  await page.getByRole('button', { name: 'Fiado', exact: true }).click();
  await expect(page.getByRole('button', { name: 'Anotar fiado' })).toBeDisabled();
  await page.getByRole('button', { name: 'Cliente nuevo' }).click();
  await page.getByLabel('Nombre').fill('Sra. Carmen');
  await page.getByLabel(/Celular/).fill('987 654 321');
  await page.getByRole('button', { name: 'Guardar' }).click();
  await page.getByRole('button', { name: 'Anotar fiado' }).click();
  await expect(page.getByText('Anotado a Sra. Carmen')).toBeVisible();
  await tab(page, 'Fiados');
  await page.getByRole('button', { name: /Sra. Carmen/ }).click();
  await expect(page.getByRole('link', { name: /WhatsApp/ })).toHaveAttribute('href', /wa\.me\/51987654321\?text=.*5\.00/);
  await page.getByRole('button', { name: 'Registrar pago' }).click();
  await page.getByLabel('¿Cuánto pagó?').fill('2');
  await expect(page.getByText('Quedará debiendo S/ 3.00')).toBeVisible();
  await page.getByRole('button', { name: 'Guardar pago' }).click();
  await expect(page.locator('.big-total')).toContainText('S/ 3.00');
});

test('anula una venta desde el resumen', async ({ page }) => {
  await start(page);
  await addProduct(page, { name: 'Atún', price: '6', cost: '4.50', stock: '5' });
  await tab(page, 'Vender');
  await page.getByRole('button', { name: /Atún/ }).click();
  await page.getByRole('button', { name: 'Cobrar' }).click();
  await page.getByRole('button', { name: 'Confirmar venta' }).click();
  await tab(page, 'Resumen');
  await expect(page.locator('.stats')).toContainText('GananciaS/ 1.50');
  await page.getByLabel('Ventas', { exact: true }).getByRole('button', { name: /Atún/ }).click();
  await page.getByRole('button', { name: 'Anular venta' }).click();
  await page.getByRole('dialog').getByRole('button', { name: 'Anular venta' }).click();
  await expect(page.getByText(/Venta anulada hoy/)).toBeVisible();
  await tab(page, 'Resumen');
  await expect(page.locator('.big-total')).toContainText('S/ 0.00');
  await tab(page, 'Productos');
  await expect(page.getByRole('button', { name: /Atún/ })).toContainText('Quedan 5');
});

test('avisa al vender algo vencido', async ({ page }) => {
  await start(page);
  await addProduct(page, { name: 'Yogurt', price: '7', stock: '4', expiry: '2020-01-31' });
  await tab(page, 'Vender');
  await page.getByRole('button', { name: /Yogurt/ }).click();
  await expect(page.getByText(/Ojo: Yogurt\. Venció hace/)).toBeVisible();
  await tab(page, 'Resumen');
  await expect(page.getByRole('button', { name: /1 producto vencido/ })).toContainText('Sácalo de la venta');
});

test('la copia de respaldo se restaura en otro celular', async ({ page, browser }) => {
  await start(page);
  await addProduct(page, { name: 'Fideos', price: '3.20', stock: '12' });
  await tab(page, 'Resumen');
  await page.getByRole('button', { name: 'Ajustes' }).click();
  const download = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Crear copia' }).click();
  const path = await (await download).path();
  await expect(page.getByText(/Última copia: Hoy/)).toBeVisible();

  const other = await (await browser.newContext()).newPage();
  await other.goto('/');
  await other.getByLabel('Archivo de respaldo').setInputFiles(path);
  await expect(other.getByRole('heading', { name: 'Bodega Rosita' })).toBeVisible();
  await expect(other.getByRole('button', { name: /Fideos/ })).toBeVisible();
});

test('explica qué hacer si no hay permiso de cámara', async ({ page }) => {
  await page.addInitScript(() => {
    navigator.mediaDevices.getUserMedia = () => Promise.reject(new DOMException('no', 'NotAllowedError'));
  });
  await start(page);
  await page.getByRole('button', { name: 'Escanear', exact: true }).click();
  await expect(page.getByRole('alert')).toContainText('no tiene permiso para usar la cámara');
});

test('el botón atrás regresa de pantalla y cierra ventanas', async ({ page }) => {
  await start(page);
  await addProduct(page, { name: 'Vela', price: '1', stock: '1' });
  await tab(page, 'Productos');
  await page.getByRole('button', { name: /Vela/ }).click();
  await page.goBack();
  await expect(page.getByRole('heading', { name: 'Productos' })).toBeVisible();
  await tab(page, 'Vender');
  await page.getByRole('button', { name: 'Otro monto' }).click();
  await page.keyboard.press('Escape');
  await expect(page.getByRole('dialog')).toBeHidden();
});

test.describe('sin internet', () => {
  test.use({ serviceWorkers: 'allow' });

  test('abre, escanea y crea etiquetas', async ({ page, context }) => {
    await fakeCamera(page);
    await start(page);
    await addProduct(page, { code: LECHE, name: 'Leche Gloria', price: '4.50', stock: '10' });
    await page.evaluate(() => navigator.serviceWorker.ready);
    await context.setOffline(true);
    await page.reload();
    await tab(page, 'Vender');
    await page.getByRole('button', { name: 'Escanear', exact: true }).click();
    await scan(page, LECHE);
    await expect(page.locator('.total-bar')).toContainText('S/ 4.50');
    await tab(page, 'Productos');
    await page.getByRole('button', { name: 'Etiquetas' }).click();
    await page.getByRole('button', { name: 'Más etiquetas de Leche Gloria' }).click();
    await page.getByRole('button', { name: 'Crear 1 etiqueta' }).click();
    await expect(page.getByRole('button', { name: /PDF/ })).toBeVisible();
  });
});
