// Abrir y anular una venta, sin pantallas (spec 009, CA-17, CA-19 a CA-21 y CA-25; plan.md,
// «Contratos»; contrato/valores.md, «Al anular», «Mensajes» y «En el celular»).
import {
  almacen,
  avanzar,
  error,
  expuestoEnAlgunLado,
  MENSAJE,
  prepararCelular,
  type Respuesta,
  TOKEN,
} from '../acceso/tests/apoyo';
import { AJENA, correr, SESION } from '../productos/tests/catalogo';
import { falla } from '../tests/expo-sqlite';
import { idDeVenta } from './tests/archivos';
import { AHORA, MINUTO, unDetalle, yaVendida } from './tests/hechas';
import {
  encenderEntera,
  encenderSola,
  type Proceso,
  reencenderEntera,
  salirEntera,
} from './tests/proceso';
import {
  CO_01_COMPLETO,
  comoSeGuardan,
  confirmada,
  efectivo,
  GASEOSA,
  irA,
  LECHE,
  llevar,
  PAN,
  PAPA_3,
  type Pedida,
  terminar,
  TIENDA_POR_KILO,
  YAPE,
} from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const NO_EXISTE = 'Esa venta no está en tus cuentas.';
const YA_ANULADA =
  'Esta venta ya estaba anulada. Antes de devolver el dinero, pregunta si ya se devolvió.';
const SESION_CERRADA = error(401, 'sesion_cerrada', MENSAJE.sesionCerrada);
const LINEAS_CO_01 = [
  { modo: 'unidad', nombre: 'Leche Gloria 400 g', cantidad: 1, precio: 450, importe: 450, al_anular: 'vuelve' },
  { modo: 'unidad', nombre: 'Gaseosa 500 ml', cantidad: 3, precio: 300, importe: 900, al_anular: 'vuelve' },
  { modo: 'monto', nombre: 'Papa amarilla', gramos: 571, precio: 350, importe: 200, al_anular: 'vuelve' },
  { modo: 'unidad', nombre: 'Pan francés', cantidad: 5, precio: 30, importe: 150, al_anular: 'vuelve' },
];

let servidor: ReturnType<typeof prepararCelular>;
let app: Proceso;
beforeEach(async () => {
  jest.useFakeTimers();
  irA(AHORA);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
  app = await encenderEntera();
});
afterEach(async () => {
  falla.sinEspacio = false;
  servidor.cortado = false;
  await correr();
  app.matar();
  expect(servidor.violaciones).toEqual([]);
  expect(expuestoEnAlgunLado(TOKEN)).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const abrir = (id: string) => terminar(app.hechas.abrirVenta(id));
const anular = (id: string) => terminar(app.hechas.anular(id));
const stock = (...productos: { id: string }[]) =>
  productos.map(({ id }) => servidor.producto(id).stock);
const enCatalogo = ({ id }: { id: string }) =>
  app.catalogo.verCatalogo().productos.find((p) => p.id === id)?.stock;
const ultima = () => app.ventas.verVentas().ultima;
const operaciones = () => servidor.pedidos.map((p) => p.operacion);

/** Una venta de este celular que ya llegó al servidor. */
async function vendida(pedidas: Pedida[] = CO_01_COMPLETO, pago = efectivo(2000)) {
  await llevar(app.ventas, ...pedidas);
  return confirmada(app.ventas, pago);
}
/** La misma, confirmada sin internet: queda en la cola. */
async function enCola(pedidas?: Pedida[]) {
  servidor.cortado = true;
  const id = await vendida(pedidas);
  expect(app.ventas.verVentas().porEnviar).toMatchObject([{ id }]);
  return id;
}

describe('CA-25 · abrir una venta', () => {
  it('trae sus líneas y su dinero, y nunca la anula', async () => {
    const id = await vendida();
    await expect(abrir(id)).resolves.toEqual({
      estado: 'guardada',
      venta: {
        id,
        hora: servidor.ventas()[0]!.hora,
        lineas: LINEAS_CO_01,
        pago: { medio: 'efectivo', paga_con: 2000 },
        monto_exacto: 1700,
        redondeo: 0,
        total: 1700,
        anulada: null,
      },
    });
    expect(servidor.de('anular_venta')).toEqual([]);
    expect(servidor.anulaciones()).toEqual([]);
  });

  it('la de otro celular también', async () => {
    const id = yaVendida(servidor, 1, 450, [[LECHE, 1]]);
    await expect(abrir(id)).resolves.toMatchObject({ estado: 'guardada', venta: { id, total: 450 } });
  });

  it('una ajena, o una que no existe, no está en tus cuentas', async () => {
    await expect(abrir(idDeVenta(99))).resolves.toEqual({ estado: 'no_existe', mensaje: NO_EXISTE });
  });

  it.each(['', 'anular', '123', `${idDeVenta(1)}/anulacion`, '../productos'])(
    'un enlace con «%s» en lugar del identificador, tampoco',
    async (id) => {
      yaVendida(servidor, 1, 450, [[LECHE, 1]]);
      await expect(abrir(id)).resolves.toEqual({ estado: 'no_existe', mensaje: NO_EXISTE });
      expect(servidor.anulaciones()).toEqual([]);
    },
  );

  it.each<[string, Respuesta]>([
    ['sin internet', 'sin_conexion'],
    ['con el servidor ocupado', error(503, 'no_disponible', MENSAJE.noDisponible)],
    ['con una respuesta que no se entiende', { status: 200, texto: '<html></html>' }],
    ['con la respuesta de otra venta', { status: 200, cuerpo: unDetalle({ id: idDeVenta(2) }) }],
  ])('%s, «sin_conexion»; después se puede', async (_, respuesta) => {
    const id = yaVendida(servidor, 1, 450, [[LECHE, 1]]);
    servidor.responder('ver_venta', respuesta);
    await expect(abrir(id)).resolves.toEqual({ estado: 'sin_conexion' });
    await expect(abrir(id)).resolves.toMatchObject({ estado: 'guardada' });
  });
});

describe('CA-17 · la venta que sigue en la cola', () => {
  it('CA-18 · sin internet muestra sus líneas y su total, desde el celular', async () => {
    const id = await enCola();
    await expect(abrir(id)).resolves.toMatchObject({
      estado: 'por_enviar',
      venta: { id, total: 1700, lineas: comoSeGuardan(...CO_01_COMPLETO), pago: efectivo(2000) },
    });
  });

  it('con internet, primero se envía y después se abre', async () => {
    const id = await enCola();
    servidor.cortado = false;
    servidor.pedidos.length = 0;
    await expect(abrir(id)).resolves.toMatchObject({ estado: 'guardada', venta: { id, total: 1700 } });
    // Las bajadas, también la de clientes (010), van por su cuenta.
    expect(operaciones().filter((o) => !o.startsWith('listar_'))).toEqual(['vender', 'ver_venta']);
    expect(app.ventas.verVentas().porEnviar).toEqual([]);
  });

  it('espera el envío que ya está en camino', async () => {
    const soltar = servidor.retener('vender');
    const id = await vendida();
    const abriendo = app.hechas.abrirVenta(id);
    await avanzar(2_500);
    soltar('normal');
    await expect(terminar(abriendo)).resolves.toMatchObject({ estado: 'guardada', venta: { id } });
    expect(servidor.de('vender')).toHaveLength(1);
  });

  it('espera 3 segundos y no más; no pide anular nada', async () => {
    const soltar = servidor.retener('vender');
    const id = await vendida();
    let abierta: unknown = 'esperando';
    void app.hechas.abrirVenta(id).then((a) => {
      abierta = a;
    });
    await avanzar(2_900);
    expect(abierta).toBe('esperando');
    await avanzar(200);
    expect(abierta).toMatchObject({ estado: 'por_enviar', venta: { id, total: 1700 } });
    expect(servidor.de('anular_venta')).toEqual([]);
    // Llega tarde, y ya se puede abrir.
    soltar('normal');
    await correr();
    await expect(abrir(id)).resolves.toMatchObject({ estado: 'guardada' });
  });

  it('si el servidor no pudo recibirla, sigue por enviar', async () => {
    const id = await enCola();
    servidor.cortado = false;
    servidor.trabadas.add(id);
    await expect(abrir(id)).resolves.toMatchObject({ estado: 'por_enviar', venta: { id } });
  });

  it('CA-19 · si ya había entrado sin que el celular lo supiera, se anula una vez', async () => {
    servidor.responder('vender', 'se_pierde');
    const id = await vendida();
    expect(servidor.ventas()).toHaveLength(1);
    expect(app.ventas.verVentas().porEnviar).toMatchObject([{ id }]);
    await expect(abrir(id)).resolves.toMatchObject({ estado: 'guardada', venta: { anulada: null } });
    await expect(anular(id)).resolves.toMatchObject({ estado: 'anulada' });
    expect(servidor.ventas()).toHaveLength(1);
    expect(servidor.anulaciones()).toHaveLength(1);
    expect(stock(LECHE, GASEOSA, PAPA_3, PAN)).toEqual([24, 24, 3000, 46]);
  });

  it('`anular` nunca pide anular una que no ha llegado', async () => {
    const id = await enCola();
    await expect(anular(id)).resolves.not.toMatchObject({ estado: 'anulada' });
    expect(servidor.de('anular_venta')).toEqual([]);
  });

  it('una no aceptada lo dice y no pregunta nada al servidor', async () => {
    servidor.responder('vender', error(422, 'venta_invalida', MENSAJE.ventaInvalida));
    const id = await vendida();
    servidor.pedidos.length = 0;
    await expect(abrir(id)).resolves.toMatchObject({
      estado: 'no_aceptada',
      venta: { id, total: 1700, mensaje: MENSAJE.ventaInvalida },
    });
    expect(operaciones()).toEqual([]);
  });

  it('y la que no se acepta justo al abrirla, también', async () => {
    const id = await enCola();
    servidor.cortado = false;
    servidor.responder('vender', error(422, 'venta_invalida', MENSAJE.ventaInvalida));
    await expect(abrir(id)).resolves.toMatchObject({ estado: 'no_aceptada', venta: { id } });
  });

  it('CA-25 · con un enlace, recién abierta la app, espera a leer la cola', async () => {
    const id = await enCola();
    app.matar();
    app = encenderSola();
    almacen.set('sesion', JSON.stringify(SESION));
    void app.catalogo.abrirCatalogo(SESION, app.ventas.abrirVentas(SESION));
    await expect(abrir(id)).resolves.toMatchObject({ estado: 'por_enviar', venta: { id } });
  });
});

describe('CA-20 · anular', () => {
  it('CO-01 · la deja anulada, sube el stock del celular y lo dice «Última venta»', async () => {
    const id = await vendida();
    expect([LECHE, GASEOSA, PAPA_3, PAN].map(enCatalogo)).toEqual([23, 21, 2429, 41]);
    const hora = Date.now();
    // Sin más bajadas: lo nuevo solo puede venir de la respuesta.
    servidor.responder('listar_productos', 'sin_conexion', 'sin_conexion');
    await expect(anular(id)).resolves.toEqual({
      estado: 'anulada',
      venta: {
        id,
        hora: servidor.ventas()[0]!.hora,
        lineas: LINEAS_CO_01,
        pago: { medio: 'efectivo', paga_con: 2000 },
        monto_exacto: 1700,
        redondeo: 0,
        total: 1700,
        anulada: hora,
      },
    });
    expect(servidor.de('anular_venta')).toMatchObject([
      { ruta: `/v1/ventas/${id}/anulacion`, texto: `{"hora":${hora}}` },
    ]);
    expect([LECHE, GASEOSA, PAPA_3, PAN].map(enCatalogo)).toEqual([24, 24, 3000, 46]);
    expect(ultima()).toMatchObject({ id, total: 1700, vuelto: 300, anulada: true });
  });

  it('todo eso queda guardado aunque la app muera', async () => {
    const id = await vendida();
    await anular(id);
    servidor.cortado = true;
    app = await reencenderEntera(app);
    expect([LECHE, GASEOSA, PAPA_3, PAN].map(enCatalogo)).toEqual([24, 24, 3000, 46]);
    expect(ultima()).toMatchObject({ id, anulada: true });
  });

  it('con el celular lleno queda anulada igual', async () => {
    const id = await vendida();
    falla.sinEspacio = true;
    await expect(anular(id)).resolves.toMatchObject({ estado: 'anulada' });
    expect(enCatalogo(LECHE)).toBe(24);
    expect(ultima()).toMatchObject({ id, anulada: true });
  });

  it('una anterior a la última no toca «Última venta»', async () => {
    const id = await vendida();
    const otra = await vendida([[LECHE, 1]], YAPE);
    await expect(anular(id)).resolves.toMatchObject({ estado: 'anulada' });
    expect(ultima()).toEqual({ id: otra, total: 450, vuelto: 0, hora: expect.any(Number) as number });
  });
});

describe('CA-20 · abrir una ya anulada', () => {
  it('pone al día «Última venta», aunque la haya anulado otro celular', async () => {
    const id = await vendida();
    servidor.otroCelularAnula(id);
    expect(ultima()?.anulada).toBeUndefined();
    await expect(abrir(id)).resolves.toMatchObject({ estado: 'guardada', venta: { id } });
    expect(ultima()).toMatchObject({ id, total: 1700, anulada: true });
    app = await reencenderEntera(app);
    expect(ultima()).toMatchObject({ id, anulada: true });
  });

  it('una anterior a la última no la toca', async () => {
    const id = await vendida();
    const otra = await vendida([[LECHE, 1]], YAPE);
    servidor.otroCelularAnula(id);
    await expect(abrir(id)).resolves.toMatchObject({ estado: 'guardada' });
    expect(ultima()).toMatchObject({ id: otra });
    expect(ultima()?.anulada).toBeUndefined();
  });
});

describe('CA-19 · mala señal', () => {
  const unaVez = (id: string) => {
    expect(servidor.anulaciones()).toMatchObject([{ venta: id }]);
    expect(stock(LECHE, GASEOSA, PAPA_3, PAN)).toEqual([24, 24, 3000, 46]);
    expect(servidor.movimientos(LECHE.id)).toHaveLength(2);
  };

  it('si la respuesta se pierde, otro toque la deja anulada una sola vez', async () => {
    const id = await vendida();
    servidor.responder('anular_venta', 'se_pierde');
    await expect(anular(id)).resolves.toEqual({ estado: 'sin_conexion' });
    unaVez(id);
    // Todavía no se sabe: «Última venta» no puede decir que está anulada.
    expect(ultima()?.anulada).toBeUndefined();
    await avanzar(MINUTO);
    await expect(anular(id)).resolves.toMatchObject({ estado: 'anulada', venta: { id } });
    unaVez(id);
    expect(ultima()).toMatchObject({ id, anulada: true });
  });

  it('si el pedido no salió, el otro toque la anula', async () => {
    const id = await vendida();
    servidor.responder('anular_venta', 'sin_conexion');
    await expect(anular(id)).resolves.toEqual({ estado: 'sin_conexion' });
    expect(servidor.anulaciones()).toEqual([]);
    await expect(anular(id)).resolves.toMatchObject({ estado: 'anulada' });
    unaVez(id);
  });

  it('sin respuesta, a los 10 segundos deja probar otra vez', async () => {
    const id = await vendida();
    servidor.responder('anular_venta', 'colgado');
    const anulando = app.hechas.anular(id);
    await avanzar(10_000);
    await expect(terminar(anulando)).resolves.toEqual({ estado: 'sin_conexion' });
    await expect(anular(id)).resolves.toMatchObject({ estado: 'anulada' });
  });

  it('si la app muere en medio, al abrir esa venta dice si quedó anulada', async () => {
    const id = await vendida();
    servidor.responder('anular_venta', 'se_pierde');
    void app.hechas.anular(id);
    await correr();
    const { en } = servidor.anulaciones()[0]!;
    app = await reencenderEntera(app, AHORA + 5 * MINUTO);
    await expect(abrir(id)).resolves.toMatchObject({
      estado: 'guardada',
      venta: { anulada: en, total: 1700, pago: efectivo(2000) },
    });
    expect(enCatalogo(LECHE)).toBe(24);
    unaVez(id);
  });

  it('dos toques hacen un solo pedido', async () => {
    const id = await vendida();
    const soltar = servidor.retener('anular_venta');
    const toques = Promise.all([app.hechas.anular(id), app.hechas.anular(id)]);
    await correr();
    expect(servidor.de('anular_venta')).toHaveLength(1);
    soltar('normal');
    await expect(terminar(toques)).resolves.toMatchObject([
      { estado: 'anulada', venta: { id } },
      { estado: 'anulada', venta: { id } },
    ]);
    expect(servidor.de('anular_venta')).toHaveLength(1);
    unaVez(id);
  });

  it('dos ventas distintas a la vez: cada una con su respuesta', async () => {
    const una = await vendida();
    const otra = await vendida([[LECHE, 2]], YAPE);
    const toques = Promise.all([app.hechas.anular(una), app.hechas.anular(otra)]);
    await expect(terminar(toques)).resolves.toMatchObject([
      { estado: 'anulada', venta: { id: una, total: 1700 } },
      { estado: 'anulada', venta: { id: otra, total: 900 } },
    ]);
    expect(stock(LECHE)).toEqual([24]);
  });

  it.each<[string, Respuesta]>([
    ['una página web', { status: 200, texto: '<html></html>' }],
    [
      'la anulación de otra venta',
      { status: 200, cuerpo: { venta: unDetalle({ id: idDeVenta(9), anulada: AHORA }), productos: [] } },
    ],
  ])('%s no la da por anulada', async (_, respuesta) => {
    const id = await vendida();
    servidor.responder('anular_venta', respuesta);
    await expect(anular(id)).resolves.toEqual({ estado: 'sin_conexion' });
    expect(enCatalogo(LECHE)).toBe(23);
    expect(ultima()?.anulada).toBeUndefined();
  });
});

describe('CA-21 · lo que contesta el servidor', () => {
  it('ya la anuló otro celular: lo dice con su mensaje, y al abrirla se ve anulada', async () => {
    const id = await vendida();
    servidor.otroCelularAnula(id);
    await expect(anular(id)).resolves.toEqual({ estado: 'ya_anulada', mensaje: YA_ANULADA });
    await expect(abrir(id)).resolves.toMatchObject({
      estado: 'guardada',
      venta: { anulada: expect.any(Number) as number },
    });
    expect(stock(LECHE)).toEqual([24]);
  });

  it.each([
    [404, 'venta_no_existe', NO_EXISTE],
    [503, 'no_disponible', MENSAJE.noDisponible],
    [400, 'pedido_invalido', 'La app envió algo que el servidor no entiende. Actualiza la app.'],
  ])('%i %s: «fallo» con ese mensaje, y no cambia nada', async (status, codigo, mensaje) => {
    const id = await vendida();
    servidor.responder('anular_venta', error(status, codigo, mensaje));
    await expect(anular(id)).resolves.toEqual({ estado: 'fallo', mensaje });
    expect(enCatalogo(LECHE)).toBe(23);
    expect(ultima()?.anulada).toBeUndefined();
  });
});

describe('sin sesión, o con otra', () => {
  const HACER = [
    ['abrir', 'ver_venta', (id: string) => app.hechas.abrirVenta(id)],
    ['anular', 'anular_venta', (id: string) => app.hechas.anular(id)],
  ] as const;

  it.each(HACER)('%s con la sesión cerrada por el servidor: «cerrada»', async (_, operacion, hacer) => {
    const id = await vendida();
    servidor.responder(operacion, SESION_CERRADA);
    await expect(terminar<unknown>(hacer(id))).resolves.toEqual({ estado: 'cerrada' });
    // Así la pantalla a la vista va al ingreso.
    expect(app.catalogo.verCatalogo().fallo).toMatchObject({ codigo: 'sesion_cerrada' });
  });

  it.each(HACER)('%s tras «Salir» no pide nada', async (_, operacion, hacer) => {
    const id = await vendida();
    await salirEntera(app);
    await expect(terminar<unknown>(hacer(id))).resolves.toEqual({ estado: 'cerrada' });
    expect(servidor.de(operacion)).toEqual([]);
  });

  it.each(HACER)('%s y entrar con otra cuenta: lo que llega tarde se descarta', async (_, operacion, hacer) => {
    const id = await vendida();
    const soltar = servidor.retener(operacion);
    let quedo: unknown = 'esperando';
    void hacer(id).then((resultado) => {
      quedo = resultado;
    });
    await correr();
    await salirEntera(app);
    servidor.productos = [];
    almacen.set('sesion', JSON.stringify(AJENA));
    void app.catalogo.abrirCatalogo(AJENA, app.ventas.abrirVentas(AJENA));
    await correr();
    const venta = unDetalle({ id });
    soltar({
      status: 200,
      cuerpo:
        operacion === 'ver_venta'
          ? venta
          : { venta: { ...venta, anulada: AHORA }, productos: [{ ...LECHE, version: 999 }] },
    });
    await correr();
    expect(quedo).toEqual({ estado: 'cerrada' });
    expect(app.catalogo.verCatalogo().productos).toEqual([]);
    expect(ultima()).toBeNull();
  });
});
