// El código de 12 números para crear un PIN nuevo (spec 021; contrato/valores.md, «Leer el código»).

/** Con un espacio, de cualquier clase, o un guion como máximo entre dos cifras, y sin otra pegada. */
const DOCE_CIFRAS =
  /(?<![0-9])[0-9](?:[ \u00a0\u1680\u2000-\u200a\u202f\u205f\u3000-]?[0-9]){11}(?![0-9])/;
/** Como lo escribe el mensaje. */
const EN_GRUPOS = /(?<![0-9])[0-9]{4}([^0-9])[0-9]{4}\1[0-9]{4}(?![0-9])/;

/** Las 12 cifras juntas del primer código que haya en ese texto, que puede ser el mensaje entero. */
export function leerCodigo(texto: string): string | null {
  return DOCE_CIFRAS.exec(texto)?.[0].replace(/[^0-9]/g, '') ?? null;
}

/**
 * Lo que queda en la casilla, «1234 5678 9012», al pasar de `antes` a `texto`. Si se pegó otro código sin
 * borrar el de antes, vale el pegado. Mientras no haya uno, lo escrito queda como está.
 */
export function agruparCodigo(antes: string, texto: string): string {
  return codigoQueVale(antes, texto)?.replace(/(....)(?=.)/g, '$1 ') ?? texto;
}

/** Primero, el que hay en lo que se agregó, sin las cifras que ya estaban a los lados. */
function codigoQueVale(antes: string, texto: string): string | null {
  const [largo, otro] = [antes.length, texto.length];
  let iguales = 0;
  while (iguales < largo && antes[iguales] === texto[iguales]) iguales += 1;
  let alFinal = 0;
  while (alFinal < largo && antes[largo - 1 - alFinal] === texto[otro - 1 - alFinal]) alFinal += 1;

  const primero = largo - alFinal;
  // También se reemplazó algo de lo que había: se lee con las cifras que tenga pegadas a los lados.
  if (primero > iguales || otro <= largo) {
    // Con cifras repetidas, lo igual de un lado y del otro se encima.
    const fin = Math.max(iguales, otro - alFinal);
    const aLaIzquierda = /[0-9]*$/.exec(texto.slice(0, iguales))![0];
    const aLaDerecha = /^[0-9]*/.exec(texto.slice(fin))![0];
    const agregado = aLaIzquierda + texto.slice(iguales, fin) + aLaDerecha;
    return leerCodigo(agregado) ?? leerCodigo(texto);
  }

  // Si lo pegado se parece a lo de al lado, pudo entrar en varios sitios: antes que nada, los extremos.
  const pegadoEn = (sitio: number) => texto.slice(sitio, sitio + otro - largo);
  const extremos = [largo, 0].filter((sitio) => sitio >= primero && sitio <= iguales);
  const enMedio = Array.from({ length: iguales - primero + 1 }, (_, i) => pegadoEn(primero + i));
  const posibles = [
    ...extremos.map(pegadoEn),
    ...enMedio.filter((pegado) => EN_GRUPOS.test(pegado)),
    ...enMedio,
  ];
  const pegado = posibles.map(leerCodigo).find((codigo) => codigo !== null);
  if (pegado) return pegado;
  // Juntar cifras del código que había con las que se pegaron no da un código.
  const [viejo, entero] = [leerCodigo(antes), leerCodigo(texto)];
  return viejo && entero !== viejo ? null : entero;
}
