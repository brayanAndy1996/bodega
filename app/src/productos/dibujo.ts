// Mientras no haya fotos, el dibujo sale del nombre (valores.md, «Dibujo»).
import { sinTildes } from './buscar';

const PALABRAS: Record<string, string> = {
  leche: 'leche, yogurt',
  queso: 'queso',
  huevo: 'huevo',
  arroz: 'arroz',
  baguette: 'pan',
  galleta: 'galleta',
  chocolate: 'chocolate',
  gaseosa: 'gaseosa, cola, coca, inca',
  jugo: 'jugo, nectar, refresco',
  lata: 'salsa, atun, conserva',
  jabon: 'jabon, detergente, champu, shampoo',
  papelh: 'papel',
  papa: 'papa',
  tomate: 'tomate',
  lechuga: 'lechuga',
  zanahoria: 'zanahoria',
  pimiento: 'pimiento, aji',
  platano: 'platano',
  limon: 'limon',
  naranja: 'naranja',
  manzana: 'manzana',
  palta: 'palta',
};

// Cada palabra, sola o con «s» o «es» al final.
const DIBUJOS = new Map(
  Object.entries(PALABRAS).flatMap(([dibujo, palabras]) =>
    palabras
      .split(', ')
      .flatMap((palabra) => ['', 's', 'es'].map((fin) => [palabra + fin, dibujo] as const)),
  ),
);

/** El nombre del archivo en `docs/diseno/iconos/`; `canasta` si no se reconoce. */
export function dibujoDe(nombre: string): string {
  for (const palabra of sinTildes(nombre).split(/[^\p{L}\p{N}]+/u)) {
    const dibujo = DIBUJOS.get(palabra);
    if (dibujo) return dibujo;
  }
  return 'canasta';
}
