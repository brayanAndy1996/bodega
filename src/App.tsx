import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { useLiveQuery } from 'dexie-react-hooks';
import { useRegisterSW } from 'virtual:pwa-register/react';
import { AppContext, type AppState } from './app-context';
import { Icon, type IconName } from './components/Icon';
import type { CartLine } from './data/cart';
import { db } from './data/db';
import { isExpiring, isLow } from './data/products';
import { loadSettings } from './data/settings';
import { countryById } from './lib/countries';
import { setMoneyCountry } from './lib/money';
import { go, useRoute } from './lib/router';
import { Checkout } from './screens/Checkout';
import { CustomerDetail } from './screens/CustomerDetail';
import { Customers } from './screens/Customers';
import { Labels } from './screens/Labels';
import { ProductDetail } from './screens/ProductDetail';
import { ProductForm } from './screens/ProductForm';
import { Products } from './screens/Products';
import { SaleDetail } from './screens/SaleDetail';
import { Sell } from './screens/Sell';
import { SettingsScreen } from './screens/SettingsScreen';
import { ShoppingList } from './screens/ShoppingList';
import { SummaryScreen } from './screens/SummaryScreen';
import { Welcome } from './screens/Welcome';

const CART_KEY = 'bodega-carrito';

function loadCart(): CartLine[] {
  try {
    const saved = JSON.parse(localStorage.getItem(CART_KEY) ?? '[]');
    return Array.isArray(saved) ? saved : [];
  } catch {
    return [];
  }
}

const TABS: { to: string; label: string; icon: IconName; also: string[] }[] = [
  { to: 'vender', label: 'Vender', icon: 'sell', also: ['cobrar'] },
  { to: 'productos', label: 'Productos', icon: 'box', also: ['producto', 'etiquetas'] },
  { to: 'fiados', label: 'Fiados', icon: 'book', also: ['cliente'] },
  { to: 'resumen', label: 'Resumen', icon: 'chart', also: ['venta', 'ajustes', 'compras'] },
];

function Screen({ path, params }: ReturnType<typeof useRoute>) {
  const [screen, arg, extra] = path;
  switch (screen) {
    case 'cobrar': return <Checkout />;
    case 'productos': return <Products initialFilter={params.get('ver')} />;
    case 'producto':
      if (arg === 'nuevo') return <ProductForm id={null} initialCode={params.get('codigo') ?? ''} selling={params.has('vender')} />;
      return extra === 'editar'
        ? <ProductForm key={arg} id={Number(arg)} initialCode="" selling={false} />
        : <ProductDetail key={arg} id={Number(arg)} />;
    case 'etiquetas': return <Labels only={params.has('id') ? Number(params.get('id')) : null} />;
    case 'fiados': return <Customers />;
    case 'cliente': return <CustomerDetail key={arg} id={Number(arg)} />;
    case 'resumen': return <SummaryScreen />;
    case 'compras': return <ShoppingList />;
    case 'venta': return <SaleDetail key={arg} id={Number(arg)} fresh={params.has('nueva')} />;
    case 'ajustes': return <SettingsScreen />;
    default: return <Sell />;
  }
}

export function App() {
  const route = useRoute();
  const settings = useLiveQuery(loadSettings);
  const products = useLiveQuery(() => db.products.orderBy('name').toArray());
  const [cart, setCartState] = useState<CartLine[]>(loadCart);
  const [toast, setToast] = useState<{ message: string; kind: 'ok' | 'error' } | null>(null);
  const toastTimer = useRef(0);
  const { needRefresh: [needRefresh], updateServiceWorker } = useRegisterSW();

  const setCart = useCallback((update: (lines: CartLine[]) => CartLine[]) => setCartState(update), []);
  useEffect(() => {
    localStorage.setItem(CART_KEY, JSON.stringify(cart));
  }, [cart]);

  const showToast = useCallback((message: string, kind: 'ok' | 'error' = 'ok') => {
    clearTimeout(toastTimer.current);
    setToast({ message, kind });
    toastTimer.current = window.setTimeout(() => setToast(null), kind === 'error' ? 5000 : 2800);
  }, []);

  const location = route.path.join('/');
  useEffect(() => {
    // Con llaves: en Chrome nuevo scrollTo devuelve una promesa y React la tomaría por limpieza.
    void window.scrollTo(0, 0);
  }, [location]);

  // Pide al navegador que no borre los datos para liberar espacio.
  const ready = settings?.ready ?? false;
  useEffect(() => {
    if (ready) void navigator.storage?.persist?.();
  }, [ready]);

  const productsById = useMemo(() => new Map((products ?? []).map((p) => [p.id, p])), [products]);

  if (!settings || !products) return null;
  const country = countryById(settings.countryId);
  setMoneyCountry(country);

  const state: AppState = { settings, country, products, productsById, cart, setCart, toast: showToast };
  const alerts = products.filter((p) => isLow(p) || isExpiring(p)).length;
  // La venta recién hecha todavía es parte de «Vender».
  const current = route.params.has('nueva') ? 'vender' : route.path[0] ?? 'vender';

  return (
    <AppContext.Provider value={state}>
      {needRefresh && (
        <div className="update-bar">
          <span>Hay una versión nueva de la app.</span>
          <button className="btn small" onClick={() => updateServiceWorker(true)}>Actualizar</button>
        </div>
      )}
      {settings.ready ? (
        <>
          <main key={location}><Screen {...route} /></main>
          <nav className="tabs" aria-label="Secciones">
            {TABS.map((tab) => {
              const active = tab.to === current || tab.also.includes(current);
              return (
                <button key={tab.to} aria-current={active ? 'page' : undefined} onClick={() => go(tab.to)}>
                  <Icon name={tab.icon} size={26} />
                  {tab.label}
                  {tab.to === 'productos' && alerts > 0 && <span className="badge" aria-label={`${alerts} por revisar`}>{alerts}</span>}
                </button>
              );
            })}
          </nav>
        </>
      ) : (
        <main><Welcome /></main>
      )}
      <div className="toast-area" role="status" aria-live="polite">
        {toast && <div className={`toast ${toast.kind}`}>{toast.message}</div>}
      </div>
    </AppContext.Provider>
  );
}
