// Qué pases guarda el celular cuando hay ventas por enviar (spec 014, CA-16, CA-18 y CA-26;
// contrato/valores.md, «En el celular»: «`pases` suma la bodega» y «No poder leer no es no tener»). Sin ventas,
// los 5 números más recientes de siempre: en `pases.test.tsx`.
import type { SesionAbierta } from '@mi-bodega/cliente';

import { AJENA, cerrarApp, SESION } from '../productos/tests/catalogo';
import { falla } from '../tests/expo-sqlite';
import { escribirVentasDeLa006, filasDeCola } from '../ventas/tests/archivos';
import {
  celularCerrado,
  enIngreso,
  IDS,
  NUMERO,
  otraBodega,
  PASE,
  rechazada,
  SEIS,
  TEXTO_014 as T,
  unaDe,
  unPase,
  yaGuardada,
} from '../ventas/tests/marcadas';
import { leido, pulsar, seLee } from '../ventas/tests/pantallas';
import { irA, terminar, TIENDA } from '../ventas/tests/ventas';
import {
  almacen,
  avanzar,
  BODEGA,
  expuestoEnAlgunLado,
  fallas,
  llenarIngreso,
  OTRO_TOKEN,
  pasesGuardados,
  prepararCelular,
  tocable,
  TOKEN,
  token,
} from './tests/apoyo';
import { guardarSesion as guardarLaSesion, leerPase, olvidarSesion } from './sesion';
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
  falla.error = null;
  fallas.leer.clear();
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  for (const suyo of [TOKEN, OTRO_TOKEN]) expect(expuestoEnAlgunLado(suyo)).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const OTRO_NUMERO = '955666777';
const dejar = (...pases: unknown[]) => almacen.set('pases', JSON.stringify(pases));
/** Alguien entra, o se registra, con ese número. */
async function entra(sesion: SesionAbierta, numero: string) {
  await expect(terminar(guardarLaSesion(sesion, numero))).resolves.toBeUndefined();
}
const NUEVO = [OTRO_NUMERO, AJENA.token, AJENA.bodega.id];

describe('no se suelta el de una bodega con ventas por enviar', () => {
  it('ni por ser el sexto número: queda, además de los 5 más recientes', async () => {
    const otros = [1, 2, 3, 4].map((n) => unPase(n, otraBodega(n)));
    dejar(...otros, PASE);
    escribirVentasDeLa006({ cola: SEIS });
    await entra(AJENA, OTRO_NUMERO);
    expect(pasesGuardados()).toStrictEqual([NUEVO, ...otros, PASE]);
  });

  it('solo ese: los demás que sobran se van, y él cuando ya no falta nada', async () => {
    const otros = [1, 2, 3, 4, 5].map((n) => unPase(n, otraBodega(n)));
    dejar(...otros, PASE);
    escribirVentasDeLa006({ cola: SEIS.slice(0, 1) });
    await entra(AJENA, OTRO_NUMERO);
    expect(pasesGuardados()).toStrictEqual([NUEVO, ...otros.slice(0, 4), PASE]);
    // Con todo enviado vuelven a ser 5.
    escribirVentasDeLa006({ cola: [{ ...SEIS[0]!, rechazo: 'No.' }] });
    await entra(AJENA, OTRO_NUMERO);
    expect(pasesGuardados()).toStrictEqual([NUEVO, ...otros.slice(0, 4)]);
  });

  it.each([
    ['una no aceptada', rechazada(8)],
    ['una que ya estaba en las cuentas', yaGuardada(8)],
  ])('%s no cuenta: no hay nada por enviar', async (_, suya) => {
    const otros = [1, 2, 3, 4].map((n) => unPase(n, otraBodega(n)));
    dejar(...otros, PASE);
    escribirVentasDeLa006({ cola: [suya] });
    await entra(AJENA, OTRO_NUMERO);
    expect(pasesGuardados()).toStrictEqual([NUEVO, ...otros]);
  });

  it('ni porque ese número entre a otra bodega: tiene dos, y al ingresar vale el más nuevo', async () => {
    dejar(PASE);
    escribirVentasDeLa006({ cola: SEIS });
    await entra(AJENA, NUMERO);
    expect(pasesGuardados()).toStrictEqual([[NUMERO, AJENA.token, AJENA.bodega.id], PASE]);
    await expect(terminar(leerPase(NUMERO))).resolves.toBe(AJENA.token);
  });

  it('sin ventas de la anterior, ese número tiene uno', async () => {
    dejar(PASE);
    await entra(AJENA, NUMERO);
    expect(pasesGuardados()).toStrictEqual([[NUMERO, AJENA.token, AJENA.bodega.id]]);
  });

  it('diez bodegas con ventas: llegan a 10, y se va el más antiguo', async () => {
    const diez = Array.from({ length: 10 }, (_, i) => unPase(i + 1, otraBodega(i + 1)));
    dejar(...diez);
    diez.forEach(([, , bodega], i) => unaDe(bodega, 100 + i));
    await entra(AJENA, OTRO_NUMERO);
    expect(pasesGuardados()).toStrictEqual([NUEVO, ...diez.slice(0, 9)]);
  });
});

describe('si la cola no se puede leer, no se suelta ninguno', () => {
  beforeEach(() => {
    falla.error = new Error('disco');
  });

  it('ni el sexto, ni el de ese número en otra bodega', async () => {
    const otros = [1, 2, 3, 4].map((n) => unPase(n, otraBodega(n)));
    dejar(...otros, PASE);
    await entra(AJENA, OTRO_NUMERO);
    expect(pasesGuardados()).toStrictEqual([NUEVO, ...otros, PASE]);
    await entra({ ...SESION, token: token(20) }, OTRO_NUMERO);
    expect(pasesGuardados()).toStrictEqual([
      [OTRO_NUMERO, token(20), BODEGA.id],
      NUEVO,
      ...otros,
      PASE,
    ]);
  });

  it('pero si vuelve a la misma bodega, el nuevo reemplaza al suyo y al que no decía bodega', async () => {
    dejar(PASE, [NUMERO, token(9)], unPase(1, otraBodega(1)));
    await entra({ ...SESION, token: token(20) }, NUMERO);
    expect(pasesGuardados()).toStrictEqual([
      [NUMERO, token(20), BODEGA.id],
      unPase(1, otraBodega(1)),
    ]);
  });

  it('hasta 10: de más, se va el más antiguo', async () => {
    const diez = Array.from({ length: 10 }, (_, i) => unPase(i + 1, otraBodega(i + 1)));
    dejar(...diez);
    await entra(AJENA, OTRO_NUMERO);
    expect(pasesGuardados()).toStrictEqual([NUEVO, ...diez.slice(0, 9)]);
  });
});

describe('al cerrarse una sesión cuyo pase no se pudo guardar, se agrega con el número vacío', () => {
  const LA_SUYA: SesionAbierta = { ...SESION, token: OTRO_TOKEN };
  const VACIO = ['', OTRO_TOKEN, BODEGA.id];
  const diez = Array.from({ length: 10 }, (_, i) => unPase(i + 1, otraBodega(i + 1)));
  async function seCierra(sesion: SesionAbierta, quien: 'persona' | 'servidor' = 'servidor') {
    almacen.set('sesion', JSON.stringify(sesion));
    await expect(terminar(olvidarSesion(sesion.token, quien))).resolves.toBe('borrada');
  }

  it.each(['persona', 'servidor'] as const)('la cierra (%s): va primero, y no reemplaza a nadie', async (quien) => {
    dejar(PASE, unPase(1, otraBodega(1)));
    await seCierra(LA_SUYA, quien);
    expect(pasesGuardados()).toStrictEqual([VACIO, PASE, unPase(1, otraBodega(1))]);
  });

  it('también si no había ninguno', async () => {
    await seCierra(LA_SUYA);
    expect(pasesGuardados()).toStrictEqual([VACIO]);
  });

  it('si alguno ya lleva su token, no se agrega', async () => {
    dejar(unPase(1, otraBodega(1)), [NUMERO, OTRO_TOKEN, BODEGA.id]);
    await seCierra(LA_SUYA);
    expect(pasesGuardados()).toStrictEqual([
      unPase(1, otraBodega(1)),
      [NUMERO, OTRO_TOKEN, BODEGA.id],
    ]);
  });

  it('si los pases no se pueden leer, no se escribe encima', async () => {
    dejar(PASE);
    fallas.leer.add('pases');
    await seCierra(LA_SUYA);
    fallas.leer.clear();
    expect(pasesGuardados()).toStrictEqual([PASE]);
  });

  it('un cierre que llega tarde no toca los pases: la sesión guardada ya es otra', async () => {
    dejar(PASE);
    almacen.set('sesion', JSON.stringify(SESION));
    await expect(terminar(olvidarSesion(OTRO_TOKEN, 'servidor'))).resolves.toBe('otra');
    expect(pasesGuardados()).toStrictEqual([PASE]);
  });

  it('dos sesiones así: quedan los dos, también cuando entra alguien', async () => {
    const DE_OTRA = ['', token(30), otraBodega(30)];
    dejar(PASE);
    await seCierra({ token: token(30), bodega: { id: otraBodega(30), nombre: 'Inventada' } });
    await seCierra(LA_SUYA);
    expect(pasesGuardados()).toStrictEqual([VACIO, DE_OTRA, PASE]);
    escribirVentasDeLa006({ cola: SEIS });
    unaDe(otraBodega(30), 50);
    await entra(AJENA, OTRO_NUMERO);
    expect(pasesGuardados()).toStrictEqual([NUEVO, VACIO, DE_OTRA, PASE]);
  });

  it('no cuenta entre los 5: con ventas por enviar queda además de ellos', async () => {
    const cinco = diez.slice(0, 5);
    dejar(VACIO, ...cinco);
    escribirVentasDeLa006({ cola: SEIS });
    await entra(AJENA, OTRO_NUMERO);
    expect(pasesGuardados()).toStrictEqual([NUEVO, VACIO, ...cinco.slice(0, 4)]);
  });

  it('sí cuenta en el tope de 10: al cerrarse y al entrar se va el más antiguo', async () => {
    dejar(...diez);
    diez.forEach(([, , bodega], i) => unaDe(bodega, 100 + i));
    escribirVentasDeLa006({ cola: SEIS });
    await seCierra(LA_SUYA);
    expect(pasesGuardados()).toStrictEqual([VACIO, ...diez.slice(0, 9)]);
    await entra(AJENA, OTRO_NUMERO);
    expect(pasesGuardados()).toStrictEqual([NUEVO, VACIO, ...diez.slice(0, 8)]);
  });

  it.each(['', ' ', '+', 'abc', NUMERO])('no es el pase de ningún número: «%s»', async (escrito) => {
    dejar(VACIO);
    await expect(terminar(leerPase(escrito))).resolves.toBeUndefined();
  });

  it.each<[string, unknown[], string | undefined]>([
    ['sin otro, va sin pase', [VACIO], undefined],
    ['con el suyo de antes, va ese', [VACIO, PASE], TOKEN],
  ])('al volver a entrar no se envía: %s', async (_, pases, enviado) => {
    celularCerrado(servidor, [], pases);
    await enIngreso();
    servidor.responder('ingresar', { status: 201, cuerpo: { token: token(40), bodega: BODEGA } });
    await llenarIngreso(NUMERO, PIN);
    await pulsar('Ingresar');
    await tocable('Ajustes');
    expect(servidor.de('ingresar').map((p) => p.cuerpo?.pase)).toEqual([enviado]);
  });
});

it('si el celular no puede leer sus pases al entrar, el de las ventas por enviar no se pierde', async () => {
  dejar(PASE);
  escribirVentasDeLa006({ cola: SEIS });
  fallas.leer.add('pases');
  await entra(AJENA, OTRO_NUMERO);
  fallas.leer.clear();
  expect(pasesGuardados()).toContainEqual(PASE);
});

it('el mismo número entra a otra bodega con seis por enviar, y al cerrarse salen con su pase', async () => {
  celularCerrado(servidor);
  IDS.forEach((id) => servidor.trabadas.add(id));
  await enIngreso();
  await seLee(T.esperando(6));
  servidor.responder('ingresar', { status: 201, cuerpo: { token: OTRO_TOKEN, bodega: AJENA.bodega } });
  await llenarIngreso(NUMERO, PIN);
  await pulsar('Ingresar');
  await tocable('Ajustes');
  await avanzar(1000);
  const antes = servidor.entregadas().length;
  servidor.trabadas.clear();
  servidor.cerrarEste(SOLO_DEL_SERVIDOR, OTRO_TOKEN);
  await avanzar(61_000);
  await seLee(SOLO_DEL_SERVIDOR, T.listo(6));
  expect(new Set(servidor.entregadas().slice(antes).map(([, suyo]) => suyo))).toEqual(new Set([TOKEN]));
  expect(filasDeCola()).toEqual([]);
});

describe('no poder leer no es no tener: se dice, no se envía nada y se prueba a los 30 segundos', () => {
  const ILEGIBLES: [string, () => void, () => void][] = [
    ['los pases', () => fallas.leer.add('pases'), () => fallas.leer.clear()],
    ['si hay sesión', () => fallas.leer.add('sesion'), () => fallas.leer.clear()],
    [
      '`ventas.db`',
      () => {
        falla.error = new Error('disco');
      },
      () => {
        falla.error = null;
      },
    ],
  ];

  describe.each(['/ingreso', '/', '/por-enviar'])('en %s', (ruta) => {
    it.each(ILEGIBLES)('no se puede leer %s, y después sí', async (_, romper, arreglar) => {
      celularCerrado(servidor);
      romper();
      const app = await enIngreso(EL_23, ruta);
      expect(app.getPathname()).toBe(ruta);
      await seLee(T.noSeLeen);
      expect(leido()).not.toContain('No falta enviar ninguna venta.');
      await avanzar(31_000);
      await seLee(T.noSeLeen);
      expect(servidor.pedidos).toEqual([]);
      arreglar();
      await avanzar(31_000);
      expect(servidor.entregadas()).toEqual(IDS.map((id) => [id, TOKEN]));
      expect(filasDeCola()).toEqual([]);
      expect(leido()).not.toContain(T.noSeLeen);
      if (ruta !== '/por-enviar') await seLee(T.listo(6));
    });
  });

  it('si al leerla resulta que sí hay sesión, nada sale con un pase', async () => {
    celularCerrado(servidor);
    almacen.set('sesion', JSON.stringify({ ...SESION, token: OTRO_TOKEN }));
    fallas.leer.add('sesion');
    await enIngreso();
    await seLee(T.noSeLeen);
    fallas.leer.clear();
    await avanzar(61_000);
    expect(servidor.entregadas().filter(([, suyo]) => suyo === TOKEN)).toEqual([]);
  });
});
