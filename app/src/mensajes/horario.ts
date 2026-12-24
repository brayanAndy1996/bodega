// Cuándo no conviene cobrar (spec 012, contrato/valores.md, «Horario restringido»). Todo en hora de
// Lima, según el reloj del celular.
import { diaDeLima } from '../ventas/textos';

export type Restringido = 'feriado' | 'sabado' | 'domingo' | 'noche' | 'madrugada';

const HORA_MS = 60 * 60 * 1000;
const DIA_MS = 24 * HORA_MS;

/** Mes y día. */
const FIJOS = new Set([
  '01-01', '05-01', '06-07', '06-29', '07-23', '07-28', '07-29', '08-06', '08-30', '10-08', '11-01',
  '12-08', '12-09', '12-25',
]);

/** Jueves y Viernes Santo. Van en lista, hasta 2030: una ley puede mover un feriado. */
const SEMANA_SANTA = new Set([
  '2026-04-02', '2026-04-03', '2027-03-25', '2027-03-26', '2028-04-13', '2028-04-14', '2029-03-29',
  '2029-03-30', '2030-04-18', '2030-04-19',
]);

/** `null`: se puede recordar sin preguntar. */
export function horarioRestringido(instante: number): Restringido | null {
  const dia = diaDeLima(instante);
  const fecha = new Date(dia * DIA_MS);
  const iso = fecha.toISOString().slice(0, 10);
  if (FIJOS.has(iso.slice(5)) || SEMANA_SANTA.has(iso)) return 'feriado';
  if (fecha.getUTCDay() === 6) return 'sabado';
  if (fecha.getUTCDay() === 0) return 'domingo';
  const hora = new Date(instante - 5 * HORA_MS).getUTCHours();
  if (hora >= 20) return 'noche';
  return hora < 7 ? 'madrugada' : null;
}
