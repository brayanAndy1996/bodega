import type { PayMethod, Sale } from '../data/db';
import type { Country } from './countries';
import { formatMoment } from './dates';
import { formatMoney, formatQty } from './money';

export const methodLabel = (method: PayMethod, country: Country): string =>
  ({ efectivo: 'Efectivo', digital: country.digital, tarjeta: 'Tarjeta', fiado: 'Fiado' })[method];

export function saleText(sale: Sale, storeName: string, country: Country): string {
  const lines = sale.items.map((i) => `• ${formatQty(i.qty)}${i.unit === 'kg' ? ' kg' : ''} ${i.name}: ${formatMoney(i.total)}`);
  return [
    `*${storeName}*`,
    formatMoment(sale.at),
    '',
    ...lines,
    '',
    `*Total: ${formatMoney(sale.total)}* (${methodLabel(sale.method, country)})`,
  ].join('\n');
}
