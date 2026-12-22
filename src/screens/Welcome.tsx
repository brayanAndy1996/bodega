import { useState } from 'react';
import { useApp } from '../app-context';
import { InstallHelp } from '../components/InstallHelp';
import { RestoreButton } from '../components/RestoreButton';
import { Field, useSubmit } from '../components/ui';
import { saveSettings } from '../data/settings';
import { COUNTRIES, guessCountry } from '../lib/countries';

export function Welcome() {
  const { toast } = useApp();
  const [name, setName] = useState('');
  const [countryId, setCountryId] = useState(() => guessCountry(navigator.languages));
  const { busy, submit } = useSubmit((m) => toast(m, 'error'));

  return (
    <form className="welcome" onSubmit={(e) => {
      e.preventDefault();
      void submit(() => saveSettings({ ready: true, storeName: name.trim() || 'Mi Bodega', countryId }));
    }}>
      <img src="./icono.svg" alt="" width="88" height="88" />
      <h1>Tu bodega en el celular</h1>
      <p>Escanea, vende y lleva la cuenta de tu stock y tus fiados. Funciona sin internet.</p>
      <InstallHelp />
      <Field label="¿Cómo se llama tu bodega?">
        {(id) => <input id={id} value={name} onChange={(e) => setName(e.target.value)} placeholder="Bodega Rosita" autoComplete="off" />}
      </Field>
      <Field label="¿En qué país está?" hint="Define la moneda.">
        {(id) => (
          <select id={id} value={countryId} onChange={(e) => setCountryId(e.target.value)}>
            {COUNTRIES.map((c) => <option key={c.id} value={c.id}>{c.name} ({c.symbol})</option>)}
          </select>
        )}
      </Field>
      <button className="btn big" disabled={busy}>Empezar</button>
      <RestoreButton className="btn ghost" label="Ya tengo una copia de respaldo" />
    </form>
  );
}
