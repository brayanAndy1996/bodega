// CA-19: un nombre que intenta ejecutarse se lee tal cual, en cada lugar donde sale un texto ajeno.
import { afterEach, describe, expect, it, vi } from 'vitest';

import {
  abrir,
  boton,
  buscar,
  conBodegas,
  entrar,
  esSecreto,
  fila,
  llenarActivacion,
  noSeLee,
  pagos,
  dice,
  prepararPanel,
  seLee,
  servidor,
  tocar,
  verBodega,
} from './apoyo';
import { FECHAS, NANDU, pago } from './datos';

prepararPanel();

const MALOS = [
  '<img src=x onerror=alert(1)>',
  '<script>alert(1)</script>',
  '"><svg onload=alert(1)>',
  '&lt;b&gt; {{7*7}} javascript:alert(1)',
];

const alerta = vi.fn();

function nadaSeEjecuto() {
  expect(document.querySelectorAll('img[src=x], script, [onerror], [onload]')).toHaveLength(0);
  expect(alerta).not.toHaveBeenCalled();
}

afterEach(() => alerta.mockReset());

describe.each(MALOS)('CA-19 · %s', (nombre) => {
  it('como nombre de la bodega, se lee igual en las tres pantallas', async () => {
    vi.stubGlobal('alert', alerta);
    conBodegas([{ ...NANDU, nombre }]);
    await abrir();
    await entrar();
    expect(dice(fila(nombre))).toContain(nombre);
    nadaSeEjecuto();
    await verBodega(nombre);
    seLee(nombre, 'Pagos anotados');
    nadaSeEjecuto();
    await tocar(boton('Activar o ampliar'));
    seLee(nombre, '¿Qué plan?');
    nadaSeEjecuto();
    await llenarActivacion('Básico', 1, '30');
    await tocar(boton('Sí, activar'));
    seLee(nombre, 'Listo. Pagado hasta el 06/02/2027.');
    nadaSeEjecuto();
  });

  it('como lo buscado, y como usuario de quien anotó', async () => {
    vi.stubGlobal('alert', alerta);
    esSecreto(nombre);
    await abrir();
    await entrar();
    await buscar(nombre);
    seLee(`No encontramos ninguna con «${nombre}».`);
    nadaSeEjecuto();
    await buscar('');
    noSeLee('No encontramos ninguna');
    servidor.contestar('ver', {
      status: 200,
      cuerpo: {
        bodega: NANDU,
        si_activas: FECHAS.slice(0, 12),
        activaciones: [pago(1, { administrador: nombre })],
        deshacer: null,
      },
    });
    await verBodega(NANDU.nombre);
    expect(dice(pagos()[0]!)).toContain(`Usuario: ${nombre}`);
    nadaSeEjecuto();
  });
});
