// CA-15 (spec 023) · la fila de «Ajustes» y «Vendedores», fila por fila de contrato/valores.md, «Textos»
// (docs/diseno 18h y 48).
import type { Vendedor } from '@mi-bodega/cliente';

import { avanzar, nombresTocables, prepararCelular } from '../acceso/tests/apoyo';
import { AL_DIA, VENCIDA } from '../acceso/tests/plan';
import { EL_28, idDeVendedor, MARIA, MAXIMILIANO, ROSA } from '../acceso/tests/vendedores';
import { cerrarApp } from '../productos/tests/catalogo';
import { diceEnOrden, hayBoton, noDice } from '../ventas/tests/anular';
import { botones, leido, pulsar, seLee } from '../ventas/tests/pantallas';
import { apagado } from '../ventas/tests/sin-senal';
import { irA } from '../ventas/tests/ventas';
import {
  abrirComoDueno,
  enLaFila,
  filaDe,
  LOS_TRES,
  quienes,
  type Servidor,
  T,
  textosSueltos,
} from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: Servidor;
beforeEach(() => {
  jest.useFakeTimers();
  irA(EL_28);
  servidor = prepararCelular();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const ANA: Vendedor = {
  ...MARIA, id: idDeVendedor(5), nombre: 'Ana', celular: '900000005',
};
const HORA = 3_600_000;

describe('«Ajustes», la fila del dueño', () => {
  it.each<[string, Vendedor[], string]>([
    ['dos con acceso, uno que falta que entre; quien no lo tiene no cuenta', LOS_TRES, T.conAcceso(2)],
    ['uno', [MARIA, ROSA], T.conAcceso(1)],
    ['ninguno', [], T.dales],
    ['solo quien ya no lo tiene', [ROSA], T.dales],
  ])('%s', async (_, vendedores, detalle) => {
    const app = await abrirComoDueno(servidor, { ruta: '/ajustes', vendedores });
    await seLee(detalle);
    expect(textosSueltos()).toContain(detalle);
    // Va tras «Mi plan» (docs/diseno 18h).
    const filas = nombresTocables();
    expect(filas[filas.indexOf('Mi plan') + 1]).toBe(T.titulo);
    await pulsar(T.titulo);
    expect(app.getPathname()).toBe('/vendedores');
  });

  it('sin internet dice que lo necesita; al volver la señal, cuántos hay', async () => {
    servidor.cortado = true;
    await abrirComoDueno(servidor, { ruta: '/ajustes' });
    await avanzar(1000);
    expect(textosSueltos()[textosSueltos().indexOf(T.titulo) + 1]).toBe(T.necesita);
    noDice('con acceso', T.dales);
    servidor.cortado = false;
    await avanzar(61_000);
    await seLee(T.conAcceso(2));
  });

  it('una sesión guardada sin `rol` es de un dueño: también la tiene', async () => {
    await abrirComoDueno(servidor, { ruta: '/ajustes', rol: null });
    await seLee(T.titulo, T.conAcceso(2), 'Mi plan', 'Celulares con tu cuenta');
  });
});

describe('«Vendedores»', () => {
  it('cuántos hay, los que tienen acceso y, tras su rótulo, los demás', async () => {
    await abrirComoDueno(servidor);
    await seLee(T.titulo);
    diceEnOrden(T.vendedores(2), T.hasta5, 'María', 'Maximiliano', T.sinAcceso, 'Rosa', T.agregar);
    expect(quienes()).toEqual(['María', 'Maximiliano', 'Rosa']);
    expect(hayBoton('Volver')).toBe(true);
    noDice(T.ninguno, T.noSeAnota, T.paraVer, T.probar);
  });

  it('con uno, en singular y sin el rótulo de los que no tienen acceso', async () => {
    await abrirComoDueno(servidor, { vendedores: [MARIA] });
    await seLee('María');
    diceEnOrden(T.vendedores(1), T.hasta5);
    noDice('1 vendedores', T.sinAcceso);
  });

  const fila = (nombre: string, celular: string, estado: string) => `${nombre} ${celular} ${estado}`;
  it.each<[string, Vendedor, string]>([
    ['usó la app hoy', MARIA, T.uso],
    ['ayer', { ...MARIA, usado: Date.parse('2026-12-27T23:15:00Z') }, 'Usó la app ayer, 6:15 p. m.'],
    ['otro día', { ...MARIA, usado: Date.parse('2026-12-20T21:00:00Z') }, 'Usó la app el 20 de diciembre, 4:00 p. m.'],
    ['nunca', { ...MARIA, usado: null }, T.tieneAcceso],
    ['tiene PIN y un código sin usar', { ...MARIA, codigo_vence: EL_28 + HORA }, T.uso],
    ['falta que cree su PIN: vence mañana', { ...MARIA, estado: 'por_entrar', usado: null, codigo_vence: EL_28 + 24 * HORA }, T.venceManana],
    ['vence hoy', { ...MARIA, estado: 'por_entrar', usado: null, codigo_vence: EL_28 + 5 * HORA }, 'Falta que cree su PIN. Su código vence hoy, 3:40 p. m.'],
    ['su código venció', { ...MARIA, estado: 'por_entrar', usado: null }, T.vencio],
    ['sin acceso', { ...MARIA, estado: 'sin_acceso' }, T.yaNo],
    ['sin acceso por el plan', { ...MARIA, estado: 'sin_acceso_por_plan' }, T.yaNo],
  ])('una fila: %s', async (_, vendedor, estado) => {
    await abrirComoDueno(servidor, { vendedores: [vendedor] });
    await expect(enLaFila('María')).resolves.toBe(fila('María', '900 000 002', estado));
    // El lector de pantalla también oye el número y el estado: dos pueden llamarse igual.
    expect(botones(filaDe('María'))).toHaveLength(1);
    expect(botones(/^María, .*900 000 002/)).toHaveLength(1);
    expect(leido().includes(T.sinAcceso)).toBe(estado === T.yaNo);
  });

  it('dos que se llaman igual son dos filas, y cada una abre la suya', async () => {
    const otra = { ...ANA, nombre: 'María' };
    const app = await abrirComoDueno(servidor, { vendedores: [MARIA, otra] });
    await seLee('900 000 002', '900 000 005');
    await pulsar(/^María, .*900 000 005/);
    expect(app.getPathname()).toBe(`/vendedores/${otra.id}`);
    await seLee('900 000 005');
  });

  it('ninguno: lo que verán, y el botón', async () => {
    const app = await abrirComoDueno(servidor, { vendedores: [] });
    await seLee(T.ninguno);
    diceEnOrden(T.ninguno, T.venderan, T.agregar);
    noDice(T.hasta5, T.sinAcceso);
    await pulsar(T.agregar);
    expect(app.getPathname()).toBe('/vendedores/nuevo');
  });

  it('nadie con acceso, pero sí quien lo tuvo: lo dice, y no que nunca hubo', async () => {
    await abrirComoDueno(servidor, { vendedores: [ROSA, { ...MARIA, estado: 'sin_acceso' }] });
    await seLee(T.nadieConAcceso);
    diceEnOrden(T.nadieConAcceso, T.sinAcceso, 'Rosa', T.agregar);
    expect([...quienes()].sort()).toEqual(['María', 'Rosa']);
    noDice(T.ninguno, T.venderan, '0 vendedores', T.basico);
  });

  it('en Básico: por qué, los que tenía, y sin botón', async () => {
    servidor.topeDeVendedores = 0;
    await abrirComoDueno(servidor, {
      vendedores: [MARIA, MAXIMILIANO].map((v) => ({ ...v, estado: 'sin_acceso_por_plan' as const })),
    });
    await seLee(T.basico);
    diceEnOrden(T.basico, T.sinAcceso, 'María', T.yaNo, 'Maximiliano', T.yaNo);
    expect(hayBoton(T.agregar)).toBe(false);
    noDice(T.hasta5, T.ninguno, T.nadieConAcceso);
  });

  it('en «Solo ver»: el botón apagado, y por qué; al activarse, se enciende solo', async () => {
    servidor.vence(VENCIDA);
    const app = await abrirComoDueno(servidor);
    await seLee(T.noSeAnota);
    diceEnOrden('María', T.agregar, T.noSeAnota);
    expect(apagado(T.agregar)).toBe(true);
    await pulsar(T.agregar);
    expect(app.getPathname()).toBe('/vendedores');
    servidor.activan(AL_DIA);
    await avanzar(31_000);
    noDice(T.noSeAnota);
    expect(apagado(T.agregar)).toBe(false);
  });

  it('sin internet: qué hace falta, y «Probar de nuevo» los trae', async () => {
    servidor.cortado = true;
    await abrirComoDueno(servidor);
    await avanzar(1000);
    await seLee(T.titulo, T.paraVer);
    noDice(T.ninguno, T.hasta5, T.agregar);
    await pulsar(T.probar);
    await avanzar(300);
    await seLee(T.paraVer);
    servidor.cortado = false;
    await pulsar(T.probar);
    await avanzar(500);
    await seLee('María', T.uso, T.vendedores(2));
    noDice(T.paraVer);
  });

  it('se pide otra vez al volver a la pantalla: lo que cambió en otro celular se ve', async () => {
    await abrirComoDueno(servidor, { vendedores: [MARIA] });
    await pulsar(filaDe('María'));
    servidor.vendedores = [MARIA, ANA];
    await pulsar('Volver');
    await avanzar(300);
    await seLee('Ana', T.vendedores(2));
  });
});
