// El servidor simulado crea, corrige, fía y pagina (spec 010, CA-2, CA-3, CA-5 a CA-9 y CA-12;
// contrato/valores.md, «Crear un cliente», «Corregirlo», «Vender fiado» y «Leer»). Todas las
// pruebas de la app dependen de que lo haga bien: aquí se le pide directo, sin el cliente ni nada
// de la app.
import type { Cliente, CuentaCliente, DatosVenta, ListaClientes } from '@mi-bodega/cliente';

import { prepararCelular, TOKEN, uuid } from '../acceso/tests/apoyo';
import { idDeVenta } from '../ventas/tests/archivos';
import { AHORA, datosDe, DIA_MS } from '../ventas/tests/hechas';
import {
  CINCO_LECHES,
  CO_01_COMPLETO,
  fiadoA,
  LECHE,
  PAPA_3,
  type Pedida,
  pesa,
  TARJETA,
  TIENDA_POR_KILO,
} from '../ventas/tests/ventas';
import { ANGEL, CARMEN, CLIENTES, idDeCliente, LUCIA, muchosClientes } from './tests/clientes';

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
  jest.setSystemTime(AHORA);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
  servidor.clientes = CLIENTES;
});
afterEach(() => {
  jest.useRealTimers();
  jest.restoreAllMocks();
});

type ErrorConCliente = { codigo: string; mensaje: string; cliente?: Cliente };
async function pedir<T>(ruta: string, cuerpo?: object): Promise<{ status: number; cuerpo: T }> {
  const respuesta = await fetch(`http://servidor.prueba/v1${ruta}`, {
    method: cuerpo ? 'PUT' : 'GET',
    headers: { authorization: `Bearer ${TOKEN}`, 'content-type': 'application/json' },
    body: cuerpo && JSON.stringify(cuerpo),
  });
  return { status: respuesta.status, cuerpo: (await respuesta.json()) as T };
}
const NUEVO = idDeCliente(50);
const crear = (datos: object, id = NUEVO) => pedir<Cliente & ErrorConCliente>(`/clientes/${id}`, datos);
const corregir = (id: string, datos: object) =>
  pedir<Cliente & ErrorConCliente>(`/dueno/clientes/${id}`, datos);
const cuenta = (id: string, consulta = '') =>
  pedir<CuentaCliente & ErrorConCliente>(`/clientes/${id}/cuenta${consulta}`);
type Vendida = { total: number; cliente?: Cliente } & Partial<ErrorConCliente>;
const vender = (n: number, datos: DatosVenta) => pedir<Vendida>(`/ventas/${idDeVenta(n)}`, datos);
const fiar = (n: number, a: Cliente, total: number, pedidas: Pedida[], hora = AHORA) =>
  vender(n, datosDe(total, pedidas, hora, fiadoA(a)));

describe('CA-7 · crear', () => {
  it.each<[string, object, Pick<Cliente, 'nombre' | 'celular'>]>([
    ['espacios de sobra', { nombre: '  Sra.  Carmen ' }, { nombre: 'Sra. Carmen', celular: null }],
    ['una marca invisible', { nombre: 'A\u202ena', celular: null }, { nombre: 'Ana', celular: null }],
    [
      'un celular con prefijo y separadores',
      { nombre: 'Ana', celular: '+51 987-654-321' },
      { nombre: 'Ana', celular: '987654321' },
    ],
    ['40 letras', { nombre: 'ñ'.repeat(40) }, { nombre: 'ñ'.repeat(40), celular: null }],
  ])('%s: 201 y queda limpio', async (_, datos, queda) => {
    await expect(crear(datos)).resolves.toEqual({
      status: 201,
      cuerpo: { id: NUEVO, ...queda, deuda: 0, ultima_vez: null, version: 1005, edicion: 1 },
    });
    expect(servidor.cliente(NUEVO)).toMatchObject(queda);
    expect(servidor.violaciones).toEqual([]);
  });

  it.each<[string, object, string]>([
    ['vacío', { nombre: '   ' }, 'nombre_de_cliente_invalido'],
    ['solo un emoji', { nombre: '🙂' }, 'nombre_de_cliente_invalido'],
    ['41 letras', { nombre: 'a'.repeat(41) }, 'nombre_de_cliente_invalido'],
    ['un control', { nombre: 'Ana\u0007' }, 'nombre_de_cliente_invalido'],
    ['celular vacío', { nombre: 'Ana', celular: '' }, 'celular_invalido'],
    ['celular 123', { nombre: 'Ana', celular: '123' }, 'celular_invalido'],
    ['celular con 8 delante', { nombre: 'Ana', celular: '887654321' }, 'celular_invalido'],
    ['los dos mal: primero el nombre', { nombre: '', celular: '1' }, 'nombre_de_cliente_invalido'],
  ])('%s: 422 y no se guarda', async (_, datos, codigo) => {
    await expect(crear(datos)).resolves.toMatchObject({ status: 422, cuerpo: { codigo } });
    expect(servidor.clientes).toEqual(CLIENTES);
  });

  it('repetido: 200 si es igual ya limpio, y 409 con el de ahora si no', async () => {
    await crear({ nombre: 'Ana', celular: '987654321' });
    const quedo = servidor.cliente(NUEVO);
    await expect(crear({ nombre: ' Ana ', celular: '987 654 321' })).resolves.toEqual({
      status: 200,
      cuerpo: quedo,
    });
    await expect(crear({ nombre: 'Ana' })).resolves.toEqual({
      status: 409,
      cuerpo: {
        codigo: 'cliente_ya_guardado',
        mensaje: 'Este cliente ya se había guardado con otros datos. Quedaron los primeros.',
        cliente: quedo,
      },
    });
    expect(servidor.clientes).toHaveLength(5);
  });

  it('acepta a otro con el mismo nombre y celular', async () => {
    await expect(
      crear({ nombre: CARMEN.nombre, celular: CARMEN.celular }),
    ).resolves.toMatchObject({ status: 201 });
  });
});

describe('CA-7 · corregir', () => {
  it('cambia los datos, sube `edicion` y `version`, y la deuda sigue', async () => {
    const datos = { nombre: 'Sra. Carmen del 302', edicion: 1 };
    const quedo = { ...CARMEN, nombre: 'Sra. Carmen del 302', celular: null, edicion: 2, version: 1005 };
    await expect(corregir(CARMEN.id, datos)).resolves.toEqual({ status: 200, cuerpo: quedo });
    // Repetido, aunque la `edicion` ya sea vieja: ya está así.
    await expect(corregir(CARMEN.id, datos)).resolves.toEqual({ status: 200, cuerpo: quedo });
    await expect(corregir(CARMEN.id, { nombre: 'Otra', edicion: 1 })).resolves.toEqual({
      status: 409,
      cuerpo: {
        codigo: 'cliente_cambiado',
        mensaje:
          'Este cliente cambió mientras lo escribías. Si guardas otra vez, queda lo que escribiste.',
        cliente: quedo,
      },
    });
    await expect(corregir(CARMEN.id, { nombre: 'Otra', edicion: 2 })).resolves.toMatchObject({
      status: 200,
      cuerpo: { nombre: 'Otra', edicion: 3 },
    });
  });

  it('422 antes que 404', async () => {
    await expect(corregir(NUEVO, { nombre: '', edicion: 1 })).resolves.toMatchObject({ status: 422 });
    await expect(corregir(NUEVO, { nombre: 'Ana', edicion: 1 })).resolves.toEqual({
      status: 404,
      cuerpo: { codigo: 'cliente_no_existe', mensaje: 'Ese cliente no está en tu bodega.' },
    });
  });
});

describe('fiar, fila por fila', () => {
  it('CA-2 · CO-06: 22.50 y luego 39.50, y el stock baja', async () => {
    servidor.clientes = [{ ...CARMEN, deuda: 0, ultima_vez: null }];
    const primera = await fiar(1, CARMEN, 2250, CINCO_LECHES);
    expect(primera).toMatchObject({ status: 201, cuerpo: { total: 2250, cliente: { deuda: 2250 } } });
    const segunda = await fiar(2, CARMEN, 1700, CO_01_COMPLETO);
    expect(segunda).toMatchObject({
      status: 201,
      cuerpo: { total: 1700, cliente: { deuda: 3950, ultima_vez: AHORA, edicion: 1 } },
    });
    expect(servidor.producto(LECHE.id).stock).toBe(18);
    expect(servidor.cuentas(CARMEN.id)).toMatchObject([
      { tipo: 'fiado', cambio: 2250, venta_id: idDeVenta(1), hora: AHORA },
      { tipo: 'fiado', cambio: 1700, venta_id: idDeVenta(2), hora: AHORA },
    ]);
    expect(servidor.violaciones).toEqual([]);
  });

  it('CA-5 · Lucía: 2.37, lo mismo dicho 2.30, y una leche de hace dos días: 9.24', async () => {
    servidor.clientes = [{ ...LUCIA, deuda: 0, ultima_vez: null }];
    const PAPA: Pedida[] = [['a', PAPA_3, pesa(677)]];
    await expect(fiar(1, LUCIA, 237, PAPA)).resolves.toMatchObject({
      cuerpo: { total: 237, cliente: { deuda: 237 } },
    });
    await expect(fiar(2, LUCIA, 230, PAPA)).resolves.toMatchObject({
      cuerpo: { total: 237, cliente: { deuda: 474 } },
    });
    expect(servidor.ventas()[1]!.marcas).toEqual(['total_distinto']);
    const antes = AHORA - 2 * DIA_MS;
    await expect(fiar(3, LUCIA, 450, [[LECHE, 1]], antes)).resolves.toMatchObject({
      cuerpo: { total: 450, cliente: { deuda: 924, ultima_vez: AHORA } },
    });
    const { cuerpo } = await cuenta(LUCIA.id);
    // La de hace dos días sale al final, aunque llegó última.
    expect(cuerpo.movimientos.map((m) => [m.hora, m.cambio])).toEqual([
      [AHORA, 237], [AHORA, 237], [antes, 450],
    ]);
  });

  it('CA-3 · repetida: 200 y no suma; a otra persona o con otro medio: 409', async () => {
    await fiar(1, CARMEN, 2250, CINCO_LECHES);
    const antes = servidor.clientes;
    await expect(fiar(1, CARMEN, 2250, CINCO_LECHES)).resolves.toMatchObject({
      status: 200,
      cuerpo: { cliente: { id: CARMEN.id, deuda: 3500 } },
    });
    const otras = [fiadoA(LUCIA), TARJETA].map((pago) => datosDe(2250, CINCO_LECHES, AHORA, pago));
    for (const datos of otras) {
      await expect(vender(1, datos)).resolves.toMatchObject({
        status: 409,
        cuerpo: { codigo: 'venta_ya_guardada' },
      });
    }
    expect(servidor.clientes).toEqual(antes);
    expect(servidor.cuentas()).toHaveLength(1);
  });

  it('CA-6 · a quien no existe, 404 y no se guarda nada; corregido después, entra', async () => {
    const ajeno = { ...CARMEN, id: NUEVO };
    await expect(fiar(1, ajeno, 2250, CINCO_LECHES)).resolves.toEqual({
      status: 404,
      cuerpo: { codigo: 'cliente_no_existe', mensaje: 'Ese cliente no está en tu bodega.' },
    });
    expect([servidor.ventas(), servidor.cuentas()]).toEqual([[], []]);
    expect(servidor.producto(LECHE.id).stock).toBe(24);
    servidor.otroCelularCorrige(CARMEN.id, { nombre: 'Doña Carmen' });
    await expect(fiar(1, CARMEN, 2250, CINCO_LECHES)).resolves.toMatchObject({
      status: 201,
      cuerpo: { cliente: { nombre: 'Doña Carmen', deuda: 3500 } },
    });
  });

  it.each<[string, object]>([
    ['sin cliente', { medio: 'fiado' }],
    ['con `paga_con`', { ...fiadoA(CARMEN), paga_con: 2250 }],
    ['un cliente en otro medio', { medio: 'tarjeta', cliente_id: CARMEN.id }],
  ])('CA-6 · %s: 400, y queda anotado como falta de la app', async (_, pago) => {
    const datos = { ...datosDe(2250, CINCO_LECHES), pago } as DatosVenta;
    await expect(vender(1, datos)).resolves.toMatchObject({
      status: 400,
      cuerpo: { codigo: 'pedido_invalido' },
    });
    expect(servidor.violaciones).toHaveLength(1);
  });

  it('CA-14 · en otro medio la respuesta no dice nada de un cliente', async () => {
    const { cuerpo } = await vender(1, datosDe(2250, CINCO_LECHES, AHORA, TARJETA));
    expect(Object.keys(cuerpo)).toEqual(['id', 'total', 'productos']);
  });

  it('CA-12 · un fiado no se anula; la que no existe sigue dando 404', async () => {
    await fiar(1, CARMEN, 2250, CINCO_LECHES);
    const antes = [servidor.clientes, servidor.productos];
    await expect(pedir(`/ventas/${idDeVenta(1)}/anulacion`, { hora: AHORA })).resolves.toEqual({
      status: 409,
      cuerpo: {
        codigo: 'fiado_no_se_anula',
        mensaje: 'Una venta fiada todavía no se puede anular. Anótalo en tu cuaderno.',
      },
    });
    expect([servidor.clientes, servidor.productos]).toEqual(antes);
    expect(servidor.anulaciones()).toEqual([]);
    await expect(pedir(`/ventas/${uuid(9)}/anulacion`, { hora: AHORA })).resolves.toMatchObject({
      status: 404,
    });
  });
});

describe('leer', () => {
  const bajar = async (desde: number) =>
    (await pedir<ListaClientes>(`/clientes?desde=${desde}`)).cuerpo;

  it('CA-8 · de 200 en 200, por `version`, y los que empatan van juntos', async () => {
    servidor.clientes = muchosClientes(450).reverse();
    const vistos: Cliente[] = [];
    const paginas: number[] = [];
    for (let sigue = true; sigue; ) {
      const { clientes, hay_mas } = await bajar(vistos.at(-1)?.version ?? 0);
      vistos.push(...clientes);
      paginas.push(clientes.length);
      sigue = hay_mas;
    }
    expect(paginas).toEqual([200, 200, 50]);
    expect(vistos).toEqual(muchosClientes(450));
    servidor.clientesPorPagina = 2;
    servidor.clientes = muchosClientes(4).map((c, i) => ({ ...c, version: i === 0 ? 1 : 2 }));
    await expect(bajar(0)).resolves.toMatchObject({ clientes: { length: 4 } });
  });

  it('CA-8 · fiar y corregir lo cambian; `desde` la última, nada', async () => {
    const { clientes } = await bajar(0);
    expect(clientes).toEqual(CLIENTES);
    await expect(bajar(1004)).resolves.toEqual({ clientes: [], hay_mas: false });
    servidor.otroCelularFia(ANGEL.id, 500);
    await expect(bajar(1004)).resolves.toMatchObject({
      clientes: [{ id: ANGEL.id, deuda: 500, edicion: 1 }],
      hay_mas: false,
    });
  });

  it('CA-9 · la cuenta va de lo más nuevo a lo más antiguo, 50 por página', async () => {
    for (let i = 0; i < 120; i += 1) {
      servidor.otroCelularFia(LUCIA.id, 100, AHORA - Math.max(0, i - 9) * 1000);
    }
    const uno = (await cuenta(LUCIA.id)).cuerpo;
    expect([uno.movimientos.length, uno.hay_mas]).toEqual([50, true]);
    // Entra una venta atrasada en medio: lo que ya se pidió no se repite.
    const enMedio = servidor.otroCelularFia(LUCIA.id, 100, AHORA - 60_500);
    const dos = (await cuenta(LUCIA.id, `?despues_de=${uno.movimientos.at(-1)!.id}`)).cuerpo;
    const tres = (await cuenta(LUCIA.id, `?despues_de=${dos.movimientos.at(-1)!.id}`)).cuerpo;
    expect([dos.movimientos.length, dos.hay_mas]).toEqual([50, true]);
    expect([tres.movimientos.length, tres.hay_mas]).toEqual([21, false]);
    const todos = [uno, dos, tres].flatMap((p) => p.movimientos);
    expect(new Set(todos.map((m) => m.id)).size).toBe(121);
    expect(todos.map((m) => m.venta_id)).toContain(enMedio);
    const puestos = todos.map((m) => `${m.hora} ${m.id}`);
    expect(puestos).toEqual([...puestos].sort().reverse());
  });

  it('CA-6 · un cliente que no existe, o `despues_de` de otra cuenta: 404, iguales', async () => {
    servidor.otroCelularFia(LUCIA.id, 100);
    const [suyo] = servidor.cuentas(LUCIA.id);
    const NO = {
      status: 404,
      cuerpo: { codigo: 'cliente_no_existe', mensaje: 'Ese cliente no está en tu bodega.' },
    };
    await expect(cuenta(NUEVO)).resolves.toEqual(NO);
    await expect(cuenta(CARMEN.id, `?despues_de=${suyo!.id}`)).resolves.toEqual(NO);
  });
});
