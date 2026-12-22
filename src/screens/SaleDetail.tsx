import { useState } from 'react';
import { useLiveQuery } from 'dexie-react-hooks';
import { useApp } from '../app-context';
import { Icon } from '../components/Icon';
import { ConfirmSheet, Empty, qtyText, TopBar, useSubmit } from '../components/ui';
import { db } from '../data/db';
import { voidSale } from '../data/sales';
import { formatMoment } from '../lib/dates';
import { formatMoney } from '../lib/money';
import { go, replace } from '../lib/router';
import { shareText } from '../lib/share';
import { methodLabel, saleText } from '../lib/texts';

export function SaleDetail({ id, fresh }: { id: number; fresh: boolean }) {
  const { settings, country, toast } = useApp();
  const [confirming, setConfirming] = useState(false);
  const { submit } = useSubmit((m) => toast(m, 'error'));
  const data = useLiveQuery(async () => {
    const sale = await db.sales.get(id);
    return { sale, customer: sale?.customerId ? await db.customers.get(sale.customerId) : undefined };
  }, [id]);
  if (!data) return null;
  const { sale, customer } = data;
  if (!sale) return <><TopBar title="Venta" backTo="resumen" /><Empty icon="sell" title="Esa venta no existe" /></>;
  const justSold = fresh && sale.voidedAt === null;

  return (
    <>
      <TopBar title={justSold ? 'Listo' : 'Venta'} backTo={fresh ? 'vender' : 'resumen'} />
      {justSold && (
        <section className="done">
          <Icon name="check" size={44} />
          <h2>{sale.method === 'fiado' ? `Anotado a ${customer?.name ?? 'cliente'}` : 'Venta registrada'}</h2>
          {sale.received !== null && sale.received > sale.total && (
            <p>Dale de vuelto <strong>{formatMoney(sale.received - sale.total)}</strong></p>
          )}
          <button className="btn big" onClick={() => replace('vender')}>Nueva venta</button>
        </section>
      )}
      {sale.voidedAt !== null && <p className="banner bad">Venta anulada {formatMoment(sale.voidedAt).toLowerCase()}</p>}

      <section className="card list" aria-label="Detalle">
        {sale.items.map((item, i) => (
          <div className="row" key={i}>
            <span className="row-main">
              <strong>{item.name}</strong>
              <span className="note">{qtyText(item.qty, item.unit)} × {formatMoney(item.price)}</span>
            </span>
            <span className="row-total">{formatMoney(item.total)}</span>
          </div>
        ))}
        <div className="row sum">
          <span className="row-main">
            <strong>Total</strong>
            <span className="note">{formatMoment(sale.at)} · {methodLabel(sale.method, country)}{customer && ` a ${customer.name}`}</span>
          </span>
          <span className="row-total">{formatMoney(sale.total)}</span>
        </div>
      </section>

      {sale.voidedAt === null && (
        <div className="actions">
          <button className="btn ghost" onClick={() => shareText(saleText(sale, settings.storeName, country))}><Icon name="share" size={20} />Enviar detalle al cliente</button>
          {sale.customerId !== null && customer && <button className="btn ghost" onClick={() => go(`cliente/${customer.id}`)}><Icon name="book" size={20} />Ver cuenta de {customer.name}</button>}
          <button className="btn ghost danger-text" onClick={() => setConfirming(true)}>Anular venta</button>
        </div>
      )}
      {confirming && (
        <ConfirmSheet title="¿Anular esta venta?" action="Anular venta" onClose={() => setConfirming(false)} onConfirm={() => submit(async () => {
          await voidSale(id);
          setConfirming(false);
          toast('Venta anulada');
        })}>
          Los productos regresan al stock{sale.method === 'fiado' ? ' y se borra esta deuda' : ''}. La venta queda marcada como anulada.
        </ConfirmSheet>
      )}
    </>
  );
}
