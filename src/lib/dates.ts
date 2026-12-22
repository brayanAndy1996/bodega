export const DAY_MS = 86_400_000;

export function startOfDay(at: number | Date): number {
  const d = new Date(at);
  d.setHours(0, 0, 0, 0);
  return d.getTime();
}

/** Suma días de calendario (no de 24 h, por los cambios de horario). */
export function addDays(at: number, days: number): number {
  const d = new Date(at);
  d.setDate(d.getDate() + days);
  return d.getTime();
}

export function startOfMonth(at: number): number {
  const d = new Date(startOfDay(at));
  d.setDate(1);
  return d.getTime();
}

/** Fecha local «AAAA-MM-DD». */
export function isoDay(at: number): string {
  const d = new Date(at);
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

/** Días que faltan para una fecha «AAAA-MM-DD» (negativo si ya pasó). */
export function daysUntil(day: string, now: number): number {
  const [y, m, d] = day.split('-').map(Number);
  return Math.round((new Date(y, m - 1, d).getTime() - startOfDay(now)) / DAY_MS);
}

export const formatTime = (at: number) =>
  new Date(at).toLocaleTimeString('es', { hour: 'numeric', minute: '2-digit', hour12: true });

export function formatDay(at: number, now = Date.now()): string {
  const diff = Math.round((startOfDay(now) - startOfDay(at)) / DAY_MS);
  if (diff === 0) return 'Hoy';
  if (diff === 1) return 'Ayer';
  return new Date(at).toLocaleDateString('es', { day: 'numeric', month: 'short', year: diff > 300 ? 'numeric' : undefined });
}

export const formatMoment = (at: number) => `${formatDay(at)}, ${formatTime(at)}`;

export function expiryLabel(day: string, now = Date.now()): string {
  const days = daysUntil(day, now);
  if (days < 0) return days === -1 ? 'Venció ayer' : `Venció hace ${-days} días`;
  if (days === 0) return 'Vence hoy';
  if (days === 1) return 'Vence mañana';
  return `Vence en ${days} días`;
}
