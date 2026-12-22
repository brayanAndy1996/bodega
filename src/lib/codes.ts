/**
 * Códigos de barras.
 *
 * Los códigos que genera la app son EAN-13 que empiezan con 200: el rango
 * 200-299 está reservado mundialmente para uso interno de cada tienda, así que
 * nunca chocan con el código de fábrica de un producto.
 */
const OWN_PREFIX = '200';

export function eanCheckDigit(digits: string): number {
  let sum = 0;
  for (let i = 0; i < digits.length; i++) {
    // De derecha a izquierda, los pesos van 3, 1, 3, 1…
    sum += Number(digits[digits.length - 1 - i]) * (i % 2 === 0 ? 3 : 1);
  }
  return (10 - (sum % 10)) % 10;
}

const hasValidCheck = (code: string) => eanCheckDigit(code.slice(0, -1)) === Number(code.at(-1));

export const isEan13 = (code: string) => /^\d{13}$/.test(code) && hasValidCheck(code);
export const isEan8 = (code: string) => /^\d{8}$/.test(code) && hasValidCheck(code);

/**
 * Un mismo producto importado puede leerse como UPC-A (12 cifras) o como
 * EAN-13 (las mismas con un 0 delante). Se guarda siempre la forma de 13.
 */
export function normalizeCode(raw: string): string {
  const code = raw.trim().replace(/\s+/g, '').toUpperCase();
  return /^\d{12}$/.test(code) && hasValidCheck(code) ? `0${code}` : code;
}

export function makeOwnCode(sequence: number): string {
  const body = OWN_PREFIX + String(sequence).padStart(9, '0');
  return body + eanCheckDigit(body);
}

export const isOwnCode = (code: string) => isEan13(code) && code.startsWith(OWN_PREFIX);

/** Código que se puede imprimir como barras y volver a leer. */
export const isPrintableCode = (code: string) => /^[\x21-\x7e]{1,40}$/.test(code);

export type Symbology = 'EAN13' | 'EAN8' | 'CODE128';
export function symbologyFor(code: string): Symbology {
  if (isEan13(code)) return 'EAN13';
  if (isEan8(code)) return 'EAN8';
  return 'CODE128';
}
