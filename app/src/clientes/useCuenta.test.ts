// `useCuenta`: la deuda y los movimientos de una persona (spec 010, CA-22, CA-24, CA-27 y CA-29;
// plan.md, «Contratos»; contrato/valores.md, «Leer» y «En el celular»). Lo usa una pantalla vacía.
import type { CuentaCliente } from '@mi-bodega/cliente';
import { act } from 'expo-router/testing-library';

import {
  avanzar,
  error,
  expuestoEnAlgunLado,
  MENSAJE,
  prepararCelular,
  type Respuesta,
} from '../acceso/tests/apoyo';
import { abrirCatalogo } from '../productos/catalogo';
import { AJENA, cerrarApp, correr, delDuenoEnElCelular, salirDeLaCuenta } from '../productos/tests/catalogo';
import { recibido } from '../tests/expo-sqlite';
import { AHORA, datosDe, MINUTO } from '../ventas/tests/hechas';
import {
  CO_01_COMPLETO,
  confirmada,
  fiadoA,
  irA,
  laVenta,
  LECHE,
  llevar,
  type Pedida,
  TIENDA_POR_KILO,
} from '../ventas/tests/ventas';
import {
  CARMEN,
  CLIENTES,
  idDeCliente,
  LUCIA,
  pintar,
  seVeComo,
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
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  expect(delDuenoEnElCelular()).toEqual([]);
  expect(expuestoEnAlgunLado('Carmen')).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const abrir = (id: string = CARMEN.id) => pintar(() => usarCuenta()(id));
type Cuenta = ReturnType<ReturnType<typeof usarCuenta>>;
/** De cada renglón, de qué venta es y cuánto; lo que falta enviar, marcado. */
const renglones = ({ movimientos }: Cuenta) =>
  movimientos.map((m) =>
    'porEnviar' in m
      ? { venta: m.porEnviar.id, monto: Number(m.porEnviar.total), falta: true }
      : { venta: m.venta_id, monto: m.cambio, falta: false },
  );
async function fiar(cliente: { id: string }, ...pedidas: Pedida[]) {
  await llevar(laVenta(), ...pedidas);
  return confirmada(laVenta(), fiadoA(cliente));
}
/** Otro celular le fió `cuantos` de S/ 1.00, uno por minuto; el más nuevo, hace un minuto. */
const yaFiados = (cuantos: number, cliente = CARMEN) =>
  Array.from({ length: cuantos }, (_, i) =>
    servidor.otroCelularFia(cliente.id, 100, AHORA - (cuantos - i) * MINUTO),
  ).reverse();
const traerMas = async (cuenta: () => Cuenta) => {
  await act(() => cuenta().traerMas());
  await correr();
};

describe('CA-24 · los movimientos', () => {
  it('primero lo por enviar y luego los del servidor, con la deuda que se ve', async () => {
    const [nuevo, viejo] = yaFiados(2);
    const cuenta = await abrir();
    expect(cuenta.ahora()).toMatchObject({ estado: 'lista', hayMas: false });
    servidor.cortado = true;
    const uno = await fiar(CARMEN, ...CO_01_COMPLETO);
    irA(Date.now() + MINUTO);
    const otro = await fiar(CARMEN, [LECHE, 1]);
    await fiar(LUCIA, [LECHE, 2]);
    const vistos = renglones(cuenta.ahora());
    // Los dos por enviar, y ninguno de Lucía; el orden entre ellos no lo dice la spec.
    expect(new Set(vistos.slice(0, 2).map((r) => r.venta))).toEqual(new Set([uno, otro]));
    expect(vistos.slice(0, 2).every((r) => r.falta)).toBe(true);
    expect(vistos.slice(2)).toEqual([
      { venta: nuevo, monto: 100, falta: false },
      { venta: viejo, monto: 100, falta: false },
    ]);
    // 12.50 + 1.00 + 1.00 + 17.00 + 4.50.
    expect(cuenta.ahora().cliente).toMatchObject({ nombre: 'Sra. Carmen', deuda: 3600 });
  });

  it('sin deuda ni movimientos: «lista», vacía', async () => {
    servidor.clientes = [{ ...CARMEN, deuda: 0, ultima_vez: null }];
    const cuenta = await abrir();
    expect(cuenta.ahora()).toMatchObject({
      estado: 'lista', movimientos: [], hayMas: false, cliente: { deuda: 0, ultimaVez: null },
    });
  });

  it('mientras llega, «cargando», con la deuda ya a la vista', async () => {
    const soltar = servidor.retener('ver_cuenta');
    const cuenta = await abrir();
    expect(cuenta.ahora()).toMatchObject({
      estado: 'cargando', movimientos: [], cliente: { deuda: 1250 },
    });
    soltar('normal');
    await correr();
    expect(cuenta.ahora().estado).toBe('lista');
  });

  it('120 movimientos llegan en 50, 50 y 20, cada uno una vez, aunque entre uno en medio', async () => {
    const ventas = yaFiados(120);
    const cuenta = await abrir();
    const cuantos = () => cuenta.ahora().movimientos.length;
    expect([cuantos(), cuenta.ahora().hayMas]).toEqual([50, true]);
    // Llega uno atrasado, más antiguo que los que ya se ven.
    const atrasado = servidor.otroCelularFia(CARMEN.id, 100, AHORA - 75 * MINUTO - 500);
    await traerMas(cuenta.ahora);
    expect([cuantos(), cuenta.ahora().hayMas]).toEqual([100, true]);
    await traerMas(cuenta.ahora);
    expect([cuantos(), cuenta.ahora().hayMas]).toEqual([121, false]);
    const vistas = renglones(cuenta.ahora()).map((r) => r.venta);
    expect(new Set(vistas)).toEqual(new Set([...ventas, atrasado]));
    expect(vistas.filter((v) => v !== atrasado)).toEqual(ventas);
    // Al final ya no hay qué pedir.
    const pedidas = servidor.paginasDeCuenta().length;
    await traerMas(cuenta.ahora);
    expect(servidor.paginasDeCuenta()).toHaveLength(pedidas);
  });

  it('pedir más dos veces seguidas trae una página', async () => {
    yaFiados(120);
    const cuenta = await abrir();
    const antes = servidor.paginasDeCuenta().length;
    await act(() => {
      cuenta.ahora().traerMas();
      cuenta.ahora().traerMas();
    });
    await correr();
    expect(servidor.paginasDeCuenta()).toHaveLength(antes + 1);
    expect(cuenta.ahora().movimientos).toHaveLength(100);
  });

  it('si falla al traer más, lo que se veía sigue y se puede probar otra vez', async () => {
    yaFiados(60);
    const cuenta = await abrir();
    servidor.responder('ver_cuenta', 'sin_conexion');
    await traerMas(cuenta.ahora);
    expect(cuenta.ahora().movimientos).toHaveLength(50);
    expect(cuenta.ahora().hayMas).toBe(true);
    await traerMas(cuenta.ahora);
    expect(cuenta.ahora().movimientos).toHaveLength(60);
    expect(cuenta.ahora().hayMas).toBe(false);
  });
});

describe('CA-24 · un fiado que está en los dos lados sale una vez', () => {
  it('ya está en su cuenta, pero el celular no lo sabe', async () => {
    servidor.responder('vender', ...Array<Respuesta>(3).fill('sin_conexion'));
    const cuenta = await abrir();
    const id = await fiar(CARMEN, ...CO_01_COMPLETO);
    const { pago, hora, total } = laVenta().verVentas().porEnviar[0]!;
    servidor.yaTenia(id, datosDe(total, CO_01_COMPLETO, hora, pago));
    await cerrarApp();
    // Al abrir, la cuenta llega antes de que se pueda reenviar.
    servidor.responder('vender', 'colgado');
    const otra = await abrir();
    expect(laVenta().verVentas().porEnviar).toMatchObject([{ id }]);
    expect(servidor.cuentas(CARMEN.id)).toMatchObject([{ venta_id: id }]);
    expect(renglones(otra.ahora()).map((r) => [r.venta, r.monto])).toEqual([[id, 1700]]);
    expect(cuenta.pintadas.length).toBeGreaterThan(0);
  });

  it('se envía con la cuenta abierta: sigue ahí, y la deuda no salta', async () => {
    const [viejo] = yaFiados(1);
    const cuenta = await abrir();
    const soltar = servidor.retener('vender');
    const id = await fiar(CARMEN, ...CO_01_COMPLETO);
    expect(renglones(cuenta.ahora()).map((r) => r.falta)).toEqual([true, false]);
    soltar('normal');
    await avanzar(31_000);
    expect(renglones(cuenta.ahora())).toEqual([
      { venta: id, monto: 1700, falta: false },
      { venta: viejo, monto: 100, falta: false },
    ]);
    const deudas = cuenta.pintadas
      .flatMap(({ cliente }) => (cliente ? [Number(cliente.deuda)] : []))
      .filter((deuda, i, todas) => deuda !== todas[i - 1]);
    expect(deudas).toEqual([1350, 3050]);
  });
});

it('CA-22 · si la cuenta trae una copia más nueva del cliente, esa es la deuda que se ve', async () => {
  const soltar = servidor.retener('ver_cuenta');
  const cuenta = await abrir();
  servidor.otroCelularFia(CARMEN.id, 500);
  soltar('normal');
  await correr();
  expect(cuenta.ahora().cliente).toEqual(seVeComo(servidor.cliente(CARMEN.id)));
  expect(cuenta.ahora().cliente!.deuda).toBe(1750);
});

describe('CA-24 · sin internet', () => {
  it('dice la deuda y lo por enviar, y que los movimientos no se pudieron traer', async () => {
    yaFiados(3);
    await abrir();
    await cerrarApp();
    servidor.cortado = true;
    const cuenta = await abrir();
    expect(cuenta.ahora()).toMatchObject({
      estado: 'sin_conexion', movimientos: [], cliente: { nombre: 'Sra. Carmen', deuda: 1550 },
    });
    const id = await fiar(CARMEN, ...CO_01_COMPLETO);
    expect(renglones(cuenta.ahora())).toEqual([{ venta: id, monto: 1700, falta: true }]);
    expect(cuenta.ahora().cliente!.deuda).toBe(3250);
  });

  it.each<[string, Respuesta]>([
    ['un 503', error(503, 'no_disponible', MENSAJE.noDisponible)],
    ['la cuenta de otra persona', { status: 200, cuerpo: { cliente: LUCIA, movimientos: [], hay_mas: false } }],
  ])('%s es lo mismo', async (_, respuesta) => {
    servidor.responder('ver_cuenta', respuesta);
    const cuenta = await abrir();
    expect(cuenta.ahora()).toMatchObject({
      estado: 'sin_conexion', movimientos: [], cliente: { id: CARMEN.id, deuda: 1250 },
    });
  });
});

describe('CA-29 · una dirección cualquiera', () => {
  it('un cliente que no es de la bodega: «no_existe»', async () => {
    const cuenta = await abrir(idDeCliente(99));
    expect(cuenta.ahora()).toMatchObject({ estado: 'no_existe', cliente: null, movimientos: [] });
  });

  it.each(['', 'nuevo', '../productos', 'Sra. Carmen', `${CARMEN.id}/cuenta`])(
    '«%s»: «no_existe», y no se pide nada',
    async (id) => {
      const cuenta = await abrir(id);
      expect(cuenta.ahora()).toMatchObject({ estado: 'no_existe', cliente: null, movimientos: [] });
      expect(servidor.de('ver_cuenta')).toEqual([]);
    },
  );
});

describe('CA-27 · los movimientos viven solo mientras se ven', () => {
  it('no se guardan en el celular', async () => {
    const [venta] = yaFiados(1);
    const [fila] = servidor.cuentas(CARMEN.id);
    const cuenta = await abrir();
    expect(renglones(cuenta.ahora())).toHaveLength(1);
    const escrito = recibido.join('\n');
    expect(escrito).not.toContain(fila!.id);
    expect(escrito).not.toContain(venta);
  });

  const CAMBIOS: [string, () => Promise<void>][] = [
    [
      '«Salir»',
      async () => {
        await salirDeLaCuenta();
        await act(() => laVenta().cerrarVentas());
        await correr();
      },
    ],
    [
      'entrar con otra bodega',
      async () => {
        await act(() => void abrirCatalogo(AJENA, laVenta().abrirVentas(AJENA)));
        await correr();
      },
    ],
  ];

  it.each(CAMBIOS)('los que ya se veían se van con %s', async (_, cambiar) => {
    yaFiados(2);
    const cuenta = await abrir();
    expect(cuenta.ahora().movimientos).toHaveLength(2);
    // La cuenta de la otra sesión todavía no llega: no puede verse la de antes mientras tanto.
    servidor.retener('ver_cuenta');
    servidor.clientes = [];
    await cambiar();
    expect(cuenta.ahora()).toMatchObject({ cliente: null, movimientos: [] });
  });

  it.each(CAMBIOS)('una cuenta que llega tarde, después de %s, se descarta', async (_, cambiar) => {
    yaFiados(1);
    const tarde = servidor.cuentaDe(CARMEN.id) as { status: number; cuerpo: CuentaCliente };
    const [suyo] = tarde.cuerpo.movimientos;
    servidor.clientes = [CARMEN];
    const soltar = servidor.retener('ver_cuenta');
    const cuenta = await abrir();
    servidor.clientes = [];
    await cambiar();
    soltar(tarde);
    await correr();
    expect(cuenta.ahora().movimientos).toEqual([]);
    expect(JSON.stringify(cuenta.pintadas.at(-1))).not.toContain(suyo!.id);
    expect(recibido.filter((orden) => orden.includes(suyo!.id))).toEqual([]);
  });

  it('`sesion_cerrada` al pedirla borra a los clientes, como en cualquier otra ruta', async () => {
    servidor.responder('ver_cuenta', error(401, 'sesion_cerrada', MENSAJE.sesionCerrada));
    const cuenta = await abrir();
    expect(cuenta.ahora()).toMatchObject({ cliente: null, movimientos: [] });
  });
});
