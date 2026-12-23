// Lo que se recuerda de una venta después de cerrar la app (spec 009, CA-17 y CA-20; ATAQUES.md,
// «Cola sin internet»): la que el servidor rechaza porque ya tenía ese identificador con otros datos
// sí está en las cuentas, y «Última venta» anulada mientras el celular no podía leer su archivo.
import { MENSAJE, prepararCelular } from '../acceso/tests/apoyo';
import { correr, delDuenoEnElCelular } from '../productos/tests/catalogo';
import { falla } from '../tests/expo-sqlite';
import { filasDeCola, textosGuardados } from './tests/archivos';
import { AHORA, datosDe, yaVendida } from './tests/hechas';
import { encender, encenderEntera, type Proceso, reencenderEntera } from './tests/proceso';
import { confirmada, irA, LECHE, llevar, terminar, TIENDA_POR_KILO, YAPE } from './tests/ventas';
import { NO_HACE_FALTA_ANULARLA } from './textos';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
let app: Proceso;
beforeEach(() => {
  jest.useFakeTimers();
  irA(AHORA);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
});
afterEach(async () => {
  falla.error = null;
  falla.sinEspacio = false;
  await correr();
  app.matar();
  expect(servidor.violaciones).toEqual([]);
  expect(delDuenoEnElCelular()).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const abrir = (id: string) => terminar(app.hechas.abrirVenta(id));
const anular = (id: string) => terminar(app.hechas.anular(id));

describe('la que el servidor ya tenía con otros datos', () => {
  /** En el celular, 1 leche de S/ 4.50; en las cuentas, con el mismo identificador, 2 por S/ 9.00. */
  let id: string;
  beforeEach(async () => {
    app = await encenderEntera();
    servidor.cortado = true;
    await llevar(app.ventas, [LECHE, 1]);
    id = await confirmada(app.ventas, YAPE);
    servidor.yaTenia(id, datosDe(900, [[LECHE, 2]]));
    servidor.cortado = false;
    await terminar(app.ventas.enviarPendientes());
    expect(app.ventas.verVentas().noAceptadas).toMatchObject([
      { id, total: 450, mensaje: MENSAJE.ventaYaGuardada },
    ]);
  });
  const lasEnviadas = () => servidor.de('vender').length;
  const esLaDelServidor = () =>
    expect(abrir(id)).resolves.toMatchObject({
      estado: 'guardada',
      venta: { id, total: 900, anulada: null },
    });

  it('al cerrar y abrir la app se sigue viendo la del servidor, y se anula', async () => {
    const antes = lasEnviadas();
    app = await reencenderEntera(app);
    expect(app.ventas.verVentas().noAceptadas).toMatchObject([
      { id, mensaje: MENSAJE.ventaYaGuardada },
    ]);
    await esLaDelServidor();
    await expect(anular(id)).resolves.toMatchObject({ estado: 'anulada', venta: { total: 900 } });
    expect(servidor.anulaciones()).toHaveLength(1);
    // Una no aceptada no se envía sola.
    expect(lasEnviadas()).toBe(antes);
  });

  it('«Ya la anoté» no lo olvida, tampoco al cerrar y abrir la app', async () => {
    await expect(terminar(app.ventas.yaLaAnote(id))).resolves.toBe('listo');
    await esLaDelServidor();
    app = await reencenderEntera(app);
    expect(app.ventas.verVentas().noAceptadas).toMatchObject([{ id, anotada: true }]);
    await esLaDelServidor();
  });

  it('«Probar otra vez» la rechaza igual, y sigue siendo la del servidor', async () => {
    await expect(terminar(app.ventas.probarOtraVez(id))).resolves.toBe('listo');
    expect(app.ventas.verVentas()).toMatchObject({ porEnviar: [], noAceptadas: [{ id }] });
    await esLaDelServidor();
    expect(servidor.ventas()).toHaveLength(1);
  });

  it('«Probar otra vez» sin internet y se cierra la app: al volver la señal, la del servidor', async () => {
    servidor.cortado = true;
    await terminar(app.ventas.probarOtraVez(id));
    app = await reencenderEntera(app);
    expect(app.ventas.verVentas()).toMatchObject({ porEnviar: [{ id }], noAceptadas: [] });
    servidor.cortado = false;
    await esLaDelServidor();
    expect(filasDeCola()).toMatchObject([{ id, rechazo: MENSAJE.ventaYaGuardada }]);
    expect(servidor.ventas()).toHaveLength(1);
  });

  it('con el celular lleno no se pudo anotar: al abrir la app se vuelve a saber', async () => {
    // Otra más, rechazada igual, con el disco lleno justo al llegar el rechazo.
    servidor.cortado = true;
    await llevar(app.ventas, [LECHE, 1]);
    const otra = await confirmada(app.ventas, YAPE);
    servidor.yaTenia(otra, datosDe(900, [[LECHE, 2]]));
    servidor.cortado = false;
    falla.sinEspacio = true;
    await terminar(app.ventas.enviarPendientes());
    await expect(abrir(otra)).resolves.toMatchObject({ venta: { id: otra, total: 900 } });
    falla.sinEspacio = false;
    app = await reencenderEntera(app);
    await expect(abrir(otra)).resolves.toMatchObject({ venta: { id: otra, total: 900 } });
  });
});

it('una que de verdad no entró sigue diciendo que no hace falta anularla', async () => {
  app = await encenderEntera();
  servidor.cortado = true;
  await llevar(app.ventas, [LECHE, 1]);
  const id = await confirmada(app.ventas, YAPE);
  servidor.productos = TIENDA_POR_KILO.filter((p) => p.id !== LECHE.id);
  servidor.cortado = false;
  await terminar(app.ventas.enviarPendientes());
  app = await reencenderEntera(app);
  await expect(abrir(id)).resolves.toMatchObject({
    estado: 'no_aceptada',
    venta: { id, mensaje: MENSAJE.productoNoExiste },
  });
  await expect(anular(id)).resolves.toEqual({ estado: 'fallo', mensaje: NO_HACE_FALTA_ANULARLA });
  expect(servidor.de('anular_venta')).toEqual([]);
});

describe('«Última venta», anulada mientras el archivo no se podía leer', () => {
  let id: string;
  beforeEach(async () => {
    app = await encenderEntera();
    await llevar(app.ventas, [LECHE, 1]);
    id = await confirmada(app.ventas, YAPE);
    await correr();
    app.matar();
    falla.error = new Error('disco');
    app = await encender();
    expect(app.ventas.verVentas().ultima).toBeNull();
  });
  const elDiscoVuelve = async () => {
    falla.error = null;
    await llevar(app.ventas, [LECHE, 1]);
    await correr();
  };

  it('queda anotada en el archivo: al cerrar y abrir la app sigue anulada', async () => {
    await expect(anular(id)).resolves.toMatchObject({ estado: 'anulada' });
    await elDiscoVuelve();
    expect(textosGuardados('ultima').map((t) => JSON.parse(t) as object)).toMatchObject([
      { id, anulada: true },
    ]);
    app = await reencenderEntera(app);
    expect(app.ventas.verVentas().ultima).toMatchObject({ id, total: 450, anulada: true });
  });

  it('si la anulada era otra, la última sigue valiendo', async () => {
    const otra = yaVendida(servidor, 7, 900, [[LECHE, 2]]);
    await expect(anular(otra)).resolves.toMatchObject({ estado: 'anulada' });
    await elDiscoVuelve();
    expect(app.ventas.verVentas().ultima).toMatchObject({ id, total: 450 });
    expect(app.ventas.verVentas().ultima).not.toHaveProperty('anulada');
  });
});
