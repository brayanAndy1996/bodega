// Ataques a «Crear mi PIN nuevo» (spec 021, A1): pegar el segundo código sobre el primero, la respuesta que
// llega tarde con otra cuenta abierta, y crear el PIN de una bodega en un celular con ventas de otra.
import { cerrarApp } from '../productos/tests/catalogo';
import { escribirVentasDeLa006 } from '../ventas/tests/archivos';
import { IDS, otraBodega, PASE, SEIS } from '../ventas/tests/marcadas';
import { arrancar, pulsar, reiniciar, seLee } from '../ventas/tests/pantallas';
import { irA, TIENDA } from '../ventas/tests/ventas';
import {
  almacen,
  avanzar,
  escribir,
  guardarSesion,
  pasesGuardados,
  prepararCelular,
  sesionGuardada,
  tocable,
  token,
  TOKEN,
} from './tests/apoyo';
import { EL_23 } from './tests/celulares';
import { mensajeDelPanel } from './tests/mensaje-del-panel';
import {
  CELULAR,
  CODIGO,
  CREADO,
  dondeEsta,
  enCrear,
  entrarCon,
  llenarCrear,
  PIN_NUEVO,
  TEXTO_021 as T,
  valorDe,
} from './tests/pin-olvidado';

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
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const NUEVO = '222233334444';
const enviados = () => servidor.de('crear_pin_con_codigo').map((p) => p.cuerpo!.codigo);

describe('el primer código no sirvió y el administrador mandó otro', () => {
  // Quien pide el segundo por WhatsApp y vuelve encuentra la casilla con el primero. Al pegar, Android
  // pone lo nuevo donde está el cursor: a menudo, al final.
  it('pegar el mensaje nuevo sin borrar lo de antes: vale el nuevo', async () => {
    servidor.crearCodigo(CELULAR, NUEVO, CREADO);
    const app = await enCrear();
    await llenarCrear({ codigo: CODIGO });
    await pulsar(T.boton);
    await avanzar(1000);
    await seLee(T.pedirOtro);

    await escribir(T.codigo, (await valorDe(T.codigo)) + mensajeDelPanel('2222 3333 4444'));
    expect((await valorDe(T.codigo)).replace(/ /g, '')).toBe(NUEVO);
    await pulsar(T.boton);
    await avanzar(1000);
    expect(enviados()).toEqual([CODIGO, NUEVO]);
    expect(app.getPathname()).toBe('/inicio');
  });
});

it('borrar una cifra que se repitió de más no agrega otras', async () => {
  // El código es 6115 1663 9915. Se teclea un 9 de más y se borra: quedan las diez de antes.
  await enCrear();
  await escribir(T.codigo, '61151663999');
  await escribir(T.codigo, '6115166399');
  expect((await valorDe(T.codigo)).replace(/ /g, '')).toBe('6115166399');
});

describe('la respuesta llega tarde', () => {
  it('ya se entró por «Ingreso»: esa sesión sigue, y la que sobra se cierra en el servidor', async () => {
    servidor.crearCodigo(CELULAR, CODIGO, CREADO);
    const soltar = servidor.retener('crear_pin_con_codigo');
    const app = await arrancar(EL_23, '/ingreso');
    await pulsar(T.olvidaste);
    await pulsar(T.tengoCodigo);
    await llenarCrear();
    await pulsar(T.boton);
    await pulsar('Volver');
    await pulsar('Volver');
    await entrarCon();
    await tocable('Ajustes');
    const abierta = sesionGuardada();
    soltar({
      status: 201,
      cuerpo: {
        token: token(7),
        bodega: { id: otraBodega(1), nombre: 'Otra inventada' },
        restablecido: CREADO,
      },
    });
    await avanzar(1000);
    expect(app.getPathname()).toBe('/inicio');
    expect(sesionGuardada()).toEqual(abierta);
    expect(servidor.de('salir').map((p) => p.autorizacion)).toEqual([`Bearer ${token(7)}`]);
    for (const secreto of [CODIGO, PIN_NUEVO]) expect(dondeEsta(app, secreto)).toEqual([]);
  });
});

describe('en ese celular hay otra cuenta abierta, con 6 ventas por enviar', () => {
  it('ninguna sale con la cuenta nueva, y después salen con la suya, una vez cada una', async () => {
    servidor.productos = TIENDA;
    guardarSesion();
    almacen.set('pases', JSON.stringify([PASE]));
    escribirVentasDeLa006({ cola: SEIS });
    const suya = { id: otraBodega(1), nombre: 'Otra inventada' };
    servidor.responder('crear_pin_con_codigo', {
      status: 201,
      cuerpo: { token: token(7), bodega: suya, restablecido: CREADO },
    });
    const app = await arrancar(EL_23, '/crear-pin');
    await llenarCrear({ celular: '900000002' });
    await pulsar(T.boton);
    await avanzar(61_000);
    expect(app.getPathname()).toBe('/inicio');
    expect(sesionGuardada()).toEqual({ token: token(7), bodega: suya });
    expect(servidor.entregadas()).toEqual([]);
    expect(pasesGuardados()).toContainEqual(PASE);

    // Quien tenía la cuenta nueva sale: las seis van con el pase de la suya.
    almacen.delete('sesion');
    await reiniciar(Date.now());
    await avanzar(61_000);
    expect(servidor.entregadas().map(([id]) => id).sort()).toEqual([...IDS].sort());
    expect(new Set(servidor.entregadas().map(([, suyo]) => suyo))).toEqual(new Set([TOKEN]));
    expect(servidor.ventas()).toHaveLength(6);
  });
});
