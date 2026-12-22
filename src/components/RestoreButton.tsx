import { useRef, useState } from 'react';
import { useApp } from '../app-context';
import { parseBackup, restoreBackup, type Backup } from '../data/backup';
import { formatMoment } from '../lib/dates';
import { replace } from '../lib/router';
import { ConfirmSheet, useSubmit } from './ui';

export function RestoreButton({ className, label }: { className: string; label: string }) {
  const { settings, setCart, toast } = useApp();
  const input = useRef<HTMLInputElement>(null);
  const [backup, setBackup] = useState<Backup | null>(null);
  const { submit } = useSubmit((m) => toast(m, 'error'));

  const restore = (data: Backup) => submit(async () => {
    setBackup(null);
    await restoreBackup(data);
    setCart(() => []);
    toast('Copia restaurada');
    replace('vender');
  });

  return (
    <>
      <button type="button" className={className} onClick={() => input.current!.click()}>{label}</button>
      <input ref={input} type="file" accept=".txt,.json,text/plain,application/json" hidden aria-label="Archivo de respaldo" onChange={(e) => {
        const file = e.target.files?.[0];
        e.target.value = '';
        if (!file) return;
        void submit(async () => {
          const data = parseBackup(await file.text());
          if (settings.ready) setBackup(data);
          else await restoreBackup(data).then(() => toast('Copia restaurada'));
        });
      }} />
      {backup && (
        <ConfirmSheet title="¿Restaurar esta copia?" action="Reemplazar todo" onClose={() => setBackup(null)} onConfirm={() => restore(backup)}>
          La copia es de {formatMoment(backup.createdAt)} y tiene {backup.tables.products.length} productos.
          Todo lo que hay ahora en este celular se reemplaza por la copia.
        </ConfirmSheet>
      )}
    </>
  );
}
