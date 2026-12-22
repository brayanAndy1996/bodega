// 02c y 03e · El bloqueo (spec 007, CA-10 a CA-15; plan.md, «Pantallas»): lo bloqueado es empezar
// una venta, y solo después de probar la conexión y fallar.
import { screen } from 'expo-router/testing-library';
import { Linking } from 'react-native';

import {
  avanzar,
  cambiarEstado,
  error,
  escribir,
  MENSAJE,
  nombresTocables,
  prepararCelular,
  tocable,
} from '../acceso/tests/apoyo';
import { camaraEncendida } from '../productos/tests/pantallas';
import { dibujos, enfocar } from '../tests/expo-camera';
import { filasDeCola } from './tests/archivos';
import {
  agregar,
  boton,
  botones,
  confirmar,
  escanear,
  irACobrar,
  leido,
  lineas,
  pulsar,
  seLee,
  venta,
  VER_VENTA,
  arrancar,
} from './tests/pantallas';
import { alPintar } from './tests/pintadas';
import {
  A_LAS_72,
  colaDe,
  conSenal,
  DIA,
  enOrden,
  HORA,
  LUNES,
  notasDeConexion,
  prepararHistoria,
  sinSenal,
  TEXTO_007 as T,
  TRES_DIAS,
  tresVentas,
  vuelveLaSenal,
} from './tests/sin-senal';
import { GASEOSA, LECHE, TRES_HORAS } from './tests/ventas';

// Lo que se pinta, confirmación por confirmación: CA-11 no mira solo cómo queda la pantalla.
jest.mock('react-reconciler', () =>
  jest.requireActual<typeof import('./tests/pintadas')>('./tests/pintadas').reconciliador(),
);

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
});
afterEach(() => {
  alPintar();
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

const BUSCAR = 'Buscar por nombre o código';
const HOY_ES = 'Según tu celular, hoy es 24 de diciembre de 2026, 4:16 p. m.';
const bloqueado = () => screen.queryByText(T.tituloDias) !== null;

/** La tarjeta de los 3 días en lugar de todo lo de la venta. */
async function veTarjetaDeDias() {
  await seLee(T.tituloDias, T.textoDias, 'Según tu celular, hoy es 24 de diciembre de 2026');
  await boton('Probar de nuevo');
  expect(leido()).not.toContain(T.textoReloj);
  expect(botones('Arreglar la hora')).toEqual([]);
}

/** Nada con que empezar una venta. */
function sinNadaQueVender() {
  expect(screen.queryByPlaceholderText(BUSCAR)).toBeNull();
  expect(screen.queryByText('Sin código de barras')).toBeNull();
  expect(botones(/^Agregar /)).toEqual([]);
  expect(botones(VER_VENTA)).toEqual([]);
}

describe('CA-10 · a las 72 horas no se empieza otra venta', () => {
  it('«Inicio»: la tarjeta en lugar de lo demás, con «Ajustes» y la barra', async () => {
    const app = await sinSenal(servidor, A_LAS_72);
    await veTarjetaDeDias();
    sinNadaQueVender();
    expect(notasDeConexion()).toBe(0);
    for (const nombre of ['Ajustes', 'Inicio', 'Escanear', 'Productos']) await tocable(nombre);
    expect(nombresTocables().sort()).toEqual(
      ['Ajustes', 'Escanear', 'Inicio', 'Probar de nuevo', 'Productos'].sort(),
    );
    expect(app.getPathname()).toBe('/inicio');
    expect(lineas()).toEqual([]);
  });

  it('dice qué día y hora es según el celular', async () => {
    await sinSenal(servidor, TRES_DIAS);
    await seLee(HOY_ES);
  });

  it('con ventas por enviar, debajo «Faltan enviar 120 ventas», que abre la lista', async () => {
    const app = await sinSenal(servidor, TRES_DIAS, {
      cola: colaDe(120, GASEOSA, LUNES),
    });
    await veTarjetaDeDias();
    enOrden(T.tituloDias, 'Faltan enviar 120 ventas');
    expect(leido()).not.toContain('Puedes seguir vendiendo');
    await pulsar(/Faltan enviar 120 ventas/);
    expect(app.getPathname()).toBe('/por-enviar');
    await seLee('S/ 360.00');
  });

  it('«Escanear»: la misma tarjeta donde iba la cámara, que no se enciende', async () => {
    await sinSenal(servidor, TRES_DIAS, { cola: tresVentas(LUNES) });
    await pulsar('Escanear');
    await veTarjetaDeDias();
    await seLee('Faltan enviar 3 ventas');
    expect(camaraEncendida()).toBe(false);
    expect(botones('Escribir el número')).toEqual([]);
    await enfocar(LECHE.codigo);
    await avanzar(1000);
    expect(lineas()).toEqual([]);
    await boton('Volver');
  });

  it('buscar, ver productos y ver lo pendiente siguen', async () => {
    await sinSenal(servidor, TRES_DIAS, { cola: tresVentas(LUNES) });
    await pulsar('Productos');
    await escribir(BUSCAR, 'leche');
    await avanzar(500);
    await seLee(LECHE.nombre);
    await pulsar(new RegExp(LECHE.nombre));
    await seLee('S/ 4.50');
  });

  it('al abrirla ya bloqueada con la venta de hace rato, primero la pregunta', async () => {
    await sinSenal(servidor, TRES_DIAS, {
      aMedias: { cambio: TRES_DIAS - TRES_HORAS - 60_000 },
    });
    await boton('Seguir con esta venta');
    expect(leido()).not.toContain(T.tituloDias);
    await pulsar('Empezar otra');
    await veTarjetaDeDias();
    expect(lineas()).toEqual([]);
  });

  it('seguir con la de hace rato la deja terminar', async () => {
    await sinSenal(servidor, TRES_DIAS, {
      aMedias: { cambio: TRES_DIAS - TRES_HORAS - 60_000 },
    });
    await pulsar('Seguir con esta venta');
    await seLee(T.termina);
    expect(lineas()).toEqual([[LECHE.nombre, 1]]);
  });

  it('la venta a medias se agrega, se cambia, se cobra y se confirma; la siguiente no', async () => {
    const app = await sinSenal(servidor, TRES_DIAS, {
      aMedias: { cambio: TRES_DIAS - 60_000 },
    });
    await seLee(T.termina);
    expect(notasDeConexion()).toBe(1);
    expect(leido()).not.toContain(T.tituloDias);
    await pulsar(agregar('Huevo'));
    await pulsar(agregar('Huevo'));
    expect(lineas()).toEqual([
      [LECHE.nombre, 1],
      ['Huevo', 2],
    ]);
    await irACobrar();
    await confirmar();
    await pulsar('Volver al inicio');
    await veTarjetaDeDias();
    sinNadaQueVender();
    await seLee('Falta enviar 1 venta');
    expect(app.getPathname()).toBe('/inicio');
    expect(venta().porEnviar.map((v) => v.total)).toEqual([590]);
  });

  it('«Nueva venta» ya lleva a la tarjeta', async () => {
    const app = await sinSenal(servidor, TRES_DIAS, {
      aMedias: { cambio: TRES_DIAS - 60_000 },
    });
    await irACobrar();
    await confirmar();
    await pulsar('Nueva venta');
    expect(app.getPathname()).toBe('/escanear');
    await veTarjetaDeDias();
    expect(camaraEncendida()).toBe(false);
  });

  it('con venta a medias, «Escanear» sigue igual: la cámara vende', async () => {
    const app = await sinSenal(servidor, TRES_DIAS, {
      aMedias: { cambio: TRES_DIAS - 60_000 },
      cola: colaDe(2, GASEOSA, LUNES),
    });
    await pulsar('Escanear');
    await tocable('Escribir el número');
    expect(camaraEncendida()).toBe(true);
    await escanear(GASEOSA);
    expect(lineas()).toEqual([
      [LECHE.nombre, 1],
      [GASEOSA.nombre, 1],
    ]);
    expect(leido()).not.toContain(T.tituloDias);
    expect(app.getPathname()).toBe('/escanear');
  });

  it('abierta desde un formulario no se bloquea: lee el código y vuelve', async () => {
    const app = await sinSenal(servidor, TRES_DIAS);
    await pulsar('Productos');
    await pulsar('Producto nuevo');
    await pulsar('Escanear código');
    expect(camaraEncendida()).toBe(true);
    expect(leido()).not.toContain(T.tituloDias);
    await escanear({ codigo: '7750182002837' });
    expect(app.getPathname()).toBe('/producto/nuevo');
  });

  it('se bloquea solo con la app abierta al cumplirse, en «Inicio»', async () => {
    await sinSenal(servidor, A_LAS_72 - 10_000);
    expect(bloqueado()).toBe(false);
    await avanzar(41_000);
    await veTarjetaDeDias();
    sinNadaQueVender();
  });

  it('y la cámara se apaga si se cumple en «Escanear»', async () => {
    await sinSenal(servidor, A_LAS_72 - 20_000);
    await pulsar('Escanear');
    await tocable('Escribir el número');
    expect(camaraEncendida()).toBe(true);
    await avanzar(51_000);
    await veTarjetaDeDias();
    expect(camaraEncendida()).toBe(false);
  });
});

describe('CA-13 · se sale con «Probar de nuevo» o solo', () => {
  it('sin señal todavía, gira y lo dice; con señal, la tarjeta se va', async () => {
    await sinSenal(servidor, TRES_DIAS);
    expect(leido()).not.toContain(T.todaviaNo);
    await pulsar('Probar de nuevo');
    await seLee(T.todaviaNo, T.tituloDias);

    servidor.cortado = false;
    const soltar = servidor.retener('listar_productos');
    await pulsar('Probar de nuevo');
    const girando = await boton('Probar de nuevo');
    expect(girando.props.accessibilityState).toMatchObject({ busy: true });
    soltar('normal');
    await avanzar(500);
    expect(screen.queryByText(T.tituloDias)).toBeNull();
    await boton(agregar('Huevo'));
  });

  it('solo, en 30 segundos o menos', async () => {
    await sinSenal(servidor, TRES_DIAS);
    await veTarjetaDeDias();
    servidor.cortado = false;
    await avanzar(30_500);
    expect(screen.queryByText(T.tituloDias)).toBeNull();
    await boton(agregar('Huevo'));
  });

  it('en «Escanear», al volver la señal se enciende la cámara', async () => {
    await sinSenal(servidor, TRES_DIAS);
    await pulsar('Escanear');
    await veTarjetaDeDias();
    await vuelveLaSenal(servidor);
    expect(screen.queryByText(T.tituloDias)).toBeNull();
    expect(camaraEncendida()).toBe(true);
  });

  it('con 500 por enviar se va con la primera respuesta, no al terminar de enviarlas', async () => {
    await sinSenal(servidor, TRES_DIAS, { cola: colaDe(500, GASEOSA, LUNES) });
    await veTarjetaDeDias();
    servidor.responder('vender', 'colgado');
    servidor.cortado = false;
    await pulsar('Probar de nuevo');
    expect(screen.queryByText(T.tituloDias)).toBeNull();
    expect(leido()).not.toContain('Sin internet');
    await boton(agregar('Huevo'));
  });

  it('un 503 es contacto: se desbloquea', async () => {
    await sinSenal(servidor, TRES_DIAS);
    await veTarjetaDeDias();
    servidor.cortado = false;
    servidor.responder('listar_productos', error(503, 'no_disponible', MENSAJE.noDisponible));
    await pulsar('Probar de nuevo');
    expect(screen.queryByText(T.tituloDias)).toBeNull();
    await boton(agregar('Huevo'));
  });

  it('una página de ingreso de un wifi no lo es', async () => {
    await sinSenal(servidor, TRES_DIAS);
    await veTarjetaDeDias();
    servidor.cortado = false;
    servidor.responder(
      'listar_productos',
      ...Array.from({ length: 5 }, () => ({ status: 200, texto: '<html>Entra aquí</html>' })),
    );
    await pulsar('Probar de nuevo');
    await seLee(T.tituloDias);
  });
});

describe('CA-11 · solo después de probar y fallar', () => {
  /** Mira cada pintada desde ahora: en cuántas se vio algo del bloqueo. */
  function vigilar() {
    const vistas = { pintadas: 0, bloqueos: 0 };
    alPintar((escrito) => {
      vistas.pintadas += 1;
      if ([T.tituloDias, T.tituloReloj, T.termina].some((texto) => escrito.includes(texto))) {
        vistas.bloqueos += 1;
      }
    });
    return vistas;
  }

  const DIEZ_DIAS = LUNES + 10 * DIA;

  it('con internet, abrir tras 10 días no muestra el bloqueo en ningún momento', async () => {
    const vistas = vigilar();
    await conSenal(servidor, DIEZ_DIAS, { aMedias: { cambio: DIEZ_DIAS - 60_000 } });
    await avanzar(31_000);
    expect(vistas.pintadas).toBeGreaterThan(5);
    expect(vistas.bloqueos).toBe(0);
    expect(leido()).not.toContain('sin internet');
  });

  it('con internet lento, mientras espera la primera respuesta tampoco', async () => {
    const vistas = vigilar();
    prepararHistoria(servidor);
    const soltar = servidor.retener('listar_productos');
    await arrancar(DIEZ_DIAS);
    for (let i = 0; i < 80; i += 1) await avanzar(100);
    // Mientras no conteste ni falle, se vende.
    await boton(agregar('Huevo'));
    soltar('normal');
    await avanzar(1000);
    expect(vistas.pintadas).toBeGreaterThan(0);
    expect(vistas.bloqueos).toBe(0);
    await boton(agregar('Huevo'));
  });

  it('abriendo en «Escanear», tampoco', async () => {
    const vistas = vigilar();
    prepararHistoria(servidor);
    const soltar = servidor.retener('listar_productos');
    await arrancar(DIEZ_DIAS, '/escanear');
    for (let i = 0; i < 30; i += 1) await avanzar(100);
    soltar('normal');
    await avanzar(1000);
    expect(vistas.bloqueos).toBe(0);
    expect(camaraEncendida()).toBe(true);
  });

  it('el vigilante sí ve el bloqueo cuando lo hay', async () => {
    const vistas = vigilar();
    await sinSenal(servidor, TRES_DIAS);
    expect(vistas.bloqueos).toBeGreaterThan(0);
  });

  it('sin fecha guardada se cuenta desde ahora', async () => {
    await sinSenal(servidor, DIEZ_DIAS, { conexion: null });
    await boton(agregar('Huevo'));
    expect(leido()).not.toContain(T.tituloDias);
  });
});

describe('CA-14 y CA-15 · la hora atrasada', () => {
  const DIEZ = 10 * 60_000;
  /** La mayor hora que vio la app, y el último contacto, una hora antes. */
  const VISTO = Date.parse('2026-12-22T15:42:00Z');
  const conexion = { contacto: VISTO - HORA, visto: VISTO };

  /** Una hora atrasada: lejos del límite, para que el tiempo que pasa en la prueba no la saque. */
  async function atrasada(historia = {}) {
    return sinSenal(servidor, VISTO - HORA, { conexion, ...historia });
  }

  async function veTarjetaDeReloj() {
    await seLee(T.tituloReloj, T.textoReloj, 'Según tu celular, hoy es 22 de diciembre de 2026');
    await boton('Arreglar la hora');
    await boton('Probar de nuevo');
    expect(leido()).not.toContain(T.tituloDias);
  }

  it('10:00 hacia atrás no hacen nada', async () => {
    await sinSenal(servidor, VISTO - DIEZ, { conexion });
    await boton(agregar('Huevo'));
    expect(leido()).not.toContain(T.tituloReloj);
  });

  it('10:01 bloquean, también con la app cerrada antes', async () => {
    // Pasa segundo y medio hasta mirar: queda 10:01 por detrás.
    await sinSenal(servidor, VISTO - DIEZ - 2500, { conexion });
    await veTarjetaDeReloj();
    sinNadaQueVender();
  });

  it('en «Escanear», la misma tarjeta', async () => {
    await atrasada({ cola: colaDe(120, GASEOSA, VISTO - HORA) });
    await pulsar('Escanear');
    await veTarjetaDeReloj();
    await seLee('Faltan enviar 120 ventas');
    expect(camaraEncendida()).toBe(false);
  });

  it('con venta a medias se termina', async () => {
    await atrasada({ aMedias: { cambio: VISTO - HORA - 60_000 } });
    await seLee(T.termina);
    await pulsar(agregar('Huevo'));
    expect(lineas()).toEqual([
      [LECHE.nombre, 1],
      ['Huevo', 1],
    ]);
  });

  it('«Arreglar la hora» abre la fecha y hora de Android', async () => {
    const enviar = jest.spyOn(Linking, 'sendIntent').mockResolvedValue(undefined);
    const ajustes = jest.spyOn(Linking, 'openSettings').mockResolvedValue(undefined);
    await atrasada();
    await pulsar('Arreglar la hora');
    expect(enviar).toHaveBeenCalledWith('android.settings.DATE_SETTINGS');
    expect(ajustes).not.toHaveBeenCalled();
  });

  it('si no se puede, los ajustes de la app', async () => {
    jest.spyOn(Linking, 'sendIntent').mockRejectedValue(new Error('No hay quien lo abra'));
    const ajustes = jest.spyOn(Linking, 'openSettings').mockResolvedValue(undefined);
    await atrasada();
    await pulsar('Arreglar la hora');
    expect(ajustes).toHaveBeenCalledTimes(1);
  });

  it('al volver con la hora bien puesta se quita sola, sin internet', async () => {
    await atrasada();
    await veTarjetaDeReloj();
    await cambiarEstado('background');
    jest.setSystemTime(VISTO + 1000);
    await cambiarEstado('active');
    await avanzar(1000);
    expect(screen.queryByText(T.tituloReloj)).toBeNull();
    await seLee(T.sinVentas);
    await boton(agregar('Huevo'));
  });

  it('«Probar de nuevo» sin señal lo dice; con señal se quita', async () => {
    await atrasada();
    await pulsar('Probar de nuevo');
    await seLee(T.todaviaNo, T.tituloReloj);
    await vuelveLaSenal(servidor);
    expect(screen.queryByText(T.tituloReloj)).toBeNull();
  });

  it('con internet no se ve nunca', async () => {
    await conSenal(servidor, VISTO - 3 * DIA, { conexion });
    await boton(agregar('Huevo'));
    expect(leido()).not.toContain(T.tituloReloj);
  });

  it('CA-15 · atrasar dos días con ventas en cola bloquea enseguida; al conectarse entran', async () => {
    const cola = tresVentas(VISTO - HORA);
    await sinSenal(servidor, VISTO - 2 * DIA, { conexion, cola });
    await seLee(T.tituloReloj, 'Faltan enviar 3 ventas');
    expect(filasDeCola()).toHaveLength(3);
    await vuelveLaSenal(servidor);
    expect(servidor.ventas()).toHaveLength(3);
    expect(filasDeCola()).toEqual([]);
    expect(screen.queryByText(T.tituloReloj)).toBeNull();
  });
});

describe('plan.md · la cámara no se repinta por lo nuevo', () => {
  it('ni con la cola a la vista, ni con los intentos que fallan, ni al volver la señal', async () => {
    await sinSenal(servidor, Date.parse('2026-12-22T15:42:00Z'), {
      cola: colaDe(20, GASEOSA, LUNES),
    });
    await pulsar('Escanear');
    await tocable('Escribir el número');
    await avanzar(1000);
    const antes = dibujos.camara;
    // Dos minutos sin señal, con un intento cada 30 segundos.
    for (let i = 0; i < 4; i += 1) await avanzar(30_000);
    await vuelveLaSenal(servidor);
    await avanzar(2000);
    expect(servidor.ventas()).toHaveLength(20);
    expect(dibujos.camara).toBe(antes);
  });
});
