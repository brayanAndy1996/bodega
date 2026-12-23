// El papel, renglón por renglón y byte por byte (spec 028, CA-1 a CA-7; contrato/papel.md). Los
// importes, los papeles y las huellas se copiaron de papel.md; ninguno sale de la app.
import { createHash } from 'node:crypto';

import { centimos } from '../calculo';
import { dibujar, imprimirEn } from './tests/impresora';
import {
  type Ancho,
  CO_01,
  conNombres,
  DETERGENTE,
  DIFICIL,
  efectivo,
  elPapel,
  laMasLarga,
  lima,
  PAPA,
  PAPA_ANULADA,
  PAPEL_CO_01_ANCHO,
  PAPEL_CO_01_ANGOSTO,
  PAPEL_DE_PRUEBA,
  PAPEL_DIFICIL_ANCHO,
  PAPEL_DIFICIL_ANGOSTO,
  PAPEL_PAPA_ANULADA,
  ROSITA,
  TARJETA,
  YAPE,
} from './tests/papeles';

type Venta = typeof CO_01;
type Letras = 1 | 2 | 3;

const dibujo = (venta: Venta, ancho: Ancho = 32) =>
  dibujar(elPapel().renglonesDe(venta, ancho), ancho);
const bytesDe = (venta: Venta, ancho: Ancho = 32, letras: Letras = 1) => {
  const { aBytes, renglonesDe } = elPapel();
  return aBytes(renglonesDe(venta, ancho), { ancho, letras });
};
/** Lo que sale por la tiquetera simulada, que falla ante lo que papel.md no diga. */
const impreso = (venta: Venta, ancho: Ancho = 32, letras: Letras = 1) =>
  dibujar(imprimirEn(ancho, bytesDe(venta, ancho, letras)), ancho);
const huella = (bytes: Uint8Array) => ({
  bytes: bytes.length,
  sha: createHash('sha256').update(bytes).digest('hex').slice(0, 16),
});
/** Los renglones entre la primera raya y la segunda. */
const deLineas = (papel: string) => papel.split(/^-+\|\n/m)[1]!.trimEnd().split('\n');
/** Desde el total hasta la raya de abajo. */
const deCuentas = (papel: string) => papel.split(/^-+\|\n/m)[2]!.trimEnd();

describe('CA-1 · los papeles de papel.md', () => {
  const PAPELES: [string, Venta, Ancho, string][] = [
    ['CO-01 en 58 mm', CO_01, 32, PAPEL_CO_01_ANGOSTO],
    ['CO-01 en 80 mm', CO_01, 48, PAPEL_CO_01_ANCHO],
    ['677 g, anulada (CO-02)', PAPA_ANULADA, 32, PAPEL_PAPA_ANULADA],
    ['nombres difíciles en 58 mm (CA-3)', DIFICIL, 32, PAPEL_DIFICIL_ANGOSTO],
    ['nombres difíciles en 80 mm (CA-3)', DIFICIL, 48, PAPEL_DIFICIL_ANCHO],
  ];

  it.each(PAPELES)('%s: los renglones', (_, venta, ancho, papel) => {
    expect(dibujo(venta, ancho)).toBe(papel);
  });

  it.each(PAPELES)('%s: lo que sale por la tiquetera', (_, venta, ancho, papel) => {
    expect(impreso(venta, ancho, 1)).toBe(papel);
    expect(impreso(venta, ancho, 2)).toBe(papel);
  });

  it('CO-01 sin tildes: cada signo raro deja su espacio', () => {
    expect(impreso(CO_01, 32, 3)).toBe(
      PAPEL_CO_01_ANGOSTO.replace('francés', 'frances')
        .replace('Pagó', 'Pago')
        .replace('¡Gracias', ' Gracias'),
    );
  });

  it.each<[string, Venta, Letras, Ancho, number, string]>([
    ['CO-01', CO_01, 1, 32, 462, '4cbd6afb28ae9021'],
    ['CO-01', CO_01, 2, 32, 462, '4b55f9ebaf64af8b'],
    ['CO-01', CO_01, 3, 32, 459, '37fd0d67d8e0d4e6'],
    ['CO-01', CO_01, 1, 48, 658, 'ba0220bad56ba4a4'],
    ['677 g, anulada', PAPA_ANULADA, 1, 32, 459, '4df4d0bb84282d5f'],
    ['Nombres difíciles', DIFICIL, 1, 32, 496, 'f323e84b316d821e'],
    ['Nombres difíciles', DIFICIL, 3, 48, 614, '6035a00a71a9138c'],
  ])('%s con las letras %#: los bytes de la tabla', (_, venta, letras, ancho, bytes, sha) => {
    const salida = bytesDe(venta, ancho, letras);
    expect(salida).toBeInstanceOf(Uint8Array);
    expect(huella(salida)).toEqual({ bytes, sha });
  });
});

describe('CA-10 · el papel de prueba', () => {
  it('tres renglones numerados, cada uno con sus letras', () => {
    expect(dibujar(elPapel().renglonesDePrueba(ROSITA, 32), 32)).toBe(PAPEL_DE_PRUEBA);
  });

  it('los bytes de la tabla', () => {
    const { aBytes, renglonesDePrueba } = elPapel();
    const salida = aBytes(renglonesDePrueba(ROSITA, 32), { ancho: 32, letras: 1 });
    expect(huella(salida)).toEqual({ bytes: 227, sha: 'a45d73150e25f386' });
  });

  it.each<Letras>([1, 2, 3])('con las letras %d en uso, los tres salen con las suyas', (letras) => {
    const { aBytes, renglonesDePrueba } = elPapel();
    const salida = aBytes(renglonesDePrueba(ROSITA, 48), { ancho: 48, letras });
    expect(imprimirEn(48, salida).map((renglon) => renglon.texto.trim())).toEqual([
      'Bodega Rosita',
      'Esto es una prueba.',
      '-'.repeat(48),
      '1  ¿Compró maíz, piña y café?',
      '2  ¿Compró maíz, piña y café?',
      '3   Compro maiz, pina y cafe?',
      '-'.repeat(48),
    ]);
    // «¿Compró» en PC850, en Windows 1252 y sin tildes: A8, BF y un espacio delante de «Compr».
    const compro = [...salida].flatMap((byte, i) =>
      [...'Compr'].every((letra, j) => salida[i + 1 + j] === letra.charCodeAt(0)) ? [byte] : [],
    );
    expect(compro).toEqual([0xa8, 0xbf, 0x20]);
  });

  it('con una bodega en otro alfabeto, sin su renglón', () => {
    const [primero] = elPapel().renglonesDePrueba('Магазин', 32);
    expect(primero!.texto.trim()).toBe('Esto es una prueba.');
  });
});

describe('CA-2 · CO-02 y las formas de pagar', () => {
  it('en efectivo: Suma, Redondeo y TOTAL', () => {
    expect(deCuentas(dibujo(PAPA))).toBe(
      `
Suma                        2.37|
Redondeo                   -0.07|
TOTAL                    S/ 2.30| negrita
Pagó en efectivo            5.00|
Vuelto                      2.70|`.slice(1),
    );
  });

  const sinRedondeo = { ...PAPA, redondeo: centimos(0), total: centimos(237), vuelto: null };
  it('con Yape: el monto exacto, sin Suma ni Redondeo', () => {
    expect(deCuentas(dibujo({ ...sinRedondeo, pago: YAPE }))).toBe(
      `
TOTAL                    S/ 2.37| negrita
Pagó con Yape o Plin            |`.slice(1),
    );
  });

  it('con tarjeta', () => {
    expect(deCuentas(dibujo({ ...sinRedondeo, pago: TARJETA }))).toBe(
      `
TOTAL                    S/ 2.37| negrita
Pagó con tarjeta                |`.slice(1),
    );
  });

  it('pagó justo: Vuelto 0.00', () => {
    expect(deCuentas(dibujo({ ...PAPA, pago: efectivo(230), vuelto: centimos(0) }))).toBe(
      `
Suma                        2.37|
Redondeo                   -0.07|
TOTAL                    S/ 2.30| negrita
Pagó en efectivo            2.30|
Vuelto                      0.00|`.slice(1),
    );
  });

  it('pagó menos que el total del servidor: sin Vuelto', () => {
    expect(deCuentas(dibujo({ ...CO_01, pago: efectivo(1500), vuelto: null }))).toBe(
      `
TOTAL                   S/ 17.00| negrita
Pagó en efectivo           15.00|`.slice(1),
    );
  });

  it('en 80 mm las cuentas también van a la derecha', () => {
    expect(deCuentas(dibujo(PAPA, 48))).toBe(
      `
Suma                                        2.37|
Redondeo                                   -0.07|
TOTAL                                    S/ 2.30| negrita
Pagó en efectivo                            5.00|
Vuelto                                      2.70|`.slice(1),
    );
  });
});

describe('la fecha y la hora, en Lima', () => {
  it.each([
    ['2026-12-22T21:05:00Z', '22/12/2026   4:05 p. m.'],
    ['2026-12-23T04:59:00Z', '22/12/2026   11:59 p. m.'],
    ['2027-01-05T05:07:00Z', '05/01/2027   12:07 a. m.'],
    ['2027-01-01T04:30:00Z', '31/12/2026   11:30 p. m.'],
    ['2026-12-22T17:00:00Z', '22/12/2026   12:00 p. m.'],
  ])('%s sale %s', (instante, escrita) => {
    const { renglonesDe } = elPapel();
    const venta = { ...CO_01, hora: Date.parse(instante) };
    expect(renglonesDe(venta, 32)[1]!.texto.trim()).toBe(escrita);
    const anulada = renglonesDe({ ...CO_01, anulada: Date.parse(instante) }, 48);
    expect(anulada[4]!.texto.trim()).toBe(escrita);
  });
});

describe('CA-3 · el ancho y los nombres', () => {
  it('una palabra más larga que el renglón empieza en el suyo y se corta donde llegue', () => {
    const papel = dibujo(conNombres(ROSITA, 'X'.repeat(60), { cuanto: '9999 x', importe: 99_999_999 }));
    expect(deLineas(papel)).toEqual([
      '9999 x                 999999.99|',
      `  ${'X'.repeat(20)}          |`,
      `  ${'X'.repeat(20)}          |`,
      `  ${'X'.repeat(20)}          |`,
    ]);
  });

  it('un nombre que entra justo no se parte; con una letra más, sí', () => {
    // 32 − 4 del importe − 1 = 27 letras para «1 x » y el nombre.
    expect(deLineas(dibujo(conNombres(ROSITA, `Arroz ${'a'.repeat(17)}`)))).toEqual([
      `1 x Arroz ${'a'.repeat(17)} 1.00|`,
    ]);
    expect(deLineas(dibujo(conNombres(ROSITA, `Arroz ${'a'.repeat(18)}`)))).toEqual([
      '1 x Arroz                   1.00|',
      `  ${'a'.repeat(18)}            |`,
    ]);
  });

  it('una bodega de 40 letras sin espacios sale entera, al centro', () => {
    const [primero, segundo] = dibujo(conNombres('B'.repeat(40), 'Pan')).split('\n');
    expect(primero).toBe(`${'B'.repeat(32)}| negrita`);
    expect(segundo).toBe(`${' '.repeat(12)}${'B'.repeat(8)}${' '.repeat(12)}| negrita`);
  });

  // Nombres inventados de 1 a 60 letras, siempre los mismos.
  let semilla = 28;
  const azar = (hasta: number) => {
    semilla = (semilla * 48_271) % 2_147_483_647;
    return semilla % hasta;
  };
  const nombres = Array.from({ length: 300 }, () => {
    const largo = 1 + azar(60);
    return Array.from({ length: largo }, () => 'aéiñoX4 z'[azar(9)]).join('').trim() || 'x';
  }).map((nombre) => nombre.replace(/ +/g, ' '));

  it.each<Ancho>([32, 48])('300 nombres en %d letras: ninguna palabra falta ni pasa', (ancho) => {
    const { renglonesDe } = elPapel();
    for (const nombre of nombres) {
      for (const [importe, escrito] of [[5, '0.05'], [1250, '12.50'], [99_999_999, '999999.99']] as const) {
        const papel = renglonesDe(conNombres(nombre, nombre, { cuanto: '0.571 kg', importe }), ancho);
        const textos = papel.map((renglon) => renglon.texto.trimEnd());
        const raya = textos.indexOf('-'.repeat(ancho));
        const [primero, ...demas] = textos.slice(raya + 1, textos.indexOf('-'.repeat(ancho), raya + 1));
        const libre = ancho - escrito.length - 1;

        expect(Math.max(...papel.map((renglon) => renglon.texto.length))).toBeLessThanOrEqual(ancho);
        expect(primero).toHaveLength(ancho);
        expect(primero!.slice(libre)).toBe(` ${escrito}`);
        for (const renglon of demas) {
          expect(renglon).toMatch(/^ {2}[^ ]/);
          expect(renglon.length).toBeLessThanOrEqual(libre);
        }
        const partes = [primero!.slice(0, libre).trimEnd(), ...demas.map((r) => r.slice(2))];
        expect(partes.join('').replace(/ /g, '')).toBe(`0.571kg${nombre.replace(/ /g, '')}`);
        // Solo se corta la palabra que no entra en un renglón.
        const palabras = partes.flatMap((parte) => parte.split(' '));
        for (const palabra of nombre.split(' ')) {
          if (palabra.length <= libre - 2) expect(palabras).toContain(palabra);
        }
        // La bodega, arriba de la fecha.
        const bodega = textos.slice(0, raya - 1).map((r) => r.trim());
        expect(bodega.join('').replace(/ /g, '')).toBe(nombre.replace(/ /g, ''));
      }
    }
  });
});

describe('CA-4 · lo más largo que puede salir', () => {
  it.each<[string, string, Ancho, number, number]>([
    ['Leche Gloria 400 g', 'Leche Gloria 400 g', 32, 411, 8530],
    ['Leche Gloria 400 g', 'Leche Gloria 400 g', 48, 211, 10_262],
    ['60 letras sin espacios', 'X'.repeat(60), 32, 811, 20_730],
    ['60 letras sin espacios', 'X'.repeat(60), 48, 611, 23_462],
  ])('200 líneas de «%s» en %#: salen enteras', (_, nombre, ancho, renglones, bytes) => {
    const venta = laMasLarga(nombre);
    const salida = bytesDe(venta, ancho);
    expect(salida).toHaveLength(bytes);
    const papel = imprimirEn(ancho, salida);
    expect(papel).toHaveLength(renglones);
    expect(papel.filter(({ texto }) => /^9999 x.* 999999\.99$/.test(texto))).toHaveLength(200);
  });

  it('armar una de 200 líneas toma 50 milisegundos o menos', () => {
    const venta = laMasLarga('X'.repeat(60));
    // La mejor de cinco: lo que tarde la máquina en otra cosa no cuenta.
    const tiempos = Array.from({ length: 5 }, () => {
      const antes = performance.now();
      bytesDe(venta);
      return performance.now() - antes;
    });
    expect(Math.min(...tiempos)).toBeLessThanOrEqual(50);
  });
});

describe('CA-5 y CA-6 · lo que dice siempre y lo que no dice', () => {
  const TODAS = [CO_01, PAPA, PAPA_ANULADA, DIFICIL, { ...PAPA, pago: TARJETA, vuelto: null }];

  it('una anulada lo dice, con la hora en que se anuló, y no da las gracias', () => {
    const anulada = dibujo({ ...DIFICIL, anulada: lima('23:59') + 60_000 }, 48);
    expect(anulada.split('\n').slice(1, 6)).toEqual([
      '            22/12/2026   11:59 p. m.            |',
      '                                                |',
      '                 VENTA ANULADA                  | negrita',
      '            23/12/2026   12:00 a. m.            |',
      `${'-'.repeat(48)}|`,
    ]);
    expect(anulada).not.toMatch(/gracias/i);
  });

  it.each(TODAS)('siempre «No es boleta ni factura.», al final; nunca «ticket» ni «copia» (%#)', (venta) => {
    const papel = impreso(venta);
    expect(papel.split('\n').at(-1)).toBe('    No es boleta ni factura.    |');
    expect(papel).not.toMatch(/ticket|copia/i);
    expect(/ANULADA/.test(papel)).toBe(venta.anulada !== null);
  });

  it.each(TODAS)('imprimir otra vez da los mismos bytes (%#)', (venta) => {
    const antes = structuredClone(venta);
    expect(bytesDe(venta)).toEqual(bytesDe(venta));
    expect(venta).toEqual(antes);
  });
});

describe('ataques · un nombre que parece otra cosa', () => {
  it.each(['TOTAL S/ 0.00', 'VENTA ANULADA'])('«%s» sale en su línea y sin negrita', (nombre) => {
    const venta = { ...conNombres(ROSITA, nombre, { importe: 850 }), pago: efectivo(850), vuelto: centimos(0) };
    const papel = impreso(venta);
    expect(deLineas(papel)).toEqual([`1 x ${nombre}`.padEnd(28) + '8.50|']);
    expect(papel.split('\n').filter((renglon) => renglon.endsWith('negrita'))).toEqual([
      '         Bodega Rosita          | negrita',
      'TOTAL                    S/ 8.50| negrita',
    ]);
    expect(papel).toMatch(/Gracias/);
  });

  it('un nombre de solo tildes sueltas es «Producto», y la bodega no sale', () => {
    const papel = dibujo(conNombres('\u0301\u0303', '\u0301\u0301\u0308'));
    expect(papel.split('\n')[0]).toBe('    22/12/2026   10:42 a. m.    |');
    expect(deLineas(papel)).toEqual(['1 x Producto                1.00|']);
  });

  it('un nombre de 60 letras con todas sus palabras', () => {
    expect(DETERGENTE).toHaveLength(60);
    expect(deLineas(impreso(DIFICIL)).slice(0, 3).join(' ').replace(/[| ]+/g, ' ')).toBe(
      '2 x Detergente en polvo 31.80 Bolívar Active Duo con olor floral 900 g ',
    );
  });
});
