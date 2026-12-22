import 'fake-indexeddb/auto';
import { beforeEach, describe, expect, it } from 'vitest';
import { exportBackup, parseBackup, restoreBackup } from '../src/data/backup';
import { addToCart, cartTotal, qtyForAmount, resolveCart, setCartQty, type CartLine } from '../src/data/cart';
import { debtOf, deleteCustomer, registerPayment, saveCustomer } from '../src/data/customers';
import { db, type SaleItem } from '../src/data/db';
import {
  countStock, createProduct, deleteProduct, findByCode, restock, searchProducts, updateProduct, type ProductInput,
} from '../src/data/products';
import { salesByDay, summarize } from '../src/data/reports';
import { registerSale, voidSale } from '../src/data/sales';

const input = (over: Partial<ProductInput> = {}): ProductInput => ({
  code: '', name: 'Pan francés', price: 50, cost: 30, minStock: 3, unit: 'unidad', expiry: null, ...over,
});

async function cartOf(...entries: [number, number, number?][]): Promise<SaleItem[]> {
  const products = new Map((await db.products.toArray()).map((p) => [p.id, p]));
  const lines = entries.reduce<CartLine[]>((all, [id, qty, amount]) => addToCart(all, id, qty, amount ?? null), []);
  return resolveCart(lines, products);
}
const sell = async (items: SaleItem[]) => registerSale({ items, method: 'efectivo', received: null, customerId: null });
const debt = async (customerId: number) => debtOf(await db.credits.where({ customerId }).toArray());

beforeEach(async () => {
  await Promise.all(db.tables.map((t) => t.clear()));
});

describe('productos', () => {
  it('genera un código si no tiene, y lo encuentra al escanearlo', async () => {
    const id = await createProduct(input(), 10);
    const product = (await db.products.get(id))!;
    expect(product.code).toMatch(/^200\d{10}$/);
    expect((await findByCode(product.code))?.id).toBe(id);
  });

  it('no deja repetir un código, ni con otra forma del mismo', async () => {
    await createProduct(input({ code: '036000291452', name: 'Papel' }), 1);
    await expect(createProduct(input({ code: '0036000291452' }), 1)).rejects.toThrow('«Papel»');
  });

  it('nunca reutiliza el código de un producto borrado', async () => {
    const a = await createProduct(input(), 0);
    const code = (await db.products.get(a))!.code;
    await deleteProduct(a);
    const b = await createProduct(input(), 0);
    expect((await db.products.get(b))!.code).not.toBe(code);
  });

  it('permite editar conservando su propio código', async () => {
    const id = await createProduct(input({ code: '7751271021975' }), 5);
    await updateProduct(id, input({ code: '7751271021975', price: 480 }));
    expect(await db.products.get(id)).toMatchObject({ price: 480, stock: 5 });
  });

  it('calcula el costo de cada uno al llegar mercadería', async () => {
    const id = await createProduct(input({ cost: null }), 2);
    await restock(id, { qty: 12, totalPaid: 3000, price: 350, expiry: null });
    expect(await db.products.get(id)).toMatchObject({ stock: 14, cost: 250, price: 350 });
  });

  it('corrige el stock contado y deja rastro', async () => {
    const id = await createProduct(input(), 10);
    await countStock(id, 7);
    const log = await db.movements.where({ productId: id }).toArray();
    expect(log.map((m) => [m.type, m.qty, m.stockAfter])).toEqual([['inicial', 10, 10], ['conteo', -3, 7]]);
  });

  it('busca sin tildes y por palabras sueltas', async () => {
    await createProduct(input({ name: 'Azúcar rubia Cartavio 1kg' }), 1);
    await createProduct(input({ name: 'Pan' }), 1);
    const all = await db.products.toArray();
    expect(searchProducts(all, 'cartavio azucar').map((p) => p.name)).toEqual(['Azúcar rubia Cartavio 1kg']);
  });
});

describe('ventas', () => {
  it('descuenta stock y suma el total', async () => {
    const pan = await createProduct(input({ price: 35 }), 20);
    const id = await sell(await cartOf([pan, 3], [pan, 1]));
    expect((await db.sales.get(id))!.total).toBe(140);
    expect((await db.products.get(pan))!.stock).toBe(16);
  });

  it('vende por monto exacto aunque el peso se redondee', async () => {
    const queso = await createProduct(input({ name: 'Queso', price: 4500, unit: 'kg' }), 5);
    const items = await cartOf([queso, qtyForAmount(200, 4500), 200]);
    expect(items[0]).toMatchObject({ qty: 0.044, total: 200 });
    await sell(items);
    expect((await db.products.get(queso))!.stock).toBe(4.956);
  });

  it('anular devuelve el stock y borra la deuda, una sola vez', async () => {
    const pan = await createProduct(input(), 10);
    const rosa = await saveCustomer(null, 'Rosa', '');
    const id = await registerSale({ items: await cartOf([pan, 4]), method: 'fiado', received: null, customerId: rosa });
    expect(await debt(rosa)).toBe(200);
    await voidSale(id);
    await voidSale(id);
    expect((await db.products.get(pan))!.stock).toBe(10);
    expect(await debt(rosa)).toBe(0);
  });

  it('si algo falla no queda la venta a medias', async () => {
    const pan = await createProduct(input(), 10);
    const items = await cartOf([pan, 4]);
    await expect(registerSale({ items, method: 'fiado', received: null, customerId: null })).rejects.toThrow('fías');
    await expect(registerSale({ items, method: 'efectivo', received: 100, customerId: null })).rejects.toThrow('alcanza');
    expect(await db.sales.count()).toBe(0);
    expect((await db.products.get(pan))!.stock).toBe(10);
  });

  it('el carrito quita lo que baja a cero y los productos borrados', async () => {
    const lines: CartLine[] = [
      { key: 'p1', productId: 1, qty: 2, amount: null },
      { key: 'l1', productId: null, name: 'Varios', price: 150, qty: 1 },
    ];
    expect(setCartQty(lines, 'p1', 0)).toHaveLength(1);
    expect(cartTotal(resolveCart(lines, new Map()))).toBe(150);
  });
});

describe('fiados', () => {
  it('descuenta los pagos y no deja pagar de más ni borrar con deuda', async () => {
    const pan = await createProduct(input({ price: 1000 }), 10);
    const rosa = await saveCustomer(null, ' Rosa ', '987 654 321');
    await registerSale({ items: await cartOf([pan, 2]), method: 'fiado', received: null, customerId: rosa });
    await registerPayment(rosa, 500, 'efectivo');
    expect(await debt(rosa)).toBe(1500);
    await expect(registerPayment(rosa, 1501, 'efectivo')).rejects.toThrow('mayor');
    await expect(deleteCustomer(rosa)).rejects.toThrow('saldo');
    await registerPayment(rosa, 1500, 'digital');
    await deleteCustomer(rosa);
    expect(await db.customers.count()).toBe(0);
  });
});

describe('resumen', () => {
  it('separa ganancia, medios de pago y efectivo en caja', async () => {
    const pan = await createProduct(input({ price: 100, cost: 60 }), 50);
    const sin = await createProduct(input({ name: 'Sin costo', price: 200, cost: null }), 50);
    const rosa = await saveCustomer(null, 'Rosa', '');
    await sell(await cartOf([pan, 5], [sin, 1]));
    await registerSale({ items: await cartOf([pan, 3]), method: 'fiado', received: null, customerId: rosa });
    await registerPayment(rosa, 100, 'efectivo');
    await voidSale(await sell(await cartOf([pan, 40])));
    const s = summarize(await db.sales.toArray(), await db.credits.toArray());
    expect(s).toMatchObject({ total: 1000, count: 2, profit: 320, withoutCost: 200, debtPaid: 100, cashIn: 800 });
    expect(s.byMethod).toEqual({ efectivo: 700, digital: 0, tarjeta: 0, fiado: 300 });
    expect(s.top.map((t) => [t.name, t.qty])).toEqual([['Pan francés', 8], ['Sin costo', 1]]);
    const days = salesByDay(await db.sales.toArray(), 7, Date.now());
    expect(days.map((d) => d.total)).toEqual([0, 0, 0, 0, 0, 0, 1000]);
  });
});

describe('copia de respaldo', () => {
  it('restaura todo tal como estaba', async () => {
    const pan = await createProduct(input(), 10);
    await sell(await cartOf([pan, 4]));
    const before = await exportBackup();
    const text = JSON.stringify(before);
    await createProduct(input({ name: 'Otro' }), 1);
    await sell(await cartOf([pan, 1]));
    await restoreBackup(parseBackup(text));
    const after = await exportBackup();
    expect(after.tables.products).toEqual(before.tables.products);
    expect(after.tables.sales).toEqual(before.tables.sales);
    // El código que ya se usó en «Otro» no se vuelve a repartir.
    const next = await createProduct(input({ name: 'Nuevo' }), 1);
    expect((await db.products.get(next))!.code).toMatch(/^200000000003\d$/);
  });

  it('rechaza archivos ajenos o dañados sin tocar los datos', async () => {
    await createProduct(input(), 10);
    expect(() => parseBackup('hola')).toThrow('no es una copia');
    expect(() => parseBackup('null')).toThrow('no es una copia');
    expect(() => parseBackup('{"format":"mi-bodega","version":1,"tables":{"products":[]}}')).toThrow('dañada');
    expect(() => parseBackup('{"format":"mi-bodega","version":9,"tables":{}}')).toThrow('más nueva');
    expect(await db.products.count()).toBe(1);
  });
});
