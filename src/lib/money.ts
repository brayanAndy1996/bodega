import { COUNTRIES, type Country } from './countries';

/**
 * El dinero se guarda siempre como un entero de céntimos (S/ 2.50 → 250) para
 * que las sumas nunca arrastren errores de decimales.
 */
let country: Country = COUNTRIES[0];

export const setMoneyCountry = (c: Country) => {
  country = c;
};
export const currencySymbol = () => country.symbol;
export const moneyDecimals = () => country.decimals;

export function formatAmount(cents: number): string {
  return (cents / 100).toLocaleString(country.locale, {
    minimumFractionDigits: country.decimals,
    maximumFractionDigits: country.decimals,
    useGrouping: true,
  });
}

export function formatMoney(cents: number): string {
  const sign = cents < 0 ? '-' : '';
  return `${sign}${country.symbol} ${formatAmount(Math.abs(cents))}`;
}

/** Texto para rellenar un campo editable (sin separador de miles). */
export function moneyToInput(cents: number | null): string {
  if (cents === null) return '';
  return country.decimals === 0 ? String(Math.round(cents / 100)) : (cents / 100).toFixed(2);
}

/** Acepta «2.50», «2,50» y «1.500». Devuelve null si no es un monto válido. */
export function parseMoney(text: string): number | null {
  const clean = text.replace(/[^\d.,]/g, '');
  if (!/\d/.test(clean)) return null;
  // Grupos de exactamente tres cifras son miles: «1.500» → 1500.
  if (/^\d{1,3}([.,]\d{3})+$/.test(clean)) return Number(clean.replace(/[.,]/g, '')) * 100;
  const cut = Math.max(clean.lastIndexOf('.'), clean.lastIndexOf(','));
  if (cut === -1) return Number(clean) * 100;
  const whole = clean.slice(0, cut).replace(/[.,]/g, '') || '0';
  const fraction = clean.slice(cut + 1);
  return Math.round(Number(`${whole}.${fraction || '0'}`) * 100);
}

/** Cantidades: enteras por unidad, hasta 3 decimales (gramos) por kilo. */
export function parseQty(text: string): number | null {
  const clean = text.trim().replace(',', '.');
  if (!/^\d*\.?\d*$/.test(clean) || !/\d/.test(clean)) return null;
  return roundQty(Number(clean));
}

export const roundQty = (n: number) => Math.round(n * 1000) / 1000;

export const formatQty = (n: number) =>
  n.toLocaleString(country.locale, { maximumFractionDigits: 3 });
