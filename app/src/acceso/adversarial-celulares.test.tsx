// Ataques a «varios celulares» desde la app (spec 013, tarea A1): lo que llega tarde de una sesión que ya
// se cerró, entrar después con otra bodega, el PIN después de dejar «Ya no entran más celulares», y
// cerrar otro celular que el elegido. Todo es inventado.
import type { SesionAbierta } from '@mi-bodega/cliente';
import { router } from 'expo-router';
import { act, screen } from 'expo-router/testing-library';
import { BackHandler } from 'react-native';

import { CARMEN, CLIENTES, rastrosDe, unCliente } from '../clientes/tests/clientes';
import { fiar } from '../clientes/tests/pantallas';
import { verCatalogo } from '../productos/catalogo';
import { AJENA, cerrarApp, enElArchivo } from '../productos/tests/catalogo';
import { noDice, toqueSeco } from '../ventas/tests/anular';
import { filasDeCola } from '../ventas/tests/archivos';
import { PASE } from '../ventas/tests/marcadas';
import { arrancar, boton, botones, leido, lineas, pulsar, seLee, vender, venta } from '../ventas/tests/pantallas';
import { confirmada, GASEOSA, irA, laVenta, LECHE, llevar, PAN, TIENDA_POR_KILO, YAPE } from '../ventas/tests/ventas';
import {
  almacen,
  almacenado,
  avanzar,
  avisos,
  cambiarEstado,
  campo,
  demora,
  error,
  escribir,
  escrito,
  expuestoEnAlgunLado,
  fallas,
  guardarSesion,
  llenarIngreso,
  llenarRegistro,
  MENSAJE,
  pasesGuardados,
  prepararCelular,
  type Puesta,
  type Respuesta,
  sesionGuardada,
  tocable,
  tocar,
  TOKEN,
} from './tests/apoyo';
import {
  CINCO_AJENOS,
  EL_23,
  ESTE,
  INFINIX,
  MOTO,
  OPPO,
  REDMI,
  SAMSUNG,
  SIN_NOMBRE,
  SOLO_DEL_SERVIDOR,
} from './tests/celulares';
import {
  alTope,
  cerrarA,
  dondeEstaElPin,
  enCelulares,
  marcados,
  NUMERO,
  opcionDe,
  PIN,
  preguntando,
  TEXTO_013 as T,
} from './tests/pantallas-celulares';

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
  servidor.productos = TIENDA_POR_KILO;
  servidor.clientes = CLIENTES;
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const R = 'Redmi 23053RN02A';
const M = 'Motorola moto g54';
const cierres = () => servidor.de('cerrar_celular').map((p) => p.ruta.split('/').pop());
const ingresos = () => servidor.de('ingresar').map((p) => p.cuerpo);
const enLaCola = () => filasDeCola().map((f) => f.id);
const entrada = ({ token, bodega }: SesionAbierta): Respuesta => ({
  status: 201,
  cuerpo: { token, bodega },
});

async function abierto(ruta = '/inicio') {
  guardarSesion();
  const app = await arrancar(EL_23, ruta);
  await avanzar(500);
  return app;
}
async function cerradoDesdeOtro(token?: string) {
  servidor.cerrarEste(SOLO_DEL_SERVIDOR, token);
  await avanzar(60_000);
  await seLee(SOLO_DEL_SERVIDOR);
  await campo('Tu PIN');
}
/** La bajada de cada 30 segundos se entera. Un pedido espera 10 como máximo: lo tardío llega antes. */
async function seEntera() {
  servidor.cerrarEste(SOLO_DEL_SERVIDOR);
  for (let i = 0; i < 40 && almacen.has('sesion'); i += 1) await avanzar(100);
  await seLee(SOLO_DEL_SERVIDOR);
}
async function entrar(celular?: string, pin?: string) {
  await llenarIngreso(celular, pin);
  await tocar('Ingresar');
  await avanzar(1000);
  await tocable('Ajustes');
  await avanzar(1000);
}

/** Lo que vende la otra bodega: nada que ver con la primera. */
const SUYO = { ...PAN, id: '00000000-0000-4000-8000-000000790001', codigo: '7750000000017', nombre: 'Fideo ajeno' };
const SU_CLIENTE = unCliente(77, { nombre: 'Vecina de la otra' });
/** Entra en otra bodega con otro número; devuelve cómo volver a poner la primera. */
async function entrarEnLaOtra() {
  const { productos, clientes } = servidor;
  servidor.productos = [SUYO];
  servidor.clientes = [SU_CLIENTE];
  servidor.responder('ingresar', entrada(AJENA));
  await entrar('911222333', '135790');
  expect(sesionGuardada()).toEqual(AJENA);
  return () => {
    servidor.productos = productos;
    servidor.clientes = clientes;
  };
}
const loDeLaOtra = () => {
  expect(verCatalogo().productos.map((p) => p.nombre)).toEqual([SUYO.nombre]);
  expect(verCatalogo().clientes.map((c) => c.nombre)).toEqual([SU_CLIENTE.nombre]);
  expect(enElArchivo()).not.toContain(LECHE.nombre);
  expect(rastrosDe(CARMEN.nombre, CARMEN.celular!)).toEqual([]);
};

describe('cerrado desde otro, y entra otra bodega', () => {
  it('la respuesta tardía de un fiado no le muestra nada ajeno; al volver la primera, entra una vez', async () => {
    const app = await abierto();
    await avanzar(27_000);
    const soltar = servidor.retener('vender');
    const id = await fiar(CARMEN, [LECHE, 2]);
    expect(enLaCola()).toEqual([id]);
    // El servidor la guardó antes del cierre, y su respuesta sigue en camino.
    const { cuerpo } = servidor.de('vender')[0]!;
    servidor.yaTenia(id, cuerpo as never);
    const respuesta = {
      id,
      total: 900,
      productos: [servidor.producto(LECHE.id)],
      cliente: servidor.cliente(CARMEN.id),
    };
    expect(respuesta).toMatchObject({ productos: [{ stock: 22 }], cliente: { deuda: 2150 } });
    await seEntera();
    expect(app.getPathname()).toBe('/ingreso');

    const laPrimera = await entrarEnLaOtra();
    const enviadas = servidor.enviadas().length;
    soltar({ status: 200, cuerpo: respuesta });
    await avanzar(61_000);
    loDeLaOtra();
    expect(leido()).not.toContain(LECHE.nombre);
    expect(venta().porEnviar).toEqual([]);
    expect(servidor.enviadas()).toHaveLength(enviadas);

    laPrimera();
    await cerradoDesdeOtro(AJENA.token);
    await entrar();
    await avanzar(31_000);
    expect(enLaCola()).toEqual([]);
    expect(servidor.ventas().map((v) => v.id)).toEqual([id]);
    expect(verCatalogo().productos.find((p) => p.id === LECHE.id)?.stock).toBe(22);
    expect(verCatalogo().clientes.find((c) => c.id === CARMEN.id)?.deuda).toBe(1250 + 900);
  });

  it('la cuenta y el pago que llegan tarde no dejan a la persona en ningún lado', async () => {
    await abierto(`/pagar/${CARMEN.id}`);
    await avanzar(27_000);
    const cuenta = servidor.cuentaDe(CARMEN.id);
    const soltarCuenta = servidor.retener('ver_cuenta');
    const soltarPago = servidor.retener('registrar_pago');
    const { losPagos, unPago } =
      jest.requireActual<typeof import('../clientes/tests/pagos')>('../clientes/tests/pagos');
    const pago = unPago(1, CARMEN, 1000);
    let dio: unknown;
    await act(() => {
      void losPagos()
        .anotarPago(pago)
        .then((r) => {
          dio = r;
        });
    });
    await avanzar(100);
    await act(() => router.push(`/cuenta/${CARMEN.id}`));
    await seEntera();
    await entrarEnLaOtra();
    soltarCuenta(cuenta);
    soltarPago({
      status: 201,
      cuerpo: {
        pago: { id: pago.id, tipo: 'pago', cambio: -1000, redondeo: 0, medio: 'efectivo', hora: EL_23 },
        cliente: { ...CARMEN, deuda: 250, version: 6000 },
      },
    });
    await avanzar(31_000);
    loDeLaOtra();
    expect(leido()).not.toContain(CARMEN.nombre);
    expect(losPagos().pagoEnDuda(CARMEN.id)).toBeNull();
    expect(dio).not.toMatchObject({ estado: 'anotado' });
  });
});

describe('la venta que se hace mientras lo cierran', () => {
  it.each([5, 45])('confirmada a los %i ms de enterarse, no se pierde ni se repite', async (ms) => {
    almacen.set('pases', JSON.stringify([PASE]));
    await abierto();
    await vender([GASEOSA, 2]);
    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    const antes = servidor.pedidos.length;
    demora.ms = 30;
    while (servidor.pedidos.length === antes) await avanzar(5);
    await avanzar(ms);
    let dio: unknown = 'esperando';
    await act(() => {
      void laVenta()
        .confirmar(YAPE)
        .then((r) => {
          dio = r;
        });
    });
    await avanzar(2000);
    demora.ms = 0;
    await avanzar(60_000);
    const dejo = typeof dio === 'object' && dio !== null ? (dio as { id: string }).id : null;
    // 014: sale sin volver a entrar, por la sesión que se cierra o desde «Ingreso».
    expect(servidor.ventas().map((v) => v.id)).toEqual(dejo ? [dejo] : []);
    expect(enLaCola()).toEqual([]);

    await entrar();
    await avanzar(31_000);
    if (dejo) {
      expect(servidor.ventas().map((v) => v.id)).toEqual([dejo]);
      expect(lineas()).toEqual([]);
    } else {
      expect(lineas()).toEqual([[GASEOSA.nombre, 2]]);
    }
  });

  it('un envío que quedó colgado con la sesión vieja no frena el de la nueva', async () => {
    await abierto();
    await avanzar(27_000);
    const soltar = servidor.retener('vender');
    await llevar(laVenta(), [LECHE, 1]);
    const id = await confirmada(laVenta(), YAPE);
    await seEntera();
    await entrar();
    // Ya entró con la sesión nueva, y ahora llega el rechazo de la vieja.
    expect(servidor.ventas().map((v) => v.id)).toEqual([id]);
    soltar('normal');
    await avanzar(31_000);
    expect(servidor.ventas().map((v) => v.id)).toEqual([id]);
    expect(enLaCola()).toEqual([]);
    expect(sesionGuardada()).toBeDefined();
    noDice(SOLO_DEL_SERVIDOR);
  });
});

describe('«Salir» en un celular ya cerrado', () => {
  it('con una venta por enviar: sale el mensaje del servidor y la venta entra sin volver a entrar, una vez', async () => {
    const app = await abierto('/ajustes');
    servidor.cortado = true;
    await llevar(laVenta(), [LECHE, 1]);
    const id = await confirmada(laVenta(), YAPE);
    servidor.cortado = false;
    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    await avanzar(200);
    await pulsar('Salir');
    await avanzar(4000);
    expect(app.getPathname()).toBe('/ingreso');
    expect(avisos()).toEqual([SOLO_DEL_SERVIDOR]);
    // 014: el token cerrado la entrega.
    expect(enLaCola()).toEqual([]);
    expect(servidor.ventas().map((v) => v.id)).toEqual([id]);
    await entrar();
    await avanzar(31_000);
    expect(servidor.ventas().map((v) => v.id)).toEqual([id]);
    expect(enLaCola()).toEqual([]);
  });
});

describe('no se cierra otro que el elegido', () => {
  it('la lista cambia con la pregunta abierta: se cierra el que dice la pregunta', async () => {
    await enCelulares(servidor);
    await preguntando(R);
    // Se va la señal y vuelve: la lista se pide otra vez y en su puesto hay otro.
    servidor.cortado = true;
    await avanzar(31_000);
    servidor.celulares = [ESTE, INFINIX, MOTO];
    servidor.cortado = false;
    await avanzar(31_000);
    await seLee(T.pregunta(R), 'Infinix');
    await pulsar(T.si);
    expect(cierres()).toEqual([REDMI.id]);
    expect(servidor.celulares).toEqual([ESTE, INFINIX, MOTO]);
    noDice(T.quedo('Infinix'), T.quedo(M));
  });

  it('mientras cierra uno no se alcanza el botón de otro, ni con el lector: su error saldría en la pregunta equivocada', async () => {
    await enCelulares(servidor);
    await preguntando(R);
    const soltar = servidor.retener('cerrar_celular');
    await pulsar(T.si);
    await seLee(T.cerrando);
    // Lo que está detrás de la pregunta, si alguien llega a tocarlo.
    const detras = botones(/^Cerrar /);
    if (detras.length) await toqueSeco(await boton(cerrarA(M)));
    soltar(error(503, 'no_disponible', MENSAJE.noDisponible));
    await avanzar(500);
    await seLee(MENSAJE.noDisponible);
    expect(cierres()).toEqual([REDMI.id]);
    expect({ detras: detras.length, pregunta: leido().includes(T.pregunta(R)) }).toEqual({
      detras: 0,
      pregunta: true,
    });
  });

  it('cerrado, y el celular no puede borrar la sesión: lo dice, y «Cerrando…» no se queda para siempre', async () => {
    const app = await enCelulares(servidor);
    fallas.borrar.add('sesion');
    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    await avanzar(60_000);
    const loDice = leido().includes(MENSAJE.noPudoCerrar) || app.getPathname() === '/ingreso';
    if (botones(cerrarA(R)).length) {
      await preguntando(R);
      await pulsar(T.si);
      await avanzar(60_000);
    }
    expect({ loDice, atascada: leido().includes(T.cerrando) }).toEqual({
      loDice: true,
      atascada: false,
    });
  });
});

describe('al ingresar con el tope lleno', () => {
  async function elegir(nombre: string) {
    await toqueSeco(await opcionDe(nombre));
    await avanzar(300);
  }

  // valores.md, «En el celular»: lo que llega cuando ya se entró por otro lado se cierra con «Salir».
  const salidas = () => servidor.de('salir').map((p) => p.autorizacion);
  const SALIR: [string, Puesta][] = [
    ['contesta bien', 'normal'],
    ['no contesta nunca', 'colgado'],
    ['se queda sin red', 'sin_conexion'],
    ['falla en el servidor', error(503, 'no_disponible', MENSAJE.noDisponible)],
    ['dice que ya estaba cerrada', error(401, 'sesion_cerrada', SOLO_DEL_SERVIDOR)],
  ];

  type App = Awaited<ReturnType<typeof arrancar>>;
  /** Llega la sesión tardía: un solo «Salir», con su token, y la persona no nota nada. */
  async function seDescarta(app: App, soltarla: () => void, token: string, salir: Puesta) {
    const queda = () => ({
      sesion: sesionGuardada(),
      pases: pasesGuardados(),
      ruta: app.getPathname(),
      dice: leido(),
      avisos: avisos(),
    });
    const antes = queda();
    expect(antes).toMatchObject({ ruta: '/inicio', avisos: [] });
    expect(salidas()).toEqual([]);
    servidor.responder('salir', salir);
    soltarla();
    await avanzar(1000);
    expect(salidas()).toEqual([`Bearer ${token}`]);
    expect(queda()).toEqual(antes);
    // Pasan el plazo del pedido y dos bajadas: ni se repite ni se dice nada.
    await avanzar(61_000);
    expect(salidas()).toEqual([`Bearer ${token}`]);
    expect(queda()).toEqual(antes);
    expect(almacenado.filter((t) => t.includes(token))).toEqual([]);
    expect(expuestoEnAlgunLado(token)).toEqual([]);
  }

  it.each(SALIR)(
    'un ingreso que llega tarde no le cambia la bodega a quien ya entró en otra; su «Salir» %s',
    async (_, salir) => {
      const app = await alTope(servidor);
      await elegir(R);
      const soltar = servidor.retener('ingresar');
      await pulsar(T.cerrarYEntrar);
      // «Volver» espera a la respuesta; un enlace, no.
      await toqueSeco(botones('Volver')[0]!);
      await seLee(T.noEntran);
      await act(() => router.push('/registro'));
      await avanzar(300);
      await llenarRegistro({ nombre: 'Bodega nueva', celular: '911222333', pin: '135790' });
      await pulsar('Crear mi bodega');
      await avanzar(1000);
      expect(app.getPathname()).toBe('/inicio');
      expect(sesionGuardada()).toMatchObject({ token: TOKEN, bodega: { nombre: 'Bodega nueva' } });
      await seDescarta(app, () => soltar(entrada(AJENA)), AJENA.token, salir);
    },
  );

  it.each(SALIR)('un registro que llega tarde, tampoco; su «Salir» %s', async (_, salir) => {
    const app = await arrancar(EL_23, '/registro');
    await llenarRegistro();
    const soltar = servidor.retener('registrar_bodega');
    await pulsar('Crear mi bodega');
    await pulsar('Ya tengo cuenta');
    servidor.responder('ingresar', entrada(AJENA));
    await entrar('911222333', '135790');
    expect(sesionGuardada()).toEqual(AJENA);
    await seDescarta(app, () => soltar('normal'), TOKEN, salir);
  });

  it('un ingreso que llega tarde y no hay otra sesión: se guarda, entra y no se envía «Salir»', async () => {
    const app = await arrancar(EL_23);
    await tocar('Ya tengo cuenta');
    await llenarIngreso(NUMERO, PIN);
    const soltar = servidor.retener('ingresar');
    await pulsar('Ingresar');
    await act(() => router.push('/registro'));
    await campo('Nombre de tu bodega');
    expect(sesionGuardada()).toBeUndefined();
    soltar(entrada(AJENA));
    await avanzar(31_000);
    expect(app.getPathname()).toBe('/inicio');
    expect(sesionGuardada()).toEqual(AJENA);
    expect(avisos()).toEqual([]);
    expect(salidas()).toEqual([]);
  });

  it('un registro que llega tarde y no hay otra sesión: se guarda, entra y no se envía «Salir»', async () => {
    const app = await arrancar(EL_23, '/registro');
    await llenarRegistro();
    const soltar = servidor.retener('registrar_bodega');
    await pulsar('Crear mi bodega');
    await pulsar('Ya tengo cuenta');
    await campo('Tu PIN');
    expect(sesionGuardada()).toBeUndefined();
    soltar('normal');
    await avanzar(31_000);
    expect(app.getPathname()).toBe('/inicio');
    expect(sesionGuardada()).toMatchObject({ token: TOKEN, bodega: { nombre: 'Bodega inventada' } });
    expect(avisos()).toEqual([]);
    expect(salidas()).toEqual([]);
  });

  it('con `inactive` la lista sigue; en segundo plano el PIN se olvida y al volver sale «Ingreso»', async () => {
    await alTope(servidor);
    await elegir(R);
    // Bajar las notificaciones o una llamada: la app sigue ahí.
    await cambiarEstado('inactive');
    await cambiarEstado('active');
    await avanzar(300);
    await seLee(T.noEntran);
    expect(marcados()).toEqual([R]);

    await cambiarEstado('background');
    await cambiarEstado('active');
    await avanzar(300);
    noDice(T.noEntran);
    expect(await escrito('Tu celular')).toBe(NUMERO);
    expect(await escrito('Tu PIN')).toBe('');
    expect(dondeEstaElPin()).toEqual([]);
    await pulsar('Ingresar');
    expect(ingresos()).toHaveLength(1);
    expect(servidor.celulares).toEqual(CINCO_AJENOS);
  });

  it('si se va a segundo plano mientras ingresa, la lista no lo espera con el PIN puesto', async () => {
    servidor.celulares = CINCO_AJENOS;
    await arrancar(EL_23);
    await tocar('Ya tengo cuenta');
    await llenarIngreso(NUMERO, PIN);
    const soltar = servidor.retener('ingresar');
    await pulsar('Ingresar');
    await cambiarEstado('background');
    soltar('normal');
    await avanzar(300);
    await cambiarEstado('active');
    await avanzar(300);
    noDice(T.noEntran);
    expect(await escrito('Tu celular')).toBe(NUMERO);
    expect(await escrito('Tu PIN')).toBe('');
    expect(dondeEstaElPin()).toEqual([]);
  });

  it('con el botón «atrás» del celular el PIN se va y no se entra sin escribirlo', async () => {
    const atras: Parameters<typeof BackHandler.addEventListener>[1][] = [];
    jest.spyOn(BackHandler, 'addEventListener').mockImplementation((_, oyente) => {
      atras.push(oyente);
      return { remove: () => void atras.splice(atras.indexOf(oyente), 1) };
    });
    await alTope(servidor);
    await elegir(R);
    await act(() => {
      for (const oyente of [...atras].reverse()) if (oyente({} as never)) return;
      if (router.canGoBack()) router.back();
    });
    await avanzar(500);
    noDice(T.noEntran);
    expect(dondeEstaElPin()).toEqual([]);
    if (botones('Ya tengo cuenta').length) await pulsar('Ya tengo cuenta');
    await campo('Tu PIN');
    expect(await escrito('Tu PIN')).toBe('');
    await pulsar('Ingresar');
    expect(ingresos()).toHaveLength(1);
    expect(servidor.celulares).toEqual(CINCO_AJENOS);
  });

  it('entra, lo cierran desde otro y vuelve a «Ingreso»: el PIN no quedó', async () => {
    await alTope(servidor);
    await elegir(R);
    await pulsar(T.cerrarYEntrar);
    await avanzar(1000);
    await tocable('Ajustes');
    await cerradoDesdeOtro();
    expect(await escrito('Tu PIN')).toBe('');
    expect(dondeEstaElPin()).toEqual([]);
    expect(rastrosDe(PIN)).toEqual([]);
    const antes = ingresos().length;
    await pulsar('Ingresar');
    expect(ingresos()).toHaveLength(antes);
  });

  it('el celular no puede guardar la sesión: al repetir entra, y se cerró uno solo', async () => {
    const app = await alTope(servidor);
    await elegir(R);
    fallas.guardar.add('sesion');
    await pulsar(T.cerrarYEntrar);
    await avanzar(1000);
    expect(app.getPathname()).toBe('/ingreso');
    expect(avisos().length).toBeGreaterThan(0);
    fallas.guardar.clear();
    if (botones(T.cerrarYEntrar).length) await pulsar(T.cerrarYEntrar);
    else {
      if (leido().includes(T.noEntran)) await pulsar('Volver');
      await escribir('Tu PIN', PIN);
      await pulsar('Ingresar');
    }
    await avanzar(1000);
    await tocable('Ajustes');
    expect(servidor.celulares.filter((c) => !c.este)).toEqual([SAMSUNG, MOTO, OPPO, SIN_NOMBRE]);
    expect(almacen.has('sesion')).toBe(true);
  });

  it('aunque le ganen el lugar varias veces, quien sabe su PIN siempre puede elegir otra vez y entra', async () => {
    const app = await alTope(servidor);
    for (let vez = 0; vez < 2; vez += 1) {
      const elegido = vez % 2 ? 'OPPO A17' : 'Motorola moto g54';
      await elegir(elegido);
      expect(marcados()).toEqual([elegido]);
      servidor.responder('ingresar', {
        status: 409,
        cuerpo: {
          codigo: 'tope_de_celulares',
          mensaje: MENSAJE.topeDeCelulares,
          celulares: CINCO_AJENOS,
        },
      });
      await pulsar(T.cerrarYEntrar);
      await seLee(T.entroOtro);
      expect(marcados()).toEqual([]);
      // Un segundo toque en el mismo punto no cierra nada.
      await toqueSeco(await boton(T.eligeUno));
    }
    expect(ingresos()).toHaveLength(3);
    await elegir(R);
    await pulsar(T.cerrarYEntrar);
    await avanzar(1000);
    expect(app.getPathname()).toBe('/inicio');
    expect(screen.queryAllByRole('radio')).toEqual([]);
  });
});
