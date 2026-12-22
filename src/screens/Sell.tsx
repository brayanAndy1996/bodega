import { useEffect, useMemo, useRef, useState } from 'react';
import { useApp } from '../app-context';
import { Icon } from '../components/Icon';
import { ProductRow } from '../components/ProductRow';
import { Scanner } from '../components/Scanner';
import { ConfirmSheet, Field, MoneyInput, PriceTag, QtyInput, qtyText, Sheet, TopBar } from '../components/ui';
import { addToCart, cartTotal, qtyForAmount, resolveCart, setCartQty, type ResolvedLine } from '../data/cart';
import type { Product } from '../data/db';
import { isExpired, searchProducts } from '../data/products';
import { isOwnCode, normalizeCode } from '../lib/codes';
import { expiryLabel } from '../lib/dates';
import { signal, unlockSound } from '../lib/feedback';
import { formatMoney, formatQty, moneyToInput, parseMoney, parseQty } from '../lib/money';
import { go, replace, useRoute } from '../lib/router';

// La cámara se reabre sola en la siguiente venta si se dejó encendida.
let cameraWasOn = false;

type Popup =
  | { type: 'peso'; product: Product; line: ResolvedLine | null }
  | { type: 'monto' }
  | { type: 'vaciar' }
  | { type: 'desconocido'; code: string };

export function Sell() {
  const { settings, products, productsById, cart, setCart, toast } = useApp();
  const weighId = Number(useRoute().params.get('pesar'));
  const [camera, setCamera] = useState(cameraWasOn);
  const [query, setQuery] = useState('');
  const [flash, setFlash] = useState<{ name: string; detail: string } | null>(null);
  const [popup, setPopup] = useState<Popup | null>(() => {
    const product = productsById.get(weighId);
    return product ? { type: 'peso', product, line: null } : null;
  });

  useEffect(() => {
    if (!flash) return;
    const timer = setTimeout(() => setFlash(null), 1800);
    return () => clearTimeout(timer);
  }, [flash]);

  const lines = resolveCart(cart, productsById);
  const total = cartTotal(lines);
  const found = query.trim() ? searchProducts(products, query).slice(0, 20) : null;

  // Primero lo que no se puede escanear de fábrica (pan, huevos, granel), luego lo más vendido.
  const quick = useMemo(
    () => [...products]
      .sort((a, b) => Number(isOwnCode(b.code)) - Number(isOwnCode(a.code)) || b.timesSold - a.timesSold)
      .slice(0, 12),
    [products],
  );

  const toggleCamera = (on: boolean) => {
    if (on) unlockSound();
    cameraWasOn = on;
    setCamera(on);
  };

  const closePopup = () => {
    setPopup(null);
    if (weighId) replace('vender');
  };

  const add = (product: Product) => {
    setQuery('');
    if (isExpired(product)) toast(`Ojo: ${product.name}. ${expiryLabel(product.expiry!)}. Revísalo antes de vender.`, 'error');
    if (product.unit === 'kg') return setPopup({ type: 'peso', product, line: null });
    setCart((c) => addToCart(c, product.id, 1));
    const qty = (cart.find((l) => l.productId === product.id)?.qty ?? 0) + 1;
    setFlash({ name: product.name, detail: `${formatMoney(product.price)}${qty > 1 ? ` · van ${formatQty(qty)}` : ''}` });
  };

  const onCode = (raw: string) => {
    const code = normalizeCode(raw);
    const product = products.find((p) => p.code === code);
    signal(product !== undefined);
    if (product) add(product);
    else setPopup({ type: 'desconocido', code });
  };

  const onEnter = () => {
    const code = normalizeCode(query);
    if (!code) return;
    // Un lector de barras USB o Bluetooth escribe el código y pulsa Enter.
    if (/^\d{8,}$/.test(code) || products.some((p) => p.code === code)) {
      setQuery('');
      onCode(code);
    } else if (found?.length === 1) add(found[0]);
  };

  return (
    <div className={`stack ${lines.length ? 'with-total' : ''}`}>
      <TopBar title={settings.storeName}>
        {lines.length > 0 && <button className="link" onClick={() => setPopup({ type: 'vaciar' })}>Vaciar</button>}
      </TopBar>

      {camera ? (
        <Scanner onCode={onCode} paused={popup !== null}>
          <button className="scanner-close" onClick={() => toggleCamera(false)}>Cerrar cámara</button>
          {flash && <div className="scanner-flash" role="status"><strong>{flash.name}</strong><span>{flash.detail}</span></div>}
        </Scanner>
      ) : (
        <button className="btn scan-btn" onClick={() => toggleCamera(true)}><Icon name="scan" size={34} />Escanear</button>
      )}

      <form className="search" role="search" onSubmit={(e) => { e.preventDefault(); onEnter(); }}>
        <Icon name="search" />
        <input type="search" value={query} onChange={(e) => setQuery(e.target.value)} placeholder="Buscar por nombre o código" aria-label="Buscar producto" autoComplete="off" enterKeyHint="search" />
      </form>

      {found ? (
        <section className="card list" aria-label="Resultados">
          {found.map((p) => <ProductRow key={p.id} product={p} onClick={() => add(p)} />)}
          {!found.length && (
            <div className="nothing">
              <p>No hay productos con «{query.trim()}».</p>
              <button className="btn small" onClick={() => go('producto/nuevo?vender')}>Agregar producto</button>
            </div>
          )}
        </section>
      ) : (
        <>
          {lines.length > 0 && (
            <section className="card list" aria-label="Productos en esta venta">
              {lines.map((line) => <CartRow key={line.key} line={line} onWeigh={() => line.product && setPopup({ type: 'peso', product: line.product, line })} />)}
            </section>
          )}
          <h2 className="section-title">Toca para agregar</h2>
          <div className="tiles">
            {quick.map((p) => (
              <button key={p.id} className="tile" onClick={() => add(p)}>
                <span>{p.name}</span>
                <PriceTag cents={p.price} unit={p.unit} />
              </button>
            ))}
            <button className="tile dashed" onClick={() => setPopup({ type: 'monto' })}><Icon name="plus" /><span>Otro monto</span></button>
            {products.length === 0 && (
              <button className="tile dashed" onClick={() => go('producto/nuevo')}><Icon name="box" /><span>Agregar mi primer producto</span></button>
            )}
          </div>
        </>
      )}

      {lines.length > 0 && (
        <div className="total-bar">
          <div><span>Total</span><strong>{formatMoney(total)}</strong></div>
          <button className="btn big" onClick={() => go('cobrar')}>Cobrar</button>
        </div>
      )}

      {popup?.type === 'peso' && (
        <WeightSheet product={popup.product} line={popup.line} onClose={closePopup} onDone={(qty, amount) => {
          setCart((c) => (popup.line ? setCartQty(c, popup.line.key, qty, amount) : addToCart(c, popup.product.id, qty, amount)));
          closePopup();
        }} />
      )}
      {popup?.type === 'monto' && (
        <FreeAmountSheet onClose={closePopup} onDone={(name, price) => {
          setCart((c) => [{ key: `m${Date.now()}`, productId: null, name, price, qty: 1 }, ...c]);
          closePopup();
        }} />
      )}
      {popup?.type === 'vaciar' && (
        <ConfirmSheet title="¿Vaciar la venta?" action="Vaciar" onClose={closePopup} onConfirm={() => { setCart(() => []); closePopup(); }}>
          Se quitan los productos agregados. No se cobra nada.
        </ConfirmSheet>
      )}
      {popup?.type === 'desconocido' && (
        <Sheet title="Producto nuevo" onClose={closePopup}>
          <p>El código <strong className="code">{popup.code}</strong> todavía no está registrado.</p>
          <div className="actions">
            <button className="btn" onClick={() => go(`producto/nuevo?vender&codigo=${encodeURIComponent(popup.code)}`)}>Registrarlo ahora</button>
            <button className="btn ghost" onClick={closePopup}>Seguir vendiendo</button>
          </div>
        </Sheet>
      )}
    </div>
  );
}

function CartRow({ line, onWeigh }: { line: ResolvedLine; onWeigh: () => void }) {
  const { setCart } = useApp();
  const setQty = (qty: number) => setCart((c) => setCartQty(c, line.key, qty));
  const short = line.product && line.qty > line.product.stock;
  return (
    <div className="row cart-row">
      <span className="row-main">
        <strong>{line.name}</strong>
        <span className={`note ${short ? 'bad' : ''}`}>
          {short ? `En stock: ${qtyText(line.product!.stock, line.unit)}` : `${formatMoney(line.price)}${line.unit === 'kg' ? ' /kg' : ' c/u'}`}
        </span>
      </span>
      {line.unit === 'kg' ? (
        <span className="stepper">
          <button onClick={() => setQty(0)} aria-label={`Quitar ${line.name}`}><Icon name="close" size={20} /></button>
          <button className="weight" onClick={onWeigh} aria-label={`Cambiar peso de ${line.name}`}>{formatQty(line.qty)} kg</button>
        </span>
      ) : (
        <span className="stepper">
          <button onClick={() => setQty(line.qty - 1)} aria-label={`${line.qty > 1 ? 'Quitar uno de' : 'Quitar'} ${line.name}`}><Icon name={line.qty > 1 ? 'minus' : 'close'} size={20} /></button>
          <output aria-label={`Cantidad de ${line.name}`}>{formatQty(line.qty)}</output>
          <button onClick={() => setQty(line.qty + 1)} aria-label={`Agregar uno de ${line.name}`}><Icon name="plus" size={20} /></button>
        </span>
      )}
      <span className="row-total">{formatMoney(line.total)}</span>
    </div>
  );
}

const WEIGHTS = [['¼ kg', 0.25], ['½ kg', 0.5], ['1 kg', 1], ['2 kg', 2]] as const;

/** Se puede poner el peso o el monto: «medio kilo» o «dame 2 soles». */
function WeightSheet({ product, line, onDone, onClose }: {
  product: Product; line: ResolvedLine | null; onDone: (qty: number, amount: number | null) => void; onClose: () => void;
}) {
  const [weight, setWeight] = useState(line ? String(line.qty) : '');
  const [money, setMoney] = useState(line ? moneyToInput(line.total) : '');
  const byMoney = useRef(line !== null && line.total !== Math.round(line.price * line.qty));

  const typeWeight = (text: string) => {
    byMoney.current = false;
    setWeight(text);
    const qty = parseQty(text);
    setMoney(qty ? moneyToInput(Math.round(qty * product.price)) : '');
  };
  const typeMoney = (text: string) => {
    byMoney.current = true;
    setMoney(text);
    const amount = parseMoney(text);
    setWeight(amount ? String(qtyForAmount(amount, product.price)) : '');
  };
  const qty = parseQty(weight) ?? 0;

  return (
    <Sheet title={product.name} onClose={onClose}>
      <form onSubmit={(e) => { e.preventDefault(); if (qty > 0) onDone(qty, byMoney.current ? parseMoney(money) : null); }}>
        <p><PriceTag cents={product.price} unit="kg" /></p>
        <div className="pair">
          <Field label="Peso">{(id) => <QtyInput id={id} unit="kg" value={weight} onChange={typeWeight} autoFocus />}</Field>
          <Field label="o monto">{(id) => <MoneyInput id={id} value={money} onChange={typeMoney} />}</Field>
        </div>
        <div className="chips">
          {WEIGHTS.map(([label, value]) => <button type="button" key={label} className="chip" onClick={() => typeWeight(String(value))}>{label}</button>)}
        </div>
        <button className="btn big" disabled={!(qty > 0)}>{line ? 'Cambiar' : 'Agregar'}</button>
      </form>
    </Sheet>
  );
}

function FreeAmountSheet({ onDone, onClose }: { onDone: (name: string, price: number) => void; onClose: () => void }) {
  const [money, setMoney] = useState('');
  const [name, setName] = useState('');
  const price = parseMoney(money) ?? 0;
  return (
    <Sheet title="Otro monto" onClose={onClose}>
      <form onSubmit={(e) => { e.preventDefault(); if (price > 0) onDone(name.trim() || 'Varios', price); }}>
        <Field label="Monto">{(id) => <MoneyInput id={id} value={money} onChange={setMoney} autoFocus />}</Field>
        <Field label="¿Qué es? (opcional)">{(id) => <input id={id} value={name} onChange={(e) => setName(e.target.value)} placeholder="Varios" autoComplete="off" />}</Field>
        <button className="btn big" disabled={!(price > 0)}>Agregar</button>
      </form>
    </Sheet>
  );
}
