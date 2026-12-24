// Ataque a la deuda y a los movimientos que se ven (spec 010, CA-20, CA-22, CA-24, CA-27 y CA-29).
// `useClientes` y `useCuenta` a la vez en una misma pantalla vacía, como quedan «Fiados» debajo de
// «Cuenta» en la app: lo que diga una lo tiene que decir la otra.
import type { DatosCliente } from '@mi-bodega/cliente';
import { act, cleanup } from 'expo-router/testing-library';
import { useState } from 'react';

import {
  abrirApp,
  almacen,
  almacenSeguro,
  avanzar,
  error,
  expuestoEnAlgunLado,
  MENSAJE,
  prepararCelular,
} from '../acceso/tests/apoyo';
import { limpiarCelular, limpiarNombre } from '../acceso/tests/clientes';
import { abrirCatalogo } from '../productos/catalogo';
import { AJENA, cerrarApp, correr, SESION } from '../productos/tests/catalogo';
import { falla } from '../tests/expo-sqlite';
import { AHORA, datosDe, MINUTO } from '../ventas/tests/hechas';
import {
  CO_01_COMPLETO,
  confirmada,
  fiadoA,
  irA,
  laVenta,
  llevar,
  TIENDA_POR_KILO,
} from '../ventas/tests/ventas';
import {
  CARMEN,
  CLIENTES,
  losClientes,
  LUCIA,
  pintar,
  rastrosDe,
  seVeComo,
  usarClientes,
  usarCuenta,
} from './tests/clientes';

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
  irA(AHORA);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
  servidor.clientes = CLIENTES;
});
afterEach(async () => {
  falla.tras = null;
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  expect(expuestoEnAlgunLado('Carmen')).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

/** «Fiados» con «Cuenta» encima. `irACuenta` cambia de persona sin cerrar la pantalla. */
async function abrirLasDos(primera: string) {
  let ir: (id: string) => void = () => {};
  const pantalla = await pintar(() => {
    const [id, ponerId] = useState(primera);
    ir = ponerId;
    return { id, cuenta: usarCuenta()(id), lista: usarClientes()() };
  });
  return {
    ...pantalla,
    irACuenta: async (id: string) => {
      await act(() => ir(id));
      await correr();
    },
  };
}
type Pantalla = Awaited<ReturnType<typeof abrirLasDos>>;

const sinRepetir = (deudas: number[]) => deudas.filter((d, i) => d !== deudas[i - 1]);
/** Por dónde pasó la deuda de esa persona en cada una de las dos. */
const deudas = ({ pintadas }: Pantalla, id: string) => ({
  enCuenta: sinRepetir(
    pintadas.flatMap(({ cuenta }) => (cuenta.cliente?.id === id ? [Number(cuenta.cliente.deuda)] : [])),
  ),
  enLista: sinRepetir(pintadas.flatMap(({ lista }) => [lista.de(id)].flatMap((c) => (c ? [Number(c.deuda)] : [])))),
});

async function fiar(cliente: { id: string }) {
  await llevar(laVenta(), ...CO_01_COMPLETO);
  return confirmada(laVenta(), fiadoA(cliente));
}
/** El servidor ya guardó esa venta; su respuesta sigue en camino. */
function yaEntro(id: string) {
  const { pago, hora, total } = laVenta().verVentas().porEnviar.find((v) => v.id === id)!;
  servidor.yaTenia(id, datosDe(total, CO_01_COMPLETO, hora, pago));
}

describe('CA-22 · la deuda con las dos pantallas a la vez', () => {
  it('la cuenta se abre cuando el fiado ya entró y su respuesta sigue en camino: no se suma dos veces', async () => {
    const pantalla = await abrirLasDos('');
    const soltar = servidor.retener('vender');
    const id = await fiar(CARMEN);
    yaEntro(id);
    await pantalla.irACuenta(CARMEN.id);
    soltar('normal');
    await correr();
    expect(pantalla.ahora().cuenta.movimientos).toHaveLength(1);
    expect(deudas(pantalla, CARMEN.id)).toEqual({ enCuenta: [2950], enLista: [1250, 2950] });
  });

  it('la cuenta abierta responde después que la venta, con una copia de antes: la deuda no baja', async () => {
    const soltarCuenta = servidor.retener('ver_cuenta');
    const pantalla = await abrirLasDos(CARMEN.id);
    const deAntes = servidor.cuentaDe(CARMEN.id);
    const id = await fiar(CARMEN);
    expect(laVenta().verVentas().porEnviar).toEqual([]);
    soltarCuenta(deAntes);
    await correr();
    await avanzar(31_000);
    expect(deudas(pantalla, CARMEN.id)).toEqual({ enCuenta: [1250, 2950], enLista: [1250, 2950] });
    // Y el fiado que explica esa deuda está a la vista.
    expect(
      pantalla.ahora().cuenta.movimientos.map((m) => ('porEnviar' in m ? m.porEnviar.id : m.venta_id)),
    ).toEqual([id]);
  });

  it('otro celular le fía con la cuenta abierta: las dos dicen lo mismo y la suma de abajo cuadra', async () => {
    servidor.clientes = [{ ...CARMEN, deuda: 0, ultima_vez: null }];
    servidor.otroCelularFia(CARMEN.id, 100, AHORA - MINUTO);
    const pantalla = await abrirLasDos(CARMEN.id);
    servidor.otroCelularFia(CARMEN.id, 500);
    await avanzar(61_000);
    const { cuenta, lista } = pantalla.ahora();
    expect([Number(cuenta.cliente!.deuda), Number(lista.de(CARMEN.id)!.deuda)]).toEqual([600, 600]);
  });
});

describe('CA-22 y CA-24 · un fiado de hace rato, con más de una página de movimientos más nuevos', () => {
  /** Se fió sin señal; en 2 horas, otro celular le fió 55 veces. Al volver, el envío se demora. */
  async function volverConUnoViejo() {
    servidor.clientes = [{ ...CARMEN, deuda: 0, ultima_vez: null }];
    const pantalla = await abrirLasDos('');
    servidor.cortado = true;
    const id = await fiar(CARMEN);
    irA(AHORA + 120 * MINUTO);
    for (let i = 55; i > 0; i -= 1) servidor.otroCelularFia(CARMEN.id, 100, Date.now() - i * MINUTO);
    const soltar = servidor.retener('vender');
    servidor.cortado = false;
    return { pantalla, id, soltar };
  }
  const ventas = ({ cuenta }: ReturnType<Pantalla['ahora']>) =>
    cuenta.movimientos.map((m) => ('porEnviar' in m ? m.porEnviar.id : m.venta_id));

  it('al enviarse con la cuenta abierta y bajada hasta el final, sigue a la vista', async () => {
    const { pantalla, id, soltar } = await volverConUnoViejo();
    await pantalla.irACuenta(CARMEN.id);
    await avanzar(30_000);
    await act(() => pantalla.ahora().cuenta.traerMas());
    await correr();
    expect(ventas(pantalla.ahora())).toHaveLength(56);
    expect(ventas(pantalla.ahora())).toContain(id);
    soltar('normal');
    await avanzar(31_000);
    expect(laVenta().verVentas().porEnviar).toEqual([]);
    expect(Number(pantalla.ahora().cuenta.cliente!.deuda)).toBe(7200);
    // Si la lista empezó otra vez, se baja de nuevo hasta el final.
    for (let i = 0; i < 3; i += 1) {
      await act(() => pantalla.ahora().cuenta.traerMas());
      await correr();
    }
    // 55 de S/ 1.00 y el de S/ 17.00: sin él, lo de abajo no explica los S/ 72.00 de arriba.
    expect(ventas(pantalla.ahora())).toContain(id);
  });

  it('la cuenta que ya lo cuenta, sin traerlo en su primera página, no lo suma dos veces', async () => {
    const { pantalla, id, soltar } = await volverConUnoViejo();
    await avanzar(30_000);
    expect(servidor.enviadas()).toContain(id);
    yaEntro(id);
    await pantalla.irACuenta(CARMEN.id);
    soltar('normal');
    await correr();
    expect(Math.max(...deudas(pantalla, CARMEN.id).enCuenta)).toBe(7200);
  });
});

it('CA-22 y CA-25 · corregir su nombre con un fiado recién entrado, sin su respuesta todavía: la deuda no salta', async () => {
  const pantalla = await abrirLasDos(CARMEN.id);
  const soltar = servidor.retener('vender');
  const id = await fiar(CARMEN);
  yaEntro(id);
  await act(() => void losClientes().corregir(CARMEN.id, { nombre: 'Doña Carmen', celular: null, edicion: 1 }));
  await correr();
  expect(pantalla.ahora().lista.de(CARMEN.id)!.nombre).toBe('Doña Carmen');
  soltar('normal');
  await correr();
  expect(deudas(pantalla, CARMEN.id)).toEqual({ enCuenta: [1250, 2950], enLista: [1250, 2950] });
});

it('CA-26 · la app se cierra justo después de «Salir»: al abrirla de nuevo no queda ningún nombre guardado', async () => {
  const { olvidarSesion } =
    jest.requireActual<typeof import('../acceso/sesion')>('../acceso/sesion');
  // Una app muerta tampoco toca el almacén seguro.
  const borrar = almacenSeguro.deleteItemAsync;
  jest
    .spyOn(almacenSeguro, 'deleteItemAsync')
    .mockImplementation((clave) =>
      falla.tras === 0 ? Promise.reject(new Error('La app se cerró')) : borrar(clave),
    );
  const quedaron: string[] = [];
  for (let operaciones = 0; operaciones < 6; operaciones += 1) {
    await pintar(() => usarClientes()());
    falla.tras = operaciones;
    const saliendo = olvidarSesion(SESION.token);
    await correr();
    await saliendo;
    falla.tras = null;
    await cleanup();
    await cerrarApp();
    // El servidor ya cerró esa sesión. Si el celular todavía la tiene, se entera al bajar la lista;
    // si no, la app abre en la bienvenida, y ahí se queda.
    if (almacen.has('sesion')) {
      servidor.responder('listar_productos', error(401, 'sesion_cerrada', MENSAJE.sesionCerrada));
    }
    await abrirApp();
    await avanzar(31_000);
    quedaron.push(...rastrosDe('Carmen', '987654321').map((r) => `tras ${operaciones}: ${r}`));
    await cleanup();
    await cerrarApp();
  }
  expect(quedaron).toEqual([]);
});

describe('de quién es lo que se ve', () => {
  it('pasar de una cuenta a otra con las respuestas al revés: nunca los movimientos de otra persona', async () => {
    const deCarmen = servidor.otroCelularFia(CARMEN.id, 100, AHORA - MINUTO);
    const deLucia = servidor.otroCelularFia(LUCIA.id, 300, AHORA - MINUTO);
    const soltarCarmen = servidor.retener('ver_cuenta');
    const pantalla = await abrirLasDos(CARMEN.id);
    const soltarLucia = servidor.retener('ver_cuenta');
    await pantalla.irACuenta(LUCIA.id);
    soltarLucia('normal');
    await correr();
    soltarCarmen('normal');
    await correr();
    const suya: Record<string, string> = { [CARMEN.id]: deCarmen, [LUCIA.id]: deLucia };
    for (const { id, cuenta } of pantalla.pintadas) {
      if (cuenta.cliente) expect(cuenta.cliente.id).toBe(id);
      for (const m of cuenta.movimientos) expect(m).toMatchObject({ venta_id: suya[id] });
    }
    expect(pantalla.ahora().cuenta).toMatchObject({
      estado: 'lista', cliente: { id: LUCIA.id, deuda: 1120 }, movimientos: [{ venta_id: deLucia }],
    });
  });

  it('CA-29 · un enlace a su cuenta con el identificador en mayúsculas es la misma persona', async () => {
    const venta = servidor.otroCelularFia(CARMEN.id, 100, AHORA - MINUTO);
    const pantalla = await abrirLasDos(CARMEN.id.toUpperCase());
    expect(pantalla.ahora().cuenta).toMatchObject({
      estado: 'lista', cliente: { id: CARMEN.id, deuda: 1350 }, movimientos: [{ venta_id: venta }],
    });
  });

  it('CA-20 · lo que el servidor guardaría igual que uno que ya está, la app lo reconoce', () => {
    const lista = CLIENTES.map((c) => seVeComo(c));
    const nombres = [
      'Sra. Carmen', 'S\u200Bra. Carmen\u200D', '\u202ESra. Carmen', 'Sra.\u00A0Carmen', 'Sra.\u2003 Carmen',
      '\uFEFFSra. Carmen', 'Sra.\tCarmen', 'Lucia Pen\u0303a', 'Luci\u0301a Peña', 'A\u0301NGEL QUISPE',
    ];
    const celulares = [
      '987654321', '987 654 321', '+51987654321', '51987654321', '(987) 654-321', '987.654.321',
      '987\u2013654\u2013321', '+51\u00A0987\u200B654321', '987\u2011654\u2011321',
    ];
    const { parecidoA } = losClientes();
    const perdidos = [
      ...nombres.map((nombre): DatosCliente => ({ nombre, celular: null })),
      ...celulares.map((celular): DatosCliente => ({ nombre: 'Rosa', celular })),
    ].filter((datos) => {
      // Lo que el servidor rechaza no crea a nadie.
      const entra =
        limpiarNombre(datos.nombre) !== null &&
        (datos.celular == null || limpiarCelular(datos.celular) !== null);
      return entra && parecidoA(datos, lista) === null;
    });
    expect(perdidos.map((d) => JSON.stringify(d))).toEqual([]);
  });
});

it('CA-27 · un 401 tardío de la sesión anterior no borra a los clientes de la nueva', async () => {
  const soltar = servidor.retener('ver_cuenta');
  const pantalla = await abrirLasDos(CARMEN.id);
  const otraVez = { ...SESION, token: AJENA.token };
  await act(() => void abrirCatalogo(otraVez, laVenta().abrirVentas(otraVez)));
  await correr();
  soltar(error(401, 'sesion_cerrada', MENSAJE.sesionCerrada));
  await correr();
  expect(pantalla.ahora().lista).toMatchObject({ estado: 'lista', teDeben: 2920 });
  expect(pantalla.ahora().cuenta).toMatchObject({ estado: 'lista', cliente: { id: CARMEN.id } });
});
