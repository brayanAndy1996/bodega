// CA-21: sin respuesta al activar, «Probar de nuevo» deja un solo pago.
import { fireEvent } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import {
  abrirFormulario,
  apagado,
  avisa,
  boton,
  casilla,
  escribir,
  hayBoton,
  llenarActivacion,
  noSeLee,
  opcion,
  pagos,
  pasar,
  prepararPanel,
  seLee,
  SEGUNDO,
  servidor,
  tocar,
  tocarDosVeces,
} from './apoyo';
import { EN_DUDA, ROSITA, YA_DESHECHO } from './datos';
import { error } from './servidor';

prepararPanel();

const DATOS = { plan: 'basico', meses: 1, monto: 3000, ultimo_dia: '2027-02-06' };

async function activar() {
  await abrirFormulario();
  await llenarActivacion('Básico', 1, '30');
  await tocar(boton('Sí, activar'));
}

/** Todos los envíos son el mismo, y hay un pago. */
function unSoloPago(envios: number) {
  const pedidos = servidor.de('activar');
  expect(pedidos).toHaveLength(envios);
  expect(new Set(pedidos.map(({ direccion }) => direccion)).size).toBe(1);
  for (const { cuerpo } of pedidos) expect(cuerpo).toStrictEqual(DATOS);
  expect(servidor.pagosDe(ROSITA.id)).toHaveLength(1);
}

describe('CA-21 · sin respuesta al activar', () => {
  it.each([
    ['se guardó y la respuesta se perdió', 'se_pierde'],
    ['no llegó al servidor', 'no_llega'],
    [
      'contesta otra cosa',
      () => new Response('<p>Portal del wifi</p>', { headers: { 'content-type': 'text/html' } }),
    ],
    [
      'contesta un cuerpo que no cumple el contrato',
      () => new Response('{"bodega":null}', { headers: { 'content-type': 'application/json' } }),
    ],
  ] as const)('%s', async (_, falla) => {
    await abrirFormulario();
    await llenarActivacion('Básico', 1, '30');
    servidor.fallar('activar', falla);
    await tocar(boton('Sí, activar'));
    avisa(EN_DUDA);
    expect(hayBoton('Sí, activar')).toBe(false);
    noSeLee('Listo.', 'Se cerrará en sus celulares', 'No hay conexión');
    // Sin que nadie toque, no se manda otra vez.
    await pasar(30 * SEGUNDO);
    expect(servidor.de('activar')).toHaveLength(1);

    servidor.arreglar('activar');
    await tocar(boton('Probar de nuevo'));
    unSoloPago(2);
    avisa('Listo. Pagado hasta el 06/02/2027.');
    noSeLee(EN_DUDA);
    expect(pagos()).toHaveLength(1);
  });

  it('si no contesta nunca, espera un tiempo y lo dice', async () => {
    await abrirFormulario();
    await llenarActivacion('Básico', 1, '30');
    servidor.fallar('activar', 'cuelga');
    await tocar(boton('Sí, activar'));
    await pasar(9 * SEGUNDO);
    expect(apagado(boton('Guardando…'))).toBe(true);
    noSeLee(EN_DUDA);
    await pasar(2 * SEGUNDO);
    avisa(EN_DUDA);
    servidor.arreglar('activar');
    await tocar(boton('Probar de nuevo'));
    unSoloPago(2);
  });

  it('cinco veces seguidas sin respuesta, y a la sexta entra', async () => {
    await abrirFormulario();
    await llenarActivacion('Básico', 1, '30');
    servidor.fallar('activar', 'se_pierde');
    await tocar(boton('Sí, activar'));
    for (let vez = 2; vez <= 5; vez += 1) {
      await tocar(boton('Probar de nuevo'));
      avisa(EN_DUDA);
    }
    servidor.arreglar('activar');
    await tocar(boton('Probar de nuevo'));
    unSoloPago(6);
  });

  it('dos toques seguidos son un envío, en «Sí, activar» y en «Probar de nuevo»', async () => {
    await abrirFormulario();
    await llenarActivacion('Básico', 1, '30');
    servidor.fallar('activar', 'se_pierde');
    await tocarDosVeces(boton('Sí, activar'));
    expect(servidor.de('activar')).toHaveLength(1);
    servidor.arreglar('activar');
    await tocarDosVeces(boton('Probar de nuevo'));
    unSoloPago(2);
  });

  it('con la duda, lo elegido no se cambia: se repite el mismo pedido', async () => {
    await abrirFormulario();
    await llenarActivacion('Básico', 1, '30');
    servidor.fallar('activar', 'se_pierde');
    await tocar(boton('Sí, activar'));
    const caja = casilla('¿Cuánto te pagó?');
    expect(apagado(caja)).toBe(true);
    for (const cual of [opcion(/^Negocio/), opcion('12')]) {
      expect(apagado(cual)).toBe(true);
      await tocar(cual);
    }
    if (!caja.matches(':disabled')) escribir(caja, '99');
    fireEvent.blur(caja);
    await pasar();
    servidor.arreglar('activar');
    await tocar(boton('Probar de nuevo'));
    unSoloPago(2);
  });

  it('«Cancelar» trae la bodega otra vez, y ahí se ve si se guardó', async () => {
    await abrirFormulario();
    await llenarActivacion('Básico', 1, '30');
    servidor.fallar('activar', 'se_pierde');
    await tocar(boton('Sí, activar'));
    const vistas = servidor.de('ver').length;
    await tocar(boton('Cancelar'));
    expect(servidor.de('ver').length).toBeGreaterThan(vistas);
    seLee('Pagado hasta el 06/02/2027', '1 mes · Básico · S/ 30.00');
    noSeLee(EN_DUDA, '¿Cuánto te pagó?');
    unSoloPago(1);
  });

  // Un 503 puede llegar cuando la base se cayó al guardar: tampoco se sabe.
  it('tras un 503, «Probar de nuevo» repite el mismo, y nada se puede cambiar', async () => {
    await abrirFormulario();
    await llenarActivacion('Básico', 1, '30');
    servidor.contestar('activar', error(503, 'no_disponible'));
    await tocar(boton('Sí, activar'));
    noSeLee('Listo.');
    expect(hayBoton('Sí, activar')).toBe(false);
    for (const cual of [casilla('¿Cuánto te pagó?'), opcion(/^Negocio/), opcion('12')]) {
      expect(apagado(cual)).toBe(true);
    }
    servidor.arreglar('activar');
    await tocar(boton('Probar de nuevo'));
    unSoloPago(2);
  });

  it('si otra pestaña ya lo deshizo, no dice que quedó pagado', async () => {
    await abrirFormulario();
    await llenarActivacion('Básico', 1, '30');
    servidor.fallar('activar', 'se_pierde');
    await tocar(boton('Sí, activar'));
    servidor.deshacerDesdeOtraPestana(ROSITA.id);
    servidor.arreglar('activar');
    await tocar(boton('Probar de nuevo'));
    avisa(YA_DESHECHO);
    noSeLee('Listo.', 'Pagado hasta el', EN_DUDA, '¿Cuánto te pagó?');
    seLee('Prueba hasta el 06/01/2027', 'Deshecho');
    expect(servidor.pagosDe(ROSITA.id)).toHaveLength(0);
  });

  it('otro pago, de otro formulario, lleva otro identificador', async () => {
    await activar();
    await tocar(boton('Activar o ampliar'));
    await llenarActivacion('Básico', 1, '30');
    seLee('Quedará en plan Básico hasta el 06/03/2027.');
    await tocar(boton('Sí, activar'));
    avisa('Listo. Pagado hasta el 06/03/2027.');
    expect(new Set(servidor.de('activar').map(({ direccion }) => direccion)).size).toBe(2);
    expect(servidor.pagosDe(ROSITA.id)).toHaveLength(2);
    expect(pagos()).toHaveLength(2);
  });
});
