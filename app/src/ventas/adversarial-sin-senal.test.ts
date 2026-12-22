// Ataques a los 3 días, al reloj, a la cola que se muestra, a «Probar otra vez», a «Ya la anoté» y
// a la primera lista (spec 007, tarea A1). La app entera menos las pantallas, en un proceso que
// puede morir.
import { avanzar, error, MENSAJE, prepararCelular, type Respuesta } from '../acceso/tests/apoyo';
import { AJENA, correr } from '../productos/tests/catalogo';
import { conexionGuardada, DIA, HORA, LUNES, MINUTO, SEGUNDO } from '../productos/tests/conexion';
import { disco, falla, vaciarSqlite } from '../tests/expo-sqlite';
import { type EnCola, escribirVentasDeLa006, idDeVenta, ventaGuardada } from './tests/archivos';
import { encenderEntera, type Proceso, reencenderEntera } from './tests/proceso';
import { confirmada, GASEOSA, irA, LECHE, llenar, terminar, TIENDA, YAPE } from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const NO_EXISTE = error(404, 'producto_no_existe', MENSAJE.productoNoExiste);

let servidor: ReturnType<typeof prepararCelular>;
let app: Proceso;
beforeEach(() => {
  jest.useFakeTimers();
  irA(LUNES);
  servidor = prepararCelular();
  servidor.productos = TIENDA;
});
afterEach(async () => {
  falla.error = null;
  falla.tras = null;
  falla.sinEspacio = false;
  disco.espera = null;
  await correr();
  app.matar();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const ver = () => app.ventas.verVentas();
const permiso = () => ver().permiso.estado;
const conexion = () => app.catalogo.verCatalogo().conexion;
const guardadas = () => servidor.ventas().map((v) => v.id);
const faltan = () => ver().porEnviar.map((v) => v.id);
const probar = () => terminar(app.catalogo.actualizarCatalogo());
const recorrer = () => terminar(app.ventas.enviarPendientes());

async function aLas(hora: number) {
  irA(hora);
  await probar();
  irA(hora);
  app.ventas.revisarVenta();
}
/** Con internet el lunes; después se corta. */
async function sinSenalDesdeElLunes() {
  app = await encenderEntera();
  servidor.cortado = true;
  return conexion()!.contacto;
}
async function vende() {
  await llenar(app.ventas, [LECHE, 1]);
  return confirmada(app.ventas, YAPE);
}

const MALA = ventaGuardada(11, 900, [[LECHE, 2]], {
  hora: LUNES - 9 * MINUTO,
  rechazo: MENSAJE.ventaInvalida,
});
const OTRA_MALA = ventaGuardada(12, 600, [[GASEOSA, 2]], {
  hora: LUNES - 8 * MINUTO,
  rechazo: MENSAJE.ventaInvalida,
});
async function con(cola: EnCola[]) {
  escribirVentasDeLa006({ cola });
  app = await encenderEntera();
}

describe('vender más de 3 días', () => {
  it.each<[string, Respuesta]>([
    ['un objeto vacío', { status: 200, cuerpo: {} }],
    ['`null`', { status: 200, cuerpo: null }],
    ['una lista de productos que no es lista', { status: 200, cuerpo: { productos: {}, hay_mas: false } }],
    ['nada, con 204', { status: 204 }],
    ['un producto que no es un producto', { status: 200, cuerpo: { productos: [{}], hay_mas: false } }],
    ['un 511 con su página', { status: 511, texto: '<html>Ingresa</html>' }],
    ['un error a medias', { status: 503, cuerpo: { codigo: 'no_disponible' } }],
  ])('un wifi que contesta %s no alarga el plazo', async (_, respuesta) => {
    const contacto = await sinSenalDesdeElLunes();
    servidor.cortado = false;
    servidor.responder('listar_productos', respuesta);
    await aLas(contacto + 71 * HORA);
    expect(conexion()!.contacto).toBe(contacto);
    servidor.responder('listar_productos', respuesta);
    await aLas(contacto + 72 * HORA);
    expect(permiso()).toBe('sin_contacto');
  });

  it('atrasar la hora mientras un intento está en camino no borra la hora más alta', async () => {
    const contacto = await sinSenalDesdeElLunes();
    await aLas(contacto + 60 * HORA);
    servidor.cortado = false;
    const soltar = servidor.retener('listar_productos');
    void app.catalogo.actualizarCatalogo();
    await correr();
    irA(contacto + HORA);
    soltar('sin_conexion');
    await correr();
    servidor.cortado = true;
    expect(permiso()).toBe('reloj');
    app = await reencenderEntera(app, contacto + 2 * HORA);
    expect(permiso()).toBe('reloj');
  });
});

describe('quien tiene derecho a vender', () => {
  it('bloqueado y con el disco lleno, la venta a medias se cobra al liberar espacio', async () => {
    const contacto = await sinSenalDesdeElLunes();
    await llenar(app.ventas, [LECHE, 1]);
    await aLas(contacto + 72 * HORA);
    app.ventas.seguirConLaVenta();
    expect(permiso()).toBe('sin_contacto');
    falla.sinEspacio = true;
    for (let i = 0; i < 2; i += 1) {
      expect(await terminar(app.ventas.confirmar(YAPE))).toBe('fallo');
      expect(app.ventas.agregar(GASEOSA)).toBe('listo');
    }
    falla.sinEspacio = false;
    await confirmada(app.ventas, YAPE);
    expect(ver().porEnviar).toMatchObject([{ total: 1050 }]);
    expect(app.ventas.agregar(LECHE)).toBe('sin_permiso');
  });

  it('sigue si sus ventas entran, aunque la lista no termine de bajar en 3 días', async () => {
    app = await encenderEntera();
    // Con datos lentos, o si un día la lista trae algo que esta app no entiende.
    servidor.responder('listar_productos', ...Array<Respuesta>(60).fill('colgado'));
    const ids: string[] = [];
    for (let hora = 12; hora <= 72; hora += 12) {
      irA(LUNES + hora * HORA);
      void app.catalogo.actualizarCatalogo();
      await avanzar(11 * SEGUNDO);
      if (hora < 72) ids.push(await vende());
      await avanzar(11 * SEGUNDO);
    }
    // El servidor recibió la última hace 12 horas.
    expect(guardadas()).toEqual(ids);
    expect(permiso()).toBe('puede');
  });

  it('con internet, corregir una hora muy adelantada o muy atrasada no lo para más de 30 segundos', async () => {
    irA(LUNES + 700 * DIA);
    app = await encenderEntera();
    for (const hora of [LUNES, LUNES - 900 * DIA, LUNES + 5 * MINUTO]) {
      irA(hora);
      await avanzar(31 * SEGUNDO);
      expect(Math.abs(conexion()!.contacto - hora)).toBeLessThan(MINUTO);
      expect(permiso()).toBe('puede');
    }
    servidor.cortado = true;
    await probar();
    expect(permiso()).toBe('puede');
  });

  it('con el disco lleno al conectarse y espacio después, el contacto no se pierde al cerrar la app', async () => {
    const contacto = await sinSenalDesdeElLunes();
    await aLas(contacto + 60 * HORA);
    servidor.cortado = false;
    falla.sinEspacio = true;
    await aLas(contacto + 61 * HORA);
    servidor.cortado = true;
    falla.sinEspacio = false;
    await aLas(contacto + 62 * HORA);
    app = await reencenderEntera(app, contacto + 80 * HORA);
    expect(permiso()).toBe('puede');
  });

  it('con el disco lento, la primera respuesta lo desbloquea sin esperar a que se guarde', async () => {
    const contacto = await sinSenalDesdeElLunes();
    await aLas(contacto + 80 * HORA);
    expect(permiso()).toBe('sin_contacto');
    servidor.cortado = false;
    let soltar = () => {};
    disco.espera = new Promise((listo) => (soltar = listo));
    await probar();
    const estado = permiso();
    soltar();
    disco.espera = null;
    await correr();
    expect(estado).toBe('puede');
  });

  it.each<[string, Respuesta | 'normal']>([
    ['un fallo', 'sin_conexion'],
    ['una lista', 'normal'],
  ])('%s que llega tarde de la cuenta anterior no toca a la de ahora', async (_, respuesta) => {
    const contacto = await sinSenalDesdeElLunes();
    await aLas(contacto + 71 * HORA);
    servidor.cortado = false;
    const soltar = servidor.retener('listar_productos');
    void app.catalogo.actualizarCatalogo();
    await correr();
    await terminar(app.catalogo.borrarCatalogo());
    app.ventas.cerrarVentas();
    irA(contacto + 100 * HORA);
    void app.catalogo.abrirCatalogo(AJENA, app.ventas.abrirVentas(AJENA));
    await correr();
    const suya = conexion();
    irA(contacto + 101 * HORA);
    soltar(respuesta);
    await correr();
    expect(app.catalogo.verCatalogo().fallo).toBeNull();
    expect(conexion()).toEqual(suya);
    expect(conexionGuardada().map((f) => f.bodega)).toEqual([AJENA.bodega.id]);
  });
});

describe('el dinero de una no aceptada', () => {
  const avisan = () => ver().noAceptadas.filter((v) => !v.anotada).map((v) => v.id);
  const anotadas = () => ver().noAceptadas.filter((v) => v.anotada).map((v) => v.id);

  it('una que ya está anotada no se vuelve a enviar', async () => {
    await con([MALA]);
    expect(await terminar(app.ventas.yaLaAnote(MALA.id))).toBe('listo');
    await terminar(app.ventas.probarOtraVez(MALA.id));
    expect(guardadas()).toEqual([]);
    expect(anotadas()).toEqual([MALA.id]);
  });

  it('«Ya la anoté» mientras se está enviando: no queda en el cuaderno y en las cuentas', async () => {
    await con([MALA]);
    const soltar = servidor.retener('vender');
    void app.ventas.probarOtraVez(MALA.id);
    await avanzar(4 * SEGUNDO);
    expect(servidor.enviadas()).toEqual([MALA.id]);
    const dijo = await terminar(app.ventas.yaLaAnote(MALA.id));
    soltar('normal');
    await correr();
    // Si se le dijo «listo», está en el cuaderno: no puede sumarse también en sus cuentas.
    expect(dijo === 'listo' && guardadas().includes(MALA.id)).toBe(false);
  });

  it('«Probar otra vez» sin red y luego «Ya la anoté»: tampoco', async () => {
    await con([MALA]);
    servidor.cortado = true;
    await terminar(app.ventas.probarOtraVez(MALA.id));
    expect(faltan()).toEqual([MALA.id]);
    const dijo = await terminar(app.ventas.yaLaAnote(MALA.id));
    servidor.cortado = false;
    await recorrer();
    expect(dijo === 'listo' && guardadas().includes(MALA.id)).toBe(false);
  });

  it('con el disco lleno, «Probar otra vez» la envía o avisa que no pudo', async () => {
    await con([MALA]);
    falla.sinEspacio = true;
    const dijo: unknown = await terminar(app.ventas.probarOtraVez(MALA.id));
    expect(avisan()).toEqual([MALA.id]);
    // Si no, la pantalla dirá «Tampoco entró esta vez» de una que nunca salió.
    expect(servidor.enviadas().length > 0 || dijo !== undefined).toBe(true);
  });

  it('si no entra, sigue avisando con su monto; y la otra se puede probar a la vez', async () => {
    await con([MALA, OTRA_MALA]);
    const soltar = servidor.retener('vender');
    const primera = app.ventas.probarOtraVez(MALA.id);
    await correr();
    const segunda = app.ventas.probarOtraVez(OTRA_MALA.id);
    await correr();
    soltar(NO_EXISTE);
    await terminar(Promise.all([primera, segunda]));
    expect(servidor.enviadas()).toEqual([MALA.id, OTRA_MALA.id]);
    expect(guardadas()).toEqual([OTRA_MALA.id]);
    expect(avisan()).toEqual([MALA.id]);
    expect(ver().noAceptadas).toMatchObject([{ total: 900, mensaje: MENSAJE.productoNoExiste }]);
  });

  it('morir en cada paso de los dos botones a la vez deja la venta en un solo lugar', async () => {
    for (let pasos = 0; pasos < 14; pasos += 1) {
      const venta = { ...MALA, id: idDeVenta(100 + pasos) };
      escribirVentasDeLa006({ cola: [venta] });
      servidor.cortado = false;
      app = await encenderEntera();
      falla.tras = pasos;
      void app.ventas.probarOtraVez(venta.id);
      void app.ventas.yaLaAnote(venta.id);
      await correr();
      app.matar();
      falla.tras = null;
      servidor.cortado = true;
      app = await encenderEntera();
      const esta = [...faltan(), ...avisan(), ...anotadas()].filter((id) => id === venta.id);
      expect(esta.length).toBeLessThanOrEqual(1);
      expect([...esta, ...guardadas()]).toContain(venta.id);
      servidor.cortado = false;
      await recorrer();
      expect(guardadas().filter((id) => id === venta.id).length).toBeLessThanOrEqual(1);
      await correr();
      app.matar();
    }
    app = await encenderEntera();
  });
});

describe('la primera lista y lo que se guarda de la conexión', () => {
  it('morir en cada paso no pierde la cola, ni el plazo, ni deja una lista a medias por completa', async () => {
    servidor.porPagina = 2;
    for (let pasos = 0; pasos < 34; pasos += 2) {
      vaciarSqlite();
      const venta = ventaGuardada(200 + pasos, 450, [[LECHE, 1]], { hora: LUNES });
      escribirVentasDeLa006({ cola: [venta] });
      irA(LUNES);
      servidor.cortado = false;
      falla.tras = pasos;
      app = await encenderEntera();
      app.matar();
      falla.tras = null;
      servidor.cortado = true;
      irA(LUNES + 71 * HORA);
      app = await encenderEntera();
      const { completo, productos, conexion: horas } = app.catalogo.verCatalogo();
      if (completo) expect(productos).toHaveLength(TIENDA.length);
      expect(horas!.contacto === LUNES + 71 * HORA || horas!.contacto - LUNES < SEGUNDO).toBe(true);
      expect(permiso()).toBe('puede');
      expect([...faltan(), ...guardadas()]).toContain(venta.id);
      servidor.cortado = false;
      await probar();
      await probar();
      expect(app.catalogo.verCatalogo()).toMatchObject({ completo: true, fallo: null });
      expect(app.catalogo.verCatalogo().productos).toHaveLength(TIENDA.length);
      expect(guardadas().filter((id) => id === venta.id)).toHaveLength(1);
      await correr();
      app.matar();
    }
    app = await encenderEntera();
  });
});
