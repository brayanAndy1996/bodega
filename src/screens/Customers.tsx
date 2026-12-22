import { useState } from 'react';
import { useLiveQuery } from 'dexie-react-hooks';
import { CustomerSheet } from '../components/CustomerPicker';
import { Icon } from '../components/Icon';
import { Empty, TopBar } from '../components/ui';
import { debtByCustomer } from '../data/customers';
import { db } from '../data/db';
import { formatMoney } from '../lib/money';
import { go } from '../lib/router';

export function Customers() {
  const [adding, setAdding] = useState(false);
  const data = useLiveQuery(async () => {
    const debts = debtByCustomer(await db.credits.toArray());
    const customers = (await db.customers.toArray()).map((c) => ({ ...c, debt: debts.get(c.id) ?? 0 }));
    return customers.sort((a, b) => b.debt - a.debt || a.name.localeCompare(b.name));
  });
  if (!data) return null;
  const total = data.reduce((sum, c) => sum + Math.max(0, c.debt), 0);

  return (
    <>
      <TopBar title="Fiados" />
      {data.length > 0 && <div className="big-total"><span>Te deben en total</span><strong>{formatMoney(total)}</strong></div>}
      <button className="btn big wide" onClick={() => setAdding(true)}><Icon name="plus" />Agregar cliente</button>
      {data.length === 0 ? (
        <Empty icon="book" title="Tu cuaderno de fiados está vacío">
          <p>Al cobrar, elige «Fiado» y anota a quién. Aquí verás cuánto te debe cada cliente.</p>
        </Empty>
      ) : (
        <section className="card list" aria-label="Clientes">
          {data.map((c) => (
            <button className="row" key={c.id} onClick={() => go(`cliente/${c.id}`)}>
              <span className="row-main"><strong>{c.name}</strong>{c.debt <= 0 && <span className="note">{c.debt < 0 ? 'Tiene saldo a favor' : 'Al día'}</span>}</span>
              <span className={`row-total ${c.debt > 0 ? 'bad' : ''}`}>{c.debt === 0 ? '' : formatMoney(Math.abs(c.debt))}</span>
              <Icon name="next" size={18} />
            </button>
          ))}
        </section>
      )}
      {adding && <CustomerSheet id={null} name="" phone="" onClose={() => setAdding(false)} onSaved={(id) => go(`cliente/${id}`)} />}
    </>
  );
}
