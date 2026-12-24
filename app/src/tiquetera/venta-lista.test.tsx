// «Imprimir» en 08e «Venta lista» (spec 028, CA-5, CA-13, CA-14, CA-15, CA-16 y CA-19; plan.md,
// «Pantallas» y «Si no sale»; docs/diseno/pantallas/08e-*).
import { waitFor } from 'expo-router/testing-library';
import { Dimensions } from 'react-native';

import { avanzar, avisos, montosQueSeCortan } from '../acceso/tests/apoyo';
import { dice, diceEnOrden, noDice, nombresEnOrden, toqueSeco } from '../ventas/tests/anular';
import { boton, botones, pulsar, seLee, venta } from '../ventas/tests/pantallas';
import { falla as sqlite } from '../tests/expo-sqlite';
import {
  anunciado,
  BOTONES_DE_FALLA,
  cobrandoCo01,
  CONECTAR,
  dejarElegida,
  imprimiendo,
  medidaDe,
  PAPEL_CO_01,
  papel,
  preparar,
  seDice,
  SI_NO_SALE,
  terminar,
  TEXTO,
  type Todo,
  ventaLista,
} from './tests/pantallas';
import { muchoDespues } from './tests/tiquetera';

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
  sqlite.sinEspacio = false;
  Dimensions.set({ window: antes });
  todo.servidor.cortado = false;
  await terminar(todo);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

// 012: el detalle por WhatsApp va bajo «Nueva venta».
const CON_TIQUETERA = ['Nueva venta', 'Enviar detalle por WhatsApp', 'Imprimir', 'Ir al inicio', 'Anular venta'];
const SIN_TIQUETERA = ['Nueva venta', 'Enviar detalle por WhatsApp', 'Volver al inicio', 'Anular venta'];

/** Lo que la venta dejó guardado: imprimir no puede cambiarlo. */
const loGuardado = () => {
  const { porEnviar, noAceptadas, ultima, lineas } = venta();
  return JSON.stringify({
    porEnviar,
    noAceptadas,
    ultima,
    lineas,
    servidor: todo.servidor.ventas().length,
    stock: todo.servidor.productos,
  });
};

describe('sin tiquetera elegida nada cambia', () => {
  it('«Venta lista» queda como en la 009 y cobrar no manda nada a imprimir', async () => {
    await dejarElegida(null);
    await ventaLista(todo);
    await muchoDespues();
    expect(nombresEnOrden()).toEqual(SIN_TIQUETERA);
    noDice(TEXTO.imprimiendo, TEXTO.noSePudo, 'Enviado a tu tiquetera');
    expect(todo.bluetooth.envios).toHaveLength(0);
    expect(todo.celular.pedidos()).toEqual([]);
  });
});

describe('CA-13 · con una tiquetera elegida', () => {
  it('«Nueva venta», WhatsApp, «Imprimir», «Ir al inicio» y «Anular venta»; y no sale solo', async () => {
    await dejarElegida();
    await ventaLista(todo);
    await seDice('4 productos');
    await boton('Imprimir');
    expect(nombresEnOrden()).toEqual(CON_TIQUETERA);
    await muchoDespues();
    expect(todo.bluetooth.envios).toHaveLength(0);
  });

  it('«Imprimir» saca el papel de esa venta, letra por letra', async () => {
    await dejarElegida();
    await ventaLista(todo);
    await pulsar('Imprimir');
    await avanzar(3000);
    expect(todo.bluetooth.envios).toHaveLength(1);
    expect(todo.bluetooth.envios[0]!.direccion).toBe('00:11:22:33:44:55');
    expect(papel(todo.bluetooth)).toEqual(PAPEL_CO_01);
  });

  it('con «siempre» sale solo, una vez y después de guardada la venta', async () => {
    await dejarElegida({ siempre: true });
    todo.servidor.cortado = true;
    /** Las ventas guardadas en el momento en que se mandó cada papel. */
    const alImprimir: number[] = [];
    const enviar = todo.bluetooth.modulo.enviar.bind(todo.bluetooth.modulo);
    todo.bluetooth.modulo.enviar = (...que) => {
      alImprimir.push(venta().porEnviar.length);
      return enviar(...que);
    };
    await ventaLista(todo);
    await seDice(TEXTO.imprimiendo);
    await muchoDespues();
    expect(alImprimir).toEqual([1]);
    expect(papel(todo.bluetooth)).toEqual(PAPEL_CO_01);
    await seDice(TEXTO.enviado);
  });

  it('con una tiquetera que no contesta, «Venta registrada» sale igual y «Nueva venta» responde al primer toque', async () => {
    await dejarElegida({ siempre: true });
    todo.bluetooth.pasa = 'colgada';
    const app = await cobrandoCo01(todo);
    await pulsar('Confirmar venta');
    expect(app.getPathname()).toBe('/venta-lista');
    dice('Venta registrada', 'Dale de vuelto', TEXTO.imprimiendo);
    expect(todo.bluetooth.envios).toHaveLength(1);
    await pulsar('Nueva venta');
    expect(app.getPathname()).toBe('/escanear');
  });

  it('si la venta no se pudo guardar, no se imprime; al guardarse, sí', async () => {
    await dejarElegida({ siempre: true });
    const app = await cobrandoCo01(todo);
    sqlite.sinEspacio = true;
    await pulsar('Confirmar venta');
    await seLee('no pudo guardar la venta');
    await muchoDespues();
    expect(todo.bluetooth.envios).toHaveLength(0);
    sqlite.sinEspacio = false;
    await pulsar('Confirmar venta');
    await seLee('Venta registrada');
    expect(app.getPathname()).toBe('/venta-lista');
    await muchoDespues();
    expect(todo.bluetooth.envios).toHaveLength(1);
  });
});

describe('los estados de «Imprimir»', () => {
  beforeEach(async () => {
    await dejarElegida();
    await ventaLista(todo);
    await boton('Imprimir');
  });

  it('mientras sale, «Imprimiendo…» apagado; y «Nueva venta» sigue', async () => {
    await pulsar('Imprimir');
    const ocupado = await boton(TEXTO.imprimiendo);
    expect(imprimiendo(ocupado)).toEqual({ apagado: true, ocupado: true });
    expect(botones('Imprimir')).toHaveLength(0);
    await boton('Nueva venta');
    await boton('Ir al inicio');
  });

  it('al salir lo dice, se anuncia y «Imprimir» vuelve', async () => {
    await pulsar('Imprimir');
    await avanzar(3000);
    await seDice(TEXTO.enviado);
    expect(anunciado(TEXTO.enviado)).toBe(true);
    noDice(TEXTO.noSePudo, 'imprime otra vez');
    await boton('Imprimir');
  });

  it('CA-15 · dos toques seguidos sacan un papel', async () => {
    const elBoton = await boton('Imprimir');
    await toqueSeco(elBoton);
    await toqueSeco(elBoton);
    await muchoDespues();
    expect(todo.bluetooth.envios).toHaveLength(1);
  });

  it('CA-15 · veinte toques y salir de la pantalla en medio: un papel', async () => {
    for (let i = 0; i < 20; i += 1) {
      const [el] = botones(/^(Imprimir|Imprimiendo…)$/);
      await toqueSeco(el!);
    }
    await pulsar('Nueva venta');
    await muchoDespues();
    expect(todo.bluetooth.envios).toHaveLength(1);
  });

  it('CA-5 y CA-15 · terminado uno, sale otro igual', async () => {
    await pulsar('Imprimir');
    await avanzar(3000);
    await pulsar('Imprimir');
    await avanzar(3000);
    expect(todo.bluetooth.envios).toHaveLength(2);
    expect(todo.bluetooth.envios[1]!.bytes).toEqual(todo.bluetooth.envios[0]!.bytes);
  });
});

describe('CA-14 · si no sale', () => {
  async function fallar(como: Todo['bluetooth']['pasa']) {
    await boton('Imprimir');
    todo.bluetooth.pasa = como;
    await pulsar('Imprimir');
    await avanzar(1000);
  }

  it.each(SI_NO_SALE)('«%s»: lo dice con su botón, y la venta queda igual', async (falla, texto, conBoton) => {
    await dejarElegida();
    await ventaLista(todo);
    const antes = loGuardado();
    await fallar(falla);
    await seDice(TEXTO.noSePudo, `${texto} ${TEXTO.guardada}`);
    expect(avisos().join(' ')).toContain(TEXTO.noSePudo);
    for (const nombre of BOTONES_DE_FALLA) {
      expect(botones(nombre)).toHaveLength(nombre === conBoton ? 1 : 0);
    }
    noDice(TEXTO.enviado);
    expect(montosQueSeCortan()).toEqual([]);
    await muchoDespues();
    expect(todo.bluetooth.envios).toHaveLength(1);
    expect(loGuardado()).toBe(antes);
    await boton('Imprimir');
  });

  it.each(['apagado', 'olvidada'] as const)('«%s»: «Abrir el Bluetooth» lleva a sus ajustes y no imprime', async (falla) => {
    await dejarElegida();
    await ventaLista(todo);
    await fallar(falla);
    await pulsar('Abrir el Bluetooth');
    expect(todo.celular.intento.mock.calls[0]![0]).toBe('android.settings.BLUETOOTH_SETTINGS');
    await muchoDespues();
    expect(todo.bluetooth.envios).toHaveLength(1);
  });

  it('«sin_permiso»: «Dar permiso» lo pide y no imprime solo', async () => {
    await dejarElegida();
    await ventaLista(todo);
    await fallar('sin_permiso');
    expect(todo.celular.pedidos()).toEqual([]);
    await pulsar('Dar permiso');
    expect(todo.celular.pedidos()).toEqual([CONECTAR]);
    await muchoDespues();
    expect(todo.bluetooth.envios).toHaveLength(1);
  });

  it('CA-16 · si el módulo no contesta, a los 25 segundos se da por cortado', async () => {
    await dejarElegida();
    await ventaLista(todo);
    await fallar('colgada');
    await avanzar(18_000);
    await boton(TEXTO.imprimiendo);
    await avanzar(6_000);
    await seDice(TEXTO.noSePudo, `${SI_NO_SALE[4]![1]} ${TEXTO.guardada}`);
    await boton('Imprimir');
  });

  it('CA-19 · por enviar: primero el fallo y después la nota de la cola', async () => {
    await dejarElegida();
    todo.servidor.cortado = true;
    await ventaLista(todo);
    await avanzar(4000);
    await seDice('Guardada en tu celular');
    await fallar('no_conecta');
    diceEnOrden(TEXTO.noSePudo, 'Guardada en tu celular');
    expect(venta().porEnviar).toHaveLength(1);
  });

  it('en un celular bajo, el recuadro va antes que las filas', async () => {
    medidaDe(360, 640);
    await dejarElegida();
    await ventaLista(todo);
    await fallar('apagado');
    await waitFor(() => expect(botones('Abrir el Bluetooth')).toHaveLength(1));
    diceEnOrden('Dale de vuelto', TEXTO.noSePudo, '4 productos');
  });
});
