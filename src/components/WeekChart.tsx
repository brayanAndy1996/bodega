import { useState } from 'react';
import { formatDay } from '../lib/dates';
import { formatMoney } from '../lib/money';

const weekday = (at: number) => new Date(at).toLocaleDateString('es', { weekday: 'short' }).slice(0, 3);

/** Ventas de los últimos días. Toca una barra para ver su monto. */
export function WeekChart({ data }: { data: { day: number; total: number }[] }) {
  const [selected, setSelected] = useState(data.length - 1);
  const max = Math.max(1, ...data.map((d) => d.total));
  const current = data[selected];
  return (
    <div className="week">
      <p className="week-value" role="status"><strong>{formatMoney(current.total)}</strong> {formatDay(current.day).toLowerCase()}</p>
      <div className="week-bars">
        {data.map((d, i) => (
          <button key={d.day} aria-pressed={i === selected} aria-label={`${formatDay(d.day)}: ${formatMoney(d.total)}`} onClick={() => setSelected(i)} onPointerEnter={() => setSelected(i)}>
            <span className="week-slot"><span className="week-bar" style={{ height: `${(d.total / max) * 100}%` }} /></span>
            <span className="week-day">{weekday(d.day)}</span>
          </button>
        ))}
      </div>
    </div>
  );
}
