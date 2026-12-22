import { Fragment, useState } from 'react';
import { useApp } from '../app-context';
import { Icon } from '../components/Icon';
import { Choice, Empty, TopBar, useSubmit } from '../components/ui';
import { isOwnCode } from '../lib/codes';
import { isoDay } from '../lib/dates';
import { buildLabelsPdf, LAYOUTS, type LabelFormat } from '../lib/labels';
import { formatMoney } from '../lib/money';
import { canShareFile, downloadFile, shareFile } from '../lib/share';

const LETTER_COUNTRIES = ['US', 'MX', 'CO', 'CL', 'GT', 'DO'];

export function Labels({ only }: { only: number | null }) {
  const { products, country, toast } = useApp();
  const [copies, setCopies] = useState<Record<number, number>>(only === null ? {} : { [only]: 1 });
  const [format, setFormat] = useState<LabelFormat>(LETTER_COUNTRIES.includes(country.id) ? 'carta' : 'a4');
  const [showPrice, setShowPrice] = useState(true);
  const [file, setFile] = useState<File | null>(null);
  const { busy, submit } = useSubmit((m) => toast(m, 'error'));

  const change = (update: () => void) => {
    setFile(null); // El PDF ya no coincide con lo elegido.
    update();
  };
  // Primero los que la app les creó código: son los que necesitan etiqueta.
  const list = only === null ? products : products.filter((p) => p.id === only);
  const groups = [
    { title: 'Con código creado por la app', products: list.filter((p) => isOwnCode(p.code)) },
    { title: 'Con código de fábrica', products: list.filter((p) => !isOwnCode(p.code)) },
  ];
  const chosen = list.filter((p) => copies[p.id] > 0);
  const total = chosen.reduce((sum, p) => sum + copies[p.id], 0);
  const setCount = (id: number, n: number) => change(() => setCopies((c) => ({ ...c, [id]: Math.max(0, Math.min(500, n)) })));

  const create = () => submit(async () => {
    const blob = await buildLabelsPdf(chosen.map((p) => ({ ...p, copies: copies[p.id] })), format, showPrice);
    setFile(new File([blob], `etiquetas-${isoDay(Date.now())}.pdf`, { type: 'application/pdf' }));
  });

  if (!list.length) return <><TopBar title="Etiquetas" backTo="productos" /><Empty icon="tag" title="No hay productos para etiquetar" /></>;
  return (
    <div className="stack with-total">
      <TopBar title="Etiquetas" backTo="productos" />
      <p className="intro">Elige cuántas etiquetas quieres de cada producto. Se crea un PDF para imprimir en casa o mandar a una librería.</p>
      <section className="card pad">
        <Choice label="Tamaño" value={format} onChange={(f) => change(() => setFormat(f))} options={(Object.keys(LAYOUTS) as LabelFormat[]).map((f) => ({ value: f, label: LAYOUTS[f].label }))} />
        <label className="switch"><input type="checkbox" checked={showPrice} onChange={(e) => change(() => setShowPrice(e.target.checked))} />Mostrar el precio</label>
      </section>
      {groups.filter((g) => g.products.length > 0).map((group) => (
        <Fragment key={group.title}>
          <h2 className="section-title">{group.title}</h2>
          <section className="card list" aria-label={group.title}>
            {group.products.map((p) => (
              <div className="row cart-row" key={p.id}>
                <span className="row-main"><strong>{p.name}</strong><span className="note">{formatMoney(p.price)}</span></span>
                <span className="stepper">
                  <button onClick={() => setCount(p.id, (copies[p.id] ?? 0) - 1)} aria-label={`Menos etiquetas de ${p.name}`}><Icon name="minus" size={20} /></button>
                  <input inputMode="numeric" aria-label={`Etiquetas de ${p.name}`} value={copies[p.id] ?? 0} onFocus={(e) => e.target.select()} onChange={(e) => setCount(p.id, Number(e.target.value.replace(/\D/g, '')))} />
                  <button onClick={() => setCount(p.id, (copies[p.id] ?? 0) + 1)} aria-label={`Más etiquetas de ${p.name}`}><Icon name="plus" size={20} /></button>
                </span>
              </div>
            ))}
          </section>
        </Fragment>
      ))}
      <div className="total-bar solo">
        {!file && <button className="btn big" disabled={busy || total === 0} onClick={create}>{total === 0 ? 'Elige cuántas' : `Crear ${total} ${total === 1 ? 'etiqueta' : 'etiquetas'}`}</button>}
        {file && canShareFile(file) && <button className="btn big" onClick={() => shareFile(file)}><Icon name="share" />Compartir PDF</button>}
        {file && <button className={canShareFile(file) ? 'btn ghost' : 'btn big'} onClick={() => downloadFile(file)}>Guardar PDF</button>}
      </div>
    </div>
  );
}
