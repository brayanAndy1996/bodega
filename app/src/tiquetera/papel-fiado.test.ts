// El papel de un fiado (spec 010, CA-31; spec 011, CA-29; contrato/valores.md de la 011, «El papel»): renglón por
// renglón, byte por byte y como lo saca la tiquetera simulada de la 028. El papel y las huellas se
// copiaron de `valores.md`; ninguno sale de la app.
import { createHash } from 'node:crypto';

import { centimos } from '../calculo';
import { CARMEN } from '../clientes/tests/clientes';
import { fiadoA } from '../ventas/tests/ventas';
import { dibujar, imprimirEn } from './tests/impresora';
import {
  type Ancho,
  CO_01,
  CO_01_CELULAR,
  CO_01_SERVIDOR,
  elPapel,
  laVentaDelPapel,
  PAPA,
  ROSITA,
} from './tests/papeles';

const FIADO = { ...CO_01, pago: fiadoA(CARMEN), vuelto: null };
/** Las 11:05 a. m. del mismo día en Lima. */
const A_LAS_11_05 = Date.parse('2026-12-22T16:05:00Z');
const FIADO_ANULADO = { ...FIADO, anulada: A_LAS_11_05 };
const PAPEL_FIADO = `
         Bodega Rosita          | negrita
    22/12/2026   10:42 a. m.    |
--------------------------------|
1 x Leche Gloria 400 g      4.50|
3 x Gaseosa 500 ml          9.00|
5 x Pan francés             1.50|
0.571 kg Papa amarilla      2.00|
--------------------------------|
TOTAL                   S/ 17.00| negrita
Fiado. Anotado en su cuenta.    |
--------------------------------|
    ¡Gracias por su compra!     |
                                |
    No es boleta ni factura.    |`.slice(1);

const bytesDe = (venta: typeof CO_01, ancho: Ancho, letras: 1 | 2 | 3) => {
  const { aBytes, renglonesDe } = elPapel();
  return aBytes(renglonesDe(venta, ancho), { ancho, letras });
};
const impreso = (venta: typeof CO_01, ancho: Ancho = 32, letras: 1 | 2 | 3 = 1) =>
  dibujar(imprimirEn(ancho, bytesDe(venta, ancho, letras)), ancho);

describe('CA-29 · el papel de un fiado', () => {
  it.each([1, 2] as const)('letra por letra, con las letras %i', (letras) => {
    expect(impreso(FIADO, 32, letras)).toBe(PAPEL_FIADO);
  });

  it.each([
    [1, 32, 425, 'ed50b031d9fd04fd'],
    [3, 32, 422, '15ef6a35734467e9'],
    [1, 48, 589, '0910bcf776200441'],
  ] as const)('letras %i en %i: 14 renglones y %i bytes', (letras, ancho, bytes, sha) => {
    const salida = bytesDe(FIADO, ancho, letras);
    expect(imprimirEn(ancho, salida)).toHaveLength(14);
    expect(salida).toHaveLength(bytes);
    expect(createHash('sha256').update(salida).digest('hex').slice(0, 16)).toBe(sha);
  });

  it('de 2.37 no tiene redondeo: TOTAL y que está en su cuenta', () => {
    const papa = { ...PAPA, redondeo: centimos(0), total: centimos(237), pago: fiadoA(CARMEN), vuelto: null };
    expect(impreso(papa).split(/^-+\|\n/m)[2]!.trimEnd()).toBe(
      `
TOTAL                    S/ 2.37| negrita
Fiado. Anotado en su cuenta.    |`.slice(1),
    );
  });

  it('sale igual de la venta del celular y de la que manda el servidor', () => {
    const { deEsteCelular, delServidor } = laVentaDelPapel();
    const pago = fiadoA(CARMEN);
    expect(impreso(deEsteCelular(ROSITA, { ...CO_01_CELULAR, pago }))).toBe(PAPEL_FIADO);
    expect(impreso(delServidor(ROSITA, { ...CO_01_SERVIDOR, pago }))).toBe(PAPEL_FIADO);
  });

  // «Queda por pagar» era mentira en uno que ya pagó, y «Anotado», en uno anulado.
  it('anulado: solo «Fiado.», cuándo se anuló y sin dar las gracias', () => {
    const papel = `
         Bodega Rosita          | negrita
    22/12/2026   10:42 a. m.    |
                                |
         VENTA ANULADA          | negrita
    22/12/2026   11:05 a. m.    |
--------------------------------|
1 x Leche Gloria 400 g      4.50|
3 x Gaseosa 500 ml          9.00|
5 x Pan francés             1.50|
0.571 kg Papa amarilla      2.00|
--------------------------------|
TOTAL                   S/ 17.00| negrita
Fiado.                          |
--------------------------------|
    No es boleta ni factura.    |`.slice(1);
    expect(impreso(FIADO_ANULADO)).toBe(papel);
    const { delServidor } = laVentaDelPapel();
    const anulada = { ...CO_01_SERVIDOR, pago: fiadoA(CARMEN), anulada: A_LAS_11_05 };
    expect(impreso(delServidor(ROSITA, anulada))).toBe(papel);
  });

  it.each([
    [32, 433, 'a7eee8d05a082fdd'],
    [48, 605, 'fe8f740c0c1311b7'],
  ] as const)('anulado, en %i: 15 renglones y %i bytes', (ancho, bytes, sha) => {
    const salida = bytesDe(FIADO_ANULADO, ancho, 1);
    expect(imprimirEn(ancho, salida)).toHaveLength(15);
    expect(salida).toHaveLength(bytes);
    expect(createHash('sha256').update(salida).digest('hex').slice(0, 16)).toBe(sha);
  });
});
