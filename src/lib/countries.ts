export interface Country {
  id: string;
  name: string;
  symbol: string;
  decimals: 0 | 2;
  locale: string;
  dial: string;
  /** Billetes y monedas grandes: atajos para «¿con cuánto paga?». */
  bills: number[];
  /** Cómo se llama ahí pagar con el celular. */
  digital: string;
}

export const COUNTRIES: Country[] = [
  { id: 'PE', name: 'Perú', symbol: 'S/', decimals: 2, locale: 'es-PE', dial: '51', bills: [5, 10, 20, 50, 100, 200], digital: 'Yape / Plin' },
  { id: 'AR', name: 'Argentina', symbol: '$', decimals: 2, locale: 'es-AR', dial: '54', bills: [1000, 2000, 10000, 20000], digital: 'Mercado Pago' },
  { id: 'BO', name: 'Bolivia', symbol: 'Bs', decimals: 2, locale: 'es-BO', dial: '591', bills: [10, 20, 50, 100, 200], digital: 'QR' },
  { id: 'CL', name: 'Chile', symbol: '$', decimals: 0, locale: 'es-CL', dial: '56', bills: [1000, 2000, 5000, 10000, 20000], digital: 'Transferencia' },
  { id: 'CO', name: 'Colombia', symbol: '$', decimals: 0, locale: 'es-CO', dial: '57', bills: [2000, 5000, 10000, 20000, 50000, 100000], digital: 'Nequi / Daviplata' },
  { id: 'EC', name: 'Ecuador', symbol: '$', decimals: 2, locale: 'es-EC', dial: '593', bills: [1, 5, 10, 20, 50], digital: 'Transferencia' },
  { id: 'US', name: 'Estados Unidos', symbol: '$', decimals: 2, locale: 'es-US', dial: '1', bills: [1, 5, 10, 20, 50, 100], digital: 'Zelle / Cash App' },
  { id: 'GT', name: 'Guatemala', symbol: 'Q', decimals: 2, locale: 'es-GT', dial: '502', bills: [5, 10, 20, 50, 100, 200], digital: 'Transferencia' },
  { id: 'MX', name: 'México', symbol: '$', decimals: 2, locale: 'es-MX', dial: '52', bills: [20, 50, 100, 200, 500], digital: 'Transferencia' },
  { id: 'DO', name: 'República Dominicana', symbol: 'RD$', decimals: 2, locale: 'es-DO', dial: '1', bills: [50, 100, 200, 500, 1000, 2000], digital: 'Transferencia' },
];

export const countryById = (id: string): Country => COUNTRIES.find((c) => c.id === id) ?? COUNTRIES[0];

export function guessCountry(languages: readonly string[]): string {
  for (const lang of languages) {
    const region = lang.split('-')[1]?.toUpperCase();
    if (region && COUNTRIES.some((c) => c.id === region)) return region;
  }
  return 'PE';
}

/** Montos redondos con los que suelen pagar un total (en céntimos), de menor a mayor. */
export function billsFor(total: number, bills: number[]): number[] {
  const options = bills.map((b) => Math.ceil(total / (b * 100)) * b * 100).filter((v) => v > total);
  return [...new Set(options)].sort((a, b) => a - b).slice(0, 4);
}
