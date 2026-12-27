// `useMarcadas` (spec 014, plan.md, «Contratos»; contrato/valores.md, «En el celular»): cuándo pide la
// lista, cómo la sigue, qué envía al revisar y qué hace con una respuesta tardía (CA-10, CA-11, CA-21 a
// CA-23). Lo usa una pantalla vacía.
import type { SesionAbierta } from '@mi-bodega/cliente';
import { router } from 'expo-router';
import { act, renderRouter } from 'expo-router/testing-library';

import {
  almacen,
  avanzar,
  cambiarEstado,
  error,
  expuestoEnAlgunLado,
  guardarSesion,
  MENSAJE,
  OTRO_TOKEN,
  prepararCelular,
  TOKEN,
} from '../acceso/tests/apoyo';
import { EL_23, losRecados, SOLO_DEL_SERVIDOR } from '../acceso/tests/celulares';
import { cerrarApp, correr, SESION } from '../productos/tests/catalogo';
import { useCatalogo } from '../productos/useCatalogo';
import { idDeVenta } from './tests/archivos';
import {
  type AlRevisar,
  comoLlega,
  HORA_CORREGIDA,
  LAS_DEL_DIBUJO,
  type LasMarcadas,
  lasDelDibujo,
  muchasMarcadas,
  unaMarcada,
  usarMarcadas,
} from './tests/marcadas';
import { irA, laVenta, terminar } from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
let ultimo: LasMarcadas;
let motivos: (string | undefined)[];
beforeEach(() => {
  jest.useFakeTimers();
  irA(EL_23);
  servidor = prepararCelular();
  motivos = [];
  guardarSesion();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  expect(expuestoEnAlgunLado(TOKEN)).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

function Pantalla() {
  useCatalogo();
  ultimo = usarMarcadas()();
  return null;
}
function Ingreso() {
  motivos.push(losRecados().useRecado('cierre'));
  return null;
}
async function abrir() {
  const app = await renderRouter({
    index: Pantalla,
    otra: Pantalla,
    vacia: () => null,
    ingreso: Ingreso,
  });
  await correr();
  return app;
}
const ir = async (como: () => void) => {
  await act(como);
  await correr();
};
const refrescar = () => ir(() => ultimo.refrescar());
const pedidas = () => servidor.de('ver_ventas_marcadas').length;
const totales = () => ultimo.ventas.map((v) => v.venta.total);
/** Dentro de un objeto: así quien llama no espera también la respuesta. */
async function revisar() {
  let revisando: Promise<AlRevisar> | undefined;
  await act(() => {
    revisando = ultimo.revisar();
  });
  return { revisando: revisando! };
}
const revisarYa = async () => terminar((await revisar()).revisando);
/** Llega otra marcada, desde cualquier celular. */
const llegaOtra = (n: number) => {
  servidor.marcadas = [...servidor.marcadas, unaMarcada(n, { total: n * 100 })];
};

describe('la lista', () => {
  it('se pide al mostrar la pantalla; mientras llega está «cargando»', async () => {
    lasDelDibujo(servidor);
    const soltar = servidor.retener('ver_ventas_marcadas');
    await abrir();
    expect(ultimo).toMatchObject({ ventas: [], nuevas: 0, estado: 'cargando', hayMas: false });
    soltar('normal');
    await correr();
    expect(ultimo).toMatchObject({
      nuevas: 3,
      estado: 'lista',
      mensaje: null,
      hayMas: false,
      masFallo: false,
    });
    const [revisada, tercera, segunda, primera] = LAS_DEL_DIBUJO;
    expect(ultimo.ventas).toEqual([
      comoLlega(primera!),
      comoLlega(segunda!),
      comoLlega(tercera!),
      comoLlega(revisada!, false),
    ]);
    expect(servidor.de('ver_ventas_marcadas')[0]).toMatchObject({
      autorizacion: `Bearer ${TOKEN}`,
    });
  });

  it('de una pantalla a otra se ve la misma, y no se pide más de una vez por minuto', async () => {
    lasDelDibujo(servidor);
    await abrir();
    expect(pedidas()).toBe(1);
    await ir(() => router.push('/otra'));
    expect(ultimo).toMatchObject({ nuevas: 3, estado: 'lista' });
    await ir(() => router.back());
    expect(pedidas()).toBe(1);
    // Ya pasó un minuto: al mostrarse otra vez, sí.
    await avanzar(60_000);
    llegaOtra(5);
    await ir(() => router.push('/otra'));
    expect(pedidas()).toBe(2);
    expect(ultimo.nuevas).toBe(4);
  });

  it('al volver a la app, con el mismo límite', async () => {
    await abrir();
    await cambiarEstado('background');
    await cambiarEstado('active');
    await correr();
    expect(pedidas()).toBe(1);
    await cambiarEstado('background');
    irA(Date.now() + 61_000);
    llegaOtra(1);
    await cambiarEstado('active');
    await correr();
    expect(pedidas()).toBe(2);
    expect(ultimo.nuevas).toBe(1);
  });

  it('`refrescar` la pide siempre', async () => {
    await abrir();
    llegaOtra(1);
    await refrescar();
    expect(pedidas()).toBe(2);
    expect(totales()).toEqual([100]);
  });

  it('sin conexión lo dice; con la lista ya vista, la deja', async () => {
    servidor.responder('ver_ventas_marcadas', 'sin_conexion');
    await abrir();
    expect(ultimo).toMatchObject({ ventas: [], estado: 'sin_conexion' });
    lasDelDibujo(servidor);
    await refrescar();
    expect(ultimo).toMatchObject({ nuevas: 3, estado: 'lista' });
    servidor.responder('ver_ventas_marcadas', 'sin_conexion');
    await refrescar();
    expect(ultimo).toMatchObject({ nuevas: 3, estado: 'sin_conexion' });
    expect(ultimo.ventas).toHaveLength(4);
  });

  it('CA-21 · con 403 dice lo del servidor y no se vuelve a pedir en esa sesión', async () => {
    servidor.esVendedor = true;
    await abrir();
    expect(ultimo).toMatchObject({
      ventas: [],
      nuevas: 0,
      estado: 'solo_dueno',
      mensaje: MENSAJE.soloDueno,
    });
    await avanzar(5 * 60_000);
    await ir(() => router.push('/otra'));
    await cambiarEstado('background');
    await cambiarEstado('active');
    await correr();
    expect(pedidas()).toBe(1);
    expect(ultimo).toMatchObject({ estado: 'solo_dueno', mensaje: MENSAJE.soloDueno });
  });

  it('no se guarda en el celular', async () => {
    servidor.marcadas = [unaMarcada(1, { primero: 'Jarabe inventado 7043' })];
    await abrir();
    expect(ultimo.ventas).toHaveLength(1);
    const { rastrosDe } =
      jest.requireActual<typeof import('../clientes/tests/clientes')>('../clientes/tests/clientes');
    expect(rastrosDe('Jarabe inventado 7043')).toEqual([]);
  });
});

describe('CA-22 · con 45, por páginas', () => {
  const traer = () => ir(() => ultimo.traerMas());
  beforeEach(() => {
    servidor.marcadas = muchasMarcadas(45);
  });

  it('20, 20 y 5, cada una una vez y de la última que llegó a la primera', async () => {
    await abrir();
    expect(ultimo).toMatchObject({ nuevas: 45, hayMas: true });
    expect(ultimo.ventas).toHaveLength(20);
    await traer();
    expect(ultimo.ventas).toHaveLength(40);
    await traer();
    expect(ultimo).toMatchObject({ hayMas: false, masFallo: false });
    expect(totales()).toEqual(Array.from({ length: 45 }, (_, i) => (45 - i) * 100));
    await traer();
    expect(servidor.paginasDeMarcadas()).toEqual([null, idDeVenta(26), idDeVenta(6)]);
  });

  it('CA-10 · aunque entre otra en medio, ninguna se repite ni falta', async () => {
    await abrir();
    llegaOtra(46);
    await traer();
    await traer();
    expect(totales()).toEqual(Array.from({ length: 45 }, (_, i) => (45 - i) * 100));
    await refrescar();
    expect(totales()[0]).toBe(4600);
    expect(new Set(totales()).size).toBe(totales().length);
  });

  it('si las revisó en otro celular, al refrescar las de más abajo tampoco siguen nuevas', async () => {
    await abrir();
    await traer();
    expect(ultimo.ventas.filter((v) => v.nueva)).toHaveLength(40);
    servidor.revisadasHasta = 45;
    await refrescar();
    expect(ultimo).toMatchObject({ nuevas: 0, hayMas: true });
    expect(ultimo.ventas.map((v) => v.nueva)).toEqual(Array(40).fill(false));
  });

  it('con todas bajadas, refrescar no dice que hay más', async () => {
    await abrir();
    await traer();
    await traer();
    await refrescar();
    expect(ultimo.ventas).toHaveLength(45);
    expect(ultimo.hayMas).toBe(false);
  });

  it('llegan 25 con la página siguiente en camino: no queda un hueco entre las nuevas y esa', async () => {
    await abrir();
    const soltar = servidor.retener('ver_ventas_marcadas');
    await act(() => ultimo.traerMas());
    servidor.marcadas = muchasMarcadas(70);
    await refrescar();
    soltar('normal');
    await correr();
    const vistas = totales();
    expect(vistas).toEqual(vistas.map((_, i) => (70 - i) * 100));
    for (let i = 0; i < 3; i += 1) await traer();
    expect(totales()).toEqual(Array.from({ length: 70 }, (_, i) => (70 - i) * 100));
  });

  describe('la página siguiente viene en camino y llega otra vez la primera', () => {
    /** Pide la siguiente, llega la primera otra vez con esas en la bodega, y recién llega la siguiente. */
    async function enCamino(hay: number, como: Parameters<ReturnType<typeof servidor.retener>>[0]) {
      const soltar = servidor.retener('ver_ventas_marcadas');
      await act(() => ultimo.traerMas());
      servidor.marcadas = muchasMarcadas(hay);
      // Lo que pasa al tocar «Ya revisé las 45» o al volver a la app.
      await refrescar();
      soltar(como);
      await correr();
    }
    /** De la última que llegó hacia atrás, sin huecos. */
    const seguidas = (desde: number, cuantas: number) =>
      Array.from({ length: cuantas }, (_, i) => (desde - i) * 100);

    it('20 de 45 y llegan las mismas 20: sirve, y quedan 40', async () => {
      await abrir();
      await enCamino(45, 'normal');
      // La pantalla ya avisó que llegó al final, y con la misma lista no vuelve a avisar.
      expect(totales()).toEqual(seguidas(45, 40));
      expect(ultimo).toMatchObject({ hayMas: true, masFallo: false });
      // Sirvió la que venía: no hizo falta otra.
      expect(servidor.paginasDeMarcadas()).toEqual([null, idDeVenta(26), null]);
    });

    it('40 de 45 y llegan las mismas 20 primeras: sirve, y quedan 45', async () => {
      await abrir();
      await traer();
      await enCamino(45, 'normal');
      expect(totales()).toEqual(seguidas(45, 45));
      expect(ultimo).toMatchObject({ hayMas: false, masFallo: false });
      expect(servidor.paginasDeMarcadas()).toEqual([null, idDeVenta(26), idDeVenta(6), null]);
    });

    it('20 de 45 y llegan 3 nuevas: sirve, y quedan 43 de 48', async () => {
      await abrir();
      await enCamino(48, 'normal');
      expect(totales()).toEqual(seguidas(48, 43));
      expect(ultimo).toMatchObject({ nuevas: 48, hayMas: true, masFallo: false });
      expect(servidor.paginasDeMarcadas()).toEqual([null, idDeVenta(26), null]);
    });

    it('20 de 45 y llegan 20 de 25 nuevas: se descarta y se pide desde la nueva última: 40 de 70', async () => {
      await abrir();
      await enCamino(70, 'normal');
      expect(totales()).toEqual(seguidas(70, 40));
      expect(ultimo).toMatchObject({ nuevas: 70, hayMas: true, masFallo: false });
      expect(servidor.paginasDeMarcadas()).toEqual([null, idDeVenta(26), null, idDeVenta(51)]);
    });

    it('si falla la que venía y la última es la misma, lo dice', async () => {
      await abrir();
      await enCamino(45, 'sin_conexion');
      expect(totales()).toEqual(seguidas(45, 20));
      expect(ultimo).toMatchObject({ hayMas: true, masFallo: true });
      await traer();
      expect(totales()).toEqual(seguidas(45, 40));
      expect(ultimo.masFallo).toBe(false);
    });

    it('si falla el nuevo pedido, lo dice, y al tocar sigue desde ahí', async () => {
      await abrir();
      const soltar = servidor.retener('ver_ventas_marcadas');
      await act(() => ultimo.traerMas());
      servidor.marcadas = muchasMarcadas(70);
      servidor.responder('ver_ventas_marcadas', 'normal', 'sin_conexion');
      await refrescar();
      soltar('normal');
      await correr();
      expect(totales()).toEqual(seguidas(70, 20));
      expect(ultimo).toMatchObject({ hayMas: true, masFallo: true });
      await traer();
      expect(totales()).toEqual(seguidas(70, 40));
      expect(ultimo).toMatchObject({ hayMas: true, masFallo: false });
    });

    it('si falla la que se descarta, no se dice: la nueva ya llegó', async () => {
      await abrir();
      await enCamino(70, 'sin_conexion');
      expect(totales()).toEqual(seguidas(70, 40));
      expect(ultimo).toMatchObject({ hayMas: true, masFallo: false });
    });
  });

  describe('«No se pudieron traer más» ya estaba a la vista y llega otra vez la primera', () => {
    const seguidas = (desde: number, cuantas: number) =>
      Array.from({ length: cuantas }, (_, i) => (desde - i) * 100);
    async function conElAviso() {
      servidor.responder('ver_ventas_marcadas', 'sin_conexion');
      await traer();
      expect(ultimo).toMatchObject({ hayMas: true, masFallo: true });
    }

    it.each([
      ['20 de 45 y las mismas 20', 0, 45, 20],
      ['40 de 45 y las mismas 20 primeras', 1, 45, 40],
      ['20 de 45 y 3 nuevas', 0, 48, 23],
    ])('%s: con la misma última sigue, sin pedir otra', async (_, bajadas, hay, quedan) => {
      await abrir();
      for (let i = 0; i < bajadas; i += 1) await traer();
      await conElAviso();
      servidor.marcadas = muchasMarcadas(hay);
      const antes = pedidas();
      await refrescar();
      expect(totales()).toEqual(seguidas(hay, quedan));
      expect(ultimo).toMatchObject({ hayMas: true, masFallo: true });
      expect(pedidas()).toBe(antes + 1);
      // Al tocarlo sigue donde iba.
      await traer();
      expect(totales()).toEqual(seguidas(hay, Math.min(hay, quedan + 20)));
      expect(ultimo.masFallo).toBe(false);
    });

    it('la última cambió y quedan más: se quita y se pide otra desde la nueva última', async () => {
      await abrir();
      await conElAviso();
      servidor.marcadas = muchasMarcadas(70);
      await refrescar();
      expect(totales()).toEqual(seguidas(70, 40));
      expect(ultimo).toMatchObject({ hayMas: true, masFallo: false });
      expect(servidor.paginasDeMarcadas()).toEqual([
        null,
        idDeVenta(26),
        null,
        idDeVenta(51),
      ]);
    });

    it.each([
      ['la última cambió', 0, 15],
      ['la última es la misma', 25, 20],
    ])('no quedan más (%s): se quita, y no se pide otra', async (_, sinLasPrimeras, quedan) => {
      await abrir();
      await conElAviso();
      servidor.marcadas = muchasMarcadas(sinLasPrimeras + quedan).slice(sinLasPrimeras);
      await refrescar();
      expect(totales()).toEqual(seguidas(sinLasPrimeras + quedan, quedan));
      expect(ultimo).toMatchObject({ hayMas: false, masFallo: false });
      expect(servidor.paginasDeMarcadas()).toEqual([null, idDeVenta(26), null]);
    });
  });

  it('si la página siguiente dice que la sesión se cerró, a «Ingreso»', async () => {
    const app = await abrir();
    servidor.responder('ver_ventas_marcadas', error(401, 'sesion_cerrada', SOLO_DEL_SERVIDOR));
    await traer();
    await avanzar(500);
    expect(app.getPathname()).toBe('/ingreso');
    expect(motivos[0]).toBe(SOLO_DEL_SERVIDOR);
  });

  it('dos avisos de «llegó al final» hacen un solo pedido', async () => {
    await abrir();
    await ir(() => {
      ultimo.traerMas();
      ultimo.traerMas();
    });
    expect(servidor.paginasDeMarcadas()).toEqual([null, idDeVenta(26)]);
  });

  it('si no se puede traer más lo dice, y al tocar sigue donde iba', async () => {
    await abrir();
    servidor.responder('ver_ventas_marcadas', 'sin_conexion');
    await traer();
    expect(ultimo).toMatchObject({ masFallo: true, hayMas: true });
    expect(ultimo.ventas).toHaveLength(20);
    await traer();
    expect(ultimo).toMatchObject({ masFallo: false });
    expect(ultimo.ventas).toHaveLength(40);
  });

  it('volver a la pantalla no pierde las que ya se bajaron', async () => {
    await abrir();
    await traer();
    await traer();
    await ir(() => router.push('/vacia'));
    await avanzar(61_000);
    await ir(() => router.back());
    expect(ultimo.ventas).toHaveLength(45);
  });
});

describe('CA-23 · revisar', () => {
  it('envía el `hasta` que vio, y las nuevas pasan a revisadas', async () => {
    lasDelDibujo(servidor);
    await abrir();
    await expect(revisarYa()).resolves.toEqual({ estado: 'listo' });
    expect(servidor.revisiones()).toEqual([4]);
    expect(ultimo.nuevas).toBe(0);
    expect(ultimo.ventas.map((v) => v.nueva)).toEqual([false, false, false, false]);
  });

  it('CA-11 · si llegó otra antes de tocar, queda 1 nueva, y se ve', async () => {
    lasDelDibujo(servidor);
    await abrir();
    llegaOtra(9);
    await expect(revisarYa()).resolves.toEqual({ estado: 'listo' });
    expect(servidor.revisiones()).toEqual([4]);
    // Tras revisar se pide siempre, aunque no haya pasado un minuto.
    expect(ultimo.nuevas).toBe(1);
    expect(ultimo.ventas.map((v) => [v.venta.total, v.nueva])).toEqual([
      [900, true],
      [1700, false],
      [900, false],
      [150, false],
      [230, false],
    ]);
  });

  it('con varias páginas bajadas envía el de la primera', async () => {
    servidor.marcadas = muchasMarcadas(45);
    await abrir();
    llegaOtra(46);
    await ir(() => ultimo.traerMas());
    await revisarYa();
    expect(servidor.revisiones()).toEqual([45]);
    expect(ultimo.nuevas).toBe(1);
  });

  it('dos toques hacen un pedido', async () => {
    lasDelDibujo(servidor);
    await abrir();
    const soltar = servidor.retener('revisar_ventas_marcadas');
    await act(() => {
      void ultimo.revisar();
      void ultimo.revisar();
    });
    const { revisando } = await revisar();
    await correr();
    expect(servidor.revisiones()).toEqual([4]);
    soltar('normal');
    await expect(terminar(revisando)).resolves.toEqual({ estado: 'listo' });
    expect(servidor.revisiones()).toEqual([4]);
  });

  it.each(['sin_conexion', 'se_pierde'] as const)(
    'sin respuesta (%s) lo dice sin texto, que lo pone la pantalla, y repetir sirve',
    async (como) => {
      lasDelDibujo(servidor);
      await abrir();
      servidor.responder('revisar_ventas_marcadas', como);
      await expect(revisarYa()).resolves.toEqual({ estado: 'sin_respuesta' });
      await expect(revisarYa()).resolves.toEqual({ estado: 'listo' });
      expect(servidor.revisiones()).toEqual([4, 4]);
      expect(ultimo.nuevas).toBe(0);
    },
  );

  it.each([
    [403, 'solo_dueno', MENSAJE.soloDueno],
    [503, 'no_disponible', MENSAJE.noDisponible],
  ])('con %i, el mensaje del servidor, y siguen nuevas', async (status, codigo, mensaje) => {
    lasDelDibujo(servidor);
    await abrir();
    servidor.responder('revisar_ventas_marcadas', error(status, codigo, mensaje));
    await expect(revisarYa()).resolves.toEqual({ estado: 'fallo', mensaje });
    expect(ultimo.ventas.filter((v) => v.nueva)).toHaveLength(3);
  });

  it('una lista pedida antes de revisar no las devuelve a nuevas', async () => {
    lasDelDibujo(servidor);
    await abrir();
    const vieja = {
      ventas: LAS_DEL_DIBUJO.map((m) => comoLlega(m)),
      nuevas: 3,
      hasta: 4,
      hay_mas: false,
    };
    const soltar = servidor.retener('ver_ventas_marcadas');
    await refrescar();
    await expect(revisarYa()).resolves.toEqual({ estado: 'listo' });
    soltar({ status: 200, cuerpo: vieja });
    await correr();
    await correr();
    expect(ultimo.nuevas).toBe(0);
    expect(ultimo.ventas.some((v) => v.nueva)).toBe(false);
  });
});

describe('lo que revisa un toque es lo que se veía un segundo antes', () => {
  /** Cambia la lista a la vista: llega esa marcada. La cuenta empieza cuando contesta el servidor. */
  async function cambiaCon(n: number) {
    llegaOtra(n);
    const soltar = servidor.retener('ver_ventas_marcadas');
    await refrescar();
    soltar('normal');
    await avanzar(1);
    expect(totales()).toContain(n * 100);
  }
  /** Las tres del dibujo, a la vista hace rato. */
  async function conTres() {
    lasDelDibujo(servidor);
    await abrir();
    await avanzar(5000);
  }

  it.each([
    [1, 4, 1],
    [900, 4, 1],
    [1000, 9, 0],
    [5000, 9, 0],
  ])(
    'llega la cuarta y se toca a los %i ms: envía hasta la %i y quedan %i nuevas',
    async (ms, hasta, quedan) => {
      await conTres();
      await cambiaCon(9);
      if (ms > 1) await avanzar(ms - (ms < 1000 ? 1 : 0));
      await expect(revisarYa()).resolves.toEqual({ estado: 'listo' });
      expect(servidor.revisiones()).toEqual([hasta]);
      expect(ultimo.nuevas).toBe(quedan);
      expect(ultimo.ventas.filter((v) => v.nueva).map((v) => v.venta.total)).toEqual(
        quedan ? [900] : [],
      );
    },
  );

  it.each([
    [300, 4, 2],
    [600, 9, 1],
  ])(
    'cambia dos veces en 600 ms y se toca %i ms después de la segunda: envía hasta la %i',
    async (ms, hasta, quedan) => {
      await conTres();
      await cambiaCon(9);
      await avanzar(500);
      await cambiaCon(12);
      await avanzar(ms);
      await revisarYa();
      expect(servidor.revisiones()).toEqual([hasta]);
      expect(ultimo.nuevas).toBe(quedan);
    },
  );

  it('sin la lista de después, la que llegó y no vio sigue a la vista como nueva', async () => {
    await conTres();
    await cambiaCon(9);
    servidor.responder('ver_ventas_marcadas', 'sin_conexion');
    await revisarYa();
    expect(servidor.revisiones()).toEqual([4]);
    expect(ultimo.nuevas).toBe(1);
    expect(ultimo.ventas.filter((v) => v.nueva).map((v) => v.venta.total)).toContain(900);
  });

  it('con el reloj del celular una hora atrás: vuelve a pedir la lista, y revisa la que ve', async () => {
    await conTres();
    await cambiaCon(9);
    jest.setSystemTime(Date.now() - 3_600_000);
    const antes = pedidas();
    await ir(() => router.push('/otra'));
    expect(pedidas()).toBe(antes + 1);
    await revisarYa();
    expect(servidor.revisiones()).toEqual([9]);
  });

  it('si no había lista antes, envía el de ahora', async () => {
    lasDelDibujo(servidor);
    servidor.responder('ver_ventas_marcadas', 'sin_conexion');
    await abrir();
    expect(ultimo.estado).toBe('sin_conexion');
    await avanzar(5000);
    await refrescar();
    await revisarYa();
    expect(servidor.revisiones()).toEqual([4]);
    expect(ultimo.nuevas).toBe(0);
  });

  it('si llega la misma lista, no cambió: envía el de ahora', async () => {
    await conTres();
    await refrescar();
    await revisarYa();
    expect(servidor.revisiones()).toEqual([4]);
    expect(ultimo.nuevas).toBe(0);
  });
});

describe('una respuesta de otra sesión se descarta', () => {
  const NUEVA: SesionAbierta = { ...SESION, token: OTRO_TOKEN };
  const AJENA = {
    ventas: [comoLlega(unaMarcada(70, { primero: 'De antes' }, [HORA_CORREGIDA]))],
    nuevas: 1,
    hasta: 70,
    hay_mas: false,
  };
  /** La persona ya entró otra vez, y la pantalla es la de la sesión nueva. */
  async function entraOtraVez() {
    almacen.set('sesion', JSON.stringify(NUEVA));
    await act(() => void laVenta().abrirVentas(NUEVA));
    await correr();
  }

  it('la lista', async () => {
    const soltar = servidor.retener('ver_ventas_marcadas');
    await abrir();
    lasDelDibujo(servidor);
    await entraOtraVez();
    await refrescar();
    expect(ultimo.nuevas).toBe(3);
    soltar({ status: 200, cuerpo: AJENA });
    await correr();
    expect(ultimo.nuevas).toBe(3);
    expect(ultimo.ventas.map((v) => v.venta.primero)).not.toContain('De antes');
  });

  it('lo que vio una sesión no lo ve la siguiente', async () => {
    lasDelDibujo(servidor);
    await abrir();
    expect(ultimo.nuevas).toBe(3);
    servidor.responder('ver_ventas_marcadas', 'sin_conexion', 'sin_conexion', 'sin_conexion');
    await entraOtraVez();
    expect(ultimo).toMatchObject({ ventas: [], nuevas: 0 });
  });

  it('un 403 de la anterior no deja a la nueva sin sus avisos', async () => {
    servidor.esVendedor = true;
    await abrir();
    expect(ultimo.estado).toBe('solo_dueno');
    servidor.esVendedor = false;
    lasDelDibujo(servidor);
    await entraOtraVez();
    await refrescar();
    expect(ultimo).toMatchObject({ nuevas: 3, estado: 'lista', mensaje: null });
  });
});

it.each(['ver_ventas_marcadas', 'revisar_ventas_marcadas'] as const)(
  'con la sesión cerrada (%s), a «Ingreso» con el mensaje del servidor',
  async (operacion) => {
    lasDelDibujo(servidor);
    if (operacion === 'ver_ventas_marcadas') {
      servidor.responder(operacion, error(401, 'sesion_cerrada', SOLO_DEL_SERVIDOR));
    }
    const app = await abrir();
    if (operacion === 'revisar_ventas_marcadas') {
      servidor.responder(operacion, error(401, 'sesion_cerrada', SOLO_DEL_SERVIDOR));
      await revisar();
    }
    await avanzar(500);
    expect(app.getPathname()).toBe('/ingreso');
    expect(motivos[0]).toBe(SOLO_DEL_SERVIDOR);
    expect(almacen.has('sesion')).toBe(false);
  },
);
