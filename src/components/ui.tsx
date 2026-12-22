import { useEffect, useId, useRef, useState, type ReactNode } from 'react';
import { back } from '../lib/router';
import { currencySymbol, formatMoney, formatQty, moneyDecimals } from '../lib/money';
import { UserError, type Unit } from '../data/db';
import { Icon, type IconName } from './Icon';

export function TopBar({ title, backTo, children }: { title: string; backTo?: string; children?: ReactNode }) {
  return (
    <header className="topbar">
      {backTo !== undefined && (
        <button className="icon-btn" onClick={() => back(backTo)} aria-label="Volver"><Icon name="back" /></button>
      )}
      <h1>{title}</h1>
      {children}
    </header>
  );
}

/** Precio como cartelito amarillo de bodega. */
export function PriceTag({ cents, unit }: { cents: number; unit?: Unit }) {
  return <span className="price-tag">{formatMoney(cents)}{unit === 'kg' && <small> /kg</small>}</span>;
}

export const qtyText = (qty: number, unit: Unit) => (unit === 'kg' ? `${formatQty(qty)} kg` : formatQty(qty));

export function Field({ label, hint, children }: { label: string; hint?: ReactNode; children: (id: string) => ReactNode }) {
  const id = useId();
  return (
    <div className="field">
      <label htmlFor={id}>{label}</label>
      {children(id)}
      {hint && <p className="hint">{hint}</p>}
    </div>
  );
}

interface InputProps {
  id?: string;
  value: string;
  onChange: (value: string) => void;
  autoFocus?: boolean;
  label?: string;
}

export function MoneyInput({ id, value, onChange, autoFocus, label }: InputProps) {
  return (
    <div className="affix">
      <span>{currencySymbol()}</span>
      <input id={id} aria-label={label} inputMode={moneyDecimals() ? 'decimal' : 'numeric'} placeholder={moneyDecimals() ? '0.00' : '0'}
        autoComplete="off" value={value} autoFocus={autoFocus} onChange={(e) => onChange(e.target.value)} />
    </div>
  );
}

export function QtyInput({ id, value, onChange, unit, autoFocus, label }: InputProps & { unit: Unit }) {
  return (
    <div className="affix">
      <input id={id} aria-label={label} inputMode={unit === 'kg' ? 'decimal' : 'numeric'} placeholder="0" autoComplete="off"
        value={value} autoFocus={autoFocus} onChange={(e) => onChange(e.target.value)} />
      <span>{unit === 'kg' ? 'kg' : 'unid.'}</span>
    </div>
  );
}

export function Choice<T extends string>({ value, options, onChange, label }: {
  value: T | null;
  options: { value: T; label: string }[];
  onChange: (value: T) => void;
  label: string;
}) {
  return (
    <div className="choice" role="group" aria-label={label}>
      {options.map((o) => (
        <button key={o.value} type="button" aria-pressed={o.value === value} onClick={() => onChange(o.value)}>{o.label}</button>
      ))}
    </div>
  );
}

/** Ventana que sube desde abajo. Usa <dialog>: atrapa el foco y se cierra con «atrás» o Escape. */
export function Sheet({ title, onClose, children }: { title: string; onClose: () => void; children: ReactNode }) {
  const ref = useRef<HTMLDialogElement>(null);
  const titleId = useId();
  useEffect(() => {
    const dialog = ref.current!;
    if (!dialog.open) dialog.showModal();
    return () => dialog.close();
  }, []);
  return (
    <dialog ref={ref} className="sheet" aria-labelledby={titleId}
      onCancel={(e) => { e.preventDefault(); onClose(); }}
      onClick={(e) => { if (e.target === ref.current) onClose(); }}>
      <div className="sheet-body">
        <div className="sheet-head">
          <h2 id={titleId}>{title}</h2>
          <button className="icon-btn" onClick={onClose} aria-label="Cerrar"><Icon name="close" /></button>
        </div>
        {children}
      </div>
    </dialog>
  );
}

export function ConfirmSheet({ title, children, action, onConfirm, onClose }: {
  title: string; children: ReactNode; action: string; onConfirm: () => void; onClose: () => void;
}) {
  return (
    <Sheet title={title} onClose={onClose}>
      <p>{children}</p>
      <div className="actions">
        <button className="btn danger" onClick={onConfirm}>{action}</button>
        <button className="btn ghost" onClick={onClose}>Cancelar</button>
      </div>
    </Sheet>
  );
}

export function Empty({ icon, title, children }: { icon: IconName; title: string; children?: ReactNode }) {
  return (
    <div className="empty">
      <Icon name={icon} size={40} />
      <h2>{title}</h2>
      {children}
    </div>
  );
}

/** Evita que un doble toque guarde dos veces; muestra el error si lo hay. */
export function useSubmit(onError: (message: string) => void) {
  const [busy, setBusy] = useState(false);
  const running = useRef(false);
  const submit = async (task: () => Promise<unknown>) => {
    if (running.current) return;
    running.current = true;
    setBusy(true);
    try {
      await task();
    } catch (e) {
      onError(e instanceof UserError ? e.message : 'No se pudo guardar. Intenta otra vez.');
      if (!(e instanceof UserError)) console.error(e);
    } finally {
      running.current = false;
      setBusy(false);
    }
  };
  return { busy, submit };
}
