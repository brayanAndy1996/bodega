import { db, UserError, type Credit } from './db';

export async function saveCustomer(id: number | null, name: string, phone: string): Promise<number> {
  const data = { name: name.trim(), phone: phone.replace(/\D/g, '') };
  if (!data.name) throw new UserError('Escribe el nombre del cliente.');
  if (id === null) return db.customers.add({ ...data, createdAt: Date.now() });
  await db.customers.update(id, data);
  return id;
}

export const debtOf = (credits: Credit[]) =>
  credits.reduce((sum, c) => sum + (c.type === 'fiado' ? c.amount : -c.amount), 0);

export function debtByCustomer(credits: Credit[]): Map<number, number> {
  const debts = new Map<number, number>();
  for (const c of credits) {
    debts.set(c.customerId, (debts.get(c.customerId) ?? 0) + (c.type === 'fiado' ? c.amount : -c.amount));
  }
  return debts;
}

export function registerPayment(customerId: number, amount: number, method: NonNullable<Credit['method']>): Promise<void> {
  return db.transaction('rw', db.credits, async () => {
    const debt = debtOf(await db.credits.where('customerId').equals(customerId).toArray());
    if (!(amount > 0)) throw new UserError('Escribe cuánto pagó.');
    if (amount > debt) throw new UserError('El pago es mayor que la deuda.');
    await db.credits.add({ customerId, at: Date.now(), type: 'pago', amount, saleId: null, method });
  });
}

export function deleteCustomer(id: number): Promise<void> {
  return db.transaction('rw', db.customers, db.credits, async () => {
    const credits = await db.credits.where('customerId').equals(id).toArray();
    if (debtOf(credits) !== 0) throw new UserError('No se puede borrar: todavía tiene saldo.');
    // Sus pagos se conservan: siguen contando en los resúmenes de esos días.
    await db.customers.delete(id);
  });
}
