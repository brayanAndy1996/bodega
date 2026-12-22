import { useState } from 'react';
import { useApp } from '../app-context';
import { Icon } from '../components/Icon';
import { ProductRow } from '../components/ProductRow';
import { ScanSheet } from '../components/Scanner';
import { Empty, TopBar } from '../components/ui';
import { isExpiring, isLow, searchProducts } from '../data/products';
import { signal, unlockSound } from '../lib/feedback';
import { go } from '../lib/router';

type Filter = 'todos' | 'agotandose' | 'por-vencer';
const PAGE = 60;

export function Products({ initialFilter }: { initialFilter: string | null }) {
  const { products } = useApp();
  const [filter, setFilter] = useState<Filter>(initialFilter === 'agotandose' || initialFilter === 'por-vencer' ? initialFilter : 'todos');
  const [query, setQuery] = useState('');
  const [limit, setLimit] = useState(PAGE);
  const [scanning, setScanning] = useState(false);

  const groups = {
    todos: products,
    agotandose: products.filter(isLow),
    'por-vencer': products.filter((p) => isExpiring(p)),
  };
  const labels: Record<Filter, string> = { todos: 'Todos', agotandose: 'Por acabarse', 'por-vencer': 'Vencimientos' };
  const shown = searchProducts(groups[filter], query);

  const onCode = (code: string) => {
    const product = products.find((p) => p.code === code);
    signal(product !== undefined);
    go(product ? `producto/${product.id}` : `producto/nuevo?codigo=${encodeURIComponent(code)}`);
  };

  return (
    <>
      <TopBar title="Productos">
        {products.length > 0 && <button className="link" onClick={() => go('etiquetas')}>Etiquetas</button>}
      </TopBar>
      <button className="btn big wide" onClick={() => go('producto/nuevo')}><Icon name="plus" />Agregar producto</button>

      {products.length === 0 ? (
        <Empty icon="box" title="Todavía no hay productos">
          <p>Escanea el código de barras de cada producto y ponle su precio. Si no tiene código, la app crea uno para que lo imprimas.</p>
        </Empty>
      ) : (
        <>
          <div className="search-row">
            <div className="search">
              <Icon name="search" />
              <input type="search" value={query} onChange={(e) => setQuery(e.target.value)} placeholder="Buscar producto" aria-label="Buscar producto" autoComplete="off" />
            </div>
            <button className="btn square" onClick={() => { unlockSound(); setScanning(true); }} aria-label="Buscar escaneando"><Icon name="scan" /></button>
          </div>
          <div className="chips" role="group" aria-label="Filtrar">
            {(Object.keys(labels) as Filter[]).map((f) => (
              <button key={f} className="chip" aria-pressed={f === filter} onClick={() => setFilter(f)}>{labels[f]} ({groups[f].length})</button>
            ))}
          </div>
          <section className="card list" aria-label="Lista de productos">
            {shown.slice(0, limit).map((p) => <ProductRow key={p.id} product={p} onClick={() => go(`producto/${p.id}`)} />)}
            {!shown.length && <p className="nothing">{query ? `Nada con «${query.trim()}».` : 'Todo en orden por aquí.'}</p>}
          </section>
          {shown.length > limit && <button className="btn ghost wide" onClick={() => setLimit(limit + PAGE)}>Ver más ({shown.length - limit})</button>}
        </>
      )}
      {scanning && <ScanSheet title="Buscar producto" onCode={onCode} onClose={() => setScanning(false)} />}
    </>
  );
}
