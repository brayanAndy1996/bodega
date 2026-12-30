// Spec 023, ataque a las pantallas de vendedores (A1) · el código y el PIN del dueño con la app al fondo, con otra
// pantalla encima, al girar, con dos toques y con una respuesta que llega tarde; y lo que se escribe o se abre como
// nadie previó.
import { router } from 'expo-router';
import { act } from 'expo-router/testing-library';

import {
  avanzar,
  campo,
  escribir,
  llenarIngreso,
  prepararCelular,
  tocar,
  volverDelFondo,
} from '../acceso/tests/apoyo';
import { EL_28, idDeVendedor, LOS_VENDEDORES, MARIA, ROSA } from '../acceso/tests/vendedores';
import { medidasDeSiempre, medirDe } from '../clientes/tests/pantallas';
import { cerrarApp } from '../productos/tests/catalogo';
import { noDice, toqueSeco } from '../ventas/tests/anular';
import { boton, pulsar, seLee } from '../ventas/tests/pantallas';
import { irA } from '../ventas/tests/ventas';
import {
  abrirComoDueno,
  agregando,
  alAbrir,
  CODIGO,
  dondeQueda,
  enPersona,
  llenarVendedor,
  PIN,
  preguntando,
  type Servidor,
  T,
} from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: Servidor;
beforeEach(() => {
  jest.useFakeTimers();
  irA(EL_28);
  servidor = prepararCelular();
});
afterEach(async () => {
  medidasDeSiempre();
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const ir = async (ruta: string) => {
  await act(() => router.navigate(ruta));
  await avanzar(500);
};
type App = Awaited<ReturnType<typeof agregando>>;
const nadaQueda = (app: App) => {
  expect(dondeQueda(app, CODIGO)).toEqual([]);
  expect(dondeQueda(app, PIN)).toEqual([]);
};

/** `[pantalla, su pedido, cómo se llega con el PIN escrito, su botón, su casilla]`. */
const DONDE = [
  [
    '«Agregar vendedor»',
    'agregar_vendedor',
    async () => {
      const app = await agregando(servidor);
      await llenarVendedor();
      return app;
    },
    T.crearCodigo,
    T.pin,
  ],
  [
    '«María»',
    'dar_codigo_a_vendedor',
    async () => {
      const app = await enPersona(servidor);
      await escribir(T.escribeTuPin, PIN);
      return app;
    },
    T.crearOtro,
    T.escribeTuPin,
  ],
] as const;

describe.each(DONDE)('%s', (_, operacion, llegar, crear, casilla) => {
  it('con el PIN escrito, al fondo se borra: al volver hay que escribirlo', async () => {
    const app = await llegar();
    await volverDelFondo(5);
    expect(dondeQueda(app, PIN)).toEqual([]);
    expect((await campo(casilla)).props.value).toBe('');
    await pulsar(crear);
    expect(servidor.de(operacion)).toEqual([]);
  });

  it.each([
    ['con otra pantalla encima', false],
    ['después de volver de otra', true],
  ])('el código llega %s: no se muestra ni queda, y se puede pedir otro', async (_cuando, volvio) => {
    const app = await llegar();
    const soltar = servidor.retener(operacion);
    await pulsar(crear);
    await ir('/tiquetera');
    const volver = async () => {
      await act(() => router.back());
      await avanzar(500);
    };
    if (volvio) await volver();
    soltar('normal');
    await avanzar(500);
    nadaQueda(app);
    if (!volvio) await volver();
    nadaQueda(app);
    await escribir(casilla, PIN);
    await pulsar(crear);
    await seLee(T.codigoPara('María'), '2222 3333 4444');
    expect(servidor.de(operacion)).toHaveLength(2);
  });

  it('al girar el celular siguen el PIN a medias y el código, y no se pide nada otra vez', async () => {
    await llegar();
    await act(() => medirDe(800, 360));
    expect((await campo(casilla)).props.value).toBe(PIN);
    await pulsar(crear);
    await seLee(T.codigo);
    await act(() => medirDe(360, 800));
    await avanzar(300);
    await seLee(T.codigo);
    expect(servidor.de(operacion)).toHaveLength(1);
  });

  it('va a WhatsApp, se corta la señal y vuelve: el código sigue, que no se vuelve a mostrar', async () => {
    const whatsapp = alAbrir();
    await llegar();
    await pulsar(crear);
    await pulsar(T.enviar);
    servidor.cortado = true;
    await volverDelFondo(120);
    await avanzar(61_000);
    await seLee(T.codigo);
    servidor.cortado = false;
    await avanzar(61_000);
    await seLee(T.codigo);
    expect(whatsapp.enviados()).toHaveLength(1);
  });

  it('dos toques seguidos en «Listo» y en WhatsApp: se abre una vez y se sale a la lista', async () => {
    const whatsapp = alAbrir();
    const app = await llegar();
    await pulsar(crear);
    const enviar = await boton(T.enviar);
    await toqueSeco(enviar);
    await toqueSeco(enviar);
    expect(whatsapp.enviados()).toHaveLength(1);
    const listo = await boton(T.listo);
    await toqueSeco(listo);
    await toqueSeco(listo);
    await avanzar(500);
    expect(app.getPathname()).toBe('/vendedores');
    nadaQueda(app);
  });
});

// ---------------------------------------------------------------- otra cuenta en el mismo celular

describe('la respuesta llega con María ya adentro, y no ve nada', () => {
  async function entraMaria(app: App) {
    await ir('/ingreso');
    await llenarIngreso(MARIA.celular, '135790');
    await tocar('Ingresar');
    await avanzar(1000);
    expect(app.getPathname()).toBe('/inicio');
    servidor.pedidos.splice(0);
  }
  async function noVeNada(app: App) {
    await avanzar(1000);
    expect(app.getPathname()).toBe('/inicio');
    nadaQueda(app);
    await ir('/vendedores');
    noDice('ya no puede entrar', 'Maximiliano');
    expect(servidor.delDueno()).toEqual([]);
  }

  it('un código para ella', async () => {
    const app = await enPersona(servidor);
    const soltar = servidor.retener('dar_codigo_a_vendedor');
    await escribir(T.escribeTuPin, PIN);
    await pulsar(T.crearOtro);
    await entraMaria(app);
    soltar({
      status: 201,
      cuerpo: { vendedor: MARIA, codigo: CODIGO, vence: EL_28 + 86_400_000 },
    });
    await noVeNada(app);
  });

  it('que le quitaron el acceso a alguien', async () => {
    const app = await preguntando(servidor);
    const soltar = servidor.retener('quitar_vendedor');
    await pulsar(T.si);
    await entraMaria(app);
    soltar({ status: 200, cuerpo: { ...MARIA, estado: 'sin_acceso' } });
    await noVeNada(app);
  });
});

// ---------------------------------------------------------------- lo que nadie previó

it.each(['900-000-002', '+51 900 000 002', '51900000002'])(
  'un número de la lista escrito así es el mismo, y dice de quién es sin preguntar: %s',
  async (celular) => {
    await agregando(servidor, [MARIA, ROSA]);
    await llenarVendedor({ nombre: 'Otra', celular });
    await pulsar(T.crearCodigo);
    await avanzar(300);
    expect(servidor.de('agregar_vendedor')).toEqual([]);
    await seLee(T.yaEsDe('María'));
  },
);

it.each([
  [`/vendedores/${MARIA.id}?id=${ROSA.id}`, 'María'],
  [`/vendedores/${MARIA.id}?id=1&id=2`, 'María'],
  [`/vendedores/${MARIA.id.toUpperCase()}`, 'María'],
  ['/vendedores/%20', T.noEsta],
  [`/vendedores/${idDeVendedor(99)}?codigo=${CODIGO}&pin=${PIN}`, T.noEsta],
])('un enlace raro no rompe la app ni llena nada: %s', async (ruta, dice) => {
  await abrirComoDueno(servidor, { ruta, vendedores: LOS_VENDEDORES });
  await seLee(dice);
  noDice(T.codigo, 'Rosa', CODIGO);
  if (dice === 'María') expect((await campo(T.escribeTuPin)).props.value).toBe('');
});
