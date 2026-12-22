import { addDays, startOfDay } from '../lib/dates';
import { roundQty } from '../lib/money';
import type { Credit, PayMethod, Sale, Unit } from './db';

export interface Summary {
  total: number;
  count: number;
  /** Ganancia de lo vendido con costo conocido. */
  profit: number;
  /** Ventas de productos sin costo registrado: no entran en la ganancia. */
  withoutCost: number;
  byMethod: Record<PayMethod, number>;
  /** Pagos de fiados recibidos en el periodo. */
  debtPaid: number;
  /** Efectivo que debería haber entrado a la caja: ventas más pagos de fiados. */
  cashIn: number;
  top: { name: string; unit: Unit; qty: number; total: number }[];
}

export function summarize(sales: Sale[], credits: Credit[]): Summary {
  const s: Summary = {
    total: 0, count: 0, profit: 0, withoutCost: 0, debtPaid: 0, cashIn: 0, top: [],
    byMethod: { efectivo: 0, digital: 0, tarjeta: 0, fiado: 0 },
  };
  const products = new Map<string, Summary['top'][number]>();
  for (const sale of sales) {
    if (sale.voidedAt !== null) continue;
    s.total += sale.total;
    s.count += 1;
    s.byMethod[sale.method] += sale.total;
    for (const item of sale.items) {
      if (item.cost === null) s.withoutCost += item.total;
      else s.profit += item.total - Math.round(item.cost * item.qty);
      if (item.productId === null) continue;
      const row = products.get(String(item.productId)) ?? { name: item.name, unit: item.unit, qty: 0, total: 0 };
      row.qty = roundQty(row.qty + item.qty);
      row.total += item.total;
      products.set(String(item.productId), row);
    }
  }
  s.cashIn = s.byMethod.efectivo;
  for (const c of credits) {
    if (c.type !== 'pago') continue;
    s.debtPaid += c.amount;
    if (c.method === 'efectivo') s.cashIn += c.amount;
  }
  s.top = [...products.values()].sort((a, b) => b.total - a.total).slice(0, 5);
  return s;
}

/** Total vendido por día, del más antiguo a hoy. */
export function salesByDay(sales: Sale[], days: number, now: number): { day: number; total: number }[] {
  const today = startOfDay(now);
  const out = Array.from({ length: days }, (_, i) => ({ day: addDays(today, i - days + 1), total: 0 }));
  for (const sale of sales) {
    if (sale.voidedAt !== null) continue;
    const slot = out.find((d) => d.day === startOfDay(sale.at));
    if (slot) slot.total += sale.total;
  }
  return out;
}
