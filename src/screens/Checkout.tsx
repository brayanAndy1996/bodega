import { useEffect, useState } from 'react';
import { useApp } from '../app-context';
import { CustomerPicker } from '../components/CustomerPicker';
import { Field, MoneyInput, TopBar, useSubmit } from '../components/ui';
import { cartTotal, resolveCart } from '../data/cart';
import type { PayMethod } from '../data/db';
import { registerSale } from '../data/sales';
import { billsFor } from '../lib/countries';
import { currencySymbol, formatMoney, moneyToInput, parseMoney } from '../lib/money';
import { replace } from '../lib/router';
import { methodLabel } from '../lib/texts';

const METHODS: PayMethod[] = ['efectivo', 'digital', 'tarjeta', 'fiado'];

export function Checkout() {
  const { country, cart, setCart, productsById, toast } = useApp();
  const [method, setMethod] = useState<PayMethod>('efectivo');
  const [money, setMoney] = useState('');
  const [customerId, setCustomerId] = useState<number | null>(null);
  const { busy, submit } = useSubmit((m) => toast(m, 'error'));

  const items = resolveCart(cart, productsById);
  const total = cartTotal(items);
  const received = parseMoney(money);
  const missing = method === 'efectivo' && received !== null && received < total;
  const showChange = method === 'efectivo' && received !== null;
  const empty = items.length === 0;

  useEffect(() => {
    if (empty) replace('vender');
  }, [empty]);

  const confirm = () => submit(async () => {
    const id = await registerSale({ items, method, received, customerId });
    replace(`venta/${id}?nueva`);
    setCart(() => []);
  });

  return (
    <div className="stack with-total">
      <TopBar title="Cobrar" backTo="vender" />
      <div className="big-total"><span>Total a cobrar</span><strong>{formatMoney(total)}</strong></div>

      <h2 className="section-title">¿Cómo paga?</h2>
      <div className="methods" role="group" aria-label="Medio de pago">
        {METHODS.map((m) => <button key={m} aria-pressed={m === method} onClick={() => setMethod(m)}>{methodLabel(m, country)}</button>)}
      </div>

      {method === 'efectivo' && (
        <section className="card pad">
          <Field label="¿Con cuánto paga? (opcional)">{(id) => <MoneyInput id={id} value={money} onChange={setMoney} />}</Field>
          <div className="chips">
            <button className="chip" onClick={() => setMoney('')} aria-pressed={!money}>Justo</button>
            {billsFor(total, country.bills).map((b) => (
              <button key={b} className="chip" aria-pressed={received === b} onClick={() => setMoney(moneyToInput(b))}>{currencySymbol()} {b / 100}</button>
            ))}
          </div>
        </section>
      )}
      {method === 'fiado' && (
        <>
          <h2 className="section-title">¿A quién le fías?</h2>
          <CustomerPicker value={customerId} onChange={setCustomerId} />
        </>
      )}

      <div className={`total-bar ${showChange ? '' : 'solo'}`}>
        {showChange && (
          <div role="status">
            <span>{missing ? 'Falta' : 'Vuelto'}</span>
            <strong className={missing ? 'bad' : ''}>{formatMoney(Math.abs(received - total))}</strong>
          </div>
        )}
        <button className="btn big" disabled={busy || missing || (method === 'fiado' && customerId === null)} onClick={confirm}>
          {method === 'fiado' ? 'Anotar fiado' : 'Confirmar venta'}
        </button>
      </div>
    </div>
  );
}
