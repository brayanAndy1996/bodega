// Cuánto ocupa un texto en Poppins: para bajar de renglón lo de al lado antes de que un nombre se parta
// a media palabra. Yoga no lo mide.

/**
 * Ancho de cada letra, en veces su tamaño. Medido en los archivos de Poppins, en el peso más ancho de
 * cada una, y redondeado hacia arriba: la cuenta puede pasarse, nunca quedarse corta.
 */
const GRUPOS: [RegExp, number][] = [
  [/[ \u00a0'.,:|·`´‘’‚iIjlìíîïÌÍÎÏ]/, 0.34],
  [/[frt1!¡;"¨¯²³¦]/, 0.44],
  [/[zEFL7()[\]{}/*?¿°ºª«»®„“”•]/, 0.57],
  [/[ceèéêëkovxyòóôõöøýÿsJPSTZBR0235689$<>§ð\-‐‑−~]/, 0.66],
  [/[ACDGHKNOQUVXÀÁÂÃÄÅÇÐÑÒÓÔÕÖØÙÚÛÜÝ&+=^_\\µß¶¬±©…€–¼×]/, 0.82],
  [/[M%#½¾™—]/, 0.94],
  [/[mwW@æÆœŒ]/, 1.11],
];
/** Las demás: a, b, d, g, h, n, p, q, u, ñ, ü, 4, F, Y y los signos que faltan. */
const DE_SIEMPRE = 0.69;
/** Lo que no está arriba ni es de nuestro alfabeto, como un emoji: lo más ancho. */
const DE_FUERA = 1.3;

const deLetra = (letra: string) =>
  GRUPOS.find(([suyas]) => suyas.test(letra))?.[1] ??
  (letra.codePointAt(0)! < 0x100 ? DE_SIEMPRE : DE_FUERA);

export const anchoDe = (texto: string, tamano: number) =>
  Math.ceil([...texto].reduce((total, letra) => total + deLetra(letra), 0) * tamano);

/** El de su palabra más ancha: con menos que eso se parte. */
export const anchoDePalabra = (texto: string, tamano: number) =>
  Math.max(...texto.split(/[\s]+/).map((palabra) => anchoDe(palabra, tamano)));
