// Las barras de un EAN-13 o un EAN-8, según la norma: cada cifra ocupa 7 módulos.
const IZQUIERDA = [
  '0001101', '0011001', '0010011', '0111101', '0100011',
  '0110001', '0101111', '0111011', '0110111', '0001011',
];
// La primera cifra de un EAN-13 no se dibuja: la dice qué cifras de la izquierda van en espejo.
const EN_ESPEJO = [
  '000000', '001011', '001101', '001110', '010011',
  '011001', '011100', '010101', '010110', '011010',
];

const derecha = (cifra: string) =>
  IZQUIERDA[Number(cifra)]!.replace(/[01]/g, (modulo) => (modulo === '0' ? '1' : '0'));
const espejo = (cifra: string) => [...derecha(cifra)].reverse().join('');

/** '1' es negro y '0', blanco. `codigo` es uno que devolvió `leerCodigo` o el servidor. */
export function barras(codigo: string): string {
  const es13 = codigo.length === 13;
  const cifras = es13 ? codigo.slice(1) : codigo;
  const espejos = es13 ? EN_ESPEJO[Number(codigo[0])]! : '0000';
  const mitad = cifras.length / 2;
  const izquierda = [...cifras.slice(0, mitad)].map((cifra, i) =>
    espejos[i] === '1' ? espejo(cifra) : IZQUIERDA[Number(cifra)]!,
  );
  const final = [...cifras.slice(mitad)].map(derecha);
  return ['101', ...izquierda, '01010', ...final, '101'].join('');
}
