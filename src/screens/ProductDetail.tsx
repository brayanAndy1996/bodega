import { useState } from 'react';
import { useLiveQuery } from 'dexie-react-hooks';
import { useApp } from '../app-context';
import { Bars } from '../components/Bars';
import { Icon } from '../components/Icon';
import { StockNote } from '../components/ProductRow';
import { Empty, Field, MoneyInput, PriceTag, QtyInput, qtyText, Sheet, TopBar, useSubmit } from '../components/ui';
import { db, type MovementType, type Product } from '../data/db';
import { countStock, restock } from '../data/products';
import { formatMoment } from '../lib/dates';
import { formatMoney, formatQty, moneyToInput, parseMoney, parseQty } from '../lib/money';
import { go } from '../lib/router';

const MOVEMENTS: Record<MovementType, string> = {
  inicial: 'Stock inicial',
  venta: 'Venta',
  entrada: 'Llegó mercadería',
  conteo: 'Corrección de conteo',
  anulacion: 'Venta anulada',
};

export function ProductDetail({ id }: { id: number }) {
  const { productsById } = useApp();
  const [sheet, setSheet] = useState<'entrada' | 'conteo' | null>(null);
  const product = productsById.get(id);
  const movements = useLiveQuery(
    async () => (await db.movements.where('productId').equals(id).reverse().sortBy('id')).slice(0, 30),
    [id],
  );
  if (!product) return <><TopBar title="Producto" backTo="productos" /><Empty icon="box" title="Ese producto ya no existe" /></>;

  return (
    <>
      <TopBar title="Producto" backTo="productos">
        <button className="link" onClick={() => go(`producto/${id}/editar`)}><Icon name="edit" size={20} />Editar</button>
      </TopBar>
      <section className="card pad product-head">
        <h2>{product.name}</h2>
        <PriceTag cents={product.price} unit={product.unit} />
        <div className="stock-now">
          <strong>{qtyText(product.stock, product.unit)}</strong>
          <span>en stock</span>
          <StockNote product={product} />
        </div>
        {product.cost !== null && (
          <p className="hint">Te cuesta {formatMoney(product.cost)} y ganas {formatMoney(product.price - product.cost)} por {product.unit === 'kg' ? 'kilo' : 'unidad'}.</p>
        )}
      </section>
      <div className="two">
        <button className="btn" onClick={() => setSheet('entrada')}><Icon name="truck" />Llegó más</button>
        <button className="btn ghost" onClick={() => setSheet('conteo')}><Icon name="edit" />Corregir stock</button>
      </div>
      <section className="card pad center">
        <Bars code={product.code} />
        <button className="btn ghost" onClick={() => go(`etiquetas?id=${id}`)}><Icon name="tag" />Imprimir etiqueta</button>
      </section>
      {movements && movements.length > 0 && (
        <>
          <h2 className="section-title">Movimientos</h2>
          <section className="card list" aria-label="Movimientos">
            {movements.map((m) => (
              <div className="row" key={m.id}>
                <span className="row-main"><strong>{MOVEMENTS[m.type]}</strong><span className="note">{formatMoment(m.at)}</span></span>
                <span className="row-total">{m.qty > 0 ? '+' : ''}{formatQty(m.qty)}<small> quedan {formatQty(m.stockAfter)}</small></span>
              </div>
            ))}
          </section>
        </>
      )}
      {sheet === 'entrada' && <RestockSheet product={product} onClose={() => setSheet(null)} />}
      {sheet === 'conteo' && <CountSheet product={product} onClose={() => setSheet(null)} />}
    </>
  );
}

function RestockSheet({ product, onClose }: { product: Product; onClose: () => void }) {
  const { toast } = useApp();
  const [qty, setQty] = useState('');
  const [paid, setPaid] = useState('');
  const [price, setPrice] = useState(moneyToInput(product.price));
  const [expiry, setExpiry] = useState('');
  const { busy, submit } = useSubmit((m) => toast(m, 'error'));
  const amount = parseQty(qty) ?? 0;
  const totalPaid = parseMoney(paid);
  const priceCents = parseMoney(price) ?? 0;
  const each = amount > 0 && totalPaid !== null ? Math.round(totalPaid / amount) : null;
  const per = product.unit === 'kg' ? 'Cada kilo' : 'Cada uno';
  return (
    <Sheet title="Llegó mercadería" onClose={onClose}>
      <form onSubmit={(e) => {
        e.preventDefault();
        void submit(async () => {
          await restock(product.id, { qty: amount, totalPaid, price: priceCents, expiry: expiry || product.expiry });
          toast('Stock actualizado');
          onClose();
        });
      }}>
        <Field label="¿Cuánto llegó?">{(id) => <QtyInput id={id} unit={product.unit} value={qty} onChange={setQty} autoFocus />}</Field>
        <Field label="¿Cuánto pagaste por todo? (opcional)" hint={each !== null ? `${per} te costó ${formatMoney(each)}${priceCents > each ? ` y ganas ${formatMoney(priceCents - each)}` : ''}.` : undefined}>
          {(id) => <MoneyInput id={id} value={paid} onChange={setPaid} />}
        </Field>
        {each !== null && priceCents <= each && <p className="banner bad">Con ese costo no estás ganando. Revisa el precio de venta.</p>}
        <Field label="Precio de venta">{(id) => <MoneyInput id={id} value={price} onChange={setPrice} />}</Field>
        {product.expiry && <Field label="Nueva fecha de vencimiento">{(id) => <input id={id} type="date" value={expiry} onChange={(e) => setExpiry(e.target.value)} />}</Field>}
        <button className="btn big" disabled={busy || !(amount > 0)}>Sumar al stock</button>
      </form>
    </Sheet>
  );
}

function CountSheet({ product, onClose }: { product: Product; onClose: () => void }) {
  const { toast } = useApp();
  const [qty, setQty] = useState('');
  const { busy, submit } = useSubmit((m) => toast(m, 'error'));
  const counted = parseQty(qty);
  return (
    <Sheet title="Corregir stock" onClose={onClose}>
      <form onSubmit={(e) => {
        e.preventDefault();
        if (counted === null) return;
        void submit(async () => {
          await countStock(product.id, counted);
          toast('Stock corregido');
          onClose();
        });
      }}>
        <p>La app dice que hay {qtyText(product.stock, product.unit)}. Cuenta lo que tienes de verdad y escríbelo.</p>
        <Field label="¿Cuánto hay?">{(id) => <QtyInput id={id} unit={product.unit} value={qty} onChange={setQty} autoFocus />}</Field>
        <button className="btn big" disabled={busy || counted === null}>Guardar</button>
      </form>
    </Sheet>
  );
}
