// La bienvenida entrega y lo dice, igual que «Ingreso»; y las ventas que se quedaron sin pase (spec 014, CA-16,
// CA-18 y CA-19; contrato/valores.md, «Ingreso y bienvenida, con ventas en el celular»; docs/diseno 01c).
// «Ingreso», en `entrega-ingreso.test.tsx`; las medidas, en `medidas-entrega.test.tsx`.
import { AJENA, cerrarApp } from '../productos/tests/catalogo';
import { dibujosALaVista } from '../productos/tests/pantallas';
import { enRojo } from '../productos/tests/stock';
import { diceEnOrden, noDice } from '../ventas/tests/anular';
import { escribirVentasDeLa006, filasDeCola, idDeVenta } from '../ventas/tests/archivos';
import {
  AVISO_YA_ESTABAN,
  celularCerrado,
  DE_LA_ENTREGA,
  enIngreso,
  IDS,
  NUMERO,
  PASE,
  PASE_ANTERIOR,
  rechazada,
  SEIS,
  TEXTO_014 as T,
  unaDe,
  yaGuardada,
} from '../ventas/tests/marcadas';
import { arrancar, boton, botones, leido, pulsar, seLee } from '../ventas/tests/pantallas';
import { GASEOSA, irA, TIENDA } from '../ventas/tests/ventas';
import {
  almacen,
  avanzar,
  cambiarEstado,
  error,
  expuestoEnAlgunLado,
  guardarSesion,
  llenarIngreso,
  OTRO_TOKEN,
  prepararCelular,
  tocable,
  TOKEN,
  volverDelFondo,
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
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  for (const suyo of [TOKEN, OTRO_TOKEN]) expect(expuestoEnAlgunLado(suyo)).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const PROMESA = 'Vende aunque se vaya el internet';
const enLaCola = () => filasDeCola().map((f) => f.id);
const entraron = () => servidor.ventas().map((v) => v.id).sort();
/** Una fila de la cola que el celular no puede leer. */
const ROTA = { ...SEIS[0]!, id: idDeVenta(70), lineas: [{ raro: true }] };
const enBienvenida = () => enIngreso(EL_23, '/');

/** Eso va bajo los dos botones, en lugar de la canasta, y la promesa sigue al final. */
async function enLugarDeLaCanasta(...textos: string[]) {
  await boton('Empezar');
  await boton('Ya tengo cuenta');
  await seLee(...textos);
  diceEnOrden('Empezar', 'Ya tengo cuenta', ...textos, PROMESA);
  expect(dibujosALaVista()).toEqual([]);
}

describe('CA-16 · la bienvenida entrega y dice en qué va', () => {
  it('enviando, y al terminar «Listo», sin pedir nada más', async () => {
    celularCerrado(servidor);
    const soltar = servidor.retener('vender');
    const app = await enBienvenida();
    await enLugarDeLaCanasta(T.enviando(6));
    soltar('normal');
    await avanzar(1000);
    await enLugarDeLaCanasta(T.listo(6));
    expect(app.getPathname()).toBe('/');
    expect(servidor.entregadas()).toEqual(IDS.map((id) => [id, TOKEN]));
    expect(servidor.pedidos.every((p) => p.operacion === 'vender')).toBe(true);
    expect(entraron()).toEqual(IDS);
    expect(servidor.producto(GASEOSA.id).stock).toBe(18);
    expect(enLaCola()).toEqual([]);
  });

  it('sin conexión lo dice, y salen solas en 30 segundos cuando vuelve', async () => {
    celularCerrado(servidor);
    servidor.cortado = true;
    await enBienvenida();
    await enLugarDeLaCanasta(T.esperando(6));
    servidor.cortado = false;
    await avanzar(31_000);
    await enLugarDeLaCanasta(T.listo(6));
    expect(entraron()).toEqual(IDS);
  });

  it('con una sola, en singular', async () => {
    celularCerrado(servidor, SEIS.slice(0, 1));
    servidor.cortado = true;
    await enBienvenida();
    await enLugarDeLaCanasta(T.esperandoUna);
    servidor.cortado = false;
    await avanzar(31_000);
    await enLugarDeLaCanasta(T.listaUna);
  });

  it('en segundo plano no envía; al volver a la app, enseguida', async () => {
    celularCerrado(servidor);
    servidor.cortado = true;
    await enBienvenida();
    await cambiarEstado('background');
    servidor.cortado = false;
    await avanzar(5 * 60_000);
    expect(entraron()).toEqual([]);
    await volverDelFondo(1);
    await seLee(T.listo(6));
    expect(entraron()).toEqual(IDS);
  });

  it('CA-18 · con 401 dice que hay que entrar, y no insiste al pasar a «Ingreso»', async () => {
    celularCerrado(servidor);
    servidor.olvidarToken(TOKEN);
    await enBienvenida();
    await enLugarDeLaCanasta(T.alEntrar(6));
    await avanzar(61_000);
    await pulsar('Ya tengo cuenta');
    await avanzar(61_000);
    await seLee(T.alEntrar(6));
    expect(servidor.enviadas()).toEqual([IDS[0]]);
    expect(enLaCola()).toEqual(IDS);
  });

  it('CA-19 · una no aceptada, en rojo: se abre, y «Volver» regresa', async () => {
    celularCerrado(servidor, [rechazada(8)]);
    const app = await enBienvenida();
    await enLugarDeLaCanasta(T.noEntro);
    expect(enRojo()).toEqual([expect.stringContaining('no entró a tus cuentas')]);
    await pulsar(/^1 venta de S\/\s12\.00 no entró a tus cuentas/);
    expect(app.getPathname()).toBe('/por-enviar');
    await seLee('4 × Gaseosa 500 ml');
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/');
    await enLugarDeLaCanasta(T.noEntro);
  });

  it('CA-24 · una que ya estaba en las cuentas, y no en rojo', async () => {
    celularCerrado(servidor, [yaGuardada(1)]);
    const app = await enBienvenida();
    await enLugarDeLaCanasta(T.unaYaEstaba);
    expect(enRojo()).toEqual([]);
    await pulsar(AVISO_YA_ESTABAN);
    expect(app.getPathname()).toBe('/por-enviar');
  });

  it('sin nada que decir, la canasta, como siempre, y no pide nada', async () => {
    celularCerrado(servidor, []);
    await enBienvenida();
    await avanzar(31_000);
    await seLee(PROMESA);
    expect(dibujosALaVista()).toContain('canasta');
    expect(leido()).not.toMatch(DE_LA_ENTREGA);
    noDice(T.noSeLeen);
    expect(servidor.pedidos).toEqual([]);
  });

  it('tras «Salir» sin que hayan podido entrar: lo dice, y salen sin volver a entrar', async () => {
    guardarSesion();
    almacen.set('pases', JSON.stringify([PASE]));
    escribirVentasDeLa006({ cola: SEIS });
    IDS.forEach((id) => servidor.trabadas.add(id));
    const app = await arrancar(EL_23, '/ajustes');
    await pulsar('Salir');
    await avanzar(4000);
    await seLee('Hay ventas que todavía no se enviaron.');
    await pulsar('Salir');
    await avanzar(1000);
    expect(app.getPathname()).toBe('/');
    await enLugarDeLaCanasta(T.esperando(6));
    servidor.trabadas.clear();
    await avanzar(61_000);
    await enLugarDeLaCanasta(T.listo(6));
    expect(entraron()).toEqual(IDS);
    expect(servidor.producto(GASEOSA.id).stock).toBe(18);
  });

  it('tras «Salir» sin nada por enviar, la canasta', async () => {
    guardarSesion();
    almacen.set('pases', JSON.stringify([PASE]));
    await arrancar(EL_23, '/ajustes');
    await pulsar('Salir');
    await avanzar(1000);
    await boton('Empezar');
    expect(dibujosALaVista()).toContain('canasta');
    expect(leido()).not.toMatch(DE_LA_ENTREGA);
  });
});

describe('las dos pantallas dicen lo mismo, y en el mismo orden', () => {
  describe.each(['/', '/ingreso'])('en %s', (ruta) => {
    it('la tarjeta, la no aceptada y lo que no se pudo leer', async () => {
      celularCerrado(servidor, [rechazada(8), ROTA, ...SEIS]);
      servidor.cortado = true;
      await enIngreso(EL_23, ruta);
      await seLee(T.esperando(6));
      diceEnOrden(T.esperando(6), T.noEntro, T.noSeLeen);
      expect(dibujosALaVista()).toEqual([]);
      noDice('Hola de nuevo');
    });

    it('la que ya estaba, y lo que no se pudo leer', async () => {
      celularCerrado(servidor, [yaGuardada(1), ROTA]);
      await enIngreso(EL_23, ruta);
      await seLee(T.unaYaEstaba);
      diceEnOrden(T.unaYaEstaba, T.noSeLeen);
    });

    it('solo lo que no se pudo leer: también en lugar del dibujo', async () => {
      celularCerrado(servidor, [ROTA]);
      await enIngreso(EL_23, ruta);
      await seLee(T.noSeLeen);
      expect(dibujosALaVista()).toEqual([]);
      noDice('Hola de nuevo');
      expect(leido()).not.toMatch(DE_LA_ENTREGA);
      expect(enLaCola()).toEqual([ROTA.id]);
    });
  });
});

describe('CA-18 · las ventas de una bodega sin pase', () => {
  const VISPERA = AJENA.bodega.id;

  describe.each(['/', '/ingreso'])('en %s', (ruta) => {
    it.each<[string, unknown[]]>([
      ['el pase no dice su bodega', [PASE_ANTERIOR]],
      ['no queda ningún pase', []],
    ])('%s: se cuentan, dicen que hay que entrar, y no se envían', async (_, pases) => {
      celularCerrado(servidor, SEIS, pases);
      await enIngreso(EL_23, ruta);
      await seLee(T.alEntrar(6));
      await avanzar(61_000);
      await seLee(T.alEntrar(6));
      expect(servidor.pedidos).toEqual([]);
      expect(enLaCola()).toEqual(IDS);
    });

    it('una sola, en singular', async () => {
      celularCerrado(servidor, SEIS.slice(0, 1), []);
      await enIngreso(EL_23, ruta);
      await seLee(T.alEntrarUna);
    });

    it('con seis que sí tienen: se dice cada parte, salen solo esas seis, y quedan dos', async () => {
      celularCerrado(servidor);
      const DOS = [unaDe(VISPERA, 50), unaDe(VISPERA, 51)];
      servidor.cortado = true;
      await enIngreso(EL_23, ruta);
      await seLee(T.esperandoYOtras(8, 6, 2));
      servidor.cortado = false;
      await avanzar(61_000);
      await seLee(T.alEntrar(2));
      noDice('Listo.', 'cuando haya internet');
      // El primer intento, sin señal, fue de una de las seis.
      expect(entraron()).toEqual(IDS);
      expect(servidor.enviadas().filter((id) => DOS.includes(id))).toEqual([]);
      expect(enLaCola()).toEqual(DOS);
    });

    it('mientras se envían las que pueden, dice cuántas esperan', async () => {
      celularCerrado(servidor);
      unaDe(VISPERA, 50);
      unaDe(VISPERA, 51);
      const soltar = servidor.retener('vender');
      await enIngreso(EL_23, ruta);
      await seLee(T.enviandoYOtras(6, 2));
      soltar('normal');
      await avanzar(1000);
      await seLee(T.alEntrar(2));
      noDice('Enviando', 'Listo.');
    });

    it('una y una, en singular', async () => {
      celularCerrado(servidor, SEIS.slice(0, 1));
      unaDe(VISPERA, 50);
      const soltar = servidor.retener('vender');
      await enIngreso(EL_23, ruta);
      await seLee(
        'Enviando 1 venta… Deja la app abierta. Otra se enviará cuando vuelvas a entrar.',
      );
      soltar('sin_conexion');
      await avanzar(1000);
      await seLee(
        'Faltan enviar 2 ventas: 1 se enviará sola cuando haya internet y 1, cuando vuelvas a entrar. No borres la app.',
      );
      await avanzar(31_000);
      await seLee(T.alEntrarUna);
    });

    it('una de dos bodegas recibe un 401: la otra sigue, y al terminar quedan las del 401', async () => {
      celularCerrado(servidor, SEIS, [PASE, ['911222333', AJENA.token, VISPERA]]);
      const DOS = [unaDe(VISPERA, 50), unaDe(VISPERA, 51)];
      servidor.cerrarEste(SOLO_DEL_SERVIDOR, AJENA.token);
      servidor.olvidarToken(TOKEN);
      const [primera, segunda] = [servidor.retener('vender'), servidor.retener('vender')];
      await enIngreso(EL_23, ruta);
      // Todavía nadie sabe que ese token ya no sirve.
      await seLee(T.enviando(8));
      primera(error(401, 'sesion_cerrada', SOLO_DEL_SERVIDOR));
      await avanzar(100);
      await seLee(T.enviandoYOtras(2, 6));
      segunda('sin_conexion');
      await avanzar(1000);
      await seLee(T.esperandoYOtras(8, 2, 6));
      await avanzar(31_000);
      await seLee(T.alEntrar(6));
      noDice('Listo.', 'cuando haya internet');
      expect(enLaCola()).toEqual(IDS);
      expect(entraron()).toEqual(DOS);
      expect(servidor.enviadas().filter((id) => IDS.includes(id))).toEqual([IDS[0]]);
    });
  });

  it('en «Ventas por enviar» sin sesión, también: con su suma, y sin «Enviar ahora»', async () => {
    celularCerrado(servidor, SEIS, []);
    await enIngreso(EL_23, '/por-enviar');
    await seLee('Faltan enviar 6 ventas', 'S/ 18.00', T.ningunaSale);
    expect(botones('Enviar ahora')).toEqual([]);
    expect(servidor.pedidos).toEqual([]);
  });

  it('una no aceptada de esa bodega también se dice', async () => {
    celularCerrado(servidor, [rechazada(8)], []);
    await enIngreso();
    await seLee(T.noEntro);
  });

  it('entra otra bodega y sale: nunca van con su token; entra la suya, y salen una vez', async () => {
    celularCerrado(servidor, SEIS, []);
    await enIngreso();
    servidor.responder('ingresar', {
      status: 201,
      cuerpo: { token: AJENA.token, bodega: AJENA.bodega },
    });
    await llenarIngreso('955666777', PIN);
    await pulsar('Ingresar');
    await tocable('Ajustes');
    await avanzar(61_000);
    servidor.cerrarEste(SOLO_DEL_SERVIDOR, AJENA.token);
    await avanzar(61_000);
    await seLee(SOLO_DEL_SERVIDOR, T.alEntrar(6));
    expect(servidor.enviadas()).toEqual([]);
    expect(enLaCola()).toEqual(IDS);
    await llenarIngreso(NUMERO, PIN);
    await pulsar('Ingresar');
    await tocable('Ajustes');
    await avanzar(31_000);
    expect(servidor.enviadas()).toEqual(IDS);
    expect(entraron()).toEqual(IDS);
    expect(enLaCola()).toEqual([]);
  });
});
