import type { Product } from '../data/db';
import { isExpiring, isLow } from '../data/products';
import { expiryLabel } from '../lib/dates';
import { PriceTag, qtyText } from './ui';

export function StockNote({ product: p }: { product: Product }) {
  const low = isLow(p);
  return (
    <span className={`note ${low ? 'bad' : ''}`}>
      {p.stock <= 0 ? 'Agotado' : `${low ? 'Solo quedan' : 'Quedan'} ${qtyText(p.stock, p.unit)}`}
      {isExpiring(p) && <span className="note bad"> · {expiryLabel(p.expiry!)}</span>}
    </span>
  );
}

export function ProductRow({ product, onClick }: { product: Product; onClick: () => void }) {
  return (
    <button className="row" onClick={onClick}>
      <span className="row-main">
        <strong>{product.name}</strong>
        <StockNote product={product} />
      </span>
      <PriceTag cents={product.price} unit={product.unit} />
    </button>
  );
}
