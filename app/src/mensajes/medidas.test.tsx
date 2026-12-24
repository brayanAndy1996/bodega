// Que entre en un celular (spec 012, CA-12 y RNF-09; plan.md, «Pantallas»; docs/diseno 08h, 26e, 15d
// y 31): tocables de 48, letra 14, contraste 4.5 y nada tapado, también con «Necesita internet» y con
// el recuadro de «No se pudo abrir WhatsApp». Las alturas se calculan por lo bajo
// (`ventas/tests/alturas.ts`). Nombres y montos inventados.
import { fireEvent, screen } from 'expo-router/testing-library';
import { Dimensions, FlatList, Linking } from 'react-native';

import { avanzar } from '../acceso/tests/apoyo';
import { CARMEN, CLIENTES } from '../clientes/tests/clientes';
import {
  abrirEn,
  escondidos,
  persona,
  sinInternetDesdeAyer,
} from '../clientes/tests/pantallas';
import { cumpleLosLimites, elTexto, tapados } from '../clientes/tests/pantallas-pagos';
import {
  dejarElegida,
  medidaDe,
  preparar,
  terminar,
  type Todo,
} from '../tiquetera/tests/pantallas';
import { toqueSeco } from '../ventas/tests/anular';
import { yaVendida } from '../ventas/tests/hechas';
import {
  abrirInicio,
  boton,
  confirmar,
  elegir,
  HOY,
  irACobrar,
  pulsar,
  seLee,
  venderDeTodo,
} from '../ventas/tests/pantallas';
import { CO_01_COMPLETO, fiadoA, irA, TIENDA_POR_KILO } from '../ventas/tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);
jest.mock('expo', () =>
  jest.requireActual<typeof import('../tiquetera/tests/expo')>('../tiquetera/tests/expo')
    .expoConTiquetera(),
);

const ENVIAR = 'Enviar detalle por WhatsApp';
const RECORDAR = 'Recordar por WhatsApp';
const SIN_INTERNET = 'WhatsApp y anular necesitan internet';
const NO_SE_ABRIO = 'No se pudo abrir WhatsApp.';
const QUE_REVISAR = 'Revisa que esté instalado en este celular.';

let todo: Todo;
let abrir: jest.SpyInstance;
const antes = Dimensions.get('window');
beforeEach(() => {
  todo = preparar();
  abrir = jest.spyOn(Linking, 'openURL');
  abrir.mockReset().mockResolvedValue(true);
});
afterEach(async () => {
  expect(todo.servidor.violaciones).toEqual([]);
  Dimensions.set({ window: antes });
  todo.servidor.cortado = false;
  await terminar(todo);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const noAbre = () =>
  abrir.mockImplementation((url: string) => Promise.reject(new Error(`No se pudo: ${url}`)));

/** Todo eso se ve sin desplazar y nada lo tapa. */
function seVe(...elementos: Parameters<typeof tapados>) {
  expect(escondidos(...elementos)).toEqual([]);
  expect(tapados(...elementos)).toEqual([]);
}

/** CO-01 hasta «Venta lista», fiada a Carmen o en efectivo. */
async function ventaLista({ fiada, sinInternet }: { fiada: boolean; sinInternet: boolean }) {
  todo.servidor.clientes = CLIENTES;
  await abrirInicio(todo.servidor, TIENDA_POR_KILO);
  await venderDeTodo(...CO_01_COMPLETO);
  await irACobrar();
  if (fiada) {
    await elegir(/^Fiado/);
    await elegir(persona('Sra. Carmen'));
  }
  todo.servidor.cortado = sinInternet;
  if (fiada) {
    await pulsar('Fiar S/ 17.00 a Sra. Carmen');
    await seLee('Venta registrada');
  } else await confirmar();
  if (sinInternet) {
    await avanzar(3500);
    await seLee('Guardada en tu celular', SIN_INTERNET);
  }
}
/** Los botones de «Venta lista», con los nombres que dice el lector. */
const losBotones = (conTiquetera: boolean) =>
  Promise.all(
    [
      'Nueva venta',
      ENVIAR,
      ...(conTiquetera ? ['Imprimir', 'Ir al inicio'] : ['Volver al inicio']),
      'Anular venta',
    ].map(boton),
  );
const elegirTiquetera = (con: boolean) => dejarElegida(con ? {} : null);

describe.each([
  ['con tiquetera', true],
  ['sin tiquetera', false],
])('CA-12 · «Venta lista» a 360 × 640, %s', (_, conTiquetera) => {
  beforeEach(async () => {
    medidaDe(360, 640);
    await elegirTiquetera(conTiquetera);
  });

  it.each([
    ['fiada', true],
    ['en efectivo', false],
  ])('%s, sin internet: el aviso y todos los botones, sin desplazar', async (__, fiada) => {
    await ventaLista({ fiada, sinInternet: true });
    seVe(
      await elTexto(/^Guardada en tu celular/),
      await elTexto(SIN_INTERNET),
      ...(await losBotones(conTiquetera)),
    );
    cumpleLosLimites();
  });

  it.each([
    ['fiada', true],
    ['en efectivo', false],
  ])('%s, si WhatsApp no se abre: el recuadro y todos los botones, sin desplazar', async (__, fiada) => {
    await ventaLista({ fiada, sinInternet: false });
    noAbre();
    await pulsar(ENVIAR);
    seVe(
      await elTexto(NO_SE_ABRIO),
      await elTexto(QUE_REVISAR),
      ...(await losBotones(conTiquetera)),
    );
    cumpleLosLimites();
  });

  it('fiada y con internet: los datos y los botones, sin desplazar', async () => {
    await ventaLista({ fiada: true, sinInternet: false });
    seVe(
      await elTexto(/^Le fiaste a/),
      await elTexto('Ahora debe'),
      ...(await losBotones(conTiquetera)),
    );
    cumpleLosLimites();
  });
});

// Con 750 a 829 de alto, debajo de las filas quedaba entero detrás de los botones (V1). Con más se ve
// donde lo pone el dibujo 08h.
describe('CA-9 · «Venta lista» en un celular mediano: el recuadro se ve al abrir', () => {
  it.each([
    [750, true],
    [800, true],
    [829, true],
    [830, false],
    [844, false],
  ])('a 360 × %i va antes que las filas: %s', async (alto, antesDeLasFilas) => {
    medidaDe(360, alto);
    await elegirTiquetera(true);
    await ventaLista({ fiada: false, sinInternet: false });
    noAbre();
    await pulsar(ENVIAR);
    seVe(await elTexto(NO_SE_ABRIO), await elTexto(QUE_REVISAR), ...(await losBotones(true)));
    const [primero] = screen.getAllByText(/^(No se pudo abrir WhatsApp\.|Hora)$/);
    expect(primero!.props.children === NO_SE_ABRIO).toBe(antesDeLasFilas);
    cumpleLosLimites();
  });
});

describe('plan «Venta lista» · con menos de 750 de alto, una fila con nombres cortos', () => {
  it.each([
    [640, ['WhatsApp', 'Imprimir', 'Inicio']],
    [749, ['WhatsApp', 'Imprimir', 'Inicio']],
    [750, [ENVIAR, 'Imprimir', 'Ir al inicio']],
    [844, [ENVIAR, 'Imprimir', 'Ir al inicio']],
  ])('a 360 × %i se lee %j, y el lector dice los nombres de siempre', async (alto, textos) => {
    medidaDe(360, alto);
    await elegirTiquetera(true);
    await ventaLista({ fiada: false, sinInternet: false });
    for (const texto of textos) expect(screen.getByText(texto)).toBeTruthy();
    await losBotones(true);
    cumpleLosLimites();
  });
});

describe('«Venta» (26e) a 360 × 640', () => {
  async function venta() {
    medidaDe(360, 640);
    await elegirTiquetera(true);
    todo.servidor.clientes = CLIENTES;
    const id = yaVendida(todo.servidor, 1, 1700, CO_01_COMPLETO, { pago: fiadoA(CARMEN), hora: HOY });
    await abrirEn(todo.servidor, `/ventas/${id}`);
    await seLee('Anular venta');
  }
  const losTres = () => Promise.all([ENVIAR, 'Imprimir', 'Anular venta'].map(boton));

  it('sin internet: los tres botones y por qué, sin nada tapado', async () => {
    await venta();
    todo.servidor.cortado = true;
    await avanzar(31_000);
    seVe(...(await losTres()), await elTexto(SIN_INTERNET));
    cumpleLosLimites();
  });

  it('si WhatsApp no se abre: el recuadro y los tres botones, sin nada tapado', async () => {
    await venta();
    noAbre();
    await pulsar(ENVIAR);
    seVe(await elTexto(NO_SE_ABRIO), await elTexto(QUE_REVISAR), ...(await losTres()));
    cumpleLosLimites();
  });
});

describe('«Cuenta» (15d) y la pregunta (31) a 360 × 640', () => {
  const RUTA = `/cuenta/${CARMEN.id}`;
  beforeEach(() => medidaDe(360, 640));

  it('sin internet: los dos botones y «Necesita internet», sin desplazar', async () => {
    await sinInternetDesdeAyer(todo.servidor, { ruta: RUTA });
    await seLee('Te debe');
    seVe(await boton('Registrar pago'), await boton(RECORDAR), await elTexto('Necesita internet'));
    cumpleLosLimites();
  });

  it('si WhatsApp no se abre, el recuadro no queda tapado y la pantalla sube hasta él', async () => {
    const subir = jest
      .spyOn(FlatList.prototype, 'scrollToOffset')
      .mockImplementation(() => {});
    todo.servidor.clientes = CLIENTES;
    await abrirEn(todo.servidor, RUTA);
    await seLee('Te debe');
    irA(HOY);
    noAbre();
    await pulsar(RECORDAR);
    const recuadro = await elTexto(NO_SE_ABRIO);
    await fireEvent(recuadro, 'layout', { nativeEvent: { layout: { x: 0, y: 500, width: 320, height: 68 } } });
    expect(subir).toHaveBeenCalled();
    const [{ offset }] = subir.mock.calls.at(-1) as [{ offset: number }];
    // Sube, pero sin pasarse del recuadro.
    expect(offset).toBeGreaterThan(0);
    expect(offset).toBeLessThanOrEqual(500);
    expect(tapados(recuadro, await elTexto(QUE_REVISAR), await boton(RECORDAR))).toEqual([]);
    cumpleLosLimites();
  });

  it('la pregunta: el motivo, el consejo y los dos botones, sin desplazar', async () => {
    todo.servidor.clientes = CLIENTES;
    await abrirEn(todo.servidor, RUTA);
    await seLee('Te debe');
    irA(Date.parse('2026-12-23T06:00:00-05:00'));
    await toqueSeco(await boton(RECORDAR));
    await seLee('¿Recordarle ahora?');
    seVe(
      await elTexto('¿Recordarle ahora?'),
      await elTexto('Todavía no son las 7 de la mañana.'),
      await elTexto('Es un horario restringido para cobrar.'),
      await elTexto(/^Mejor recuérdale/),
      await boton('Recordarle ahora'),
      await boton('Mejor después'),
    );
    cumpleLosLimites();
  });
});
