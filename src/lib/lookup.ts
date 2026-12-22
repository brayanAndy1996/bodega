/**
 * Sugiere el nombre de un producto a partir de su código, usando Open Food
 * Facts (base de datos abierta). Solo se envía el código de barras.
 */
export async function lookupName(code: string, signal: AbortSignal): Promise<string | null> {
  // AbortSignal.any y .timeout no existen en celulares con Chrome o iOS antiguos.
  const controller = new AbortController();
  const stop = () => controller.abort();
  const timer = setTimeout(stop, 6000);
  signal.addEventListener('abort', stop);
  try {
    const res = await fetch(
      `https://world.openfoodfacts.org/api/v2/product/${encodeURIComponent(code)}.json?fields=product_name,product_name_es,brands,quantity`,
      { signal: controller.signal },
    );
    if (!res.ok) return null;
    return composeName((await res.json()).product);
  } catch {
    return null; // Sin internet o producto desconocido: se escribe a mano.
  } finally {
    clearTimeout(timer);
    signal.removeEventListener('abort', stop);
  }
}

const text = (value: unknown) => (typeof value === 'string' ? value.trim() : '');

export function composeName(product: Record<string, unknown> | undefined): string | null {
  const name = text(product?.product_name_es) || text(product?.product_name);
  if (!name) return null;
  const parts = [name];
  const brand = text(product?.brands).split(',')[0].trim();
  if (brand && !name.toLowerCase().includes(brand.toLowerCase())) parts.push(brand);
  const quantity = text(product?.quantity).replace(/\s*e$/, '');
  if (quantity && !name.toLowerCase().includes(quantity.toLowerCase())) parts.push(quantity);
  return parts.join(' ').slice(0, 80);
}
