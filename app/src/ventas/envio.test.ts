// Confirmar y enviar (spec 006, CA-21, CA-25, CA-26, CA-28 y CA-32; contrato/valores.md, «En el
// celular» y «Envío»; ADR 0006). Sin pantallas ni catálogo; con el catálogo, `stock-visto.test.ts`.
import {
  avanzar,
  error,
  expuestoEnAlgunLado,
  MENSAJE,
  OTRO_TOKEN,
  prepararCelular,
  type Respuesta,
  TOKEN,
} from '../acceso/tests/apoyo';
import { AJENA, correr, SESION } from '../productos/tests/catalogo';
import { falla } from '../tests/expo-sqlite';
import {
  encender,
  entrar,
  type Proceso,
  reencender,
  salir,
  sesionCerrada,
} from './tests/proceso';
import {
  CO_01,
  confirmada,
  efectivo,
  enviada,
  enVentas,
  GASEOSA,
  irA,
  LECHE,
  linea,
  llenar,
  PAN,
  TARJETA,
  terminar,
  TIENDA,
  VELA,
  YAPE,
} from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const DE_NUEVO = { ...SESION, token: OTRO_TOKEN };
const NO_DISPONIBLE = error(503, 'no_disponible', MENSAJE.noDisponible);
const SESION_CERRADA = error(401, 'sesion_cerrada', MENSAJE.sesionCerrada);

let servidor: ReturnType<typeof prepararCelular>;
let app: Proceso;
beforeEach(async () => {
  jest.useFakeTimers();
  irA(Date.parse('2026-12-22T15:42:00Z'));
  servidor = prepararCelular();
  servidor.productos = TIENDA;
  app = await encender();
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  expect(expuestoEnAlgunLado(TOKEN)).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const ver = () => app.ventas.verVentas();
const pendientes = () => ver().porEnviar.map((v) => v.id);
const guardadas = () => servidor.ventas().map((v) => v.id);
const cuerpo = (n: number) => servidor.de('vender')[n]!.cuerpo as unknown as Record<string, number>;

/** Un recorrido entero, y a quiénes intentó. */
async function recorrer(): Promise<string[]> {
  const antes = servidor.enviadas().length;
  expect(await terminar(app.ventas.enviarPendientes())).not.toBe('esperando');
  return servidor.enviadas().slice(antes);
}

/** Una venta de 1 leche, confirmada sin señal un segundo después de la anterior. */
async function sinSenal(): Promise<string> {
  const antes = servidor.cortado;
  servidor.cortado = true;
  await avanzar(1000);
  await llenar(app.ventas, [LECHE, 1]);
  const id = await confirmada(app.ventas, efectivo(500));
  servidor.cortado = antes;
  return id;
}

/**
 * Esas ventas en la cola, de la más antigua a la más nueva, y la app cerrada: al encenderla,
 * ninguna ha fallado todavía. Borra los pedidos hechos hasta aquí.
 */
async function conCola(cuantas: number): Promise<string[]> {
  const ids: string[] = [];
  for (let i = 0; i < cuantas; i += 1) ids.push(await sinSenal());
  expect(pendientes()).toEqual(ids);
  app.matar();
  servidor.pedidos.length = 0;
  return ids;
}

describe('confirmar', () => {
  it('CO-01 por unidad: envía la venta entera y la quita de la cola', async () => {
    await llenar(app.ventas, ...CO_01);
    const hora = Date.now();
    const id = await confirmada(app.ventas, efectivo(2000));
    expect(servidor.pedidos).toHaveLength(1);
    expect(servidor.pedidos[0]).toMatchObject({
      metodo: 'PUT',
      ruta: `/v1/ventas/${id}`,
      autorizacion: `Bearer ${TOKEN}`,
    });
    const { reloj, ...datos } = cuerpo(0);
    expect(datos).toEqual({
      lineas: [enviada(LECHE, 1), enviada(GASEOSA, 3), enviada(PAN, 5)],
      pago: { medio: 'efectivo', paga_con: 2000 },
      total: 1500,
      hora,
    });
    expect(reloj).toBeGreaterThanOrEqual(hora);
    expect(reloj).toBeLessThanOrEqual(hora + 50);
    expect(ver()).toMatchObject({
      lineas: [],
      ultima: { total: 1500, vuelto: 500, hora },
      porEnviar: [],
      noAceptadas: [],
    });
    expect(servidor.ventas()).toMatchObject([{ id, total: 1500, hora, marcas: [] }]);
    expect(servidor.producto(LECHE.id).stock).toBe(23);
  });

  it.each([
    ['en efectivo, justo', efectivo(230), 230, 0],
    ['en efectivo, con 5', efectivo(500), 230, 270],
    ['con Yape', YAPE, 237, 0],
    ['con tarjeta', TARJETA, 237, 0],
  ])('CO-02 · S/ 2.37 %s', async (_, pago, total, vuelto) => {
    await llenar(app.ventas, [{ ...LECHE, precio: 237 }, 1]);
    await confirmada(app.ventas, pago);
    expect(cuerpo(0)).toMatchObject({ pago, total });
    expect(ver().ultima).toMatchObject({ total, vuelto });
  });

  it('CA-25 · no espera al servidor: queda por enviar, con sus líneas', async () => {
    servidor.responder('vender', 'colgado');
    await llenar(app.ventas, [LECHE, 2]);
    const id = await confirmada(app.ventas, efectivo(1000));
    expect(ver()).toMatchObject({
      lineas: [],
      ultima: { total: 900, vuelto: 100 },
      porEnviar: [{ id, lineas: [linea(LECHE, 2)] }],
    });
  });

  it('CA-23 · dos toques seguidos guardan una', async () => {
    await llenar(app.ventas, [LECHE, 2]);
    const toques = Promise.all([app.ventas.confirmar(YAPE), app.ventas.confirmar(YAPE)]);
    const [primero] = (await terminar(toques)) as Awaited<typeof toques>;
    expect(guardadas()).toEqual([(primero as { id: string }).id]);
    expect(servidor.producto(LECHE.id).stock).toBe(22);
    expect(ver()).toMatchObject({ lineas: [], porEnviar: [] });
    app = await reencender(app);
    expect(ver()).toMatchObject({ lineas: [], porEnviar: [] });
    expect(servidor.ventas()).toHaveLength(1);
  });

  it('sin líneas no hay venta', async () => {
    await terminar(app.ventas.confirmar(YAPE));
    expect(servidor.pedidos).toEqual([]);
    expect(ver()).toMatchObject({ porEnviar: [], ultima: null });
  });

  it('el identificador nace con la primera línea, y la siguiente venta tiene otro', async () => {
    await llenar(app.ventas, [LECHE, 1]);
    const guardado = enVentas();
    await llenar(app.ventas, [GASEOSA, 1]);
    const una = await confirmada(app.ventas, YAPE);
    expect(guardado).toContain(una);
    await llenar(app.ventas, [LECHE, 1]);
    const otra = await confirmada(app.ventas, YAPE);
    expect(otra).not.toBe(una);
    expect(guardadas()).toEqual([una, otra]);
  });

  it('«Vaciar» y empezar otra también cambia el identificador', async () => {
    await llenar(app.ventas, [LECHE, 1]);
    const guardado = enVentas();
    app.ventas.vaciar();
    await llenar(app.ventas, [LECHE, 1]);
    expect(guardado).not.toContain(await confirmada(app.ventas, YAPE));
  });

  it('la última venta es la última, y sobrevive a cerrar la app', async () => {
    await llenar(app.ventas, ...CO_01);
    await confirmada(app.ventas, efectivo(2000));
    await avanzar(60_000);
    await llenar(app.ventas, [LECHE, 1]);
    const hora = Date.now();
    const id = await confirmada(app.ventas, efectivo(1000));
    // 009: también cuál es, para saber después si se anuló.
    expect(ver().ultima).toEqual({ id, total: 450, vuelto: 550, hora });
    app = await reencender(app);
    expect(ver().ultima).toEqual({ id, total: 450, vuelto: 550, hora });
  });
});

describe('CA-25 · el envío', () => {
  it('cada intento lleva la hora de la venta y el reloj de ese momento', async () => {
    const hora = Date.now() + 1000 + 50;
    const id = await sinSenal();
    const DOS_DIAS = 2 * 24 * 60 * 60 * 1000;
    irA(hora + DOS_DIAS);
    expect(await recorrer()).toEqual([id]);
    const [antes, despues] = [cuerpo(0), cuerpo(1)];
    expect(antes.hora).toBe(hora);
    expect(despues.reloj).toBeGreaterThanOrEqual(hora + DOS_DIAS);
    expect(despues.reloj).toBeLessThanOrEqual(hora + DOS_DIAS + 50);
    // Lo demás es idéntico: el servidor lo compara al repetir.
    expect({ ...despues, reloj: 0 }).toEqual({ ...antes, reloj: 0 });
    expect(servidor.ventas()).toMatchObject([{ id, hora, marcas: [] }]);
  });

  it('al encender la app envía lo pendiente, de la más antigua a la más nueva', async () => {
    const ids = await conCola(3);
    app = await encender();
    expect(servidor.enviadas()).toEqual(ids);
    expect(guardadas()).toEqual(ids);
    expect(pendientes()).toEqual([]);
    expect(servidor.producto(LECHE.id).stock).toBe(21);
  });

  it('una por pedido: la segunda sale cuando contestaron la primera', async () => {
    const ids = await conCola(2);
    const soltar = servidor.retener('vender');
    app = await encender();
    void app.ventas.enviarPendientes();
    void app.ventas.enviarPendientes();
    await avanzar(5000);
    expect(servidor.enviadas()).toEqual([ids[0]]);
    soltar('normal');
    await correr();
    expect(servidor.enviadas()).toEqual(ids);
    expect(guardadas()).toEqual(ids);
  });

  it('`enviarPendientes` termina cuando termina el recorrido en curso', async () => {
    await conCola(1);
    const soltar = servidor.retener('vender');
    app = await encender();
    let termino = false;
    void app.ventas.enviarPendientes().then(() => (termino = true));
    await avanzar(3000);
    expect(termino).toBe(false);
    soltar('normal');
    await correr();
    expect(termino).toBe(true);
  });

  it('la que se confirma durante un recorrido se envía al terminar, sin esperar más', async () => {
    const [primera] = await conCola(1);
    const soltar = servidor.retener('vender');
    app = await encender();
    await llenar(app.ventas, [GASEOSA, 1]);
    const segunda = await confirmada(app.ventas, YAPE);
    expect(servidor.enviadas()).toEqual([primera]);
    soltar('normal');
    await correr();
    expect(guardadas()).toEqual([primera, segunda]);
  });

  it('sin respuesta en 10 segundos queda por enviar y el recorrido termina', async () => {
    const ids = await conCola(3);
    servidor.responder('vender', 'colgado');
    app = await encender();
    await avanzar(9_900);
    expect(servidor.enviadas()).toEqual([ids[0]]);
    await avanzar(200);
    expect(servidor.enviadas()).toEqual([ids[0]]);
    expect(pendientes()).toEqual(ids);
    // La que no alcanzó a subir va al final.
    expect(await recorrer()).toEqual([ids[1], ids[2], ids[0]]);
    expect(pendientes()).toEqual([]);
  });

  it('si la respuesta se pierde, se repite y queda una sola', async () => {
    await llenar(app.ventas, [LECHE, 2]);
    servidor.responder('vender', 'se_pierde');
    const id = await confirmada(app.ventas, YAPE);
    expect(guardadas()).toEqual([id]);
    expect(pendientes()).toEqual([id]);
    expect(await recorrer()).toEqual([id]);
    expect(guardadas()).toEqual([id]);
    expect(servidor.producto(LECHE.id).stock).toBe(22);
    expect(ver()).toMatchObject({ porEnviar: [], noAceptadas: [] });
    // Ya no está en el archivo: no se envía nunca más.
    app = await reencender(app);
    expect(servidor.enviadas()).toEqual([id, id]);
  });

  it('nunca lanza, tampoco sin sesión o con el disco fallando', async () => {
    await sinSenal();
    falla.error = new Error('disk I/O error');
    await expect(terminar(app.ventas.enviarPendientes())).resolves.toBeUndefined();
    falla.error = null;
    await sesionCerrada(app);
    await expect(terminar(app.ventas.enviarPendientes())).resolves.toBeUndefined();
  });
});

describe('CA-32 · una trabada no frena a las demás', () => {
  it('con siete y la primera trabada, llegan las otras seis en el primer recorrido', async () => {
    const ids = await conCola(7);
    servidor.trabadas.add(ids[0]!);
    app = await encender();
    expect(servidor.enviadas()).toEqual(ids);
    expect(guardadas()).toEqual(ids.slice(1));
    expect(pendientes()).toEqual([ids[0]]);
  });

  it('con las dos primeras trabadas, llegan las otras cinco en el segundo', async () => {
    const ids = await conCola(7);
    servidor.trabadas.add(ids[0]!).add(ids[1]!);
    app = await encender();
    expect(servidor.enviadas()).toEqual(ids.slice(0, 2));
    const segundo = await recorrer();
    expect(segundo.slice(0, 5)).toEqual(ids.slice(2));
    expect(segundo.slice(5).sort()).toEqual(ids.slice(0, 2).sort());
    expect(guardadas()).toEqual(ids.slice(2));
    expect(pendientes()).toEqual(ids.slice(0, 2));
    // Una nueva pasa delante de las trabadas, y cuando el servidor puede, llegan.
    await llenar(app.ventas, [GASEOSA, 1]);
    const antes = servidor.enviadas().length;
    const nueva = await confirmada(app.ventas, YAPE);
    expect(servidor.enviadas()[antes]).toBe(nueva);
    servidor.trabadas.clear();
    await recorrer();
    expect(pendientes()).toEqual([]);
    expect(servidor.ventas()).toHaveLength(8);
  });

  it('dos trabadas que no van seguidas no terminan el recorrido', async () => {
    const ids = await conCola(5);
    servidor.trabadas.add(ids[0]!).add(ids[2]!);
    app = await encender();
    expect(servidor.enviadas()).toEqual(ids);
    expect(pendientes()).toEqual([ids[0], ids[2]]);
  });

  it('una no aceptada en medio también rompe la seguidilla', async () => {
    const ids = await conCola(4);
    servidor.responder(
      'vender',
      NO_DISPONIBLE,
      error(422, 'venta_invalida', MENSAJE.ventaInvalida),
      NO_DISPONIBLE,
    );
    app = await encender();
    expect(servidor.enviadas()).toEqual(ids);
    expect(guardadas()).toEqual([ids[3]]);
  });

  it.each<[string, Respuesta]>([
    ['503', NO_DISPONIBLE],
    ['un 500 sin formato', { status: 500, texto: 'error' }],
    ['una página web con 200', { status: 200, texto: '<html></html>' }],
    ['una venta a medias', { status: 201, cuerpo: { id: LECHE.id } }],
  ])('dos seguidas con %s terminan el recorrido; una, no', async (_, respuesta) => {
    const ids = await conCola(3);
    servidor.responder('vender', respuesta);
    app = await encender();
    expect(servidor.enviadas()).toEqual(ids);
    expect(pendientes()).toEqual([ids[0]]);

    const otras = [await sinSenal(), await sinSenal(), await sinSenal()];
    app.matar();
    servidor.responder('vender', respuesta, respuesta);
    servidor.pedidos.length = 0;
    app = await encender();
    expect(servidor.enviadas()).toEqual([ids[0], otras[0]]);
    expect(pendientes()).toEqual([ids[0], ...otras]);
  });

  it('sin red se intenta una sola, que después va al final', async () => {
    const ids = await conCola(4);
    servidor.cortado = true;
    app = await encender();
    expect(servidor.enviadas()).toEqual([ids[0]]);
    servidor.cortado = false;
    expect(await recorrer()).toEqual([ids[1], ids[2], ids[3], ids[0]]);
    expect(pendientes()).toEqual([]);
  });

  it('al encender la app se olvida cuáles fallaron', async () => {
    const ids = await conCola(3);
    servidor.cortado = true;
    app = await encender();
    app.matar();
    servidor.cortado = false;
    servidor.pedidos.length = 0;
    app = await encender();
    expect(servidor.enviadas()).toEqual(ids);
  });
});

describe('CA-28 · una que el servidor no acepta', () => {
  it.each([
    [400, 'pedido_invalido', 'La app envió algo que el servidor no entiende. Actualiza la app.'],
    [404, 'producto_no_existe', MENSAJE.productoNoExiste],
    [422, 'venta_invalida', MENSAJE.ventaInvalida],
    [409, 'venta_ya_guardada', MENSAJE.ventaYaGuardada],
  ])('%i %s: sigue guardada, no frena a las demás y no se envía más', async (status, codigo, mensaje) => {
    const ids = await conCola(3);
    servidor.responder('vender', error(status, codigo, mensaje));
    app = await encender();
    expect(servidor.enviadas()).toEqual(ids);
    expect(guardadas()).toEqual(ids.slice(1));
    expect(ver()).toMatchObject({ porEnviar: [], noAceptadas: [{ id: ids[0], mensaje }] });
    expect(await recorrer()).toEqual([]);

    app = await reencender(app);
    expect(servidor.enviadas()).toHaveLength(3);
    expect(ver()).toMatchObject({ porEnviar: [], noAceptadas: [{ id: ids[0], mensaje }] });
    // Sigue entera en el celular.
    expect(enVentas()).toContain(ids[0]);
    expect(enVentas()).toContain(LECHE.id);
  });

  it('se cuentan todas, y sobreviven a «Salir»', async () => {
    const mal = error(422, 'venta_invalida', MENSAJE.ventaInvalida);
    await conCola(3);
    servidor.responder('vender', mal, mal);
    app = await encender();
    expect(ver().noAceptadas).toHaveLength(2);
    await salir(app);
    await entrar(app, DE_NUEVO);
    expect(ver().noAceptadas).toHaveLength(2);
  });
});

describe('CA-26 · con qué sesión se envía', () => {
  const tokens = () => servidor.de('vender').map((p) => p.autorizacion);

  it.each<[string, (proceso: Proceso) => Promise<void>]>([
    ['«Salir»', salir],
    ['`sesion_cerrada`', sesionCerrada],
  ])('sobreviven a %s, no salen sin sesión y se envían al volver', async (_, cerrar) => {
    const ids = [await sinSenal(), await sinSenal()];
    await cerrar(app);
    servidor.pedidos.length = 0;
    void app.ventas.enviarPendientes();
    await avanzar(65_000);
    expect(servidor.pedidos).toEqual([]);

    await entrar(app, DE_NUEVO);
    expect(servidor.enviadas()).toEqual(ids);
    expect(tokens()).toEqual([`Bearer ${OTRO_TOKEN}`, `Bearer ${OTRO_TOKEN}`]);
    expect(pendientes()).toEqual([]);
  });

  it.each<[string, () => Promise<void>]>([
    [
      'sin cerrar la app',
      async () => {
        await sesionCerrada(app);
        await entrar(app, AJENA);
      },
    ],
    ['tras cerrarla', async () => void (app = await reencender(app, AJENA))],
  ])('la de otra bodega no las envía ni las cuenta, %s', async (_, cambiar) => {
    servidor.cortado = true;
    const suya = await sinSenal();
    servidor.pedidos.length = 0;
    await cambiar();
    servidor.cortado = false;
    expect(ver()).toMatchObject({ porEnviar: [], noAceptadas: [] });
    expect(await recorrer()).toEqual([]);
    // La otra vende lo suyo.
    await llenar(app.ventas, [VELA, 1]);
    const ajena = await confirmada(app.ventas, YAPE);
    expect(servidor.enviadas()).toEqual([ajena]);

    await sesionCerrada(app);
    await entrar(app, SESION);
    expect(servidor.enviadas()).toEqual([ajena, suya]);
    expect(tokens()).toEqual([`Bearer ${OTRO_TOKEN}`, `Bearer ${TOKEN}`]);
  });

  it('si la cuenta cambia en medio de un recorrido, no sigue con la nueva', async () => {
    const ids = await conCola(3);
    const soltar = servidor.retener('vender');
    app = await encender();
    await sesionCerrada(app);
    await entrar(app, AJENA);
    soltar(NO_DISPONIBLE);
    await correr();
    await recorrer();
    expect(servidor.enviadas()).toEqual([ids[0]]);
    expect(ver().porEnviar).toEqual([]);
    await sesionCerrada(app);
    await entrar(app, SESION);
    expect(guardadas().sort()).toEqual(ids);
  });

  it('con `sesion_cerrada` el recorrido termina y ninguna se pierde', async () => {
    const ids = await conCola(3);
    servidor.responder('vender', SESION_CERRADA);
    app = await encender();
    expect(servidor.enviadas()).toEqual([ids[0]]);
    expect(guardadas()).toEqual([]);
    await sesionCerrada(app);
    await entrar(app, DE_NUEVO);
    expect(guardadas()).toEqual(ids);
  });
});
