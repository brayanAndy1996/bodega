import { db, UserError, type PayMethod, type SaleItem } from './db';
import { moveStock } from './products';

export interface NewSale {
  items: SaleItem[];
  method: PayMethod;
  received: number | null;
  customerId: number | null;
}

export function registerSale({ items, method, received, customerId }: NewSale): Promise<number> {
  return db.transaction('rw', [db.sales, db.products, db.movements, db.credits, db.customers], async () => {
    if (!items.length) throw new UserError('No hay productos en la venta.');
    const total = items.reduce((sum, i) => sum + i.total, 0);
    if (method === 'fiado' && (customerId === null || !(await db.customers.get(customerId)))) {
      throw new UserError('Elige a quién le fías.');
    }
    if (method === 'efectivo' && received !== null && received < total) {
      throw new UserError('El pago no alcanza para el total.');
    }
    const at = Date.now();
    const saleId = await db.sales.add({
      at,
      items: items.map(({ productId, name, unit, qty, price, cost, total }) => ({ productId, name, unit, qty, price, cost, total })),
      total,
      method,
      received: method === 'efectivo' ? received : null,
      customerId: method === 'fiado' ? customerId : null,
      voidedAt: null,
    });
    for (const item of items) {
      const product = item.productId === null ? undefined : await db.products.get(item.productId);
      if (!product) continue;
      // Se permite vender aunque el stock diga 0: si el producto está en la mano, existe.
      await moveStock(product, 'venta', -item.qty, at);
      await db.products.update(product.id, { timesSold: product.timesSold + 1 });
    }
    if (method === 'fiado') {
      await db.credits.add({ customerId: customerId!, at, type: 'fiado', amount: total, saleId, method: null });
    }
    return saleId;
  });
}

/** Anula una venta: devuelve el stock y borra la deuda, pero la venta queda en el historial. */
export function voidSale(id: number): Promise<void> {
  return db.transaction('rw', db.sales, db.products, db.movements, db.credits, async () => {
    const sale = await db.sales.get(id);
    if (!sale || sale.voidedAt !== null) return;
    await db.sales.update(id, { voidedAt: Date.now() });
    for (const item of sale.items) {
      const product = item.productId === null ? undefined : await db.products.get(item.productId);
      if (product) await moveStock(product, 'anulacion', item.qty);
    }
    await db.credits.where('saleId').equals(id).delete();
  });
}
