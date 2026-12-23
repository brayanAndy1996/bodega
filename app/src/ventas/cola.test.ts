// Las ventas que faltan enviar y las que el servidor no aceptó (spec 007, CA-1 a CA-7 y CA-26;
// plan.md, «Contratos» y «Valores exactos», «La cola»). Lo que la lista necesita saber y lo que se
// puede hacer con cada venta, sin pantallas ni catálogo.
import { olvidarSesion } from '../acceso/sesion';
import {
  almacen,
  avanzar,
  error,
  MENSAJE,
  OTRO_TOKEN,
  prepararCelular,
  type Respuesta,
} from '../acceso/tests/apoyo';
import { correr, SESION } from '../productos/tests/catalogo';
import { falla } from '../tests/expo-sqlite';
import {
  alLeer,
  colaDe,
  type EnCola,
  escribirVentasDeLa006,
  filasDeCola,
  idDeVenta,
  tablasDe,
  ventaGuardada,
} from './tests/archivos';
import {
  encender,
  entrar,
  type Proceso,
  reencender,
  salir,
  sesionCerrada,
} from './tests/proceso';
import {
  confirmada,
  efectivo,
  GASEOSA,
  irA,
  LECHE,
  linea,
  llenar,
  PAN,
  rutaDeVentas,
  TARJETA,
  terminar,
  TIENDA,
  YAPE,
} from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const AHORA = Date.parse('2026-12-22T15:42:00Z');
const DE_NUEVO = { ...SESION, token: OTRO_TOKEN };
const NO_DISPONIBLE = error(503, 'no_disponible', MENSAJE.noDisponible);
const INVALIDA = error(422, 'venta_invalida', MENSAJE.ventaInvalida);
const NO_EXISTE = error(404, 'producto_no_existe', MENSAJE.productoNoExiste);

let servidor: ReturnType<typeof prepararCelular>;
let app: Proceso;
beforeEach(() => {
  jest.useFakeTimers();
  irA(AHORA);
  servidor = prepararCelular();
  servidor.productos = TIENDA;
});
afterEach(() => {
  falla.tras = null;
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const ver = () => app.ventas.verVentas();
const pendientes = () => ver().porEnviar.map((v) => v.id);
const guardadas = () => servidor.ventas().map((v) => v.id);
const recorrer = () => terminar(app.ventas.enviarPendientes());

/** Los datos con que salió esa venta cada vez, sin `reloj`, que es el de cada intento. */
const cuerposDe = (id: string) =>
  servidor
    .de('vender')
    .filter((p) => p.ruta.endsWith(id))
    .map((p) => ({ ...p.cuerpo, reloj: 0 }));

/** Otro producto, para que la primera sume S/ 17.00: 4.50 + 9.00 + 1.50 + 2.00. */
const GALLETA = { ...LECHE, id: idDeVenta(900), nombre: 'Galleta de vainilla', precio: 200 };
// Tres ventas: S/ 17.00, 4.50 y 24.00. Suman S/ 45.50 (CA-1).
const DIECISIETE = ventaGuardada(1, 1700, [[LECHE, 1], [GASEOSA, 3], [PAN, 5], [GALLETA, 1]], {
  hora: AHORA - 3 * 60_000,
});
const CUATRO_CINCUENTA = ventaGuardada(2, 450, [[LECHE, 1]], {
  hora: AHORA - 2 * 60_000,
  pago: efectivo(1000),
});
const VEINTICUATRO = ventaGuardada(3, 2400, [[GASEOSA, 8]], {
  hora: AHORA - 60_000,
  pago: TARJETA,
});
/** Una venta de `porEnviar` como tiene que verse. */
const comoSeVe = ({ id, lineas, pago, total, hora }: EnCola, trabada = false) => ({
  id,
  lineas: alLeer(lineas),
  pago,
  total,
  hora,
  trabada,
});
/** Una no aceptada como tiene que verse. */
const noAceptada = ({ id, lineas, pago, total, hora, rechazo }: EnCola, anotada = false) => ({
  id,
  lineas: alLeer(lineas),
  pago,
  total,
  hora,
  mensaje: rechazo,
  anotada,
});

/** El celular ya tenía esas ventas, y la app se abre sin señal si no se dice otra cosa. */
async function con(cola: EnCola[], cortado = true) {
  escribirVentasDeLa006({ cola });
  servidor.cortado = cortado;
  app = await encender();
}

describe('CA-1 y CA-2 · lo que falta enviar', () => {
  it('lleva hora, líneas, medio y total de cada una, de la más antigua a la más nueva', async () => {
    await con([VEINTICUATRO, DIECISIETE, CUATRO_CINCUENTA]);
    expect(ver().porEnviar).toMatchObject([
      comoSeVe(DIECISIETE),
      comoSeVe(CUATRO_CINCUENTA),
      comoSeVe(VEINTICUATRO),
    ]);
    expect(ver().porEnviar.map((v) => v.total)).toEqual([1700, 450, 2400]);
  });

  it('una recién confirmada también, con la hora en que se cobró', async () => {
    servidor.cortado = true;
    app = await encender();
    await llenar(app.ventas, [LECHE, 1], [GASEOSA, 2]);
    const hora = Date.now();
    const id = await confirmada(app.ventas, efectivo(2000));
    const esperada = {
      id,
      lineas: [linea(LECHE, 1), linea(GASEOSA, 2)],
      pago: { medio: 'efectivo', paga_con: 2000 },
      total: 1050,
      hora,
      trabada: false,
    };
    expect(ver().porEnviar).toMatchObject([esperada]);
    app = await reencender(app);
    expect(ver().porEnviar).toMatchObject([esperada]);
  });

  it('CA-2 · se actualiza sola: avisa cuando una sale', async () => {
    await con([DIECISIETE, CUATRO_CINCUENTA]);
    const cuantas: number[] = [];
    app.ventas.suscribirVentas(() => cuantas.push(ver().porEnviar.length));
    servidor.otroCelular(GALLETA);
    servidor.cortado = false;
    await recorrer();
    expect(cuantas.at(-1)).toBe(0);
    expect(cuantas).toContain(1);
  });

  it('CA-2 · con 500 están todas y en orden, entren como entren al archivo', async () => {
    const cola = colaDe(500, GASEOSA);
    // Un orden cualquiera, siempre el mismo: 137 y 500 no tienen divisores comunes.
    await con(cola.map((_, i) => cola[(i * 137) % 500]!));
    expect(pendientes()).toEqual(cola.map((v) => v.id));
    expect(ver().porEnviar[499]).toMatchObject(comoSeVe(cola[499]!));
  });
});

describe('CA-3 · «Enviar ahora»', () => {
  it('sin conexión prueba una vez y no cambia nada', async () => {
    await con([DIECISIETE, CUATRO_CINCUENTA, VEINTICUATRO]);
    const antes = ver().porEnviar;
    const archivo = filasDeCola();
    servidor.pedidos.length = 0;
    await recorrer();
    expect(servidor.enviadas()).toHaveLength(1);
    expect(ver().porEnviar).toMatchObject(antes);
    expect(ver().porEnviar.map((v) => v.trabada)).toEqual([false, false, false]);
    expect(filasDeCola()).toEqual(archivo);
  });

  it('dos toques seguidos hacen un solo recorrido', async () => {
    const cola = colaDe(3, GASEOSA);
    await con(cola);
    servidor.cortado = false;
    servidor.pedidos.length = 0;
    const toques = [app.ventas.enviarPendientes(), app.ventas.enviarPendientes()];
    await terminar(Promise.all(toques));
    expect(servidor.enviadas()).toHaveLength(3);
    expect(guardadas().sort()).toEqual(cola.map((v) => v.id));
  });
});

describe('CA-4 · cuáles están trabadas', () => {
  const trabadas = () => ver().porEnviar.map((v) => v.trabada);

  it.each<[string, Respuesta]>([
    ['503', NO_DISPONIBLE],
    ['un 500 sin formato', { status: 500, texto: 'error' }],
    ['una página web con 200', { status: 200, texto: '<html></html>' }],
    ['una venta a medias', { status: 201, cuerpo: { id: LECHE.id } }],
  ])('con %s, esa queda trabada y las demás no', async (_, respuesta) => {
    const cola = colaDe(3, GASEOSA);
    await con(cola);
    servidor.cortado = false;
    // Sin señal se había probado la primera: ahora va al final.
    servidor.responder('vender', 'normal', respuesta, 'sin_conexion');
    await recorrer();
    expect(ver().porEnviar).toMatchObject([comoSeVe(cola[0]!, false), comoSeVe(cola[2]!, true)]);
  });

  it.each<[string, Respuesta, number]>([
    ['la red falla', 'sin_conexion', 0],
    ['la respuesta se pierde', 'se_pierde', 0],
    ['no contesta en 10 segundos', 'colgado', 10_100],
  ])('si solo %s, no', async (_, respuesta, espera) => {
    escribirVentasDeLa006({ cola: colaDe(1, GASEOSA) });
    servidor.responder('vender', respuesta);
    app = await encender();
    await avanzar(espera);
    expect(servidor.enviadas()).toHaveLength(1);
    expect(trabadas()).toEqual([false]);
  });

  it('manda la última vez: tras un 503, si no hay red deja de estarlo', async () => {
    await con(colaDe(1, GASEOSA), false);
    expect(ver().porEnviar).toEqual([]);
    servidor.responder('vender', NO_DISPONIBLE);
    await llenar(app.ventas, [LECHE, 1]);
    await confirmada(app.ventas, YAPE);
    expect(trabadas()).toEqual([true]);
    servidor.cortado = true;
    await recorrer();
    expect(trabadas()).toEqual([false]);
    servidor.cortado = false;
    servidor.responder('vender', NO_DISPONIBLE);
    await recorrer();
    expect(trabadas()).toEqual([true]);
    await recorrer();
    expect(ver()).toMatchObject({ porEnviar: [], noAceptadas: [] });
  });

  it('avisa del cambio, y no se guarda: al abrir la app todavía no se sabe', async () => {
    const cola = colaDe(1, GASEOSA);
    await con(cola);
    servidor.cortado = false;
    let avisos = 0;
    app.ventas.suscribirVentas(() => (avisos += 1));
    servidor.responder('vender', NO_DISPONIBLE);
    await recorrer();
    expect(trabadas()).toEqual([true]);
    expect(avisos).toBeGreaterThan(0);
    expect(JSON.stringify(filasDeCola())).not.toContain('trabada');
    servidor.cortado = true;
    app = await reencender(app);
    expect(trabadas()).toEqual([false]);
  });
});

/** Dos no aceptadas y dos por enviar, mezcladas. */
const MALA = ventaGuardada(11, 1200, [[LECHE, 2], [GASEOSA, 1]], {
  hora: AHORA - 9 * 60_000,
  rechazo: MENSAJE.ventaInvalida,
});
const OTRA_MALA = ventaGuardada(13, 1800, [[GASEOSA, 6]], {
  hora: AHORA - 7 * 60_000,
  pago: efectivo(2000),
  rechazo: MENSAJE.productoNoExiste,
});
const BUENA = ventaGuardada(12, 300, [[GASEOSA, 1]], { hora: AHORA - 8 * 60_000 });
const OTRA_BUENA = ventaGuardada(14, 450, [[LECHE, 1]], { hora: AHORA - 6 * 60_000 });
const MEZCLA = [MALA, BUENA, OTRA_MALA, OTRA_BUENA];

describe('CA-5 · las no aceptadas', () => {
  it('van aparte, con su monto, sus líneas y el motivo, y no cuentan en las que faltan', async () => {
    await con(MEZCLA);
    expect(ver().noAceptadas).toMatchObject([noAceptada(MALA), noAceptada(OTRA_MALA)]);
    expect(ver().porEnviar).toMatchObject([comoSeVe(BUENA), comoSeVe(OTRA_BUENA)]);
  });

  it('una que el servidor rechaza ahora pasa entera', async () => {
    servidor.responder('vender', INVALIDA);
    app = await encender();
    await llenar(app.ventas, [LECHE, 2]);
    const hora = Date.now();
    const id = await confirmada(app.ventas, TARJETA);
    expect(ver().porEnviar).toEqual([]);
    expect(ver().noAceptadas).toMatchObject([
      {
        id,
        lineas: [linea(LECHE, 2)],
        pago: { medio: 'tarjeta' },
        total: 900,
        hora,
        mensaje: MENSAJE.ventaInvalida,
        anotada: false,
      },
    ]);
  });
});

describe('CA-6 · «Probar otra vez»', () => {
  it('si entra, desaparece: el mismo identificador, los mismos datos y una sola vez', async () => {
    const mala = ventaGuardada(11, 1200, [[LECHE, 2], [GASEOSA, 1]], { rechazo: null });
    escribirVentasDeLa006({ cola: [mala] });
    servidor.responder('vender', INVALIDA);
    app = await encender();
    expect(ver().noAceptadas).toHaveLength(1);
    await avanzar(5000);
    expect(await terminar(app.ventas.probarOtraVez(mala.id))).toBe('listo');
    expect(ver()).toMatchObject({ porEnviar: [], noAceptadas: [] });
    expect(guardadas()).toEqual([mala.id]);
    const [primero, segundo, ...mas] = cuerposDe(mala.id);
    expect(mas).toEqual([]);
    expect(segundo).toEqual(primero);
    expect(segundo).toMatchObject({ total: 1200, hora: mala.hora });
    expect(servidor.producto(LECHE.id).stock).toBe(22);
    expect(filasDeCola()).toEqual([]);
  });

  it('solo esa: la otra no aceptada sigue como estaba', async () => {
    await con([MALA, OTRA_MALA], false);
    await terminar(app.ventas.probarOtraVez(OTRA_MALA.id));
    expect(servidor.enviadas()).toEqual([OTRA_MALA.id]);
    expect(ver().noAceptadas).toMatchObject([noAceptada(MALA)]);
  });

  it('si no entra, vuelve a su lugar con el motivo de ahora, también tras cerrar la app', async () => {
    await con([MALA, OTRA_MALA], false);
    servidor.responder('vender', NO_EXISTE);
    expect(await terminar(app.ventas.probarOtraVez(MALA.id))).toBe('listo');
    const esperadas = [
      { ...noAceptada(MALA), mensaje: MENSAJE.productoNoExiste },
      noAceptada(OTRA_MALA),
    ];
    expect(ver().noAceptadas).toMatchObject(esperadas);
    expect(ver().porEnviar).toEqual([]);
    app = await reencender(app);
    expect(ver().noAceptadas).toMatchObject(esperadas);
    expect(servidor.enviadas()).toEqual([MALA.id]);
  });

  it('sin red queda por enviar, también tras cerrar la app, y llega cuando vuelve', async () => {
    await con([MALA]);
    expect(await terminar(app.ventas.probarOtraVez(MALA.id))).toBe('listo');
    expect(ver()).toMatchObject({ porEnviar: [comoSeVe(MALA)], noAceptadas: [] });
    app = await reencender(app);
    expect(ver()).toMatchObject({ porEnviar: [comoSeVe(MALA)], noAceptadas: [] });
    servidor.cortado = false;
    await recorrer();
    expect(guardadas()).toEqual([MALA.id]);
    expect(ver()).toMatchObject({ porEnviar: [], noAceptadas: [] });
  });

  it('con un 503 queda por enviar y trabada', async () => {
    await con([MALA], false);
    servidor.responder('vender', NO_DISPONIBLE);
    await terminar(app.ventas.probarOtraVez(MALA.id));
    expect(ver()).toMatchObject({ porEnviar: [comoSeVe(MALA, true)], noAceptadas: [] });
  });

  it('dos toques seguidos la envían una vez', async () => {
    await con([MALA], false);
    await terminar(
      Promise.all([app.ventas.probarOtraVez(MALA.id), app.ventas.probarOtraVez(MALA.id)]),
    );
    expect(servidor.enviadas()).toEqual([MALA.id]);
    expect(guardadas()).toEqual([MALA.id]);
  });

  it('en medio del recorrido que la rechazó, igual se envía', async () => {
    escribirVentasDeLa006({ cola: [{ ...MALA, rechazo: null }, BUENA] });
    servidor.responder('vender', INVALIDA);
    const soltar = servidor.retener('vender');
    app = await encender();
    expect(ver().noAceptadas).toHaveLength(1);
    let termino = false;
    void app.ventas.probarOtraVez(MALA.id).then(() => (termino = true));
    await correr();
    soltar('normal');
    await correr();
    expect(termino).toBe(true);
    expect(guardadas().sort()).toEqual([MALA.id, BUENA.id]);
    expect(servidor.enviadas()).toEqual([MALA.id, BUENA.id, MALA.id]);
    expect(ver()).toMatchObject({ porEnviar: [], noAceptadas: [] });
  });

  it('contesta en cuanto se sabe de esa, sin esperar a que se envíen las demás', async () => {
    await con([MALA, BUENA]);
    servidor.cortado = false;
    // La que se prueba se rechaza enseguida; la siguiente deja el pedido abierto.
    servidor.responder('vender', NO_EXISTE, 'colgado');
    let contesto: string | null = null;
    void app.ventas.probarOtraVez(MALA.id).then((resultado) => (contesto = resultado));
    await avanzar(1000);
    expect(contesto).toBe('listo');
    expect(ver().noAceptadas.map((v) => v.id)).toEqual([MALA.id]);
    expect(pendientes()).toEqual([BUENA.id]);
  });

  it('si queda trabada también contesta enseguida, aunque falten muchas', async () => {
    await con([MALA, ...colaDe(5, GASEOSA)]);
    servidor.cortado = false;
    servidor.responder('vender', NO_DISPONIBLE, 'colgado');
    let contesto: string | null = null;
    void app.ventas.probarOtraVez(MALA.id).then((resultado) => (contesto = resultado));
    await avanzar(1000);
    expect(contesto).toBe('listo');
    expect(ver().porEnviar.find((v) => v.id === MALA.id)).toMatchObject({ trabada: true });
  });

  it('va antes que las demás: con 503 para todas, igual se prueba', async () => {
    const mayores = [41, 42, 43].map((n) =>
      ventaGuardada(n, 300, [[GASEOSA, 1]], { hora: MALA.hora - n * 60_000 }),
    );
    await con([...mayores, MALA]);
    servidor.cortado = false;
    servidor.responder('vender', ...Array.from({ length: 20 }, () => NO_DISPONIBLE));
    const antes = servidor.enviadas().length;
    await terminar(app.ventas.probarOtraVez(MALA.id));
    expect(servidor.enviadas()[antes]).toBe(MALA.id);
    expect(ver().porEnviar.find((v) => v.id === MALA.id)).toMatchObject({ trabada: true });
  });

  it('nunca lanza: con el disco fallando la venta sigue en un solo lugar', async () => {
    await con([MALA], false);
    servidor.cortado = true;
    falla.error = new Error('disk I/O error');
    expect(await terminar(app.ventas.probarOtraVez(MALA.id))).toBe('fallo');
    expect([...pendientes(), ...ver().noAceptadas.map((v) => v.id)]).toEqual([MALA.id]);
    falla.error = null;
    app = await reencender(app);
    expect([...pendientes(), ...ver().noAceptadas.map((v) => v.id)]).toEqual([MALA.id]);
  });

  it('nunca lanza: una que ya no está, o sin sesión', async () => {
    await con([MALA], false);
    expect(await terminar(app.ventas.probarOtraVez(idDeVenta(77)))).toBe('fallo');
    expect(servidor.enviadas()).toEqual([]);
    expect(ver().noAceptadas).toMatchObject([noAceptada(MALA)]);
    await sesionCerrada(app);
    expect(await terminar(app.ventas.probarOtraVez(MALA.id))).toBe('fallo');
    expect(servidor.enviadas()).toEqual([]);
  });
});

/** Más operaciones de disco de las que hace cualquiera de los dos: lo comprueba cada grupo. */
const PASOS = 16;
const pasos = Array.from({ length: PASOS }, (_, i) => i);

describe('CA-6 · cerrar la app en medio de «Probar otra vez» no la pierde ni la repite', () => {
  async function morir(operaciones: number, respuesta: Respuesta | 'normal') {
    await con([MALA, OTRA_MALA], false);
    servidor.responder('vender', respuesta);
    falla.tras = operaciones;
    await terminar(app.ventas.probarOtraVez(MALA.id));
    app.matar();
    const sobraron = falla.tras;
    falla.tras = null;
    return sobraron;
  }

  describe.each<[string, Respuesta | 'normal']>([
    ['entra', 'normal'],
    ['la respuesta se pierde', 'se_pierde'],
    ['la rechaza otra vez', NO_EXISTE],
  ])('%s', (_, respuesta) => {
    it.each(pasos)('tras %i operaciones', async (operaciones) => {
      await morir(operaciones, respuesta);
      servidor.cortado = true;
      app = await encender();
      const estan = [...pendientes(), ...ver().noAceptadas.map((v) => v.id)];
      expect(estan).toContain(OTRA_MALA.id);
      expect(new Set(estan).size).toBe(estan.length);
      expect([...estan, ...guardadas()]).toContain(MALA.id);

      servidor.cortado = false;
      // Dos veces: la respuesta puesta arriba pudo quedar sin usar.
      await terminar(app.ventas.probarOtraVez(MALA.id));
      await terminar(app.ventas.probarOtraVez(MALA.id));
      await recorrer();
      await recorrer();
      expect(guardadas()).toEqual([MALA.id]);
      expect(servidor.producto(LECHE.id).stock).toBe(22);
      expect(ver()).toMatchObject({ porEnviar: [], noAceptadas: [noAceptada(OTRA_MALA)] });
    });

    it('con todas las operaciones, llega a terminar', async () => {
      const sobraron = await morir(PASOS, respuesta);
      expect(sobraron).toBeGreaterThan(0);
      expect(sobraron).toBeLessThan(PASOS);
    });
  });
});

describe('CA-7 · «Ya la anoté»', () => {
  it('queda anotada, sigue en la lista y no se envía más', async () => {
    await con([MALA, OTRA_MALA], false);
    let avisos = 0;
    app.ventas.suscribirVentas(() => (avisos += 1));
    expect(await terminar(app.ventas.yaLaAnote(MALA.id))).toBe('listo');
    const esperadas = [noAceptada(MALA, true), noAceptada(OTRA_MALA)];
    expect(ver().noAceptadas).toMatchObject(esperadas);
    expect(avisos).toBeGreaterThan(0);
    app = await reencender(app);
    expect(ver().noAceptadas).toMatchObject(esperadas);
    await recorrer();
    expect(servidor.enviadas()).toEqual([]);
  });

  it('se guarda dentro de `datos`: nada más cambia y no hay columnas nuevas', async () => {
    await con([MALA, OTRA_MALA]);
    const antes = filasDeCola();
    await terminar(app.ventas.yaLaAnote(MALA.id));
    expect(filasDeCola()).toEqual([
      { ...antes[0], datos: { ...antes[0]!.datos, anotada: true } },
      antes[1],
    ]);
    expect(tablasDe(rutaDeVentas())).toEqual({
      actual: ['bodega', 'datos'],
      ultima: ['bodega', 'datos'],
      cola: ['id', 'bodega', 'datos', 'rechazo'],
    });
  });

  it('si no se pudo guardar lo dice, y sigue avisando', async () => {
    await con([MALA]);
    falla.sinEspacio = true;
    expect(await terminar(app.ventas.yaLaAnote(MALA.id))).toBe('fallo');
    expect(ver().noAceptadas).toMatchObject([noAceptada(MALA)]);
    falla.sinEspacio = false;
    expect(await terminar(app.ventas.yaLaAnote(MALA.id))).toBe('listo');
    expect(ver().noAceptadas).toMatchObject([noAceptada(MALA, true)]);
  });

  it('dos toques seguidos dejan una anotada', async () => {
    await con([MALA]);
    const toques = [app.ventas.yaLaAnote(MALA.id), app.ventas.yaLaAnote(MALA.id)];
    expect(await terminar(Promise.all(toques))).toEqual(['listo', 'listo']);
    expect(ver().noAceptadas).toMatchObject([noAceptada(MALA, true)]);
    expect(filasDeCola()).toHaveLength(1);
  });

  it('nada la borra: ni «Salir», ni una sesión cerrada, ni otra venta que entra', async () => {
    await con([MALA], false);
    await terminar(app.ventas.yaLaAnote(MALA.id));
    await llenar(app.ventas, [LECHE, 1]);
    await confirmada(app.ventas, YAPE);
    await salir(app);
    await entrar(app, DE_NUEVO);
    expect(ver().noAceptadas).toMatchObject([noAceptada(MALA, true)]);
    await sesionCerrada(app);
    await entrar(app, SESION);
    expect(ver().noAceptadas).toMatchObject([noAceptada(MALA, true)]);
  });

  it.each(pasos)('morir tras %i operaciones no la pierde', async (operaciones) => {
    await con([MALA, OTRA_MALA]);
    falla.tras = operaciones;
    const resultado = await terminar(app.ventas.yaLaAnote(MALA.id));
    app.matar();
    falla.tras = null;
    app = await encender();
    const [mala, otra] = ver().noAceptadas;
    expect(otra).toMatchObject(noAceptada(OTRA_MALA));
    expect({ ...mala, anotada: false }).toMatchObject(noAceptada(MALA));
    // Si se le dijo que sí, quedó.
    if (resultado === 'listo') expect(mala!.anotada).toBe(true);
    if (operaciones === PASOS - 1) expect(resultado).toBe('listo');
  });

  it('si el rechazo no se pudo guardar, anotarla lo guarda: al abrir no se envía otra vez', async () => {
    const venta = { ...MALA, rechazo: null };
    await con([venta]);
    servidor.cortado = false;
    servidor.responder('vender', NO_EXISTE);
    falla.sinEspacio = true;
    await recorrer();
    falla.sinEspacio = false;
    expect(ver().noAceptadas).toHaveLength(1);
    expect(filasDeCola()).toMatchObject([{ rechazo: null }]);
    expect(await terminar(app.ventas.yaLaAnote(venta.id))).toBe('listo');
    app = await reencender(app);
    await recorrer();
    // Está en el cuaderno: no puede sumarse también en las cuentas.
    expect(guardadas()).toEqual([]);
    expect(ver().noAceptadas).toMatchObject([
      { id: venta.id, anotada: true, mensaje: MENSAJE.productoNoExiste },
    ]);
  });
});

describe('CA-26 · la sesión se cerró antes que «Salir»', () => {
  const SESION_CERRADA = error(401, 'sesion_cerrada', MENSAJE.sesionCerrada);

  /** Dos por enviar y una a medias; al enviar la primera, el servidor dice `sesion_cerrada`. */
  async function cerradaAlEnviar() {
    await con(colaDe(2, GASEOSA));
    await llenar(app.ventas, [LECHE, 2]);
    servidor.cortado = false;
    servidor.responder('vender', SESION_CERRADA);
    await recorrer();
    await sesionCerrada(app);
  }
  const IDS = [idDeVenta(1), idDeVenta(2)];

  it('quien tocó «Salir» no deja la venta a medias, y lo que falta enviar queda', async () => {
    await cerradaAlEnviar();
    // Lo que `ajustes.tsx` encuentra: ya no hay sesión guardada que borrar.
    expect(await terminar(olvidarSesion(SESION.token))).toBe('ninguna');
    await terminar(app.ventas.olvidarVentaActual());
    expect(filasDeCola().map((fila) => fila.id)).toEqual(IDS);
    app = await reencender(app, DE_NUEVO);
    expect(ver().lineas).toEqual([]);
    expect(guardadas()).toEqual(IDS);
  });

  it('si no se tocó «Salir», la venta a medias sigue', async () => {
    await cerradaAlEnviar();
    expect(almacen.has('sesion')).toBe(false);
    app = await reencender(app, DE_NUEVO);
    expect(ver().lineas).toEqual([linea(LECHE, 2)]);
    expect(guardadas()).toEqual(IDS);
  });
});
