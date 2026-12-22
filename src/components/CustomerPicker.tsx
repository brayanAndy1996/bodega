import { useState } from 'react';
import { useLiveQuery } from 'dexie-react-hooks';
import { useApp } from '../app-context';
import { debtByCustomer, saveCustomer } from '../data/customers';
import { db } from '../data/db';
import { formatMoney } from '../lib/money';
import { Field, Sheet, useSubmit } from './ui';
import { Icon } from './Icon';

export function CustomerPicker({ value, onChange }: { value: number | null; onChange: (id: number) => void }) {
  const [adding, setAdding] = useState(false);
  const customers = useLiveQuery(() => db.customers.orderBy('name').toArray());
  const debts = useLiveQuery(async () => debtByCustomer(await db.credits.toArray()));
  if (!customers || !debts) return null;
  return (
    <section className="card list" aria-label="¿A quién le fías?">
      <button className="row" onClick={() => setAdding(true)}><Icon name="plus" /><span className="row-main"><strong>Cliente nuevo</strong></span></button>
      {customers.map((c) => (
        <button key={c.id} className="row pick" aria-pressed={c.id === value} onClick={() => onChange(c.id)}>
          <span className="radio" />
          <span className="row-main">
            <strong>{c.name}</strong>
            <span className="note">{(debts.get(c.id) ?? 0) > 0 ? `Ya debe ${formatMoney(debts.get(c.id)!)}` : 'Sin deuda'}</span>
          </span>
        </button>
      ))}
      {adding && <CustomerSheet id={null} name="" phone="" onClose={() => setAdding(false)} onSaved={(id) => { setAdding(false); onChange(id); }} />}
    </section>
  );
}

export function CustomerSheet({ id, name: oldName, phone: oldPhone, onClose, onSaved }: {
  id: number | null; name: string; phone: string; onClose: () => void; onSaved: (id: number) => void;
}) {
  const { toast } = useApp();
  const [name, setName] = useState(oldName);
  const [phone, setPhone] = useState(oldPhone);
  const { busy, submit } = useSubmit((m) => toast(m, 'error'));
  return (
    <Sheet title={id === null ? 'Cliente nuevo' : 'Editar cliente'} onClose={onClose}>
      <form onSubmit={(e) => { e.preventDefault(); void submit(async () => onSaved(await saveCustomer(id, name, phone))); }}>
        <Field label="Nombre">{(f) => <input id={f} value={name} onChange={(e) => setName(e.target.value)} placeholder="Sra. Rosa" autoComplete="off" autoFocus />}</Field>
        <Field label="Celular (opcional)" hint="Para recordarle su deuda por WhatsApp.">
          {(f) => <input id={f} type="tel" inputMode="tel" value={phone} onChange={(e) => setPhone(e.target.value)} autoComplete="off" />}
        </Field>
        <button className="btn big" disabled={busy || !name.trim()}>Guardar</button>
      </form>
    </Sheet>
  );
}
