import { useState } from 'react';
import { useApp } from '../app-context';
import { InstallHelp } from '../components/InstallHelp';
import { RestoreButton } from '../components/RestoreButton';
import { Field, TopBar, useSubmit } from '../components/ui';
import { exportBackup } from '../data/backup';
import { saveSettings } from '../data/settings';
import { COUNTRIES } from '../lib/countries';
import { formatMoment, isoDay } from '../lib/dates';
import { canShareFile, downloadFile, shareFile } from '../lib/share';

export function SettingsScreen() {
  const { settings, toast } = useApp();
  const [name, setName] = useState(settings.storeName);
  const { busy, submit } = useSubmit((m) => toast(m, 'error'));

  // «.txt» y no «.json»: es un tipo que Android deja compartir por WhatsApp o Drive.
  const backup = () => submit(async () => {
    const data = await exportBackup();
    const file = new File([JSON.stringify(data)], `respaldo-bodega-${isoDay(data.createdAt)}.txt`, { type: 'text/plain' });
    if (canShareFile(file)) {
      if (!(await shareFile(file))) return;
    } else downloadFile(file);
    await saveSettings({ lastBackupAt: data.createdAt });
    toast('Copia creada');
  });

  return (
    <>
      <TopBar title="Ajustes" backTo="resumen" />
      <InstallHelp />
      <h2 className="section-title">Copia de respaldo</h2>
      <section className="card pad">
        <p>Tus datos viven solo en este celular. Guarda una copia cada semana en tu WhatsApp o Google Drive.</p>
        <p className="hint">{settings.lastBackupAt ? `Última copia: ${formatMoment(settings.lastBackupAt)}` : 'Todavía no has hecho ninguna copia.'}</p>
        <div className="actions">
          <button className="btn" disabled={busy} onClick={backup}>Crear copia</button>
          <RestoreButton className="btn ghost" label="Restaurar una copia" />
        </div>
      </section>
      <h2 className="section-title">Mi bodega</h2>
      <section className="card pad">
        <Field label="Nombre">
          {(id) => <input id={id} value={name} onChange={(e) => setName(e.target.value)} onBlur={() => submit(async () => {
            const clean = name.trim() || 'Mi Bodega';
            setName(clean);
            await saveSettings({ storeName: clean });
          })} autoComplete="off" />}
        </Field>
        <Field label="País y moneda">
          {(id) => (
            <select id={id} value={settings.countryId} onChange={(e) => submit(() => saveSettings({ countryId: e.target.value }))}>
              {COUNTRIES.map((c) => <option key={c.id} value={c.id}>{c.name} ({c.symbol})</option>)}
            </select>
          )}
        </Field>
        <label className="switch">
          <input type="checkbox" checked={settings.lookupNames} onChange={(e) => submit(() => saveSettings({ lookupNames: e.target.checked }))} />
          Buscar en internet el nombre de los productos nuevos
        </label>
        <p className="hint">Solo se envía el código de barras a Open Food Facts, una base de datos abierta.</p>
      </section>
    </>
  );
}
