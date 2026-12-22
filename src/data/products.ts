import { isPrintableCode, makeOwnCode, normalizeCode } from '../lib/codes';
import { daysUntil } from '../lib/dates';
import { roundQty } from '../lib/money';
import { db, UserError, type Movement, type Product, type Unit } from './db';

export interface ProductInput {
  /** Vacío = la app genera uno. */
  code: string;
  name: string;
  price: number;
  cost: number | null;
  minStock: number;
  unit: Unit;
  expiry: string | null;
}

export const EXPIRY_WARNING_DAYS = 15;
export const isLow = (p: Product) => p.stock <= p.minStock;
const daysLeft = (p: Product, now: number) => (p.expiry === null || p.stock <= 0 ? Infinity : daysUntil(p.expiry, now));
export const isExpired = (p: Product, now = Date.now()) => daysLeft(p, now) < 0;
/** Ya vencido o por vencer pronto. */
export const isExpiring = (p: Product, now = Date.now()) => daysLeft(p, now) <= EXPIRY_WARNING_DAYS;

export const findByCode = (code: string) => db.products.where('code').equals(normalizeCode(code)).first();

/**
 * Siguiente código propio libre. El contador nunca retrocede: si se borra un
 * producto, su etiqueta impresa no puede terminar cobrando otro.
 */
async function nextOwnCode(): Promise<string> {
  const saved = (await db.settings.get('ownCodeSequence'))?.value;
  let sequence = typeof saved === 'number' ? saved : 0;
  let code: string;
  do {
    sequence += 1;
    code = makeOwnCode(sequence);
  } while (await findByCode(code));
  await db.settings.put({ key: 'ownCodeSequence', value: sequence });
  return code;
}

async function checkInput(input: ProductInput, ownId: number | null): Promise<ProductInput> {
  const name = input.name.trim();
  if (!name) throw new UserError('Escribe el nombre del producto.');
  if (!(input.price > 0)) throw new UserError('Escribe el precio de venta.');
  const code = normalizeCode(input.code);
  if (code) {
    if (!isPrintableCode(code)) throw new UserError('El código solo puede tener letras sin tilde y números.');
    const other = await findByCode(code);
    if (other && other.id !== ownId) throw new UserError(`Ese código ya lo tiene «${other.name}».`);
  }
  return { ...input, name, code };
}

export function createProduct(input: ProductInput, stock: number): Promise<number> {
  return db.transaction('rw', db.products, db.movements, db.settings, async () => {
    const data = await checkInput(input, null);
    const now = Date.now();
    const id = await db.products.add({
      ...data,
      code: data.code || (await nextOwnCode()),
      stock: roundQty(stock),
      timesSold: 0,
      createdAt: now,
      updatedAt: now,
    });
    if (stock !== 0) await logMovement(id, 'inicial', stock, stock, now);
    return id;
  });
}

export function updateProduct(id: number, input: ProductInput): Promise<void> {
  return db.transaction('rw', db.products, db.settings, async () => {
    const data = await checkInput(input, id);
    await db.products.update(id, { ...data, code: data.code || (await nextOwnCode()), updatedAt: Date.now() });
  });
}

export function deleteProduct(id: number): Promise<void> {
  return db.transaction('rw', db.products, db.movements, async () => {
    await db.products.delete(id);
    await db.movements.where('productId').equals(id).delete();
  });
}

function logMovement(productId: number, type: Movement['type'], qty: number, stockAfter: number, at = Date.now()) {
  return db.movements.add({ productId, type, qty: roundQty(qty), stockAfter: roundQty(stockAfter), at });
}

/** Cambia el stock y deja el rastro en el historial. Debe llamarse dentro de una transacción. */
export async function moveStock(product: Product, type: Movement['type'], qty: number, at?: number): Promise<void> {
  const stock = roundQty(product.stock + qty);
  await db.products.update(product.id, { stock, updatedAt: Date.now() });
  await logMovement(product.id, type, qty, stock, at);
}

export interface Restock {
  qty: number;
  /** Lo que se pagó por todo lo que llegó. */
  totalPaid: number | null;
  price: number;
  expiry: string | null;
}

export function restock(id: number, { qty, totalPaid, price, expiry }: Restock): Promise<void> {
  return db.transaction('rw', db.products, db.movements, async () => {
    const product = await db.products.get(id);
    if (!product) throw new UserError('Ese producto ya no existe.');
    if (!(qty > 0)) throw new UserError('Escribe cuánto llegó.');
    if (!(price > 0)) throw new UserError('Escribe el precio de venta.');
    await moveStock(product, 'entrada', qty);
    await db.products.update(id, {
      price,
      expiry,
      ...(totalPaid === null ? {} : { cost: Math.round(totalPaid / qty) }),
    });
  });
}

/** Deja el stock igual a lo contado a mano. */
export function countStock(id: number, counted: number): Promise<void> {
  return db.transaction('rw', db.products, db.movements, async () => {
    const product = await db.products.get(id);
    if (!product) throw new UserError('Ese producto ya no existe.');
    const diff = roundQty(counted - product.stock);
    if (diff !== 0) await moveStock(product, 'conteo', diff);
  });
}

const plain = (s: string) => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();

/** Busca por palabras sueltas, sin importar tildes ni mayúsculas, o por código. */
export function searchProducts(products: Product[], query: string): Product[] {
  const words = plain(query).split(/\s+/).filter(Boolean);
  if (!words.length) return products;
  const code = normalizeCode(query);
  return products.filter((p) => {
    const name = plain(p.name);
    return words.every((w) => name.includes(w)) || (code.length >= 3 && p.code.includes(code));
  });
}
