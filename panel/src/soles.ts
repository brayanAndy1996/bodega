/**
 * De lo escrito a céntimos, o `null` si no es un monto. Junta las cifras, sin decimales de por medio:
 * `1.15 * 100` da 114.99. El tope lo mira el servidor.
 */
export function leerMonto(texto: string): number | null {
  const [, soles, centimos = ''] = /^(\d+)(?:[.,](\d{1,2}))?$/.exec(texto.trim()) ?? [];
  if (soles === undefined) return null;
  const monto = Number(soles + centimos.padEnd(2, '0'));
  return Number.isSafeInteger(monto) ? monto : null;
}

/** «S/ 30.50», con un espacio que no se parte al final del renglón. */
export function escribirSoles(centimos: number): string {
  const cifras = String(centimos).padStart(3, '0');
  return `S/\u00a0${cifras.slice(0, -2)}.${cifras.slice(-2)}`;
}
