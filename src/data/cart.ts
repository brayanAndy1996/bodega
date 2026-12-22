import { roundQty } from '../lib/money';
import type { Product, SaleItem } from './db';

/** Del carrito solo se guarda qué y cuánto; nombre y precio salen del producto al día. */
export type CartLine =
  | { key: string; productId: number; qty: number; /** Venta por monto: «dame 2 soles de azúcar». */ amount: number | null }
  | { key: string; productId: null; name: string; price: number; qty: number };

export interface ResolvedLine extends SaleItem {
  key: string;
  product: Product | null;
}

export const lineTotal = (price: number, qty: number) => Math.round(price * qty);

export function resolveCart(lines: CartLine[], products: Map<number, Product>): ResolvedLine[] {
  const out: ResolvedLine[] = [];
  for (const line of lines) {
    if (line.productId === null) {
      const { key, name, price, qty } = line;
      out.push({ key, product: null, productId: null, name, unit: 'unidad', qty, price, cost: null, total: lineTotal(price, qty) });
      continue;
    }
    const product = products.get(line.productId);
    if (!product) continue; // Se borró mientras estaba en el carrito.
    const { name, unit, price, cost } = product;
    out.push({
      key: line.key, product, productId: product.id, name, unit, qty: line.qty, price, cost,
      total: line.amount ?? lineTotal(price, line.qty),
    });
  }
  return out;
}

export const cartTotal = (lines: ResolvedLine[]) => lines.reduce((sum, l) => sum + l.total, 0);

/** Suma al producto si ya está en el carrito; lo último agregado queda arriba. */
export function addToCart(lines: CartLine[], productId: number, qty: number, amount: number | null = null): CartLine[] {
  const key = `p${productId}`;
  const old = lines.find((l) => l.key === key);
  if (!old || old.productId === null) return [{ key, productId, qty, amount }, ...lines];
  return [
    {
      key,
      productId,
      qty: roundQty(old.qty + qty),
      // Dos ventas por monto se suman; si se mezcla con peso, vuelve a mandar el peso.
      amount: old.amount !== null && amount !== null ? old.amount + amount : null,
    },
    ...lines.filter((l) => l !== old),
  ];
}

export function setCartQty(lines: CartLine[], key: string, qty: number, amount: number | null = null): CartLine[] {
  if (!(qty > 0)) return lines.filter((l) => l.key !== key);
  return lines.map((l) => {
    if (l.key !== key) return l;
    return l.productId === null ? { ...l, qty } : { ...l, qty, amount };
  });
}

/** Peso que corresponde a un monto en productos por kilo. */
export const qtyForAmount = (amount: number, price: number) => roundQty(amount / price);
