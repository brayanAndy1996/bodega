// Lo que se apaga y lo que sigue, pantalla por pantalla (spec 022, CA-14; contrato/valores.md, «La app en «Solo
// ver»», segunda tabla; docs/diseno 09i, 10h, 15e y 26f). El botón queda a la vista y apagado, con una línea por
// pantalla. Los formularios, en `formularios.test.tsx`; «Inicio» y «Escanear», en `tarjeta.test.tsx`.
import { fireEvent } from 'expo-router/testing-library';

import { avanzar, prepararCelular } from '../acceso/tests/apoyo';
import { AL_DIA, VENCIDA } from '../acceso/tests/plan';
import { CARMEN, CLIENTES } from '../clientes/tests/clientes';
import { TEXTO_011 } from '../clientes/tests/pantallas-pagos';
import { losGastos } from '../gastos/tests/apoyo';
import { cerrarApp } from '../productos/tests/catalogo';
import { noDice, TEXTO_009 } from '../ventas/tests/anular';
import { yaVendida } from '../ventas/tests/hechas';
import { unaMarcada } from '../ventas/tests/marcadas';
import { boton, botones, cobrando, confirmar, HOY, pulsar, seLee } from '../ventas/tests/pantallas';
import { apagado, hayCasilla, idDeVenta } from '../ventas/tests/sin-senal';
import { efectivo, irA, LECHE, TIENDA_POR_KILO, VELA } from '../ventas/tests/ventas';
import { abrir, abrirVencida, enterarse, T, veces } from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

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

type Pantalla = {
  ruta: string;
  /** Lo que hace falta en el servidor, y cómo se llega si no basta la ruta. */
  antes?: () => void;
  llegar?: () => Promise<unknown>;
  apagados: (string | RegExp)[];
  /** Lo que se sigue tocando. */
  siguen: (string | RegExp)[];
  /** Lo que sin internet no se dice, porque va la otra línea. */
  noDiga?: string[];
  /** Con una hoja encima, la de atrás también la lleva. */
  conHoja?: true;
};

const venderLeche = () =>
  void yaVendida(servidor, 1, 450, [[LECHE, 1]], { hora: HOY - 60_000, pago: efectivo(500) });

const PANTALLAS: Record<string, Pantalla> = {
  Productos: {
    ruta: '/productos',
    apagados: ['Producto nuevo'],
    siguen: ['Etiquetas', 'Todos', /^Leche Gloria 400 g/],
  },
  'Productos, sin ninguno': {
    ruta: '/productos',
    antes: () => (servidor.productos = []),
    apagados: ['Producto nuevo', 'Agregar producto'],
    siguen: ['Etiquetas'],
  },
  'Detalle de uno contado': {
    ruta: `/producto/${LECHE.id}`,
    antes: () => servidor.ponerCosto(LECHE.id, 4200, 10),
    apagados: ['Editar producto', 'Llegó más', 'Corregir'],
    siguen: ['Volver', 'Imprimir etiqueta'],
  },
  'Detalle de uno sin contar': {
    ruta: `/producto/${VELA.id}`,
    apagados: ['Editar producto', 'Llegó más', 'Contar'],
    siguen: ['Volver', 'Imprimir etiqueta'],
  },
  Fiados: {
    ruta: '/fiados',
    antes: () => (servidor.clientes = CLIENTES),
    apagados: ['Cliente nuevo'],
    siguen: [/^Sra\. Carmen,/],
  },
  'Fiados, sin clientes': {
    ruta: '/fiados',
    apagados: ['Cliente nuevo', 'Agregar cliente'],
    siguen: [],
  },
  Cuenta: {
    ruta: `/cuenta/${CARMEN.id}`,
    antes: () => (servidor.clientes = CLIENTES),
    apagados: ['Registrar pago', 'Corregir a Sra. Carmen'],
    siguen: ['Recordar por WhatsApp', 'Volver'],
  },
  Pago: {
    ruta: `/cuenta/${CARMEN.id}`,
    antes: () => {
      servidor.clientes = [{ ...CARMEN, deuda: 0, ultima_vez: null }];
      servidor.otroCelularFia(CARMEN.id, 2250, HOY - 7_200_000);
      servidor.otroCelularPaga(CARMEN.id, 1000, 'efectivo', HOY - 3_600_000);
    },
    llegar: () => pulsar(/^Pagó en efectivo/),
    apagados: ['Anular pago'],
    siguen: ['Cerrar'],
    noDiga: [TEXTO_011.paraAnular],
    conHoja: true,
  },
  Venta: {
    ruta: `/ventas/${idDeVenta(1)}`,
    antes: venderLeche,
    apagados: ['Anular venta'],
    siguen: ['Enviar detalle por WhatsApp', 'Volver'],
    noDiga: [TEXTO_009.anularSinInternet],
  },
  Gastos: {
    ruta: '/gastos',
    antes: () => (servidor.gastos = losGastos()),
    apagados: ['Anotar gasto', /^Quitar Bolsas,/],
    siguen: ['Mes anterior', 'Volver'],
    noDiga: ['Necesita internet'],
  },
};
const CADA_UNA = Object.entries(PANTALLAS);
const TODOS = TIENDA_POR_KILO;

async function llegarA({ ruta, antes, llegar }: Pantalla, vencida: boolean) {
  servidor.productos = TODOS;
  antes?.();
  // `abrir` pone la lista: la de esa pantalla puede ser otra, o haber cambiado con lo vendido.
  const lista = servidor.productos as typeof TODOS;
  const app = await (vencida ? abrirVencida : abrir)(servidor, ruta, lista);
  await llegar?.();
  await avanzar(300);
  return app;
}
const estanApagados = async (nombres: (string | RegExp)[]) => {
  const como: [string, boolean][] = [];
  for (const nombre of nombres) {
    const { props } = await boton(nombre);
    const estado = props.accessibilityState as { disabled?: boolean } | undefined;
    como.push([String(nombre), Boolean(estado?.disabled ?? props['aria-disabled'])]);
  }
  return como;
};
const todos = (nombres: (string | RegExp)[], como: boolean) =>
  nombres.map((nombre) => [String(nombre), como]);

describe.each(CADA_UNA)('CA-14 · %s', (_, pantalla) => {
  const { apagados, siguen, noDiga = [], conHoja } = pantalla;

  it('abierta en «Solo ver»: a la vista y apagado, con una sola línea; lo demás sigue', async () => {
    const app = await llegarA(pantalla, true);
    expect(await estanApagados(apagados)).toEqual(todos(apagados, true));
    if (conHoja) await seLee(T.noSeAnota);
    else expect(veces(T.noSeAnota)).toBe(1);
    expect(await estanApagados(siguen)).toEqual(todos(siguen, false));
    // Tocarlo no hace nada.
    const donde = app.getPathname();
    for (const nombre of apagados) await fireEvent.press(await boton(nombre));
    await avanzar(300);
    expect(app.getPathname()).toBe(donde);
  });

  it('se apaga sola al vencer y vuelve sola al activar', async () => {
    await llegarA(pantalla, false);
    expect(await estanApagados(apagados)).toEqual(todos(apagados, false));
    noDice(T.noSeAnota);
    servidor.vence(VENCIDA);
    await enterarse();
    expect(await estanApagados(apagados)).toEqual(todos(apagados, true));
    await seLee(T.noSeAnota);
    servidor.activan(AL_DIA);
    await enterarse();
    expect(await estanApagados(apagados)).toEqual(todos(apagados, false));
    noDice(T.noSeAnota);
  });

  it('también sin internet: esa línea, y no la de internet', async () => {
    await llegarA(pantalla, true);
    servidor.cortado = true;
    await enterarse();
    await seLee(T.noSeAnota);
    if (!conHoja) expect(veces(T.noSeAnota)).toBe(1);
    noDice(...noDiga);
    expect(await estanApagados(apagados)).toEqual(todos(apagados, true));
  });
});

/** Una leche recién cobrada, en «Venta registrada». */
async function recienCobrada() {
  const app = await abrir(servidor);
  await cobrando([LECHE, 1]);
  await confirmar();
  expect(app.getPathname()).toBe('/venta-lista');
  return app;
}

describe('CA-14 · Venta lista', () => {
  const ANULAR = 'Anular venta';

  it('se apaga al vencer, con una sola línea, y vuelve al activar; «Enviar» y «Nueva venta» siguen', async () => {
    const app = await recienCobrada();
    expect(apagado(ANULAR)).toBe(false);
    noDice(T.noSeAnota);
    servidor.vence(VENCIDA);
    await enterarse();
    expect(apagado(ANULAR)).toBe(true);
    expect(veces(T.noSeAnota)).toBe(1);
    for (const sigue of ['Enviar detalle por WhatsApp', 'Nueva venta', 'Volver al inicio']) {
      expect([sigue, apagado(sigue)]).toEqual([sigue, false]);
    }
    await fireEvent.press(await boton(ANULAR));
    await avanzar(300);
    expect(app.getPathname()).toBe('/venta-lista');
    servidor.activan(AL_DIA);
    await enterarse();
    expect(apagado(ANULAR)).toBe(false);
    noDice(T.noSeAnota);
  });

  it('sin internet, esa línea una sola vez', async () => {
    await recienCobrada();
    servidor.vence(VENCIDA);
    await enterarse();
    servidor.cortado = true;
    await enterarse();
    expect(apagado(ANULAR)).toBe(true);
    expect(veces(T.noSeAnota)).toBe(1);
  });
});

describe.each<[string, () => Promise<unknown>]>([
  ['Venta', () => llegarA(PANTALLAS.Venta!, false)],
  ['Venta lista', recienCobrada],
])('CA-14 · %s: qué necesita internet', (_, llegar) => {
  const LAS_DOS = 'WhatsApp y anular necesitan internet';
  const SOLO_WHATSAPP = 'WhatsApp necesita internet';
  const lineas = () => [T.noSeAnota, SOLO_WHATSAPP, LAS_DOS].map(veces);

  it('en «Solo ver», con internet solo la suya; sin internet, además la de WhatsApp', async () => {
    await llegar();
    servidor.vence(VENCIDA);
    await enterarse();
    expect(lineas()).toEqual([1, 0, 0]);
    servidor.cortado = true;
    await enterarse();
    expect(lineas()).toEqual([1, 1, 0]);
    expect(apagado('Enviar detalle por WhatsApp')).toBe(true);
    expect(apagado('Anular venta')).toBe(true);
    // Al volver la señal ya activada, ninguna.
    servidor.cortado = false;
    servidor.activan(AL_DIA);
    await enterarse();
    expect(lineas()).toEqual([0, 0, 0]);
  });

  it('sin «Solo ver» y sin internet, como hoy', async () => {
    await llegar();
    servidor.cortado = true;
    await enterarse();
    expect(lineas()).toEqual([0, 0, 1]);
  });
});

describe('CA-14 · lo que sigue', () => {
  it('«Productos»: se busca y se abre un producto', async () => {
    const app = await llegarA(PANTALLAS.Productos!, true);
    await seLee(T.noSeAnota);
    expect(hayCasilla('Buscar por nombre o código')).toBe(1);
    await pulsar(/^Leche Gloria 400 g/);
    expect(app.getPathname()).toBe(`/producto/${LECHE.id}`);
  });

  it('«Fiados»: se busca y se abre una cuenta', async () => {
    const app = await llegarA(PANTALLAS.Fiados!, true);
    await seLee(T.noSeAnota);
    expect(hayCasilla('Buscar cliente')).toBe(1);
    await pulsar(/^Sra\. Carmen,/);
    expect(app.getPathname()).toBe(`/cuenta/${CARMEN.id}`);
  });

  it('«Ya la revisé» en «Ventas por revisar»: es mirar, no anotar', async () => {
    servidor.marcadas = [unaMarcada(1, {}, [{ motivo: 'en_solo_ver' }])];
    await abrirVencida(servidor, '/marcadas');
    await seLee(T.marcada);
    await pulsar('Ya la revisé');
    await avanzar(300);
    expect(servidor.revisiones()).toEqual([1]);
    noDice(T.noSeAnota);
  });

  it('«Ajustes»: nada se apaga', async () => {
    await abrirVencida(servidor, '/ajustes');
    await seLee('Negocio, hasta el 6 de febrero');
    for (const fila of ['Mi plan', 'Tamaño de etiquetas', 'Cambiar mi PIN', 'Celulares con tu cuenta', 'Salir']) {
      expect([fila, apagado(fila)]).toEqual([fila, false]);
    }
    noDice(T.noSeAnota);
  });

  it('vale igual para quien no es el dueño', async () => {
    servidor.esVendedor = true;
    await llegarA(PANTALLAS['Detalle de uno contado']!, true);
    expect(botones('Llegó más')).toHaveLength(1);
    expect(apagado('Llegó más')).toBe(true);
    expect(veces(T.noSeAnota)).toBe(1);
  });
});
