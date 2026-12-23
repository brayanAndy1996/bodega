// «Última venta» sabe cuál es y si se anuló (spec 009, CA-24; contrato/valores.md, «En el
// celular»). El `ventas.db` de la app anterior se escribe aquí como lo dejaba la 008: `ultima` sin
// `id`, y la cola con sus cuatro modos.
import { MENSAJE, prepararCelular } from '../acceso/tests/apoyo';
import { correr, delDuenoEnElCelular } from '../productos/tests/catalogo';
import { disco, falla } from '../tests/expo-sqlite';
import {
  escribirVentasDeLa006,
  filasDeCola,
  idDeVenta,
  tablasDe,
  textosGuardados,
  ventaDeLa008,
} from './tests/archivos';
import { AHORA, MINUTO } from './tests/hechas';
import { encenderEntera, type Proceso, reencenderEntera } from './tests/proceso';
import {
  CO_01_COMPLETO,
  comoSeGuardan,
  confirmada,
  efectivo,
  GASEOSA,
  irA,
  LECHE,
  llevar,
  rutaDeVentas,
  TIENDA_POR_KILO,
  YAPE,
} from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

/** Confirmada con la app anterior, hace 5 minutos y sin señal: es la última y sigue en la cola. */
const DE_ANTES = ventaDeLa008(1, 1700, CO_01_COMPLETO, {
  hora: AHORA - 5 * MINUTO,
  pago: efectivo(2000),
});
const ULTIMA = { total: 1700, vuelto: 300, hora: DE_ANTES.hora };
const NO_ACEPTADA = ventaDeLa008(2, 300, [[GASEOSA, 1]], {
  hora: AHORA - 9 * MINUTO,
  rechazo: MENSAJE.productoNoExiste,
});
const A_MEDIAS = {
  id: idDeVenta(3),
  lineas: comoSeGuardan([LECHE, 2]),
  cambio: AHORA - MINUTO,
};

let servidor: ReturnType<typeof prepararCelular>;
let app: Proceso;
beforeEach(() => {
  jest.useFakeTimers();
  irA(AHORA);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
});
afterEach(async () => {
  falla.sinEspacio = false;
  disco.espera = null;
  await correr();
  app.matar();
  expect(servidor.violaciones).toEqual([]);
  expect(delDuenoEnElCelular()).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const ultima = () => app.ventas.verVentas().ultima;
const guardada = () => textosGuardados('ultima').map((t) => JSON.parse(t) as object);

describe('con el archivo de la 008', () => {
  beforeEach(async () => {
    escribirVentasDeLa006({ actual: A_MEDIAS, ultima: ULTIMA, cola: [NO_ACEPTADA, DE_ANTES] });
    servidor.cortado = true;
    app = await encenderEntera();
  });

  it('CA-24 · se lee todo igual y nadie lo reescribe', () => {
    expect(ultima()).toEqual(ULTIMA);
    const { lineas, porEnviar, noAceptadas, ilegible } = app.ventas.verVentas();
    expect({ lineas, ilegible }).toEqual({ lineas: A_MEDIAS.lineas, ilegible: false });
    expect(porEnviar).toMatchObject([{ id: DE_ANTES.id, lineas: DE_ANTES.lineas }]);
    expect(noAceptadas).toMatchObject([{ id: NO_ACEPTADA.id, mensaje: MENSAJE.productoNoExiste }]);
    expect(textosGuardados('ultima')).toEqual([JSON.stringify(ULTIMA)]);
    expect(filasDeCola().map((f) => f.id)).toEqual([NO_ACEPTADA.id, DE_ANTES.id]);
  });

  it('CA-24 · anular una venta que dejó aquella app funciona, y su `ultima` no se marca', async () => {
    servidor.cortado = false;
    const abriendo = app.hechas.abrirVenta(DE_ANTES.id);
    await correr();
    await expect(abriendo).resolves.toMatchObject({ estado: 'guardada', venta: { total: 1700 } });
    const anulando = app.hechas.anular(DE_ANTES.id);
    await correr();
    await expect(anulando).resolves.toMatchObject({ estado: 'anulada' });
    // No tiene `id`: no se sabe si es esa.
    expect(ultima()).toEqual(ULTIMA);
    app = await reencenderEntera(app);
    expect(ultima()).toEqual(ULTIMA);
  });

  it('la siguiente venta ya sabe cuál es, y las tablas son las mismas', async () => {
    const id = await confirmada(app.ventas, YAPE);
    const nueva = { id, total: 900, vuelto: 0, hora: expect.any(Number) as number };
    expect(ultima()).toEqual(nueva);
    expect(guardada()).toEqual([nueva]);
    expect(tablasDe(rutaDeVentas())).toEqual({
      actual: ['bodega', 'datos'],
      ultima: ['bodega', 'datos'],
      cola: ['id', 'bodega', 'datos', 'rechazo'],
    });
  });
});

describe('`marcarAnulada`', () => {
  let id: string;
  beforeEach(async () => {
    app = await encenderEntera();
    await llevar(app.ventas, ...CO_01_COMPLETO);
    id = await confirmada(app.ventas, efectivo(2000));
  });
  const suya = () => ({ id, total: 1700, vuelto: 300, hora: expect.any(Number) as number });

  it('CA-20 · marca la última, avisa a las pantallas y sobrevive a cerrar la app', async () => {
    expect(ultima()).toEqual(suya());
    const avisos = jest.fn();
    app.ventas.suscribirVentas(avisos);
    app.ventas.marcarAnulada(id);
    expect(ultima()).toEqual({ ...suya(), anulada: true });
    expect(avisos).toHaveBeenCalled();
    await correr();
    expect(guardada()).toEqual([{ ...suya(), anulada: true }]);
    app = await reencenderEntera(app);
    expect(ultima()).toEqual({ ...suya(), anulada: true });
  });

  it('otra venta no la marca', async () => {
    app.ventas.marcarAnulada(idDeVenta(9));
    await correr();
    expect(ultima()).toEqual(suya());
    expect(guardada()).toEqual([suya()]);
  });

  it('la venta que sigue no nace anulada', async () => {
    app.ventas.marcarAnulada(id);
    await llevar(app.ventas, [LECHE, 1]);
    const otra = await confirmada(app.ventas, YAPE);
    const nueva = { id: otra, total: 450, vuelto: 0, hora: expect.any(Number) as number };
    expect(ultima()).toEqual(nueva);
    // Anular ahora la de antes ya no es asunto de «Última venta».
    app.ventas.marcarAnulada(id);
    await correr();
    expect(ultima()).toEqual(nueva);
    expect(guardada()).toEqual([nueva]);
  });

  it('si otra venta se está guardando justo entonces, la marca no cae en la nueva', async () => {
    let seguir!: () => void;
    disco.espera = new Promise((listo) => (seguir = listo));
    await llevar(app.ventas, [LECHE, 1]);
    const confirmando = app.ventas.confirmar(YAPE);
    await correr();
    // «Última venta» todavía es la de antes, y así se ve al anularla.
    expect(ultima()).toEqual(suya());
    app.ventas.marcarAnulada(id);
    disco.espera = null;
    seguir();
    await correr();
    const nueva = { id: expect.any(String) as string, total: 450, vuelto: 0 };
    await expect(confirmando).resolves.not.toBe('fallo');
    expect(guardada()).toMatchObject([nueva]);
    expect(guardada()[0]).not.toHaveProperty('anulada');
    app = await reencenderEntera(app);
    expect(ultima()).toMatchObject(nueva);
    expect(ultima()).not.toHaveProperty('anulada');
  });

  it('con el celular lleno se ve igual, y no lanza', async () => {
    falla.sinEspacio = true;
    app.ventas.marcarAnulada(id);
    await correr();
    expect(ultima()).toEqual({ ...suya(), anulada: true });
  });

  it('sin última venta, o sin sesión, no hace nada', async () => {
    await app.ventas.olvidarVentaActual();
    app.ventas.marcarAnulada(id);
    expect(ultima()).toBeNull();
    app.ventas.cerrarVentas();
    app.ventas.marcarAnulada(id);
    expect(ultima()).toBeNull();
  });
});
