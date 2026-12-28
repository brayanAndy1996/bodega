const CINCO_HORAS_MS = 5 * 60 * 60 * 1000;

/** «06/02/2027», de «2027-02-06». Es un día, no un instante: no pasa por la hora de la computadora. */
export const escribirDia = (dia: string): string => dia.split('-').reverse().join('/');

/** «26/12/2026, 21:40», en la hora de Lima, que es siempre UTC-5. Recibe milisegundos desde 1970. */
export function escribirMomento(momento: number): string {
  const lima = new Date(momento - CINCO_HORAS_MS).toISOString();
  return `${escribirDia(lima.slice(0, 10))}, ${lima.slice(11, 16)}`;
}
