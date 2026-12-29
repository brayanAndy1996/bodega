// El código de 12 números para crear un PIN nuevo (spec 021; contrato/valores.md, «Leer el código»).

/** Con un espacio o un guion como máximo entre dos cifras, y sin otra pegada. */
const DOCE_CIFRAS = /(?<![0-9])[0-9](?:[ -]?[0-9]){11}(?![0-9])/;

/** Las 12 cifras juntas del primer código que haya en ese texto, que puede ser el mensaje entero. */
export function leerCodigo(texto: string): string | null {
  return DOCE_CIFRAS.exec(texto)?.[0].replace(/[ -]/g, '') ?? null;
}

/** «1234 5678 9012». Mientras no haya un código, lo escrito queda como está. */
export function agruparCodigo(texto: string): string {
  return leerCodigo(texto)?.replace(/(....)(?=.)/g, '$1 ') ?? texto;
}
