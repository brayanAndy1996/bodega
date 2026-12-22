// El código de barras escrito o escaneado (valores.md, «Código»). Rust hace lo mismo.

/** Sin espacios, guiones ni marcas invisibles, que llegan al pegar un número. */
export const sinSeparadores = (texto: string) =>
  texto.replace(/[\s\-\u2010-\u2015\u2212\p{Cf}]/gu, '');

/** Las 8 o 13 cifras del código, o `null` si está incompleto o tiene una cifra mal. */
export function leerCodigo(texto: string): string | null {
  const cifras = sinSeparadores(texto);
  if (!/^([0-9]{8}|[0-9]{12,13})$/.test(cifras)) return null;
  const codigo = cifras.length === 12 ? `0${cifras}` : cifras;
  // Desde la derecha, el dígito de control cuenta 1; los demás, 3, 1, 3, 1…
  const suma = [...codigo]
    .reverse()
    .reduce((total, cifra, i) => total + Number(cifra) * (i % 2 === 0 ? 1 : 3), 0);
  return suma % 10 === 0 ? codigo : null;
}
