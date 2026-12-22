import { createContext, useContext } from 'react';
import type { CartLine } from './data/cart';
import type { Product } from './data/db';
import type { Settings } from './data/settings';
import type { Country } from './lib/countries';

export interface AppState {
  settings: Settings;
  country: Country;
  products: Product[];
  productsById: Map<number, Product>;
  cart: CartLine[];
  setCart: (update: (lines: CartLine[]) => CartLine[]) => void;
  toast: (message: string, kind?: 'ok' | 'error') => void;
}

export const AppContext = createContext<AppState | null>(null);

export function useApp(): AppState {
  const app = useContext(AppContext);
  if (!app) throw new Error('useApp fuera de <App>');
  return app;
}
