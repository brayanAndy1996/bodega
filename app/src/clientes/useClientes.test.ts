// `useClientes`: la lista con la deuda que se ve (spec 010, CA-8, CA-21 a CA-23, CA-25 y CA-26;
// plan.md, «Contratos»; contrato/valores.md, «La deuda que se ve»). Lo usa una pantalla vacía: cómo
// se ve está en las pruebas de las pantallas. `deudaGuardada`, spec 011, CA-22.
import { act } from 'expo-router/testing-library';

import {
  avanzar,
  error,
  expuestoEnAlgunLado,
  MENSAJE,
  prepararCelular,
} from '../acceso/tests/apoyo';
import { AJENA, cerrarApp, correr, salirDeLaCuenta } from '../productos/tests/catalogo';
import { AHORA } from '../ventas/tests/hechas';
import {
  CO_01_COMPLETO,
  confirmada,
  fiadoA,
  irA,
  laVenta,
  LECHE,
  llevar,
  type Pedida,
  terminar,
  TIENDA_POR_KILO,
  YAPE,
} from '../ventas/tests/ventas';
import {
  ANGEL,
  CARMEN,
  CLIENTES,
  idDeCliente,
  JULIO,
  losClientes,
  LUCIA,
  pintar,
  seVeComo,
  usarClientes,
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
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  expect(expuestoEnAlgunLado('Carmen')).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const abrir = () => pintar(() => usarClientes()());
type Pantalla = Awaited<ReturnType<typeof abrir>>;
async function fiar(cliente: { id: string }, ...pedidas: Pedida[]) {
  await llevar(laVenta(), ...pedidas);
  return confirmada(laVenta(), fiadoA(cliente));
}
/** Las deudas de esa persona en cada pintada, sin repetir las seguidas. */
const deudasPintadas = ({ pintadas }: Pantalla, { id }: { id: string }) =>
  pintadas
    .flatMap(({ clientes }) => clientes.filter((c) => c.id === id).map((c) => Number(c.deuda)))
    .filter((deuda, i, todas) => deuda !== todas[i - 1]);

it('CA-8 · entrega a cada cliente como lo dice el servidor', async () => {
  const pantalla = await abrir();
  const { clientes, estado, sinInternet, teDeben, de } = pantalla.ahora();
  expect({ estado, sinInternet, teDeben }).toEqual({
    estado: 'lista', sinInternet: false,
    // 12.50 + 8.50 + 8.20.
    teDeben: 2920,
  });
  expect([...clientes].sort((a, b) => (a.id < b.id ? -1 : 1))).toEqual(
    CLIENTES.map((c) => seVeComo(c)),
  );
  expect(de(ANGEL.id)).toEqual(seVeComo(ANGEL));
  expect(de(idDeCliente(99))).toBeUndefined();
});

it('CA-22 y CA-23 · con 17.00 por enviar: 29.50, 8.50, 8.20 y 0 son 46.20, sin saltar', async () => {
  const pantalla = await abrir();
  const soltar = servidor.retener('vender');
  const id = await fiar(CARMEN, ...CO_01_COMPLETO);
  const { teDeben, de } = pantalla.ahora();
  expect(teDeben).toBe(4620);
  expect(de(CARMEN.id)).toMatchObject({ deuda: 2950, porEnviar: [{ id, total: 1700 }] });
  // La última vez también cuenta lo que falta enviar: se le acaba de fiar.
  expect(de(CARMEN.id)!.ultimaVez).toBe(de(CARMEN.id)!.porEnviar[0]!.hora);
  expect(de(CARMEN.id)!.ultimaVez).toBeGreaterThanOrEqual(AHORA);
  for (const otro of [JULIO, LUCIA, ANGEL]) expect(de(otro.id)).toEqual(seVeComo(otro));

  soltar('normal');
  await correr();
  expect(pantalla.ahora().de(CARMEN.id)).toMatchObject({ deuda: 2950, porEnviar: [] });
  expect(pantalla.ahora().teDeben).toBe(4620);
  expect(deudasPintadas(pantalla, CARMEN)).toEqual([1250, 2950]);
  const sumas = pantalla.pintadas.map((p) => Number(p.teDeben));
  expect([...new Set(sumas)].filter((suma) => suma > 0)).toEqual([2920, 4620]);
});

it('CA-22 · lo que no es suyo, o no es un fiado, no se le suma', async () => {
  const pantalla = await abrir();
  servidor.cortado = true;
  await fiar(LUCIA, [LECHE, 1]);
  await fiar(LUCIA, [LECHE, 2]);
  await llevar(laVenta(), [LECHE, 3]);
  await confirmada(laVenta(), YAPE);
  const { de, teDeben } = pantalla.ahora();
  // 8.20 + 4.50 + 9.00.
  expect(de(LUCIA.id)).toMatchObject({ deuda: 2170, porEnviar: [{ total: 450 }, { total: 900 }] });
  expect(de(CARMEN.id)).toEqual(seVeComo(CARMEN));
  expect(teDeben).toBe(4270);
});

it('CA-22 · uno no aceptado no suma', async () => {
  const pantalla = await abrir();
  servidor.responder('vender', error(404, 'cliente_no_existe', MENSAJE.clienteNoExiste));
  await fiar(CARMEN, ...CO_01_COMPLETO);
  expect(laVenta().verVentas().noAceptadas).toHaveLength(1);
  expect(pantalla.ahora().de(CARMEN.id)).toEqual(seVeComo(CARMEN));
  expect(pantalla.ahora().teDeben).toBe(2920);
});

it('CA-22 · un fiado de hace días que falta enviar no atrasa la última vez', async () => {
  servidor.clientes = [{ ...CARMEN, ultima_vez: AHORA + 3_600_000 }];
  const pantalla = await abrir();
  servidor.cortado = true;
  await fiar(CARMEN, [LECHE, 1]);
  expect(pantalla.ahora().de(CARMEN.id)!.ultimaVez).toBe(AHORA + 3_600_000);
});

describe('spec 011, CA-22 · `deudaGuardada` es la del servidor: contra ella se paga', () => {
  it('no cuenta lo que falta enviar, y se pone al día cuando entra', async () => {
    const pantalla = await abrir();
    const soltar = servidor.retener('vender');
    await fiar(CARMEN, ...CO_01_COMPLETO);
    expect(pantalla.ahora().de(CARMEN.id)).toMatchObject({ deuda: 2950, deudaGuardada: 1250 });
    expect(pantalla.ahora().de(JULIO.id)).toMatchObject({ deuda: 850, deudaGuardada: 850 });
    soltar('normal');
    await correr();
    expect(pantalla.ahora().de(CARMEN.id)).toMatchObject({ deuda: 2950, deudaGuardada: 2950 });
  });

  it('un saldo a favor también se entrega como es', async () => {
    servidor.clientes = [{ ...LUCIA, deuda: -1000 }];
    const pantalla = await abrir();
    servidor.cortado = true;
    await fiar(LUCIA, [LECHE, 1]);
    expect(pantalla.ahora().de(LUCIA.id)).toMatchObject({ deuda: -550, deudaGuardada: -1000 });
  });
});

it('CA-23 · un saldo a favor se entrega como es, y no resta de lo que te deben', async () => {
  servidor.clientes = [CARMEN, { ...LUCIA, deuda: -500 }];
  const pantalla = await abrir();
  expect(pantalla.ahora().de(LUCIA.id)!.deuda).toBe(-500);
  expect(pantalla.ahora().teDeben).toBe(1250);
});

describe('CA-21 · en qué está la lista', () => {
  it('mientras baja la primera vez, «cargando»; con ella, «lista», aunque esté vacía', async () => {
    servidor.clientes = [];
    const soltar = servidor.retener('listar_clientes');
    const pantalla = await abrir();
    expect(pantalla.ahora()).toMatchObject({ clientes: [], estado: 'cargando', teDeben: 0 });
    soltar('normal');
    await correr();
    expect(pantalla.ahora()).toMatchObject({ clientes: [], estado: 'lista', teDeben: 0 });
  });

  it('sin internet la primera vez, «sin_lista»; al volver la señal, llega sola', async () => {
    servidor.cortado = true;
    const pantalla = await abrir();
    expect(pantalla.ahora()).toMatchObject({
      clientes: [], estado: 'sin_lista', sinInternet: true, teDeben: 0,
    });
    servidor.cortado = false;
    await avanzar(31_000);
    expect(pantalla.ahora()).toMatchObject({ estado: 'lista', sinInternet: false, teDeben: 2920 });
  });

  it('CA-23 · sin internet y con ella guardada, funciona igual', async () => {
    await abrir();
    await cerrarApp();
    servidor.cortado = true;
    const pantalla = await abrir();
    expect(pantalla.ahora()).toMatchObject({ estado: 'lista', sinInternet: true, teDeben: 2920 });
    await fiar(CARMEN, ...CO_01_COMPLETO);
    expect(pantalla.ahora().teDeben).toBe(4620);
  });
});

it('CA-25 · al corregir un nombre se ve enseguida, y la deuda por enviar sigue', async () => {
  const pantalla = await abrir();
  servidor.responder('vender', 'sin_conexion');
  await fiar(CARMEN, ...CO_01_COMPLETO);
  servidor.responder('listar_clientes', 'sin_conexion');
  let guardando: ReturnType<ReturnType<typeof losClientes>['corregir']> | undefined;
  await act(() => {
    guardando = losClientes().corregir(CARMEN.id, { nombre: 'Doña Carmen', celular: null, edicion: 1 });
  });
  await expect(terminar(guardando!)).resolves.toMatchObject({ estado: 'listo' });
  expect(pantalla.ahora().de(CARMEN.id)).toMatchObject({
    nombre: 'Doña Carmen', celular: null, edicion: 2, deuda: 2950,
  });
});

describe('CA-25 y CA-22 · corregir a alguien que tiene un fiado trabado', () => {
  /** El servidor contesta 503 a ese fiado y sigue bien con lo demás. */
  async function conUnoTrabado() {
    const pantalla = await abrir();
    servidor.responder('vender', error(503, 'no_disponible', MENSAJE.noDisponible));
    const id = await fiar(CARMEN, ...CO_01_COMPLETO);
    servidor.trabadas.add(id);
    expect(laVenta().verVentas().porEnviar).toMatchObject([{ id, trabada: true }]);
    return pantalla;
  }
  async function corregirla(nombre: string, edicion: number) {
    let guardando: ReturnType<ReturnType<typeof losClientes>['corregir']> | undefined;
    await act(() => {
      guardando = losClientes().corregir(CARMEN.id, { nombre, celular: '912000111', edicion });
    });
    return terminar(guardando!);
  }

  it('el nombre se ve enseguida, se puede corregir otra vez y la deuda es siempre 29.50', async () => {
    const pantalla = await conUnoTrabado();
    const desde = pantalla.pintadas.length;
    await expect(corregirla('Doña Carmen', 1)).resolves.toMatchObject({ estado: 'listo' });
    expect(pantalla.ahora().de(CARMEN.id)).toMatchObject({
      nombre: 'Doña Carmen', celular: '912000111', edicion: 2, deuda: 2950,
    });
    // Con la `edicion` que se ve: si fuera la de antes, sería un 409.
    await expect(
      corregirla('Carmen del 302', pantalla.ahora().de(CARMEN.id)!.edicion),
    ).resolves.toMatchObject({ estado: 'listo' });
    expect(pantalla.ahora().de(CARMEN.id)).toMatchObject({ nombre: 'Carmen del 302', edicion: 3 });
    await avanzar(31_000);
    servidor.trabadas.clear();
    await avanzar(31_000);
    expect(laVenta().verVentas().porEnviar).toEqual([]);
    expect(pantalla.ahora().de(CARMEN.id)).toEqual(
      seVeComo(servidor.cliente(CARMEN.id), { deuda: pantalla.ahora().de(CARMEN.id)!.deuda }),
    );
    expect(new Set(pantalla.pintadas.slice(desde).map(({ de }) => Number(de(CARMEN.id)!.deuda)))).toEqual(
      new Set([2950]),
    );
  });

  it('cerrar la app sin que ese fiado entre no pierde el nombre nuevo', async () => {
    await conUnoTrabado();
    await corregirla('Doña Carmen', 1);
    await cerrarApp();
    const pantalla = await abrir();
    await avanzar(31_000);
    expect(laVenta().verVentas().porEnviar).toHaveLength(1);
    expect(pantalla.ahora().de(CARMEN.id)).toMatchObject({
      nombre: 'Doña Carmen', celular: '912000111', edicion: 2, deuda: 2950,
    });
  });

  it('si al final ese fiado no se acepta, queda la deuda que traía la corrección, aunque llegue otra más vieja', async () => {
    const pantalla = await conUnoTrabado();
    const vieja = servidor.cliente(CARMEN.id);
    // El servidor le suma 5.00 de otro celular: la respuesta de corregir ya los trae.
    servidor.otroCelularFia(CARMEN.id, 500);
    await corregirla('Doña Carmen', 1);
    await act(() => losClientes().recibirCliente(laVenta().sesionDeVentas()!, vieja));
    expect(pantalla.ahora().de(CARMEN.id)).toMatchObject({ nombre: 'Doña Carmen', deuda: 2950 });
    servidor.responder('vender', error(404, 'cliente_no_existe', MENSAJE.clienteNoExiste));
    await act(() => void laVenta().enviarPendientes());
    await correr();
    expect(laVenta().verVentas()).toMatchObject({ porEnviar: [], noAceptadas: [{ total: 1700 }] });
    // En ese instante, sin esperar a la próxima bajada.
    expect(pantalla.ahora().de(CARMEN.id)).toMatchObject({ nombre: 'Doña Carmen', deuda: 1750 });
  });

  it('una lista pedida antes de corregirla, que llega después, no le devuelve el nombre viejo', async () => {
    const pantalla = await conUnoTrabado();
    // Otro celular le fía 5.00: ella viene en la próxima bajada, que espera al envío.
    servidor.otroCelularFia(CARMEN.id, 500);
    const productos = servidor.retener('vender');
    const clientes = servidor.retener('vender');
    await avanzar(30_100);
    productos(error(503, 'no_disponible', MENSAJE.noDisponible));
    await correr();
    // La lista con el nombre viejo ya bajó y espera a este envío.
    await corregirla('Doña Carmen', 1);
    expect(pantalla.ahora().de(CARMEN.id)!.nombre).toBe('Doña Carmen');
    const desde = pantalla.pintadas.length;
    clientes(error(503, 'no_disponible', MENSAJE.noDisponible));
    await correr();
    await avanzar(31_000);
    const nombres = pantalla.pintadas.slice(desde).map(({ de }) => de(CARMEN.id)!.nombre);
    expect([...new Set(nombres)]).toEqual(['Doña Carmen']);
  });
});

it('R1 · la respuesta de un fiado anterior a la corrección no devuelve el nombre viejo', async () => {
  const pantalla = await abrir();
  const soltar = servidor.retener('vender');
  const soltarOtro = servidor.retener('vender');
  const primero = await fiar(CARMEN, [LECHE, 1]);
  const segundo = await fiar(CARMEN, ...CO_01_COMPLETO);
  servidor.trabadas.add(segundo);
  // El servidor ya anotó el primero; su respuesta viene en camino, con el nombre de entonces.
  const { hora, total } = laVenta().verVentas().porEnviar.find((v) => v.id === primero)!;
  servidor.yaTenia(primero, {
    lineas: [{ modo: 'unidad', producto_id: LECHE.id, cantidad: 1, precio: LECHE.precio }],
    pago: fiadoA(CARMEN), total, hora, reloj: hora,
  } as never);
  const cliente = servidor.cliente(CARMEN.id);
  const deCorregir = losClientes().corregir(CARMEN.id, { nombre: 'Doña Carmen', celular: '912000111', edicion: 1 });
  await expect(terminar(deCorregir)).resolves.toMatchObject({ estado: 'listo' });
  // 12.50 que debía, más 4.50 y 17.00.
  const desde = pantalla.pintadas.length;
  soltar({ status: 201, cuerpo: { id: primero, total, productos: [], cliente } });
  await correr();
  await avanzar(5_000);
  soltarOtro('normal');
  await correr();
  const vistos = pantalla.pintadas.slice(desde).map(({ de }) => `${de(CARMEN.id)!.nombre} ${Number(de(CARMEN.id)!.deuda)}`);
  expect([...new Set(vistos)]).toEqual(['Doña Carmen 3400']);
});

it('CA-26 · al salir no queda nadie a la vista; otra bodega ve solo a los suyos', async () => {
  const pantalla = await abrir();
  await salirDeLaCuenta();
  expect(pantalla.ahora()).toMatchObject({ clientes: [], teDeben: 0 });
  expect(pantalla.ahora().de(CARMEN.id)).toBeUndefined();
  servidor.clientes = [JULIO];
  await cerrarApp();
  const otra = await pintar(() => usarClientes()(), AJENA);
  expect(otra.ahora().clientes).toEqual([seVeComo(JULIO)]);
});
