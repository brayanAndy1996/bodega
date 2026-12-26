// Ataques a lo que entrega un celular sin sesión (spec 014, A1; catálogo, «Cola sin internet» y «Acceso
// y sesiones»). Que una venta se pierda, salga con el token de otra bodega, entre dos veces o quede
// trabada sin que nadie lo sepa; y que sin sesión se vea algo de la bodega.
import { writeFileSync } from 'node:fs';

import { CARMEN, CLIENTES, rastrosDe } from '../clientes/tests/clientes';
import { verCatalogo } from '../productos/catalogo';
import { AJENA, cerrarApp } from '../productos/tests/catalogo';
import { falla } from '../tests/expo-sqlite';
import {
  escribirVentasDeLa006,
  filasDeCola,
  idDeVenta,
  ventaGuardada,
} from '../ventas/tests/archivos';
import {
  celularCerrado,
  enIngreso,
  IDS,
  NUMERO,
  PASE,
  PASE_ANTERIOR,
  SEIS,
  TEXTO_014 as T,
} from '../ventas/tests/marcadas';
import { arrancar, cerrar, leido, pulsar, seLee } from '../ventas/tests/pantallas';
import { fiadoA, GASEOSA, irA, LECHE, rutaDeVentas, TIENDA } from '../ventas/tests/ventas';
import {
  almacen,
  avanzar,
  BODEGA,
  cambiarEstado,
  expuestoEnAlgunLado,
  fallas,
  guardarSesion,
  llenarIngreso,
  llenarRegistro,
  OTRO_TOKEN,
  pasesGuardados,
  prepararCelular,
  type Puesta,
  tocable,
  tocar,
  TOKEN,
  token,
} from './tests/apoyo';
import { EL_23, SOLO_DEL_SERVIDOR } from './tests/celulares';
import { PIN } from './tests/pantallas-celulares';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(EL_23);
  servidor = prepararCelular();
  servidor.productos = TIENDA;
  servidor.clientes = CLIENTES;
});
afterEach(async () => {
  falla.error = null;
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  for (const suyo of [TOKEN, OTRO_TOKEN]) expect(expuestoEnAlgunLado(suyo)).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const NINGUNA_FALTA = 'No falta enviar ninguna venta.';
const NO_SE_LEEN = 'Tu celular no pudo leer algunas ventas que faltaba enviar.';
const enLaCola = () => filasDeCola().map((f) => f.id);
const entraron = () => servidor.ventas().map((v) => v.id).sort();
const stock = () => servidor.producto(GASEOSA.id).stock;
/** Si la persona puede saber, por lo que lee, que en este celular quedan esas seis. */
const loDice = () => /6 ventas/.test(leido());

/** El próximo ingreso es en la otra bodega. */
const entraEnLaOtra = () =>
  servidor.responder('ingresar', {
    status: 201,
    cuerpo: { token: OTRO_TOKEN, bodega: AJENA.bodega },
  });
async function entrarCon(numero: string) {
  await llenarIngreso(numero, PIN);
  await pulsar('Ingresar');
  await tocable('Ajustes');
  await avanzar(1000);
}
/** «Ingreso» con las seis sin poder salir, por falta de señal, y la señal de vuelta. */
async function conLasSeisTrabadas(pases: unknown[] = [PASE]) {
  celularCerrado(servidor, SEIS, pases);
  IDS.forEach((id) => servidor.trabadas.add(id));
  await enIngreso();
  await seLee(T.esperando(6));
}

// ---------------------------------------------------------------- lo que nadie llega a saber

it('la app muere en «Ingreso» sin señal; al abrirla otra vez con señal, las ventas salen o lo dice', async () => {
  celularCerrado(servidor);
  servidor.cortado = true;
  await enIngreso();
  await seLee(T.esperando(6));
  await cerrar();
  servidor.cortado = false;
  // Se abre desde su icono, no por un enlace a «Ingreso».
  await arrancar(EL_23);
  await avanzar(10 * 60_000);
  expect({ salieronOLoDice: entraron().length === 6 || loDice() }).toEqual({
    salieronOLoDice: true,
  });
});

describe('ventas de una bodega que se quedó sin pase: siguen en el celular y se dice', () => {
  /** Cierran la sesión de la otra bodega: «Ingreso» queda a la vista, con señal y el servidor bien. */
  async function cierranLaOtra() {
    servidor.trabadas.clear();
    servidor.cerrarEste(SOLO_DEL_SERVIDOR, OTRO_TOKEN);
    await avanzar(61_000);
    await seLee(SOLO_DEL_SERVIDOR);
  }
  const seSabe = () => {
    expect(entraron().length + enLaCola().length).toBe(6);
    expect({ salieronOLoDice: entraron().length === 6 || loDice() }).toEqual({
      salieronOLoDice: true,
    });
  };

  it('el sexto número que entra en ese celular saca su pase', async () => {
    const otros = [1, 2, 3, 4].map((n) => [`91122233${n}`, token(n), idDeVenta(700 + n)]);
    await conLasSeisTrabadas([...otros, PASE]);
    entraEnLaOtra();
    await entrarCon('955666777');
    await cierranLaOtra();
    seSabe();
  });

  it('sin pasar por «Ingreso», su número crea otra bodega y reemplaza su pase', async () => {
    celularCerrado(servidor);
    await arrancar(EL_23);
    await tocar('Empezar');
    servidor.responder('registrar_bodega', {
      status: 201,
      cuerpo: { token: OTRO_TOKEN, bodega: AJENA.bodega },
    });
    await llenarRegistro({ nombre: AJENA.bodega.nombre, celular: NUMERO, pin: PIN });
    await pulsar('Crear mi bodega');
    await tocable('Ajustes');
    await cierranLaOtra();
    seSabe();
  });

  it('el celular no pudo guardar la bodega en su pase al cerrarse la sesión', async () => {
    guardarSesion();
    almacen.set('pases', JSON.stringify([PASE_ANTERIOR]));
    escribirVentasDeLa006({ cola: SEIS });
    servidor.cortado = true;
    await arrancar(EL_23, '/inicio');
    fallas.guardar.add('pases');
    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    servidor.cortado = false;
    await avanzar(60_000);
    await seLee(SOLO_DEL_SERVIDOR);
    seSabe();
  });

  it('«Ventas por enviar» no dice que no falta ninguna', async () => {
    celularCerrado(servidor, SEIS, [PASE_ANTERIOR]);
    await enIngreso(EL_23, '/por-enviar');
    await seLee('Ventas por enviar');
    expect(enLaCola()).toEqual(IDS);
    expect(leido()).not.toContain(NINGUNA_FALTA);
  });
});

it('con la sesión de otra bodega abierta, «Ventas por enviar» no dice que no falta ninguna', async () => {
  await conLasSeisTrabadas();
  entraEnLaOtra();
  await entrarCon('955666777');
  servidor.trabadas.clear();
  await cerrar();
  await arrancar(EL_23, '/por-enviar');
  await avanzar(61_000);
  await seLee('Ventas por enviar');
  // O salieron con su pase, o se dice que siguen aquí.
  const calla = enLaCola().length > 0 && leido().includes(NINGUNA_FALTA);
  expect({ calla }).toEqual({ calla: false });
});

it('si el celular no puede leer su sesión, «Ventas por enviar» no dice que no falta ninguna', async () => {
  guardarSesion();
  almacen.set('pases', JSON.stringify([PASE]));
  escribirVentasDeLa006({ cola: SEIS });
  servidor.cortado = true;
  fallas.leer.add('sesion');
  await enIngreso(EL_23, '/por-enviar');
  expect(enLaCola()).toEqual(IDS);
  expect(leido()).not.toContain(NINGUNA_FALTA);
});

describe('«Ingreso» no calla lo que el celular no puede leer', () => {
  it('una venta rota entre las seis: entran las seis y se dice que quedó una', async () => {
    const rota = { ...SEIS[0]!, id: idDeVenta(70), lineas: [{ raro: true }] };
    celularCerrado(servidor, [rota, ...SEIS]);
    await enIngreso();
    await seLee(T.listo(6));
    expect(enLaCola()).toEqual([rota.id]);
    expect(leido()).toContain(NO_SE_LEEN);
  });

  it('`ventas.db` dañado', async () => {
    celularCerrado(servidor);
    writeFileSync(rutaDeVentas(), 'esto no es una base de datos '.repeat(200));
    await enIngreso();
    await avanzar(31_000);
    expect(leido()).toContain(NO_SE_LEEN);
  });
});

// ---------------------------------------------------------------- lo que aguantó

it('«Salir» sin señal deja la sesión abierta en el servidor: lo que contesta no se guarda ni se ve', async () => {
  const fiada = ventaGuardada(1, 900, [[LECHE, 2]], {
    hora: EL_23 - 60_000,
    pago: fiadoA(CARMEN),
  });
  // Este token no está cerrado: vender devuelve los productos y a la clienta con su deuda.
  almacen.set('pases', JSON.stringify([PASE]));
  escribirVentasDeLa006({ cola: [fiada, ...SEIS.slice(1)] });
  await enIngreso();
  await seLee(T.listo(6));
  expect(verCatalogo()).toMatchObject({ productos: [], clientes: [] });
  expect(rastrosDe(CARMEN.nombre, GASEOSA.codigo)).toEqual([]);
  expect(almacen.has('sesion')).toBe(false);
});

it('el 401 de una bodega no frena a la otra, y dice cuántas esperan que alguien entre', async () => {
  celularCerrado(servidor, SEIS, [PASE, ['911222333', AJENA.token, AJENA.bodega.id]]);
  const DE_OTRA = ventaGuardada(50, 300, [[GASEOSA, 1]], { hora: EL_23 - 90_000_000 });
  escribirVentasDeLa006({ cola: [DE_OTRA] }, AJENA.bodega.id);
  servidor.cerrarEste(SOLO_DEL_SERVIDOR, AJENA.token);
  servidor.olvidarToken(TOKEN);
  await enIngreso();
  await avanzar(61_000);
  await seLee(T.alEntrar(6));
  expect(servidor.entregadas()).toEqual([
    [IDS[0], TOKEN],
    [DE_OTRA.id, AJENA.token],
  ]);
});

it.each<[string, Puesta]>([
  ['un 401 del wifi del local', { status: 401, texto: '<html>Paga tu wifi</html>' }],
  ['un 401 con otro JSON', { status: 401, cuerpo: { error: 'portal' } }],
  ['un 200 vacío', { status: 200, cuerpo: {} }],
  ['un 200 de otra venta', { status: 200, cuerpo: { id: idDeVenta(99), total: 300, productos: [] } }],
  ['un 200 cortado a la mitad', { status: 200, texto: `{"id":"${IDS[0]}","tot` }],
  ['un 4xx sin código', { status: 400, cuerpo: { mensaje: 'x' } }],
])('%s no la da por enviada, por rechazada ni por «al volver a entrar»', async (_, respuesta) => {
  celularCerrado(servidor);
  servidor.responder('vender', respuesta);
  await enIngreso();
  expect(filasDeCola()).toMatchObject([{ id: IDS[0], rechazo: null }]);
  await seLee(T.esperandoUna);
  await avanzar(31_000);
  await seLee(T.listo(6));
  expect(entraron()).toEqual(IDS);
  expect(stock()).toBe(18);
});

it('entra otra bodega con un pedido en camino: las demás esperan y salen después con su propio token', async () => {
  celularCerrado(servidor);
  const soltar = servidor.retener('vender');
  await enIngreso();
  entraEnLaOtra();
  await entrarCon('955666777');
  soltar('normal');
  await avanzar(61_000);
  expect(servidor.entregadas()).toEqual([[IDS[0], TOKEN]]);
  servidor.cerrarEste(SOLO_DEL_SERVIDOR, OTRO_TOKEN);
  await avanzar(61_000);
  await seLee(SOLO_DEL_SERVIDOR, T.listo(6));
  expect(servidor.entregadas().every(([, suyo]) => suyo === TOKEN)).toBe(true);
  expect(entraron()).toEqual(IDS);
  expect(stock()).toBe(18);
});

it('el disco falla justo al cerrarse la sesión: salen todas cuando vuelve', async () => {
  guardarSesion();
  almacen.set('pases', JSON.stringify([PASE]));
  escribirVentasDeLa006({ cola: SEIS });
  servidor.cortado = true;
  await arrancar(EL_23, '/inicio');
  falla.error = new Error('disco');
  servidor.cerrarEste(SOLO_DEL_SERVIDOR);
  servidor.cortado = false;
  await avanzar(60_000);
  await seLee(SOLO_DEL_SERVIDOR);
  falla.error = null;
  await avanzar(61_000);
  await seLee(T.listo(6));
  expect(entraron()).toEqual(IDS);
  expect(enLaCola()).toEqual([]);
});

it('tras un 401, ir a «Crear mi bodega» y volver no insiste', async () => {
  celularCerrado(servidor);
  servidor.olvidarToken(TOKEN);
  await enIngreso();
  await seLee(T.alEntrar(6));
  await pulsar('Crear mi bodega');
  await avanzar(1000);
  await tocar('Ya tengo cuenta');
  await avanzar(61_000);
  await seLee(T.alEntrar(6));
  expect(servidor.enviadas()).toEqual([IDS[0]]);
});

it('pases rotos y miles de pases viejos alrededor del bueno no lo tapan', async () => {
  const viejos = Array.from({ length: 5000 }, () => ['911222333', 'x'.repeat(64), BODEGA.id]);
  celularCerrado(servidor, SEIS, [null, ['x'], { token: TOKEN }, ...viejos, PASE]);
  await enIngreso();
  await seLee(T.listo(6));
  expect(servidor.entregadas().every(([, suyo]) => suyo === TOKEN)).toBe(true);
  expect(pasesGuardados()).toHaveLength(5004);
});

it('pasa a segundo plano con un pedido en camino y se pierde: al volver salen, una vez cada una', async () => {
  celularCerrado(servidor);
  const soltar = servidor.retener('vender');
  await enIngreso();
  await cambiarEstado('background');
  soltar('se_pierde');
  await avanzar(5 * 60_000);
  await cambiarEstado('active');
  await avanzar(1000);
  await seLee(T.listo(6));
  expect(entraron()).toEqual(IDS);
  expect(stock()).toBe(18);
});

it.each([
  `/ventas/${IDS[0]}`,
  `/cuenta/${CARMEN.id}`,
  `/pagar/${CARMEN.id}`,
  `/producto/${GASEOSA.id}`,
  '/venta-lista',
  '/cobrar',
  '/escanear',
  '/celulares',
])('sin sesión, un enlace a %s no muestra ni pide nada', async (ruta) => {
  celularCerrado(servidor);
  const app = await enIngreso(EL_23, ruta);
  await avanzar(31_000);
  expect(app.getPathname()).toBe('/');
  expect(leido()).not.toMatch(/S\/|Gaseosa|Carmen/);
  expect(servidor.pedidos.filter((p) => p.operacion !== 'vender')).toEqual([]);
});
