import { useState } from 'react';
import { useLiveQuery } from 'dexie-react-hooks';
import { useApp } from '../app-context';
import { Icon } from '../components/Icon';
import { Choice, Empty, qtyText, TopBar } from '../components/ui';
import { WeekChart } from '../components/WeekChart';
import { db, type PayMethod } from '../data/db';
import { isExpired, isExpiring, isLow } from '../data/products';
import { salesByDay, summarize } from '../data/reports';
import { addDays, DAY_MS, formatMoment, startOfDay, startOfMonth } from '../lib/dates';
import { formatMoney } from '../lib/money';
import { go } from '../lib/router';
import { methodLabel } from '../lib/texts';

type Period = 'hoy' | 'semana' | 'mes';
const BACKUP_EVERY_DAYS = 7;
const RECENT = 15;

export function SummaryScreen() {
  const { settings, country, products } = useApp();
  const [period, setPeriod] = useState<Period>('hoy');
  const [allSales, setAllSales] = useState(false);
  const data = useLiveQuery(async () => {
    const now = Date.now();
    const from = { hoy: startOfDay(now), semana: startOfDay(addDays(now, -6)), mes: startOfMonth(now) }[period];
    const [sales, credits, week, first] = await Promise.all([
      db.sales.where('at').aboveOrEqual(from).reverse().toArray(),
      db.credits.where('at').aboveOrEqual(from).toArray(),
      db.sales.where('at').aboveOrEqual(startOfDay(addDays(now, -6))).toArray(),
      db.sales.orderBy('at').first(),
    ]);
    const lastSafe = settings.lastBackupAt ?? first?.at;
    return {
      sales,
      summary: summarize(sales, credits),
      week: salesByDay(week, 7, now),
      needsBackup: first !== undefined && lastSafe !== undefined && now - lastSafe > BACKUP_EVERY_DAYS * DAY_MS,
    };
  }, [period, settings.lastBackupAt]);

  const low = products.filter(isLow).length;
  const expired = products.filter((p) => isExpired(p)).length;
  const expiring = products.filter((p) => isExpiring(p)).length - expired;
  const s = data?.summary;

  return (
    <>
      <TopBar title="Resumen">
        <button className="link" onClick={() => go('ajustes')}><Icon name="gear" size={20} />Ajustes</button>
      </TopBar>

      {data?.needsBackup && (
        <button className="alert-row" onClick={() => go('ajustes')}>
          <Icon name="alert" /><span><strong>Haz una copia de respaldo</strong>Si se pierde el celular, no pierdes tus datos.</span><Icon name="next" size={18} />
        </button>
      )}
      {expired > 0 && (
        <button className="alert-row" onClick={() => go('productos?ver=por-vencer')}>
          <Icon name="alert" /><span><strong>{expired} {expired === 1 ? 'producto vencido' : 'productos vencidos'}</strong>Sácalo de la venta y corrige el stock</span><Icon name="next" size={18} />
        </button>
      )}
      {low > 0 && (
        <button className="alert-row" onClick={() => go('compras')}>
          <Icon name="box" /><span><strong>{low} {low === 1 ? 'producto' : 'productos'} por acabarse</strong>Ver lista de compras</span><Icon name="next" size={18} />
        </button>
      )}
      {expiring > 0 && (
        <button className="alert-row" onClick={() => go('productos?ver=por-vencer')}>
          <Icon name="alert" /><span><strong>{expiring} {expiring === 1 ? 'producto' : 'productos'} por vencer</strong>Ofrécelo primero</span><Icon name="next" size={18} />
        </button>
      )}

      <Choice label="Periodo" value={period} onChange={setPeriod} options={[{ value: 'hoy', label: 'Hoy' }, { value: 'semana', label: '7 días' }, { value: 'mes', label: 'Este mes' }]} />

      {data && s && (
        <>
          <div className="big-total"><span>Vendiste</span><strong>{formatMoney(s.total)}</strong></div>
          <div className="stats">
            <div><span>Ganancia</span><strong>{formatMoney(s.profit)}</strong></div>
            <div><span>Ventas</span><strong>{s.count}</strong></div>
            <div><span>Efectivo que entró</span><strong>{formatMoney(s.cashIn)}</strong></div>
          </div>
          {s.withoutCost > 0 && <p className="hint">La ganancia no cuenta {formatMoney(s.withoutCost)} vendidos sin costo registrado. Ponle el costo a tus productos para verla completa.</p>}

          {s.count > 0 && (
            <section className="card list" aria-label="Por medio de pago">
              {(Object.keys(s.byMethod) as PayMethod[]).filter((m) => s.byMethod[m] > 0).map((m) => (
                <div className="row slim" key={m}><span className="row-main">{methodLabel(m, country)}</span><span className="row-total">{formatMoney(s.byMethod[m])}</span></div>
              ))}
              {s.debtPaid > 0 && <div className="row slim"><span className="row-main">Pagos de fiados recibidos</span><span className="row-total">{formatMoney(s.debtPaid)}</span></div>}
            </section>
          )}

          {data.week.some((d) => d.total > 0) && (
            <><h2 className="section-title">Últimos 7 días</h2><section className="card pad"><WeekChart data={data.week} /></section></>
          )}

          {s.top.length > 0 && (
            <>
              <h2 className="section-title">Lo que más vendiste</h2>
              <section className="card list" aria-label="Más vendidos">
                {s.top.map((t, i) => (
                  <div className="row slim" key={i}><span className="row-main"><strong>{t.name}</strong><span className="note">{qtyText(t.qty, t.unit)}{t.unit === 'unidad' && (t.qty === 1 ? ' unidad' : ' unidades')}</span></span><span className="row-total">{formatMoney(t.total)}</span></div>
                ))}
              </section>
            </>
          )}

          {data.sales.length > 0 ? (
            <>
              <h2 className="section-title">Ventas</h2>
              <section className="card list" aria-label="Ventas">
                {data.sales.slice(0, allSales ? undefined : RECENT).map((sale) => (
                  <button className="row" key={sale.id} onClick={() => go(`venta/${sale.id}`)}>
                    <span className="row-main">
                      <strong>{sale.items.map((i) => i.name).join(', ')}</strong>
                      <span className="note">{formatMoment(sale.at)} · {sale.voidedAt !== null ? 'Anulada' : methodLabel(sale.method, country)}</span>
                    </span>
                    <span className={`row-total ${sale.voidedAt !== null ? 'void' : ''}`}>{formatMoney(sale.total)}</span>
                  </button>
                ))}
              </section>
              {!allSales && data.sales.length > RECENT && <button className="btn ghost wide" onClick={() => setAllSales(true)}>Ver las {data.sales.length} ventas</button>}
            </>
          ) : <Empty icon="chart" title="Sin ventas en este periodo" />}
        </>
      )}
    </>
  );
}
