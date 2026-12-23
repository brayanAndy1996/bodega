// Las pantallas de la 028 (se mantienen los límites de la 002 y RNF-09): tocables de 48, letra de
// 14, contraste 4.5, todo lo que se toca con nombre y ningún monto partido, en un celular de
// 390 × 844 y en uno de 360 × 640.
import { Dimensions } from 'react-native';

import {
  avanzar,
  letrasChicas,
  montosQueSeCortan,
  nombresTocables,
  tocablesChicos,
} from '../acceso/tests/apoyo';
import { contrasteBajo } from '../productos/tests/pantallas';
import { yaVendida } from '../ventas/tests/hechas';
import { arrancar, boton, HOY, pulsar, seLee } from '../ventas/tests/pantallas';
import { CO_01_COMPLETO, efectivo } from '../ventas/tests/ventas';
import {
  abrirRuta,
  dejarElegida,
  guardarSesion,
  irATiquetera,
  medidaDe,
  preparar,
  seDice,
  terminar,
  TEXTO,
  type Todo,
  ventaLista,
} from './tests/pantallas';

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
const antes = Dimensions.get('window');
beforeEach(() => {
  todo = preparar();
});
afterEach(async () => {
  expect(todo.servidor.violaciones).toEqual([]);
  todo.servidor.cortado = false;
  await terminar(todo);
  Dimensions.set({ window: antes });
  jest.useRealTimers();
  jest.restoreAllMocks();
});

async function elegirTiquetera(como: () => void, texto: string) {
  como();
  await irATiquetera(todo);
  await seDice(texto);
}
async function conTiquetera() {
  await dejarElegida();
  await irATiquetera(todo);
  await boton('Imprimir una prueba');
}
async function lista(como: Todo['bluetooth']['pasa'], texto: string) {
  await dejarElegida();
  await ventaLista(todo);
  await boton('Imprimir');
  todo.bluetooth.pasa = como;
  await pulsar('Imprimir');
  await avanzar(3000);
  await seDice(texto);
}

const PANTALLAS: [string, () => Promise<unknown>][] = [
  ['27 elegir', () => elegirTiquetera(() => {}, TEXTO.cual)],
  [
    '27 sin permiso',
    () => elegirTiquetera(() => (todo.bluetooth.pasa = 'sin_permiso'), TEXTO.faltaPermiso),
  ],
  [
    '27 permiso negado',
    async () => {
      todo.celular.respuesta = 'never_ask_again';
      await elegirTiquetera(() => (todo.bluetooth.pasa = 'sin_permiso'), TEXTO.faltaPermiso);
      await pulsar('Dar permiso');
      await seDice(TEXTO.negado);
    },
  ],
  [
    '27 Bluetooth apagado',
    () => elegirTiquetera(() => (todo.bluetooth.pasa = 'apagado'), TEXTO.apagado),
  ],
  [
    '27 ninguna',
    () => elegirTiquetera(() => (todo.bluetooth.pasa = 'olvidada'), TEXTO.ninguna),
  ],
  [
    '27 sin Bluetooth',
    () =>
      elegirTiquetera(
        () => (todo.bluetooth.modulo.bluetooth = () => 'no_hay'),
        TEXTO.sinBluetooth,
      ),
  ],
  ['27 elegida', conTiquetera],
  [
    '27 tras la prueba',
    async () => {
      await conTiquetera();
      await pulsar('Imprimir una prueba');
      await avanzar(3000);
      await seDice(TEXTO.mira);
    },
  ],
  [
    '18d Ajustes',
    async () => {
      await dejarElegida();
      guardarSesion();
      await arrancar(HOY);
      await pulsar('Ajustes');
      await seDice('Impresora 58 · papel angosto');
    },
  ],
  [
    '08e con «Imprimir»',
    async () => {
      await dejarElegida();
      await ventaLista(todo);
      await boton('Imprimir');
    },
  ],
  ['08e enviado', () => lista('contesta', TEXTO.enviado)],
  ['08e con el Bluetooth apagado', () => lista('apagado', TEXTO.noSePudo)],
  [
    '26b Venta',
    async () => {
      await dejarElegida();
      const id = yaVendida(todo.servidor, 1, 1700, CO_01_COMPLETO, { pago: efectivo(2000) });
      await abrirRuta(todo.servidor, `/ventas/${id}`);
      await seLee('Cobraste');
      await boton('Imprimir');
    },
  ],
  [
    '02f Inicio, no salió el papel',
    async () => {
      await dejarElegida({ siempre: true });
      todo.bluetooth.pasa = 'colgada';
      await ventaLista(todo);
      await pulsar('Ir al inicio');
      todo.bluetooth.soltar('no_conecta');
      await avanzar(500);
      await boton(/^No salió el papel/);
    },
  ],
];

describe.each([
  [390, 844],
  [360, 640],
] as const)('en %i × %i', (width, height) => {
  it.each(PANTALLAS)(
    '%s: 48, letra 14, contraste 4.5, nombres y montos enteros',
    async (_, abrir) => {
      medidaDe(width, height);
      await abrir();
      await avanzar(300);
      const nombres = nombresTocables();
      expect(nombres.length).toBeGreaterThan(0);
      expect(nombres.filter((n) => !n)).toEqual([]);
      expect(tocablesChicos()).toEqual([]);
      expect(letrasChicas()).toEqual([]);
      expect(contrasteBajo()).toEqual([]);
      expect(montosQueSeCortan()).toEqual([]);
    },
  );
});
