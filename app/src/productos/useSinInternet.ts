import { useCatalogo } from './useCatalogo';
import { useReintento } from './useEnvio';

/**
 * Para las pantallas que guardan sin ser de productos: si el último intento falló por conexión. Al
 * abrir comprueba y, mientras no haya, sigue probando.
 */
export function useSinInternet(): boolean {
  const { sinInternet } = useCatalogo();
  useReintento(sinInternet);
  return sinInternet;
}
