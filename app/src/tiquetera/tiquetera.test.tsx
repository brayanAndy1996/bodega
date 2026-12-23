// 27 «Tiquetera»: elegir y probar (spec 028, CA-9, CA-10, CA-11, CA-14, CA-16, CA-19 y CA-22;
// plan.md, «Pantallas»; docs/diseno/pantallas/27-*).
import { screen, waitFor } from 'expo-router/testing-library';

import {
  almacen,
  avanzar,
  cambiarEstado,
  fallas,
  nombresTocables,
} from '../acceso/tests/apoyo';
import { dice, diceEnOrden, noDice, nombresEnOrden } from '../ventas/tests/anular';
import {
  arrancar,
  boton,
  botones,
  elegir,
  HOY,
  marcada,
  opcion,
  opciones,
  pulsar,
} from '../ventas/tests/pantallas';
import {
  alto,
  BOTONES_DE_FALLA,
  CONECTAR,
  dejarElegida,
  encendida,
  guardarSesion,
  imprimiendo,
  irATiquetera,
  llave,
  papel,
  preparar,
  seDice,
  SI_NO_SALE,
  terminar,
  TEXTO,
  tocarLlave,
  type Todo,
} from './tests/pantallas';
import { DIRECCION, ELEGIDA, muchoDespues } from './tests/tiquetera';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);
jest.mock('expo', () =>
  jest.requireActual<typeof import('./tests/expo')>('./tests/expo').expoConTiquetera(),
);

let todo: Todo;
beforeEach(() => {
  todo = preparar();
});
afterEach(async () => {
  expect(todo.servidor.violaciones).toEqual([]);
  await terminar(todo);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const guardada = (): unknown => JSON.parse(almacen.get('tiquetera') ?? 'null') as unknown;

type Unida = { direccion: string; nombre: string; impresora: boolean };
const OTRA = '66:77:88:99:AA:BB';
const PARLANTE: Unida = { direccion: OTRA, nombre: 'Parlante de la sala', impresora: false };
const IMPRESORA: Unida = { direccion: DIRECCION, nombre: 'Impresora 58', impresora: true };
const SIN_NOMBRE: Unida = { direccion: 'CC:DD:EE:FF:00:11', nombre: '', impresora: false };

/** Lo que está unido al Bluetooth del celular. */
const unidas = (...aparatos: Unida[]) => {
  todo.bluetooth.modulo.unidas = () => Promise.resolve(aparatos);
};

const volverALaApp = async () => {
  await cambiarEstado('background');
  await cambiarEstado('active');
  await avanzar(500);
};

const LA_PRUEBA = [
  '        Bodega inventada  [negrita]',
  '      Esto es una prueba.',
  '--------------------------------',
  '1  ¿Compró maíz, piña y café?',
  '2  ¿Compró maíz, piña y café?',
  '3   Compro maiz, pina y cafe?',
  '--------------------------------',
];

async function probar() {
  await pulsar('Imprimir una prueba');
  await avanzar(3000);
}

/** El botón del número de las letras. */
const numero = (n: number) => opcion(new RegExp(`^${n}$`));

describe('CA-9 · elegir', () => {
  it('muestra los tres pasos y lo unido al Bluetooth, primero lo que dice ser impresora', async () => {
    unidas(PARLANTE, IMPRESORA, SIN_NOMBRE);
    await irATiquetera(todo);
    await seDice(TEXTO.cual);
    diceEnOrden(TEXTO.paso1, TEXTO.paso2, TEXTO.paso3, 'Abrir el Bluetooth', TEXTO.cual);
    expect(nombresEnOrden()).toEqual([
      'Volver',
      'Abrir el Bluetooth',
      'Impresora 58',
      'Parlante de la sala',
      'Sin nombre',
    ]);
    noDice('ticket', TEXTO.ancho);
  });

  it('«Abrir el Bluetooth» abre los ajustes de Bluetooth del celular', async () => {
    await irATiquetera(todo);
    await pulsar('Abrir el Bluetooth');
    expect(todo.celular.intento).toHaveBeenCalledTimes(1);
    expect(todo.celular.intento.mock.calls[0]![0]).toBe('android.settings.BLUETOOTH_SETTINGS');
    expect(todo.celular.ajustes).not.toHaveBeenCalled();
  });

  it('si el celular no abre el Bluetooth, abre los ajustes', async () => {
    todo.celular.intento.mockRejectedValue(new Error('No se puede'));
    await irATiquetera(todo);
    await pulsar('Abrir el Bluetooth');
    expect(todo.celular.ajustes).toHaveBeenCalledTimes(1);
  });

  it('la lista se rehace al volver a la app', async () => {
    unidas();
    await irATiquetera(todo);
    await seDice(TEXTO.ninguna);
    expect(botones('Impresora 58')).toHaveLength(0);
    expect(botones('Abrir el Bluetooth')).toHaveLength(1);
    unidas(IMPRESORA);
    await volverALaApp();
    await boton('Impresora 58');
    noDice(TEXTO.ninguna);
  });

  it('tocar una la guarda con papel angosto, letras 1 y sin imprimir siempre', async () => {
    await irATiquetera(todo);
    await pulsar('Impresora 58');
    expect(guardada()).toEqual(ELEGIDA);
    await seDice('Tu tiquetera', 'Impresora 58', TEXTO.ancho, TEXTO.siempre, TEXTO.leyenda);
    dice('Angosto', '58 mm', 'Ancho', '80 mm', 'Imprimir siempre al cobrar');
    for (const nombre of ['Cambiar', 'Imprimir una prueba', 'Quitar la tiquetera']) {
      await boton(nombre);
    }
    expect(marcada(await opcion(/^Angosto/))).toBe(true);
    expect(marcada(await opcion(/^Ancho\b/))).toBe(false);
    // CA-13: apagado al elegir.
    expect(encendida(await llave())).toBe(false);
    expect(todo.bluetooth.envios).toHaveLength(0);
  });

  it('al elegir otra vuelve a angosto y letras 1, y «siempre» queda como estaba', async () => {
    await dejarElegida({ ancho: 48, letras: 3, siempre: true });
    unidas(IMPRESORA, { ...PARLANTE, nombre: 'Impresora 80' });
    await irATiquetera(todo);
    await pulsar('Cambiar');
    await seDice(TEXTO.cual);
    await pulsar('Impresora 80');
    expect(guardada()).toEqual({
      direccion: OTRA,
      nombre: 'Impresora 80',
      ancho: 32,
      letras: 1,
      siempre: true,
    });
    expect(encendida(await llave())).toBe(true);
  });

  it('el ancho y la llave se guardan al tocarlos', async () => {
    await dejarElegida();
    await irATiquetera(todo);
    await elegir(/^Ancho\b/);
    await avanzar(200);
    expect(guardada()).toEqual({ ...ELEGIDA, ancho: 48 });
    expect(marcada(await opcion(/^Ancho\b/))).toBe(true);
    expect(marcada(await opcion(/^Angosto/))).toBe(false);

    await tocarLlave();
    expect(guardada()).toEqual({ ...ELEGIDA, ancho: 48, siempre: true });
    expect(encendida(await llave())).toBe(true);

    await elegir(/^Angosto/);
    await tocarLlave();
    expect(guardada()).toEqual(ELEGIDA);
    noDice(TEXTO.noGuardo);
  });

  it.each([
    ['el ancho', () => elegir(/^Ancho\b/)],
    ['la llave', tocarLlave],
  ])('si el celular no puede guardar %s, lo dice y queda como estaba', async (_, tocar) => {
    await dejarElegida();
    await irATiquetera(todo);
    await boton('Imprimir una prueba');
    fallas.guardar.add('tiquetera');
    await tocar();
    await avanzar(300);
    await seDice(TEXTO.noGuardo);
    expect(guardada()).toEqual(ELEGIDA);
    expect(marcada(await opcion(/^Angosto/))).toBe(true);
    expect(encendida(await llave())).toBe(false);
  });

  it('«Quitar la tiquetera» no pregunta y vuelve a la lista', async () => {
    await dejarElegida();
    await irATiquetera(todo);
    await pulsar('Quitar la tiquetera');
    await seDice(TEXTO.cual);
    expect(guardada()).toBeNull();
    expect(botones('Imprimir una prueba')).toHaveLength(0);
  });
});

describe('CA-9 y CA-12 · lo que se muestra en lugar de la lista', () => {
  it('sin Bluetooth en el celular, reemplaza todo', async () => {
    todo.bluetooth.modulo.bluetooth = () => 'no_hay';
    await irATiquetera(todo);
    await seDice(TEXTO.sinBluetooth);
    noDice(TEXTO.paso1, TEXTO.cual);
    expect(botones('Abrir el Bluetooth')).toHaveLength(0);
    expect(botones('Impresora 58')).toHaveLength(0);
    expect(botones('Volver').length).toBeGreaterThan(0);
  });

  it('con el Bluetooth apagado lo dice, con «Abrir el Bluetooth» una sola vez', async () => {
    todo.bluetooth.pasa = 'apagado';
    await irATiquetera(todo);
    await seDice(TEXTO.apagado, TEXTO.paso1, TEXTO.cual);
    expect(botones('Abrir el Bluetooth')).toHaveLength(1);
    expect(botones('Impresora 58')).toHaveLength(0);
    await pulsar('Abrir el Bluetooth');
    expect(todo.celular.intento.mock.calls[0]![0]).toBe('android.settings.BLUETOOTH_SETTINGS');
  });

  it('sin permiso y además apagado, primero se pide el permiso', async () => {
    todo.bluetooth.pasa = 'sin_permiso';
    todo.bluetooth.modulo.bluetooth = () => 'apagado';
    await irATiquetera(todo);
    await seDice(TEXTO.faltaPermiso);
    await boton('Dar permiso');
    noDice(TEXTO.apagado);
  });
});

describe.each([
  ['Android 12', 31],
  ['Android 16', 36],
])('CA-11 · en %s', (_, version) => {
  beforeEach(() => {
    jest.restoreAllMocks();
    todo = preparar(version);
    todo.bluetooth.pasa = 'sin_permiso';
  });

  it('pide el permiso al tocar «Dar permiso», y no antes', async () => {
    await irATiquetera(todo);
    await seDice(TEXTO.faltaPermiso, TEXTO.cual);
    await muchoDespues();
    expect(todo.celular.pedidos()).toEqual([]);
    await pulsar('Dar permiso');
    expect(todo.celular.pedidos()).toEqual([CONECTAR]);
    await boton('Impresora 58');
    noDice(TEXTO.faltaPermiso);
  });

  it('negado, lo dice y vuelve a ofrecerlo', async () => {
    todo.celular.respuesta = 'denied';
    await irATiquetera(todo);
    await pulsar('Dar permiso');
    await seDice(TEXTO.faltaPermiso);
    await pulsar('Dar permiso');
    expect(todo.celular.pedidos()).toEqual([CONECTAR, CONECTAR]);
    expect(botones('Impresora 58')).toHaveLength(0);
  });

  it('negado para siempre, abre los ajustes; y al volver con el permiso sale la lista', async () => {
    todo.celular.respuesta = 'never_ask_again';
    await irATiquetera(todo);
    await pulsar('Dar permiso');
    await seDice(TEXTO.negado);
    expect(botones('Dar permiso')).toHaveLength(0);
    await pulsar('Abrir los ajustes');
    expect(todo.celular.ajustes).toHaveBeenCalledTimes(1);
    expect(todo.celular.pedidos()).toEqual([CONECTAR]);
    todo.bluetooth.pasa = 'contesta';
    await volverALaApp();
    await boton('Impresora 58');
    noDice(TEXTO.negado);
  });
});

describe('CA-11 · en Android 11', () => {
  it('no pide nada: sale la lista y se elige', async () => {
    jest.restoreAllMocks();
    todo = preparar(30);
    await irATiquetera(todo);
    await pulsar('Impresora 58');
    await seDice(TEXTO.ancho);
    expect(todo.celular.pedidos()).toEqual([]);
  });
});

describe('CA-10 · imprimir una prueba', () => {
  beforeEach(() => dejarElegida());

  it('saca los tres renglones numerados, con el nombre de la bodega de la sesión', async () => {
    await irATiquetera(todo);
    await pulsar('Imprimir una prueba');
    const ocupado = await boton(TEXTO.imprimiendo);
    expect(imprimiendo(ocupado)).toEqual({ apagado: true, ocupado: true });
    await avanzar(3000);
    expect(todo.bluetooth.envios).toHaveLength(1);
    expect(papel(todo.bluetooth)).toEqual(LA_PRUEBA);
    await boton('Imprimir una prueba');
  });

  it('después pregunta qué número se lee mejor, con el que está en uso marcado', async () => {
    await irATiquetera(todo);
    await seDice(TEXTO.ancho);
    noDice(TEXTO.mira);
    await probar();
    await seDice(TEXTO.mira, TEXTO.tieneQueDecir, TEXTO.raya);
    diceEnOrden(TEXTO.mira, TEXTO.ancho);
    expect(marcada(await numero(1))).toBe(true);
    expect(marcada(await numero(2))).toBe(false);
    expect(marcada(await numero(3))).toBe(false);
    for (const n of [1, 2, 3]) expect(alto(await numero(n))).toBeGreaterThanOrEqual(64);
    noDice(TEXTO.listo);
  });

  it.each([2, 3, 1])('tocar el %i deja esas letras', async (n) => {
    await irATiquetera(todo);
    await probar();
    await elegir(new RegExp(`^${n}$`));
    await avanzar(200);
    expect(guardada()).toEqual({ ...ELEGIDA, letras: n });
    await seDice(TEXTO.listo);
    expect(marcada(await numero(n))).toBe(true);
    expect([1, 2, 3].flatMap((otro) => opciones(new RegExp(`^${otro}$`)).filter(marcada)))
      .toHaveLength(1);
  });

  it('CA-15 · dos toques seguidos sacan una sola prueba', async () => {
    await irATiquetera(todo);
    await pulsar('Imprimir una prueba');
    await pulsar(TEXTO.imprimiendo).catch(() => {});
    await muchoDespues();
    expect(todo.bluetooth.envios).toHaveLength(1);
  });

  it.each(SI_NO_SALE)('si falla con «%s», lo dice sin hablar de ninguna venta', async (falla, texto, conBoton) => {
    await irATiquetera(todo);
    await boton('Imprimir una prueba');
    todo.bluetooth.pasa = falla;
    await probar();
    await seDice(TEXTO.noSePudo, texto);
    noDice(TEXTO.guardada, TEXTO.mira);
    for (const nombre of BOTONES_DE_FALLA) {
      expect(botones(nombre).length > 0).toBe(nombre === conBoton);
    }
    await muchoDespues();
    expect(todo.bluetooth.envios).toHaveLength(1);
    await boton('Imprimir una prueba');
  });

  it('CA-16 · si el módulo no contesta, la app lo da por cortado', async () => {
    await irATiquetera(todo);
    await boton('Imprimir una prueba');
    todo.bluetooth.pasa = 'colgada';
    await pulsar('Imprimir una prueba');
    await avanzar(19_000);
    await boton(TEXTO.imprimiendo);
    await avanzar(6_000);
    await seDice(TEXTO.noSePudo, SI_NO_SALE[4]![1]);
    await boton('Imprimir una prueba');
  });
});

describe('CA-19 · sin internet', () => {
  it('se elige y se prueba igual', async () => {
    todo.servidor.cortado = true;
    await irATiquetera(todo);
    await pulsar('Impresora 58');
    await probar();
    await seDice(TEXTO.mira);
    expect(papel(todo.bluetooth)).toEqual(LA_PRUEBA);
    expect(guardada()).toEqual(ELEGIDA);
  });
});

describe('CA-22 · un enlace no hace nada', () => {
  const ENLACE =
    '/tiquetera?direccion=66%3A77%3A88%3A99%3AAA%3ABB&nombre=Ajena&ancho=48&letras=3&siempre=true&imprimir=si&prueba=1';

  it('sin ninguna elegida: muestra la lista y no elige ni imprime', async () => {
    guardarSesion();
    const app = await arrancar(HOY, ENLACE);
    await seDice(TEXTO.cual);
    await muchoDespues();
    expect(app.getPathname()).toBe('/tiquetera');
    expect(guardada()).toBeNull();
    expect(todo.bluetooth.envios).toHaveLength(0);
    expect(todo.celular.pedidos()).toEqual([]);
  });

  it('con una elegida: queda la misma y no imprime', async () => {
    await dejarElegida();
    guardarSesion();
    await arrancar(HOY, ENLACE);
    await seDice('Impresora 58', TEXTO.ancho);
    await muchoDespues();
    expect(guardada()).toEqual(ELEGIDA);
    expect(todo.bluetooth.envios).toHaveLength(0);
    noDice('Ajena', TEXTO.mira);
    expect(nombresTocables()).toContain('Imprimir una prueba');
    expect(screen.queryByText(/Ajena/)).toBeNull();
    await waitFor(() => expect(opciones(/^Angosto/).filter(marcada)).toHaveLength(1));
  });
});

describe('CA-9 · desde Ajustes', () => {
  async function ajustes() {
    guardarSesion();
    const app = await arrancar(HOY);
    await pulsar('Ajustes');
    await seDice('Nombre de tu bodega');
    return app;
  }

  it('sin ninguna elegida, la fila invita a conectar y abre «Tiquetera»', async () => {
    const app = await ajustes();
    await seDice(TEXTO.conecta);
    await pulsar('Tiquetera');
    await waitFor(() => expect(app.getPathname()).toBe('/tiquetera'));
    await seDice(TEXTO.cual);
  });

  it.each([
    [32, 'Impresora 58 · papel angosto'],
    [48, 'Impresora 58 · papel ancho'],
  ] as const)('con una elegida de %i letras dice «%s»', async (ancho, detalle) => {
    await dejarElegida({ ancho });
    const app = await ajustes();
    await seDice(detalle);
    noDice(TEXTO.conecta);
    await pulsar('Tiquetera');
    await waitFor(() => expect(app.getPathname()).toBe('/tiquetera'));
    await seDice(TEXTO.ancho);
  });

  it('CA-19 · abre sin internet', async () => {
    todo.servidor.cortado = true;
    const app = await ajustes();
    await pulsar('Tiquetera');
    await waitFor(() => expect(app.getPathname()).toBe('/tiquetera'));
  });
});
