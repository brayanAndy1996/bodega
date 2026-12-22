import Dexie, { type EntityTable } from 'dexie';

export type Unit = 'unidad' | 'kg';
export type PayMethod = 'efectivo' | 'digital' | 'tarjeta' | 'fiado';

export interface Product {
  id: number;
  /** Código de barras, único en la bodega. */
  code: string;
  name: string;
  /** Céntimos por unidad o por kilo. */
  price: number;
  /** Lo que costó cada unidad o kilo; null si no se sabe. */
  cost: number | null;
  stock: number;
  /** Se avisa cuando quedan esta cantidad o menos. */
  minStock: number;
  unit: Unit;
  /** «AAAA-MM-DD» */
  expiry: string | null;
  /** Veces que se vendió: ordena los atajos de la pantalla de venta. */
  timesSold: number;
  createdAt: number;
  updatedAt: number;
}

/** Copia de los datos del producto al vender: el historial no cambia si luego sube el precio. */
export interface SaleItem {
  productId: number | null;
  name: string;
  unit: Unit;
  qty: number;
  price: number;
  cost: number | null;
  total: number;
}

export interface Sale {
  id: number;
  at: number;
  items: SaleItem[];
  total: number;
  method: PayMethod;
  /** Con cuánto pagó en efectivo, para recordar el vuelto. */
  received: number | null;
  customerId: number | null;
  voidedAt: number | null;
}

export type MovementType = 'inicial' | 'venta' | 'entrada' | 'conteo' | 'anulacion';
export interface Movement {
  id: number;
  productId: number;
  at: number;
  type: MovementType;
  qty: number;
  stockAfter: number;
}

export interface Customer {
  id: number;
  name: string;
  phone: string;
  createdAt: number;
}

/** Cuaderno de fiados: la deuda es la suma de «fiado» menos la de «pago». */
export interface Credit {
  id: number;
  customerId: number;
  at: number;
  type: 'fiado' | 'pago';
  amount: number;
  saleId: number | null;
  method: Exclude<PayMethod, 'fiado'> | null;
}

export interface Setting {
  key: string;
  value: unknown;
}

export class BodegaDB extends Dexie {
  products!: EntityTable<Product, 'id'>;
  sales!: EntityTable<Sale, 'id'>;
  movements!: EntityTable<Movement, 'id'>;
  customers!: EntityTable<Customer, 'id'>;
  credits!: EntityTable<Credit, 'id'>;
  settings!: EntityTable<Setting, 'key'>;

  constructor(name = 'bodega') {
    super(name);
    this.version(1).stores({
      products: '++id, &code, name',
      sales: '++id, at, customerId',
      movements: '++id, productId, at',
      customers: '++id, name',
      credits: '++id, customerId, at, saleId',
      settings: 'key',
    });
  }
}

export const db = new BodegaDB();

/** Error con un mensaje pensado para mostrarse tal cual en pantalla. */
export class UserError extends Error {}
