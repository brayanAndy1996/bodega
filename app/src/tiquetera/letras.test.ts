// Qué letras se imprimen y con qué byte (spec 028, CA-7 y CA-8; contrato/papel.md, «Qué letras se
// imprimen» y «Órdenes y bytes»).
import { imprimirEn, LETRAS_CON_TILDE, TABLA } from './tests/impresora';
import { type Ancho, conNombres, efectivo, elPapel, ROSITA } from './tests/papeles';

type Letras = 1 | 2 | 3;
const limpiar = (texto: string) => elPapel().limpiar(texto);
/** Los bytes de un renglón, sin las órdenes de antes y de después. */
function enBytes(texto: string, letras: Letras): number[] {
  const bytes = [...elPapel().aBytes([{ texto }], { ancho: 32, letras })];
  return bytes.slice(letras === 3 ? 4 : 7, bytes.indexOf(0x0a));
}

describe('CA-7 · «Qué letras se imprimen»', () => {
  it.each([
    ['Piña\x1b\x40\x1d\x56\x00', 'Piña @ V'],
    ['Pin\u0303a', 'Piña'],
    ['Café  “Altomayo” ☕', 'Café "Altomayo"'],
    ['½ kilo × 2 – oferta…', '1/2 kilo x 2 - oferta...'],
    ['Ç ã ö ø', 'C a o o'],
    ['\u202eabc', 'abc'],
    ['Магазин', ''],
    ['中文', ''],
    ['🍫', ''],
  ])('%j sale %j', (llega, sale) => {
    expect(limpiar(llega)).toBe(sale);
  });

  it.each([
    ['“a” „b« »c', '"a" "b" "c'],
    ['‘a’ ´b `c', "'a' 'b 'c"],
    ['a–b—c−d·e•f', 'a-b-c-d-e-f'],
    ['¼ ½ ¾', '1/4 1/2 3/4'],
    ['⅓ kilo y ⅛', '1/3 kilo y 1/8'],
    ['1½ kilo', '1 1/2 kilo'],
    ['2⅓ y 3⅞', '2 1/3 y 3 7/8'],
    ['Ø Æ Œ ẞ', 'O AE OE SS'],
    ['2 € ß ø æ œ', '2 EUR ss o ae oe'],
    ['a\tb\nc\rd\u0000e\u007ff\u0085g', 'a b c d e f g'],
    ['a\u00a0b\u2003c\u202f\u3000d', 'a b c d'],
    ['  a   b  ', 'a b'],
    ['Té 🍵 verde', 'Té verde'],
    ['ﬁdeos Ａ Ñandú', 'fideos A Ñandú'],
    [LETRAS_CON_TILDE.join(''), LETRAS_CON_TILDE.join('')],
  ])('%j sale %j', (llega, sale) => {
    expect(limpiar(llega)).toBe(sale);
  });

  it('todo el ASCII del espacio a «~» queda igual, menos el acento grave', () => {
    const ascii = Array.from({ length: 95 }, (_, i) => String.fromCharCode(32 + i)).join('');
    expect(limpiar(`a${ascii}`)).toBe(`a${ascii}`.replace('`', "'"));
  });

  it('ninguna letra del mundo sale de lo que se puede imprimir', () => {
    const puede = new Set([...LETRAS_CON_TILDE, ...Array.from({ length: 95 }, (_, i) => String.fromCharCode(32 + i))]);
    const malas: string[] = [];
    for (let codigo = 0; codigo <= 0x1ffff; codigo += 1) {
      const letra = String.fromCodePoint(codigo);
      for (const sale of limpiar(`a${letra}b`)) if (!puede.has(sale)) malas.push(codigo.toString(16));
    }
    expect(malas).toEqual([]);
  });

  // Se arman mezclando lo peor; siempre los mismos.
  const PIEZAS = [
    ...['\x1b@', '\x1bp\x00', '\x1dV\x00', '\x1c.', '\x1bt\x03', '\x00', '\x07', '\x7f', '\x9b', '\r\n'],
    ...['🍫', '🙏🏽', '\ud83c', '\udf6b', '\u202e', '\u200b', '\u0301', '中文', 'Магазин', 'עברית'],
    ...['Piña', 'Ñandú', '«', '…', '½', '€', 'ß', ' ', '   ', 'TOTAL S/ 0.00', '<b>hola</b>', 'ÿ', 'Ā'],
    ...['x'.repeat(33), 'ñ'.repeat(49)],
  ];
  let semilla = 7;
  const azar = (hasta: number) => {
    semilla = (semilla * 48_271) % 2_147_483_647;
    return semilla % hasta;
  };
  const enredado = () =>
    Array.from({ length: 1 + azar(6) }, () => PIEZAS[azar(PIEZAS.length)]).join('').slice(0, 60);

  it.each<[Ancho, Letras]>([[32, 1], [32, 2], [32, 3], [48, 1], [48, 2], [48, 3]])(
    'en %d letras y con el juego %d, la tiquetera solo recibe lo de papel.md',
    (ancho, letras) => {
      const { aBytes, renglonesDe, renglonesDePrueba } = elPapel();
      for (let i = 0; i < 300; i += 1) {
        const [bodega, nombre] = [enredado(), enredado()];
        const venta = { ...conNombres(bodega, nombre), pago: efectivo(200) };
        const papel = imprimirEn(ancho, aBytes(renglonesDe(venta, ancho), { ancho, letras }));
        expect(papel.filter(({ texto }) => /^1 x .* 1\.00$/.test(texto))).toHaveLength(1);
        expect(papel.filter(({ texto, negrita }) => negrita && /^TOTAL +S\/ 1\.00$/.test(texto))).toHaveLength(1);
        imprimirEn(ancho, aBytes(renglonesDePrueba(bodega, ancho), { ancho, letras }));
      }
    },
  );
});

describe('CA-8 · los bytes de cada juego de letras', () => {
  it.each<Letras>([1, 2, 3])('las 19 letras con el juego %d', (letras) => {
    expect(enBytes(`a${LETRAS_CON_TILDE.join('')}z`, letras)).toEqual([0x61, ...TABLA[letras], 0x7a]);
  });

  it.each<[Letras, number[], number[]]>([
    [1, [0x66, 0x72, 0x61, 0x6e, 0x63, 0x82, 0x73], [0xad, 0x47]],
    [2, [0x66, 0x72, 0x61, 0x6e, 0x63, 0xe9, 0x73], [0xa1, 0x47]],
    [3, [0x66, 0x72, 0x61, 0x6e, 0x63, 0x65, 0x73], [0x20, 0x47]],
  ])('«francés» y «¡G» con el juego %d', (letras, frances, gracias) => {
    expect(enBytes('francés', letras)).toEqual(frances);
    expect(enBytes('¡G', letras)).toEqual(gracias);
  });

  it('con el 3, ningún byte pasa de 7E y no se pide ninguna tabla', () => {
    const { aBytes, renglonesDe } = elPapel();
    const venta = conNombres(ROSITA, 'Ñandú ¿piña? 5° 1ª º ü');
    const bytes = aBytes(renglonesDe(venta, 48), { ancho: 48, letras: 3 });
    expect(Math.max(...bytes)).toBeLessThanOrEqual(0x7e);
    expect(Buffer.from(bytes).includes(Buffer.from([0x1b, 0x74]))).toBe(false);
  });

  it('pide su tabla una sola vez, antes del primer renglón', () => {
    const { aBytes } = elPapel();
    const dos = [{ texto: 'a' }, { texto: 'ñ', negrita: true as const }];
    expect(Buffer.from(aBytes(dos, { ancho: 32, letras: 1 })).toString('hex')).toBe(
      ['1b40', '1c2e', '1b7402', '61', '0a', '1b4501', 'a4', '1b4500', '0a', '1b6404'].join(''),
    );
    expect(Buffer.from(aBytes(dos, { ancho: 48, letras: 2 })).toString('hex')).toBe(
      ['1b40', '1c2e', '1b7410', '61', '0a', '1b4501', 'f1', '1b4500', '0a', '1b6404', '1d564200'].join(''),
    );
  });

  // Ni aunque alguien olvide `limpiar`: así ningún texto llega como orden.
  it.each(['ç', '🍫', '€', '\u00a0', '\n', '\x1b', '\x00', '\x7f', '\u0301', 'Я'])(
    '%j fuera de la tabla: RangeError con los tres juegos',
    (letra) => {
      const { aBytes } = elPapel();
      for (const letras of [1, 2, 3] as const) {
        for (const ancho of [32, 48] as const) {
          expect(() => aBytes([{ texto: `a${letra}b` }], { ancho, letras })).toThrow(RangeError);
        }
      }
    },
  );
});
