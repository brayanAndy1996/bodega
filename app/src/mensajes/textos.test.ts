// Los mensajes, letra por letra (spec 012, CA-1, CA-2, CA-3 y CA-5; contrato/valores.md). Montos,
// nombres y celulares inventados y escritos a mano. Cada venta se arma con las dos formas de la app,
// la de este celular y la del servidor.
import type { VentaDetalle } from '@mi-bodega/cliente';

import { centimos, gramos } from '../calculo';
import { delServidor, deEsteCelular } from '../tiquetera/venta';
import {
  CO_01_CELULAR,
  CO_01_SERVIDOR,
  efectivo,
  PAPA_CELULAR,
  PAPA_SERVIDOR,
  ROSITA,
  TARJETA,
  YAPE,
} from '../tiquetera/tests/papeles';
import { mensajeDeDeuda, mensajeDeVenta } from './textos';

const CUANDO = '22 de diciembre de 2026, 10:42\u00a0a.\u00a0m.';
const FIADO = { medio: 'fiado' as const, cliente_id: '00000000-0000-4000-b000-000000000001' };

const CABEZA = `Bodega Rosita
${CUANDO}

1 x Leche Gloria 400 g: S/\u00a04.50
3 x Gaseosa 500 ml: S/\u00a09.00
5 x Pan francés: S/\u00a01.50
0.571 kg de Papa amarilla: S/\u00a02.00

*Total: S/\u00a017.00*
`;
const COLA = `

¡Gracias por su compra!
No es boleta ni factura.`;
const co01 = (renglon: string) => CABEZA + renglon + COLA;

const PAPA_677 = `Bodega Rosita
22 de diciembre de 2026, 10:40\u00a0a.\u00a0m.

0.677 kg de Papa amarilla: S/\u00a02.37

Suma: S/\u00a02.37
Redondeo: −\u00a0S/\u00a00.07
*Total: S/\u00a02.30*
Pagó en efectivo S/\u00a05.00. Vuelto: S/\u00a02.70

¡Gracias por su compra!
No es boleta ni factura.`;

const OTRO = `Bodega Rosita
${CUANDO}

Otro monto: S/\u00a01.50

*Total: S/\u00a01.50*
Pagó en efectivo.${COLA}`;

const PAGOS = [
  ['en efectivo con vuelto', efectivo(2000), 'Pagó en efectivo S/\u00a020.00. Vuelto: S/\u00a03.00'],
  ['en efectivo, justo', efectivo(1700), 'Pagó en efectivo.'],
  ['menos que el total del servidor', efectivo(1600), 'Pagó en efectivo.'],
  ['con Yape o Plin', YAPE, 'Pagó con Yape o Plin.'],
  ['con tarjeta', TARJETA, 'Pagó con tarjeta.'],
  ['fiada', FIADO, 'Fiado. Anotado en su cuenta.'],
] as const;

describe('CA-1 · CO-01, con cada forma de pagar', () => {
  it.each(PAGOS)('%s, desde este celular', (_, pago, renglon) => {
    expect(mensajeDeVenta(deEsteCelular(ROSITA, { ...CO_01_CELULAR, pago }))).toBe(co01(renglon));
  });

  it.each(PAGOS)('%s, desde el servidor', (_, pago, renglon) => {
    expect(mensajeDeVenta(delServidor(ROSITA, { ...CO_01_SERVIDOR, pago }))).toBe(co01(renglon));
  });
});

describe('CA-1 y CA-2 · redondeo y «Otro monto»: las dos formas dan lo mismo', () => {
  it('677 g de papa: «Suma» y «Redondeo»', () => {
    expect(mensajeDeVenta(deEsteCelular(ROSITA, PAPA_CELULAR))).toBe(PAPA_677);
    expect(mensajeDeVenta(delServidor(ROSITA, PAPA_SERVIDOR))).toBe(PAPA_677);
  });

  it('«Otro monto», justo y sin «Suma» ni «Redondeo»', () => {
    const celular = deEsteCelular(ROSITA, {
      lineas: [{ clave: 'o', modo: 'otro', monto: centimos(150) }],
      pago: efectivo(150),
      total: centimos(150),
      hora: CO_01_CELULAR.hora,
    });
    const servidor: VentaDetalle = {
      ...CO_01_SERVIDOR,
      lineas: [{ modo: 'otro', importe: 150 }],
      pago: efectivo(150),
      monto_exacto: 150,
      total: 150,
    };
    expect(mensajeDeVenta(celular)).toBe(OTRO);
    expect(mensajeDeVenta(delServidor(ROSITA, servidor))).toBe(OTRO);
  });

  it('un kilo justo dice «1 kg de»', () => {
    const venta = deEsteCelular(ROSITA, {
      lineas: [
        { clave: 'k', modo: 'peso', producto_id: 'p', nombre: 'Arroz', precio: centimos(420), gramos: gramos(1000) },
      ],
      pago: YAPE,
      total: centimos(420),
      hora: CO_01_CELULAR.hora,
    });
    expect(mensajeDeVenta(venta)).toContain('\n1 kg de Arroz: S/\u00a04.20\n');
  });
});

describe('CA-3 · lo que un detalle no lleva', () => {
  it('ni el nombre del cliente, ni cuánto debe, ni un costo', () => {
    const lineas = CO_01_CELULAR.lineas.map((linea) => ({ ...linea, costo: 98_765 }));
    const texto = mensajeDeVenta(deEsteCelular(ROSITA, { ...CO_01_CELULAR, lineas, pago: FIADO }));
    expect(texto).toBe(co01('Fiado. Anotado en su cuenta.'));
    expect(texto).not.toMatch(/Carmen|987|29\.50|debe|por pagar|costo|98765|000000000001/i);
  });
});

describe('nombres como vienen', () => {
  const NOMBRE = 'Café «Ñandú» & Hnos. #1 100% 🙏\nde 2ª *oferta*';

  it('van enteros, sin lo que la tiquetera les quita', () => {
    const venta = delServidor('Bodega Doña Peña & Hijos 🛒', {
      ...CO_01_SERVIDOR,
      lineas: [{ modo: 'unidad', nombre: NOMBRE, cantidad: 2, precio: 850, importe: 1700, al_anular: 'vuelve' }],
    });
    const texto = mensajeDeVenta(venta);
    expect(texto.startsWith(`Bodega Doña Peña & Hijos 🛒\n${CUANDO}\n\n`)).toBe(true);
    expect(texto).toContain(`\n2 x ${NOMBRE}: S/\u00a017.00\n`);
  });
});

describe('CA-5 · el recordatorio', () => {
  it('dice la bodega y la deuda, y no el nombre del cliente', () => {
    expect(mensajeDeDeuda(ROSITA, centimos(2950))).toBe(
      'Hola. Le saluda Bodega Rosita.\nLe recordamos que tiene S/\u00a029.50 por pagar.\nSi ya pagó, no tome en cuenta este mensaje. ¡Gracias!',
    );
  });
});
