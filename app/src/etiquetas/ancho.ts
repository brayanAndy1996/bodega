// Cuánto ocupa un texto, a ojo, en Poppins: para bajar de renglón lo de al lado antes de que un
// nombre se parta a media palabra. Yoga no lo mide.
const deLetra = (letra: string) => {
  if (/[ .,:;'ijlI|!()]/.test(letra)) return 0.32;
  if (/[mwMW@%]/.test(letra)) return 0.95;
  return /[A-ZÑÁÉÍÓÚ]/.test(letra) ? 0.72 : 0.62;
};

export const anchoDe = (texto: string, tamano: number) =>
  Math.ceil([...texto].reduce((total, letra) => total + deLetra(letra), 0) * tamano);

/** El de su palabra más ancha: con menos que eso se parte. */
export const anchoDePalabra = (texto: string, tamano: number) =>
  Math.max(...texto.split(/[\s]+/).map((palabra) => anchoDe(palabra, tamano)));
