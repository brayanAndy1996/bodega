// CA-18 (spec 023) · «Salir» y «Ventas por enviar», caso por caso (contrato/valores.md, «“Salir” y “Ventas por
// enviar”»): el aviso que queda viejo, la venta que vuelve a la cola, cómo le fue al último intento y la lista
// larga en la versión web. Con `todas` o sin él, en `vendedores/mismo-celular.test.tsx`.
import { StyleSheet } from 'react-native';
import type { TestInstance } from 'test-renderer';

import {
  aLaVista,
  almacen,
  avanzar,
  avisos,
  prepararCelular,
} from '../acceso/tests/apoyo';
import { color, espacio } from '../diseno';
import { cerrarApp } from '../productos/tests/catalogo';
import { colorDe, ROJO } from '../productos/tests/stock';
import { filasDeCola } from './tests/archivos';
import { boton, botones, pulsar, seLee } from './tests/pantallas';
import {
  colaDe,
  conSenal,
  idDeVenta,
  noAceptada,
  sinSenal,
  TEXTO_007 as T,
  tresVentas,
} from './tests/sin-senal';
import { hayBoton, noDice } from './tests/anular';
import { GASEOSA, irA } from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

/** El martes 22 a las 10:42 a. m. en Lima. */
const HOY = Date.parse('2026-12-22T15:42:00Z');
/** El de la 007. */
const AVISO =
  'Hay ventas que todavía no se enviaron. Si sales, se enviarán solas cuando haya internet. No borres la app. Toca «Salir» otra vez para salir.';
const YA = 'Ya se enviaron. Toca «Salir» para salir.';

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(HOY);
  servidor = prepararCelular();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const trabar = (...cuales: number[]) => cuales.forEach((n) => servidor.trabadas.add(idDeVenta(n)));
const salidas = () => servidor.de('salir').length;
const tocarSalir = async () => {
  await pulsar('Salir');
  await avanzar(4000);
};

describe('el aviso de «Salir»', () => {
  /** En «Ajustes», con el aviso puesto por las tres que faltan. */
  async function conAviso(cola = tresVentas(HOY)) {
    trabar(1, 2, 3);
    const app = await conSenal(servidor, HOY, { cola }, '/ajustes');
    await tocarSalir();
    await seLee(AVISO);
    expect(salidas()).toBe(0);
    return app;
  }

  it('si enseguida entran todas, cambia en verde; «Salir» sale con un toque', async () => {
    const app = await conAviso();
    servidor.trabadas.clear();
    await avanzar(31_000);
    expect(servidor.ventas()).toHaveLength(3);
    await seLee(YA);
    noDice(AVISO, 'todavía no se enviaron');
    expect(avisos()).toEqual([YA]);
    expect([colorDe(YA), colorDe(YA) === ROJO]).toEqual([color.verde, false]);
    // No sale sola: lo decide la persona.
    expect([app.getPathname(), salidas()]).toEqual(['/ajustes', 0]);
    await tocarSalir();
    expect([app.getPathname(), salidas()]).toEqual(['/', 1]);
  });

  it('si solo entran algunas, el aviso sigue, y el segundo toque sale', async () => {
    const app = await conAviso();
    servidor.trabadas.delete(idDeVenta(1));
    // Las que fallaron se prueban de a una.
    await avanzar(121_000);
    expect(servidor.ventas()).toHaveLength(1);
    await seLee(AVISO);
    noDice(YA);
    await tocarSalir();
    expect([app.getPathname(), salidas()]).toEqual(['/', 1]);
    expect(filasDeCola().map((f) => f.id).sort()).toEqual([2, 3].map(idDeVenta));
  });

  it('otra vuelve a la cola con «Probar otra vez»: avisa de nuevo, y recién después sale', async () => {
    const app = await conAviso([...tresVentas(HOY), noAceptada(4, HOY)]);
    trabar(4);
    await pulsar('Ventas que no entraron a tus cuentas');
    await pulsar('Probar otra vez');
    await avanzar(1000);
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/ajustes');
    await tocarSalir();
    await seLee(AVISO);
    expect([app.getPathname(), salidas()]).toEqual(['/ajustes', 0]);
    expect(almacen.has('sesion')).toBe(true);
    // Ya estaban todas en el aviso.
    await tocarSalir();
    expect([app.getPathname(), salidas()]).toEqual(['/', 1]);
    expect(filasDeCola()).toHaveLength(4);
  });

  it('la que vuelve también entra: queda lo de las que ya estaban, y el segundo toque sale', async () => {
    const app = await conAviso([...tresVentas(HOY), noAceptada(4, HOY)]);
    await pulsar('Ventas que no entraron a tus cuentas');
    await pulsar('Probar otra vez');
    await avanzar(1000);
    await pulsar('Volver');
    await tocarSalir();
    expect([app.getPathname(), salidas()]).toEqual(['/', 1]);
  });

  it('entraron todas y después vuelve una a la cola: con «Salir» avisa', async () => {
    const app = await conAviso([...tresVentas(HOY), noAceptada(4, HOY)]);
    servidor.trabadas.clear();
    await avanzar(31_000);
    await seLee(YA);
    trabar(4);
    await pulsar('Ventas que no entraron a tus cuentas');
    await pulsar('Probar otra vez');
    await avanzar(1000);
    await pulsar('Volver');
    noDice(YA);
    await tocarSalir();
    await seLee(AVISO);
    expect([app.getPathname(), salidas()]).toEqual(['/ajustes', 0]);
  });
});

describe('«Enviar ahora» con sesión: dice cómo le fue al último intento', () => {
  it('sin red, y después la app prueba sola y el servidor no puede recibirlas', async () => {
    await sinSenal(servidor, HOY, { cola: tresVentas(HOY) }, '/por-enviar');
    await pulsar('Enviar ahora');
    await seLee(T.todaviaNo);
    trabar(1, 2, 3);
    servidor.cortado = false;
    await avanzar(31_000);
    await seLee(T.trabada, T.noTodas, 'Faltan enviar 3 ventas');
    noDice(T.todaviaNo);
  });

  it('al revés: el servidor no pudo, y ahora no hay red', async () => {
    trabar(1, 2, 3);
    await conSenal(servidor, HOY, { cola: tresVentas(HOY) }, '/por-enviar');
    await pulsar('Enviar ahora');
    await avanzar(1000);
    await seLee(T.noTodas);
    // La señal va y viene: la lista baja y ninguna venta llega.
    servidor.responder('vender', ...Array.from({ length: 20 }, () => 'sin_conexion' as const));
    await avanzar(61_000);
    await seLee(T.todaviaNo);
    noDice(T.noTodas);
  });

  it('entran algunas sin tocar nada: baja el número y dice que la app sigue probando', async () => {
    await sinSenal(servidor, HOY, { cola: tresVentas(HOY) }, '/por-enviar');
    await pulsar('Enviar ahora');
    await seLee(T.todaviaNo);
    trabar(2);
    servidor.cortado = false;
    await avanzar(31_000);
    await seLee('Falta enviar 1 venta', T.noTodas);
    noDice(T.todaviaNo);
  });

  it('sin tocar nada no dice nada debajo del botón', async () => {
    await sinSenal(servidor, HOY, { cola: tresVentas(HOY) }, '/por-enviar');
    await avanzar(61_000);
    await boton('Enviar ahora');
    noDice(T.todaviaNo, T.noTodas);
  });
});

describe('la lista de 500', () => {
  const plano = (estilo: unknown) =>
    (StyleSheet.flatten(estilo as never) ?? {}) as Record<string, unknown>;
  /** La lista a la vista: lo que se desplaza y pinta por partes. */
  const laLista = () => aLaVista().find((e) => typeof e.props.onEndReached !== 'undefined' || e.props.data)!;

  it('el espacio va entre filas y no en la lista: en la versión web `gap` descuadra su alto', async () => {
    await sinSenal(servidor, HOY, { cola: colaDe(500, GASEOSA, HOY) }, '/por-enviar');
    await seLee('Faltan enviar 500 ventas');
    const lista = laLista();
    const { gap, rowGap } = plano(lista.props.contentContainerStyle);
    expect([gap ?? 0, rowGap ?? 0]).toEqual([0, 0]);
    // Y las filas siguen separadas.
    const [una, otra] = botones(/S\/\s3\.00\s·\sYape/);
    expect(separacion(lista, una!, otra!)).toBe(espacio.entre);
    expect(hayBoton('Enviar ahora')).toBe(true);
  });

  /** Lo que hay entre esas dos filas, que van seguidas: un separador de alto fijo, o el margen de una. */
  function separacion(lista: TestInstance, una: TestInstance, otra: TestInstance): number {
    const orden: TestInstance[] = [];
    const andar = (e: TestInstance) => {
      orden.push(e);
      // Lo de adentro de la primera fila no la separa de la otra.
      for (const h of e === una ? [] : e.children) if (typeof h !== 'string') andar(h);
    };
    andar(lista);
    const medio = orden.slice(orden.indexOf(una) + 1, orden.indexOf(otra));
    const altos = medio.flatMap((e) => {
      const { height, marginTop } = plano(e.props.style);
      return [e.children.length === 0 ? height : 0, marginTop];
    });
    const deAntes: unknown[] = [];
    for (let e: TestInstance | null = una; e && e !== lista; e = e.parent) {
      // Hasta lo que las contiene a las dos.
      if (orden.indexOf(e) < orden.indexOf(una) && contiene(e, otra)) break;
      deAntes.push(plano(e.props.style).marginBottom);
    }
    return [...altos, ...deAntes].reduce<number>((a, v) => a + (typeof v === 'number' ? v : 0), 0);
  }
  const contiene = (e: TestInstance, buscado: TestInstance): boolean =>
    e === buscado || e.children.some((h) => typeof h !== 'string' && contiene(h, buscado));
});
