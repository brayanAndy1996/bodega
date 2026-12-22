import { useEffect, useRef, useState } from 'react';
import { useApp } from '../app-context';
import { Icon } from '../components/Icon';
import { ScanSheet } from '../components/Scanner';
import { Choice, ConfirmSheet, Empty, Field, MoneyInput, QtyInput, TopBar, useSubmit } from '../components/ui';
import { addToCart } from '../data/cart';
import type { Unit } from '../data/db';
import { createProduct, deleteProduct, updateProduct } from '../data/products';
import { isEan13, isEan8, isOwnCode, normalizeCode } from '../lib/codes';
import { signal, unlockSound } from '../lib/feedback';
import { lookupName } from '../lib/lookup';
import { formatMoney, moneyToInput, parseMoney, parseQty } from '../lib/money';
import { go, replace } from '../lib/router';

const DEFAULT_MIN: Record<Unit, string> = { unidad: '3', kg: '1' };

export function ProductForm({ id, initialCode, selling }: { id: number | null; initialCode: string; selling: boolean }) {
  const { settings, products, productsById, setCart, toast } = useApp();
  const original = id === null ? undefined : productsById.get(id);
  const [code, setCode] = useState(original?.code ?? initialCode);
  const [name, setName] = useState(original?.name ?? '');
  const [unit, setUnit] = useState<Unit>(original?.unit ?? 'unidad');
  const [price, setPrice] = useState(moneyToInput(original?.price ?? null));
  const [cost, setCost] = useState(moneyToInput(original?.cost ?? null));
  const [stock, setStock] = useState('');
  const [minStock, setMinStock] = useState(original ? String(original.minStock) : '');
  const [expiry, setExpiry] = useState(original?.expiry ?? '');
  const [scanning, setScanning] = useState(false);
  const [deleting, setDeleting] = useState(false);
  const [lookup, setLookup] = useState<'buscando' | 'usado' | { offer: string } | null>(null);
  const nameInput = useRef<HTMLInputElement>(null);
  const { busy, submit } = useSubmit((m) => toast(m, 'error'));

  const clean = normalizeCode(code);
  const duplicate = clean ? products.find((p) => p.code === clean && p.id !== id) : undefined;
  const isDuplicate = duplicate !== undefined;

  // Producto nuevo con código de fábrica: intenta traer el nombre de internet.
  useEffect(() => {
    if (id !== null || !settings.lookupNames || isDuplicate || isOwnCode(clean) || !(isEan13(clean) || isEan8(clean))) return;
    const controller = new AbortController();
    setLookup('buscando');
    void lookupName(clean, controller.signal).then((found) => {
      if (controller.signal.aborted) return;
      const input = nameInput.current;
      if (!found || input?.value.trim()) return setLookup(null); // Nunca pisa lo ya escrito.
      // Con el campo en uso, escribir ahí mezclaría la sugerencia con lo que se está tecleando.
      if (document.activeElement === input) return setLookup({ offer: found });
      setName(found);
      setLookup('usado');
    });
    return () => {
      controller.abort();
      setLookup(null);
    };
  }, [clean, id, isDuplicate, settings.lookupNames]);

  if (id !== null && !original) return <><TopBar title="Producto" backTo="productos" /><Empty icon="box" title="Ese producto ya no existe" /></>;

  const priceCents = parseMoney(price);
  const costCents = parseMoney(cost);
  const profit = priceCents && costCents ? priceCents - costCents : null;
  const per = unit === 'kg' ? 'kilo' : 'unidad';

  const save = () => submit(async () => {
    const input = {
      code: clean, name, unit, price: priceCents ?? 0, cost: costCents,
      minStock: parseQty(minStock || DEFAULT_MIN[unit]) ?? 0,
      expiry: expiry || null,
    };
    if (id !== null) {
      await updateProduct(id, input);
      toast('Cambios guardados');
      replace(`producto/${id}`);
      return;
    }
    const newId = await createProduct(input, parseQty(stock) ?? 0);
    toast(clean ? 'Producto guardado' : 'Producto guardado con código nuevo');
    if (!selling) return replace(`producto/${newId}`);
    if (unit === 'kg') return replace(`vender?pesar=${newId}`);
    setCart((c) => addToCart(c, newId, 1));
    replace('vender');
  });

  return (
    <form className="stack with-total" onSubmit={(e) => { e.preventDefault(); void save(); }}>
      <TopBar title={id === null ? 'Producto nuevo' : 'Editar producto'} backTo={id === null ? (selling ? 'vender' : 'productos') : `producto/${id}`} />
      <section className="card pad">
        <Field label="Código de barras" hint={duplicate ? undefined : '¿No tiene código? Déjalo vacío y la app crea uno.'}>
          {(f) => (
            <div className="search-row">
              <input id={f} value={code} onChange={(e) => setCode(e.target.value)} autoComplete="off" autoCapitalize="characters" spellCheck={false} placeholder="Escanea o escribe" enterKeyHint="next" />
              <button type="button" className="btn square" onClick={() => { unlockSound(); setScanning(true); }} aria-label="Escanear código"><Icon name="scan" /></button>
            </div>
          )}
        </Field>
        {duplicate && (
          <p className="banner bad">Ese código ya es de «{duplicate.name}». <button type="button" className="link" onClick={() => go(`producto/${duplicate.id}`)}>Ver producto</button></p>
        )}
        <Field label="Nombre" hint={lookup === 'buscando' ? 'Buscando el nombre…' : lookup === 'usado' ? 'Nombre sugerido por Open Food Facts. Corrígelo si hace falta.' : undefined}>
          {(f) => <input ref={nameInput} id={f} value={name} onChange={(e) => setName(e.target.value)} placeholder="Leche Gloria 400 g" autoComplete="off" />}
        </Field>
        {lookup !== null && typeof lookup === 'object' && (
          <button type="button" className="chip offer" onClick={() => { setName(lookup.offer); setLookup('usado'); }}>Usar «{lookup.offer}»</button>
        )}
        <Choice label="¿Cómo se vende?" value={unit} onChange={setUnit} options={[{ value: 'unidad', label: 'Por unidad' }, { value: 'kg', label: 'Por kilo' }]} />
        <div className="pair">
          <Field label={`Precio por ${per}`}>{(f) => <MoneyInput id={f} value={price} onChange={setPrice} />}</Field>
          <Field label="Te costó (opcional)">{(f) => <MoneyInput id={f} value={cost} onChange={setCost} />}</Field>
        </div>
        {profit !== null && (
          <p className={`hint ${profit < 0 ? 'bad' : ''}`}>{profit < 0 ? `Pierdes ${formatMoney(-profit)}` : `Ganas ${formatMoney(profit)}`} por {per}.</p>
        )}
        {id === null && <Field label="¿Cuánto tienes ahora?">{(f) => <QtyInput id={f} unit={unit} value={stock} onChange={setStock} />}</Field>}
      </section>

      <details className="card pad" open={id !== null}>
        <summary>Avisos (opcional)</summary>
        <Field label="Avisarme cuando queden">{(f) => <QtyInput id={f} unit={unit} value={minStock || DEFAULT_MIN[unit]} onChange={setMinStock} />}</Field>
        <Field label="Fecha de vencimiento">{(f) => <input id={f} type="date" value={expiry} onChange={(e) => setExpiry(e.target.value)} />}</Field>
      </details>

      {id !== null && <button type="button" className="btn ghost danger-text wide" onClick={() => setDeleting(true)}>Borrar producto</button>}
      <div className="total-bar solo"><button className="btn big" disabled={busy || isDuplicate}>Guardar</button></div>

      {scanning && <ScanSheet title="Escanear código" onClose={() => setScanning(false)} onCode={(c) => { signal(true); setCode(c); setScanning(false); }} />}
      {deleting && (
        <ConfirmSheet title={`¿Borrar «${original!.name}»?`} action="Borrar" onClose={() => setDeleting(false)} onConfirm={() => submit(async () => {
          await deleteProduct(id!);
          toast('Producto borrado');
          replace('productos');
        })}>
          Se borran su precio, su stock y su historial. Las ventas ya hechas no cambian.
        </ConfirmSheet>
      )}
    </form>
  );
}
