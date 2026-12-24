// El papel de un fiado (spec 010, CA-31; contrato/valores.md, «El papel de un fiado»): renglón por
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
Fiado. Queda por pagar.         |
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

describe('CA-31 · el papel de un fiado', () => {
  it.each([1, 2] as const)('letra por letra, con las letras %i', (letras) => {
    expect(impreso(FIADO, 32, letras)).toBe(PAPEL_FIADO);
  });

  it.each([
    [1, 32, 420, 'f36884a169f7c74a'],
    [3, 32, 417, '257217e6d6b40c3c'],
    [1, 48, 584, 'acc1ce3cfe3770c3'],
  ] as const)('letras %i en %i: 14 renglones y %i bytes', (letras, ancho, bytes, sha) => {
    const salida = bytesDe(FIADO, ancho, letras);
    expect(imprimirEn(ancho, salida)).toHaveLength(14);
    expect(salida).toHaveLength(bytes);
    expect(createHash('sha256').update(salida).digest('hex').slice(0, 16)).toBe(sha);
  });

  it('de 2.37 no tiene redondeo: TOTAL y que queda por pagar', () => {
    const papa = { ...PAPA, redondeo: centimos(0), total: centimos(237), pago: fiadoA(CARMEN), vuelto: null };
    expect(impreso(papa).split(/^-+\|\n/m)[2]!.trimEnd()).toBe(
      `
TOTAL                    S/ 2.37| negrita
Fiado. Queda por pagar.         |`.slice(1),
    );
  });

  it('sale igual de la venta del celular y de la que manda el servidor', () => {
    const { deEsteCelular, delServidor } = laVentaDelPapel();
    const pago = fiadoA(CARMEN);
    expect(impreso(deEsteCelular(ROSITA, { ...CO_01_CELULAR, pago }))).toBe(PAPEL_FIADO);
    expect(impreso(delServidor(ROSITA, { ...CO_01_SERVIDOR, pago }))).toBe(PAPEL_FIADO);
  });
});
