import { useState } from 'react';
import { useLiveQuery } from 'dexie-react-hooks';
import { useApp } from '../app-context';
import { CustomerSheet } from '../components/CustomerPicker';
import { Icon } from '../components/Icon';
import { Choice, ConfirmSheet, Empty, Field, MoneyInput, Sheet, TopBar, useSubmit } from '../components/ui';
import { debtOf, deleteCustomer, registerPayment } from '../data/customers';
import { db, type Credit } from '../data/db';
import { formatMoment } from '../lib/dates';
import { formatMoney, moneyToInput, parseMoney } from '../lib/money';
import { go, replace } from '../lib/router';
import { whatsappLink } from '../lib/share';
import { methodLabel } from '../lib/texts';

export function CustomerDetail({ id }: { id: number }) {
  const { settings, country, toast } = useApp();
  const [sheet, setSheet] = useState<'pago' | 'editar' | 'borrar' | null>(null);
  const { submit } = useSubmit((m) => toast(m, 'error'));
  const data = useLiveQuery(async () => ({
    customer: await db.customers.get(id),
    credits: await db.credits.where('customerId').equals(id).reverse().sortBy('at'),
  }), [id]);
  if (!data) return null;
  const { customer, credits } = data;
  if (!customer) return <><TopBar title="Cliente" backTo="fiados" /><Empty icon="book" title="Ese cliente ya no existe" /></>;
  const debt = debtOf(credits);
  const reminder = `Hola ${customer.name}, te saluda ${settings.storeName}. Tu cuenta pendiente es de ${formatMoney(debt)}. ¡Gracias!`;

  return (
    <>
      <TopBar title={customer.name} backTo="fiados">
        <button className="link" onClick={() => setSheet('editar')}><Icon name="edit" size={20} />Editar</button>
      </TopBar>
      <div className="big-total"><span>{debt < 0 ? 'Saldo a favor' : 'Te debe'}</span><strong>{formatMoney(Math.abs(debt))}</strong></div>
      {debt > 0 && (
        <div className="actions">
          <button className="btn big" onClick={() => setSheet('pago')}>Registrar pago</button>
          <a className="btn ghost" href={whatsappLink(customer, reminder, country)} target="_blank" rel="noopener"><Icon name="share" size={20} />Recordar por WhatsApp</a>
        </div>
      )}
      {credits.length > 0 ? (
        <section className="card list" aria-label="Cuenta">
          {credits.map((c) => {
            const body = (
              <>
                <span className="row-main">
                  <strong>{c.type === 'fiado' ? 'Se llevó fiado' : 'Pagó'}</strong>
                  <span className="note">{formatMoment(c.at)}{c.method && ` · ${methodLabel(c.method, country)}`}</span>
                </span>
                <span className="row-total">{c.type === 'pago' && '−'}{formatMoney(c.amount)}</span>
              </>
            );
            return c.saleId === null
              ? <div className="row" key={c.id}>{body}</div>
              : <button className="row" key={c.id} onClick={() => go(`venta/${c.saleId}`)}>{body}<Icon name="next" size={18} /></button>;
          })}
        </section>
      ) : <p className="nothing">Todavía no se ha llevado nada fiado.</p>}
      {debt === 0 && <button className="btn ghost danger-text wide" onClick={() => setSheet('borrar')}>Borrar cliente</button>}

      {sheet === 'pago' && <PaymentSheet customerId={id} debt={debt} onClose={() => setSheet(null)} />}
      {sheet === 'editar' && <CustomerSheet id={id} name={customer.name} phone={customer.phone} onClose={() => setSheet(null)} onSaved={() => setSheet(null)} />}
      {sheet === 'borrar' && (
        <ConfirmSheet title={`¿Borrar a ${customer.name}?`} action="Borrar" onClose={() => setSheet(null)} onConfirm={() => submit(async () => {
          await deleteCustomer(id);
          toast('Cliente borrado');
          replace('fiados');
        })}>
          No debe nada. Sus compras anteriores siguen en el resumen.
        </ConfirmSheet>
      )}
    </>
  );
}

function PaymentSheet({ customerId, debt, onClose }: { customerId: number; debt: number; onClose: () => void }) {
  const { country, toast } = useApp();
  const [money, setMoney] = useState('');
  const [method, setMethod] = useState<NonNullable<Credit['method']>>('efectivo');
  const { busy, submit } = useSubmit((m) => toast(m, 'error'));
  const amount = parseMoney(money) ?? 0;
  return (
    <Sheet title="Registrar pago" onClose={onClose}>
      <form onSubmit={(e) => {
        e.preventDefault();
        void submit(async () => {
          await registerPayment(customerId, amount, method);
          toast(amount === debt ? 'Cuenta saldada' : 'Pago registrado');
          onClose();
        });
      }}>
        <Field label="¿Cuánto pagó?" hint={amount > debt ? 'Es más de lo que debe.' : amount > 0 && amount < debt ? `Quedará debiendo ${formatMoney(debt - amount)}.` : undefined}>
          {(id) => <MoneyInput id={id} value={money} onChange={setMoney} autoFocus />}
        </Field>
        <div className="chips"><button type="button" className="chip" onClick={() => setMoney(moneyToInput(debt))}>Todo: {formatMoney(debt)}</button></div>
        <Choice label="Medio de pago" value={method} onChange={setMethod} options={(['efectivo', 'digital', 'tarjeta'] as const).map((m) => ({ value: m, label: methodLabel(m, country) }))} />
        <button className="btn big" disabled={busy || !(amount > 0) || amount > debt}>Guardar pago</button>
      </form>
    </Sheet>
  );
}
