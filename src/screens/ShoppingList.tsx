import { useApp } from '../app-context';
import { Icon } from '../components/Icon';
import { ProductRow } from '../components/ProductRow';
import { Empty, qtyText, TopBar } from '../components/ui';
import { isLow } from '../data/products';
import { go } from '../lib/router';
import { shareText } from '../lib/share';

export function ShoppingList() {
  const { products, settings } = useApp();
  const list = products.filter(isLow).sort((a, b) => b.timesSold - a.timesSold);
  const text = [
    `*Lista de compras, ${settings.storeName}*`,
    ...list.map((p) => `• ${p.name} (${p.stock > 0 ? `quedan ${qtyText(p.stock, p.unit)}` : 'agotado'})`),
  ].join('\n');
  return (
    <>
      <TopBar title="Lista de compras" backTo="resumen" />
      {list.length ? (
        <>
          <p className="intro">Se están acabando. Primero lo que más vendes.</p>
          <section className="card list" aria-label="Por comprar">
            {list.map((p) => <ProductRow key={p.id} product={p} onClick={() => go(`producto/${p.id}`)} />)}
          </section>
          <button className="btn big wide" onClick={() => shareText(text)}><Icon name="share" />Enviar lista</button>
        </>
      ) : <Empty icon="check" title="No falta nada" />}
    </>
  );
}
