// 07c «¿A quién le fías?», la hoja de buscar de «Cobrar» (spec 010: CA-16, CA-17, CA-18, CA-19 y
// CA-21; plan.md, «Pantallas»; contrato/valores.md, «Orden y búsqueda»; docs/diseno 07c).
import { screen } from 'expo-router/testing-library';

import { avanzar, campo, escribir, escrito, prepararCelular } from '../acceso/tests/apoyo';
import { ANGEL, CARMEN, CLIENTES, idDeCliente, muchosClientes, unCliente } from '../clientes/tests/clientes';
import {
  BUSCAR_CLIENTE,
  elegidos,
  fiandoCo01,
  FIADO,
  filas,
  hay,
  medidasDeSiempre,
  persona,
  quienes,
  sinInternetDesdeAyer,
  TEXTO_010 as T,
} from '../clientes/tests/pantallas';
import { cerrarApp } from '../productos/tests/catalogo';
import { dice, noDice } from './tests/anular';
import { botonAtras } from './tests/hojas';
import { boton, elegir, HOY, irACobrar, pulsar, seLee, venderDeTodo } from './tests/pantallas';
import { CO_01_COMPLETO, irA } from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(HOY);
  servidor = prepararCelular();
});
afterEach(async () => {
  medidasDeSiempre();
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

async function abrirHoja(clientes = CLIENTES) {
  const app = await fiandoCo01(servidor, clientes);
  await pulsar(T.buscarOtro);
  await campo(BUSCAR_CLIENTE);
  return app;
}
async function buscar(texto: string) {
  await escribir(BUSCAR_CLIENTE, texto);
  await avanzar(300);
}
const cerrada = () => screen.queryByLabelText(BUSCAR_CLIENTE) === null;
const EN_COBRAR = ['Sra. Carmen', 'Lucía Peña', 'Don Julio del 302'];

describe('CA-16 y CA-17 · elegir a alguien que no se veía', () => {
  it('tocarlo la cierra, queda elegido y va primero', async () => {
    const app = await abrirHoja();
    expect(quienes()).toEqual([...EN_COBRAR, 'Ángel Quispe']);
    await elegir(persona('Ángel Quispe'));
    await avanzar(500);
    expect(cerrada()).toBe(true);
    expect(app.getPathname()).toBe('/cobrar');
    expect(elegidos()).toEqual(['Ángel Quispe']);
    expect(quienes()).toEqual(['Ángel Quispe', 'Sra. Carmen', 'Lucía Peña']);
    dice('Con esta deberá S/ 17.00');
    await pulsar('Fiar S/ 17.00 a Ángel Quispe');
    await seLee('Venta registrada');
    expect(servidor.cuentas()).toMatchObject([{ cliente_id: ANGEL.id, cambio: 1700 }]);
  });

  it('tocar a uno que ya se veía lo elige', async () => {
    await abrirHoja();
    await elegir(persona('Lucía Peña'));
    await avanzar(500);
    expect(cerrada()).toBe(true);
    expect(elegidos()).toEqual(['Lucía Peña']);
    expect(quienes()).toContain('Sra. Carmen');
  });

  it.each(['la «X»', 'el botón de atrás'])('%s la cierra sin cambiar a quién se eligió', async (cual) => {
    const atras = botonAtras();
    const app = await fiandoCo01(servidor);
    await elegir(persona('Lucía Peña'));
    await pulsar(T.buscarOtro);
    await buscar('angel');
    if (cual === 'la «X»') await pulsar('Cerrar');
    else await atras();
    await avanzar(500);
    expect(cerrada()).toBe(true);
    expect(app.getPathname()).toBe('/cobrar');
    expect(elegidos()).toEqual(['Lucía Peña']);
    expect(quienes()).toEqual(EN_COBRAR);
    // Al abrirla otra vez empieza de nuevo.
    await pulsar(T.buscarOtro);
    expect(await escrito(BUSCAR_CLIENTE)).toBeFalsy();
  });

  it('una bajada no mueve la lista mientras está abierta', async () => {
    await abrirHoja();
    const antes = quienes();
    servidor.otroCelularFia(ANGEL.id, 500, HOY);
    await avanzar(31_000);
    expect(quienes()).toEqual(antes);
    // La deuda sí es la de ahora.
    expect(filas().at(-1)).toContain('S/ 5.00');
  });
});

describe('CA-19 · buscar', () => {
  it.each([
    ['cármen', ['Sra. Carmen']],
    ['LUCIA pena', ['Lucía Peña']],
    ['302', ['Don Julio del 302']],
    ['321', ['Sra. Carmen']],
    ['678', ['Lucía Peña']],
  ])('«%s» deja solo a %j', async (texto, salen) => {
    await abrirHoja();
    await buscar(texto);
    expect(quienes()).toEqual(salen);
  });

  it('CA-17 · con dos Carmen se sabe cuál es cuál, y se elige la que se toca', async () => {
    const otra = unCliente(5, { nombre: 'Sra. Carmen' });
    await abrirHoja([CARMEN, otra, ...CLIENTES.slice(1), unCliente(6, { nombre: 'Carlos del 302', deuda: 500 })]);
    await buscar('car');
    expect(quienes()).toEqual(['Sra. Carmen', 'Carlos del 302', 'Sra. Carmen']);
    expect(filas()[0]).toMatch(/S\/ 12\.50.*termina en 321/);
    expect(filas()[2]).toMatch(/sin deuda.*sin celular/i);
    expect(filas()[1]).not.toMatch(/celular|termina/);
    await elegir(/^Sra\. Carmen,.*sin celular/i);
    await avanzar(500);
    await pulsar('Fiar S/ 17.00 a Sra. Carmen');
    expect(servidor.cuentas()).toMatchObject([{ cliente_id: otra.id }]);
  });

  it('entre 5 000 encuentra a la persona, y nunca los pinta a todos', async () => {
    await abrirHoja([...muchosClientes(4999), { ...CARMEN, id: idDeCliente(5000), version: 6000 }]);
    expect(quienes().length).toBeGreaterThan(0);
    expect(quienes().length).toBeLessThanOrEqual(40);
    await buscar('inventado');
    expect(quienes().length).toBeLessThanOrEqual(40);
    await buscar('carmen');
    expect(quienes()).toEqual(['Sra. Carmen']);
    await buscar('654321');
    expect(quienes()).toEqual(['Sra. Carmen']);
  });

  it('sin resultado lo dice con lo que se escribió, y ofrece agregarlo', async () => {
    await abrirHoja();
    await buscar('juana');
    expect(quienes()).toEqual([]);
    dice(T.noEncuentro('juana'));
    await boton(T.agregarNuevo);
    await buscar('');
    expect(quienes()).toHaveLength(4);
    noDice('No encuentro a');
    expect(hay(T.agregarNuevo)).toBe(0);
  });
});

it('CA-21 · sin internet también se busca y se elige', async () => {
  await sinInternetDesdeAyer(servidor);
  await venderDeTodo(...CO_01_COMPLETO);
  await irACobrar();
  await elegir(FIADO);
  await pulsar(T.buscarOtro);
  await buscar('angel');
  await elegir(persona('Ángel Quispe'));
  await avanzar(500);
  expect(elegidos()).toEqual(['Ángel Quispe']);
  await boton('Fiar S/ 17.00 a Ángel Quispe');
});
