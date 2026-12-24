// `pagos.ts` y anular una venta fiada, sin pantallas (spec 011, CA-20 a CA-22, CA-24, CA-28 y CA-31;
// plan.md, «Contratos»; contrato/valores.md, «En el celular» y «Textos»). La deuda que se ve se suma
// aparte en `tests/clientes.ts`; los montos están escritos a mano.
import type { Cliente, MedioDeCobro } from '@mi-bodega/cliente';

import {
  avanzar,
  error,
  expuestoEnAlgunLado,
  MENSAJE,
  prepararCelular,
  type Respuesta,
  TOKEN,
} from '../acceso/tests/apoyo';
import { AJENA, correr, delDuenoEnElCelular, SESION } from '../productos/tests/catalogo';
import { falla, recibido } from '../tests/expo-sqlite';
import { AHORA, MINUTO } from '../ventas/tests/hechas';
import {
  encenderEntera,
  encenderSola,
  type Proceso,
  reencenderEntera,
  salirEntera,
} from '../ventas/tests/proceso';
import {
  CO_01_COMPLETO,
  confirmada,
  fiadoA,
  GASEOSA,
  irA,
  LECHE,
  llevar,
  type Pedida,
  terminar,
  TIENDA_POR_KILO,
  YAPE,
} from '../ventas/tests/ventas';
import {
  CARMEN,
  CLIENTES,
  deudaVista,
  guardado,
  JULIO,
  LUCIA,
  rastrosDe,
  seguirDeuda,
} from './tests/clientes';
import { comoViajaElPago, fiadoTrabado, idDePago, type PagoPorAnotar, unPago } from './tests/pagos';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
let app: Proceso;
beforeEach(async () => {
  jest.useFakeTimers();
  irA(AHORA);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
  servidor.clientes = CLIENTES;
  app = await encenderEntera();
});
afterEach(async () => {
  Object.assign(falla, { sinEspacio: false, tras: null });
  await correr();
  app.matar();
  expect(servidor.violaciones).toEqual([]);
  expect(delDuenoEnElCelular()).toEqual([]);
  expect(expuestoEnAlgunLado('Carmen')).toEqual([]);
  expect(expuestoEnAlgunLado(TOKEN)).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const NO_DISPONIBLE = error(503, 'no_disponible', MENSAJE.noDisponible);
const SESION_CERRADA = error(401, 'sesion_cerrada', MENSAJE.sesionCerrada);
/** S/ 10.00 en efectivo de los S/ 12.50 que debe. */
const DIEZ = unPago(1, CARMEN, 1000);

const anotar = (pago: PagoPorAnotar = DIEZ) => terminar(app.pagos.anotarPago(pago));
const anular = (id: string) => terminar(app.pagos.anularUnPago(id));
const enDuda = (cliente: Cliente = CARMEN) => app.pagos.pagoEnDuda(cliente.id);
const deuda = (cliente: Cliente = CARMEN) => deudaVista(app, cliente);
const enElServidor = (cliente: Cliente = CARMEN) => servidor.cliente(cliente.id).deuda;
const pagosDe = (cliente: Cliente = CARMEN) =>
  servidor.cuentas(cliente.id).filter((m) => m.tipo === 'pago').map((m) => [m.id, m.cambio]);
async function fiar(cliente: Cliente, ...pedidas: Pedida[]): Promise<string> {
  await llevar(app.ventas, ...pedidas);
  return confirmada(app.ventas, fiadoA(cliente));
}
/** Le fía S/ 17.00 a Carmen, y ese fiado no termina de enviarse. */
const conUnoTrabado = async () => {
  const id = await fiadoTrabado(servidor, () => fiar(CARMEN, ...CO_01_COMPLETO));
  expect(app.ventas.verVentas().porEnviar).toMatchObject([{ id, trabada: true }]);
  return id;
};
/** Las bajadas de clientes no traen nada: lo nuevo solo puede venir de la respuesta. */
const sinBajadas = () =>
  servidor.responder('listar_clientes', ...Array<Respuesta>(4).fill('sin_conexion'));
/** Debe ese monto en el servidor y en el celular. */
async function debiendo(cuanto: number) {
  app.matar();
  servidor.clientes = [{ ...CARMEN, deuda: cuanto, version: 2000 }, JULIO, LUCIA];
  app = await encenderEntera();
  expect(deuda()).toBe(cuanto);
}

describe('CA-24 · `anotarPago`: la deuda cambia en ese instante', () => {
  it('10.00 en efectivo de 12.50: queda en 2.50, sin esperar a la bajada, y no salta con ella', async () => {
    const deudas = seguirDeuda(app, CARMEN);
    sinBajadas();
    const quedo = await anotar();
    expect(quedo).toEqual({
      estado: 'anotado',
      pago: expect.objectContaining({
        id: DIEZ.id, tipo: 'pago', cambio: -1000, medio: 'efectivo', redondeo: 0, anulado: null,
      }) as object,
      cliente: servidor.cliente(CARMEN.id),
    });
    expect(servidor.de('registrar_pago')).toMatchObject([
      { ruta: `/v1/clientes/${CARMEN.id}/pagos/${DIEZ.id}`, cuerpo: { monto: 1000, medio: 'efectivo' } },
    ]);
    expect(guardado(app, CARMEN)!.deuda).toBe(250);
    await avanzar(200_000);
    expect(deudas()).toEqual([1250, 250]);
    // Nadie más cambió.
    expect([deuda(JULIO), deuda(LUCIA)]).toEqual([850, 820]);
  });

  it.each<[MedioDeCobro, number, number, number]>([
    ['efectivo', 850, 7, 0],
    ['yape_plin', 850, 0, 7],
    ['tarjeta', 857, 0, 0],
  ])('debe 8.57 y paga con %s %d: redondeo %d y queda %d', async (medio, monto, redondeo, queda) => {
    await debiendo(857);
    await expect(anotar(unPago(1, CARMEN, monto, medio))).resolves.toMatchObject({
      estado: 'anotado',
      pago: { medio, redondeo },
      cliente: { id: CARMEN.id, deuda: queda },
    });
    expect(deuda()).toBe(queda);
  });

  it('queda guardada aunque la app muera', async () => {
    await anotar();
    servidor.cortado = true;
    app = await reencenderEntera(app);
    expect(deuda()).toBe(250);
  });

  it('con el celular lleno se anota y se ve igual', async () => {
    falla.sinEspacio = true;
    await expect(anotar()).resolves.toMatchObject({ estado: 'anotado' });
    expect(deuda()).toBe(250);
  });

  it('con un fiado suyo trabado también, y no salta cuando ese fiado entra', async () => {
    const deudas = seguirDeuda(app, CARMEN);
    await conUnoTrabado();
    await expect(anotar()).resolves.toMatchObject({ estado: 'anotado', cliente: { deuda: 250 } });
    // 2.50 en el servidor y 17.00 por enviar.
    expect([guardado(app, CARMEN)!.deuda, deuda()]).toEqual([250, 1950]);
    await avanzar(31_000);
    servidor.trabadas.clear();
    await avanzar(31_000);
    expect(app.ventas.verVentas().porEnviar).toEqual([]);
    expect(enElServidor()).toBe(1950);
    expect(deudas()).toEqual([1250, 2950, 1950]);
  });

  it('una respuesta más vieja que lo que ya bajó no la devuelve atrás', async () => {
    const soltar = servidor.retener('registrar_pago');
    const anotando = app.pagos.anotarPago(DIEZ);
    await correr();
    servidor.yaPago(CARMEN.id, DIEZ.id, comoViajaElPago(DIEZ));
    const { cliente, movimientos } = (
      servidor.cuentaDe(CARMEN.id) as { cuerpo: { cliente: Cliente; movimientos: object[] } }
    ).cuerpo;
    servidor.otroCelularFia(CARMEN.id, 500);
    await avanzar(5_000);
    await terminar(app.catalogo.actualizarCatalogo());
    expect(deuda()).toBe(750);
    soltar({ status: 201, cuerpo: { cliente, pago: movimientos[0] } });
    await expect(terminar(anotando)).resolves.toMatchObject({ estado: 'anotado' });
    expect(deuda()).toBe(750);
  });
});

describe('CA-21 · sin respuesta', () => {
  it.each<[string, Respuesta]>([
    ['la red falla', 'sin_conexion'],
    ['se anotó y la respuesta se perdió', 'se_pierde'],
    ['contesta otra cosa', { status: 200, texto: '<html></html>' }],
    ['contesta el pago de otra persona', { status: 201, cuerpo: { pago: null, cliente: LUCIA } }],
  ])('%s: lo dice, queda en duda, y otro toque lo anota una sola vez', async (_, respuesta) => {
    servidor.responder('registrar_pago', respuesta);
    expect(enDuda()).toBeNull();
    await expect(anotar()).resolves.toEqual({ estado: 'sin_conexion' });
    // La pantalla abre con ese: mismo identificador, monto y medio. El de nadie más.
    expect(enDuda()).toEqual({ id: DIEZ.id, cliente: CARMEN.id, monto: 1000, medio: 'efectivo' });
    expect(enDuda(JULIO)).toBeNull();
    await expect(anotar(enDuda()!)).resolves.toMatchObject({
      estado: 'anotado',
      cliente: { deuda: 250 },
    });
    expect(enDuda()).toBeNull();
    expect(pagosDe()).toEqual([[DIEZ.id, -1000]]);
    expect([deuda(), enElServidor()]).toEqual([250, 250]);
    const [uno, otro] = servidor.de('registrar_pago');
    expect([otro!.ruta, otro!.texto]).toEqual([uno!.ruta, uno!.texto]);
  });

  it('a los 10 segundos deja de esperar', async () => {
    servidor.responder('registrar_pago', 'colgado');
    let quedo: unknown = 'esperando';
    void app.pagos.anotarPago(DIEZ).then((r) => {
      quedo = r;
    });
    await avanzar(9_900);
    expect(quedo).toBe('esperando');
    await avanzar(200);
    expect(quedo).toEqual({ estado: 'sin_conexion' });
    expect(enDuda()).toEqual(DIEZ);
  });

  it('dos toques hacen un solo pedido, y los dos saben en qué quedó', async () => {
    const dos = [app.pagos.anotarPago(DIEZ), app.pagos.anotarPago({ ...DIEZ })];
    const [uno, otro] = (await terminar(Promise.all(dos))) as object[];
    expect(uno).toMatchObject({ estado: 'anotado' });
    expect(otro).toEqual(uno);
    expect(servidor.de('registrar_pago')).toHaveLength(1);
    expect(deuda()).toBe(250);
  });

  it('si cambia el monto, el servidor dice que el primero entró: la deuda se pone al día', async () => {
    servidor.responder('registrar_pago', 'se_pierde');
    await anotar();
    await expect(anotar(unPago(1, CARMEN, 200))).resolves.toEqual({
      estado: 'ya_habia',
      cliente: servidor.cliente(CARMEN.id),
      mensaje: 'El pago que tocaste antes sí se anotó. Revisa la cuenta antes de anotar otro.',
    });
    expect(deuda()).toBe(250);
    expect(enDuda()).toBeNull();
    expect(pagosDe()).toEqual([[DIEZ.id, -1000]]);
  });

  it('si mientras tanto lo anularon, lo dice', async () => {
    servidor.responder('registrar_pago', 'se_pierde');
    await anotar();
    irA(Date.now() + MINUTO);
    const cuando = Date.now();
    servidor.otroCelularAnulaPago(DIEZ.id);
    await expect(anotar()).resolves.toMatchObject({
      estado: 'ya_anulado',
      pago: { id: DIEZ.id, anulado: cuando },
      cliente: { deuda: 1250 },
    });
    expect(deuda()).toBe(1250);
    expect(enDuda()).toBeNull();
  });

  it('un 503 después no aclara nada: sigue en duda', async () => {
    servidor.responder('registrar_pago', 'se_pierde', NO_DISPONIBLE);
    await anotar();
    await expect(anotar()).resolves.toEqual({
      estado: 'fallo',
      mensaje: 'El servidor no responde. Prueba de nuevo en un minuto.',
    });
    expect(enDuda()).toEqual(DIEZ);
  });

  it.each<[string, Respuesta]>([
    ['404', error(404, 'cliente_no_existe', MENSAJE.clienteNoExiste)],
    ['422', error(422, 'pago_invalido', MENSAJE.pagoInvalido)],
  ])('un %s sí: deja de estar en duda', async (_, respuesta) => {
    servidor.responder('registrar_pago', 'sin_conexion', respuesta);
    await anotar();
    expect(enDuda()).toEqual(DIEZ);
    await expect(anotar()).resolves.toMatchObject({ estado: 'fallo' });
    expect(enDuda()).toBeNull();
  });

  it('un 422 con otro monto no borra la duda que ya había: el servidor no miró cuál era', async () => {
    servidor.responder('registrar_pago', 'se_pierde');
    await anotar();
    // S/ 0.05 en efectivo: el servidor lo rechaza por el monto.
    await expect(anotar(unPago(1, CARMEN, 5))).resolves.toEqual({
      estado: 'fallo',
      mensaje: MENSAJE.pagoInvalido,
    });
    expect(enDuda()).toEqual(DIEZ);
    // Terminarlo lo deja anotado una sola vez.
    await expect(anotar(enDuda()!)).resolves.toMatchObject({
      estado: 'anotado',
      cliente: { deuda: 250 },
    });
    expect(enDuda()).toBeNull();
    expect(pagosDe()).toEqual([[DIEZ.id, -1000]]);
  });

  it('un 422 por cambiar solo el medio tampoco la borra', async () => {
    // S/ 8.57 con Yape sí se puede; en efectivo, no.
    const yape = unPago(1, CARMEN, 857, 'yape_plin');
    servidor.responder('registrar_pago', 'se_pierde');
    await anotar(yape);
    await expect(anotar(unPago(1, CARMEN, 857))).resolves.toEqual({
      estado: 'fallo',
      mensaje: MENSAJE.pagoInvalido,
    });
    expect(enDuda()).toEqual(yape);
    await expect(anotar(enDuda()!)).resolves.toMatchObject({ estado: 'anotado' });
    expect(enDuda()).toBeNull();
    expect(pagosDe()).toEqual([[yape.id, -857]]);
  });

  it('dos en duda de la misma persona: primero el más antiguo, y cada uno se aclara por su lado', async () => {
    const [uno, dos] = [DIEZ, unPago(2, CARMEN, 200)];
    servidor.responder('registrar_pago', 'se_pierde', 'sin_conexion', 'sin_conexion');
    await anotar(uno);
    await anotar(dos);
    expect(enDuda()).toEqual(uno);
    // Repetir el primero sin respuesta no lo manda al final.
    await anotar(uno);
    expect(enDuda()).toEqual(uno);
    // En su cuenta aparece solo el primero: el segundo sigue sin saberse.
    app.pagos.olvidarSiAparece(CARMEN.id, servidor.cuentas(CARMEN.id));
    expect(enDuda()).toEqual(dos);
    await expect(anotar(enDuda()!)).resolves.toMatchObject({
      estado: 'anotado',
      cliente: { deuda: 50 },
    });
    expect(enDuda()).toBeNull();
    expect(pagosDe()).toEqual([[uno.id, -1000], [dos.id, -200]]);
  });

  it('un 422 sin nada en duda no deja una', async () => {
    await expect(anotar(unPago(1, CARMEN, 5))).resolves.toMatchObject({ estado: 'fallo' });
    expect(enDuda()).toBeNull();
  });

  it('si la app muere, ya no se recuerda, y nunca estuvo en un archivo: el pago está o no está', async () => {
    servidor.responder('registrar_pago', 'se_pierde');
    await anotar();
    expect(rastrosDe(DIEZ.id)).toEqual([]);
    expect(recibido.filter((orden) => orden.includes(DIEZ.id))).toEqual([]);
    app = await reencenderEntera(app);
    expect(enDuda()).toBeNull();
    expect(pagosDe()).toEqual([[DIEZ.id, -1000]]);
    expect(deuda()).toBe(250);
  });
});

describe('lo que el servidor no acepta', () => {
  const DEBE_MENOS = 'Ahora debe menos que eso. Mira cuánto debe y anota el pago otra vez.';

  it('CA-24 · otro celular ya le cobró: lo dice y la deuda se pone al día', async () => {
    servidor.otroCelularPaga(CARMEN.id, 1000);
    sinBajadas();
    await expect(anotar()).resolves.toEqual({
      estado: 'debe_menos', cliente: servidor.cliente(CARMEN.id), mensaje: DEBE_MENOS,
    });
    expect(deuda()).toBe(250);
    expect(pagosDe()).toHaveLength(1);
    expect(enDuda()).toBeNull();
  });

  it('CA-24 · lo mismo con un fiado suyo trabado', async () => {
    await conUnoTrabado();
    servidor.otroCelularPaga(CARMEN.id, 1000);
    await expect(anotar()).resolves.toMatchObject({ estado: 'debe_menos', cliente: { deuda: 250 } });
    expect([guardado(app, CARMEN)!.deuda, deuda()]).toEqual([250, 1950]);
  });

  it.each<[number, string, string]>([
    [404, 'cliente_no_existe', 'Ese cliente no está en tu bodega.'],
    [
      422,
      'pago_invalido',
      'Escribe cuánto te pagó. En efectivo, sin céntimos sueltos: S/ 8.50, no S/ 8.57.',
    ],
    [503, 'no_disponible', 'El servidor no responde. Prueba de nuevo en un minuto.'],
  ])('%i: «fallo» con su mensaje, y la deuda sigue', async (status, codigo, mensaje) => {
    servidor.responder('registrar_pago', error(status, codigo, mensaje));
    await expect(anotar()).resolves.toEqual({ estado: 'fallo', mensaje });
    expect(deuda()).toBe(1250);
  });
});

describe('CA-22 · `enviarSusFiados`', () => {
  const porEnviar = () => app.ventas.verVentas().porEnviar.map((v) => v.id);
  /** Sin internet, le fía a esas personas; después vuelve la señal y todavía no se envía nada. */
  async function fiadosSinSenal(...aQuienes: [Cliente, ...Pedida[]][]) {
    servidor.cortado = true;
    const ids: string[] = [];
    for (const [cliente, ...pedidas] of aQuienes) ids.push(await fiar(cliente, ...pedidas));
    expect(porEnviar()).toEqual(ids);
    servidor.cortado = false;
    servidor.pedidos.length = 0;
    return ids;
  }

  it('primero salen los suyos, y después se paga contra lo que ya sabe el servidor', async () => {
    const [deLucia, uno, otro] = await fiadosSinSenal(
      [LUCIA, [LECHE, 1]],
      [CARMEN, ...CO_01_COMPLETO],
      [CARMEN, [GASEOSA, 1]],
    );
    await expect(terminar(app.pagos.enviarSusFiados(CARMEN.id))).resolves.toBeUndefined();
    expect(servidor.enviadas().slice(0, 2).sort()).toEqual([uno!, otro!].sort());
    expect(porEnviar().filter((id) => id !== deLucia)).toEqual([]);
    // 12.50, 17.00 y 3.00.
    expect(guardado(app, CARMEN)!.deuda).toBe(3250);
    await expect(anotar(unPago(1, CARMEN, 3250))).resolves.toMatchObject({
      estado: 'anotado', cliente: { deuda: 0 },
    });
  });

  it('sin nada suyo por enviar, termina enseguida y no pide nada', async () => {
    servidor.pedidos.length = 0;
    await expect(terminar(app.pagos.enviarSusFiados(CARMEN.id))).resolves.toBeUndefined();
    expect(servidor.pedidos).toEqual([]);
  });

  it('si el servidor no contesta, espera 3 segundos entre todos y no más', async () => {
    const ids = await fiadosSinSenal([CARMEN, ...CO_01_COMPLETO], [CARMEN, [LECHE, 1]]);
    const soltarUno = servidor.retener('vender');
    servidor.retener('vender');
    let termino = false;
    void app.pagos.enviarSusFiados(CARMEN.id).then(() => {
      termino = true;
    });
    await avanzar(2_000);
    soltarUno('normal');
    await avanzar(900);
    expect(termino).toBe(false);
    await avanzar(200);
    expect(termino).toBe(true);
    expect(porEnviar()).toHaveLength(1);
    expect(ids).toContain(porEnviar()[0]);
  });

  it('con uno trabado termina, y se puede pagar hasta lo que sabe el servidor', async () => {
    const id = await conUnoTrabado();
    await expect(terminar(app.pagos.enviarSusFiados(CARMEN.id))).resolves.toBeUndefined();
    expect(porEnviar()).toEqual([id]);
    await expect(anotar(unPago(1, CARMEN, 1250))).resolves.toMatchObject({
      estado: 'anotado', cliente: { deuda: 0 },
    });
    // «Quedará debiendo S/ 17.00», nunca en cero.
    expect(deuda()).toBe(1700);
  });

  it('sin sesión no lanza', async () => {
    app.matar();
    app = encenderSola();
    await expect(terminar(app.pagos.enviarSusFiados(CARMEN.id))).resolves.toBeUndefined();
  });
});

describe('CA-24 · `anularUnPago`', () => {
  it('8.50 con 0.07 de redondeo: vuelven 8.57 en ese instante, y no salta después', async () => {
    await debiendo(857);
    await anotar(unPago(1, CARMEN, 850));
    const deudas = seguirDeuda(app, CARMEN);
    sinBajadas();
    irA(Date.now() + MINUTO);
    const cuando = Date.now();
    const quedo = await anular(idDePago(1));
    expect(quedo).toEqual({
      estado: 'anulado',
      pago: expect.objectContaining({ id: idDePago(1), cambio: -850, anulado: cuando }) as object,
      cliente: servidor.cliente(CARMEN.id),
    });
    expect(guardado(app, CARMEN)!.deuda).toBe(857);
    await avanzar(200_000);
    expect(deudas()).toEqual([0, 857]);
  });

  it('con un fiado suyo trabado también', async () => {
    await anotar();
    await conUnoTrabado();
    const deudas = seguirDeuda(app, CARMEN);
    await expect(anular(DIEZ.id)).resolves.toMatchObject({ estado: 'anulado', cliente: { deuda: 1250 } });
    expect([guardado(app, CARMEN)!.deuda, deuda()]).toEqual([1250, 2950]);
    await avanzar(31_000);
    servidor.trabadas.clear();
    await avanzar(31_000);
    expect(deudas()).toEqual([1950, 2950]);
  });

  it('si además se quita el redondeo de un pago posterior, vale lo que dice el servidor', async () => {
    await debiendo(857);
    await anotar(unPago(1, CARMEN, 500, 'yape_plin'));
    await anotar(unPago(2, CARMEN, 350));
    expect(deuda()).toBe(0);
    await expect(anular(idDePago(1))).resolves.toMatchObject({ cliente: { deuda: 507 } });
    expect(deuda()).toBe(507);
  });

  it('sin respuesta, otra vez: se anula una sola', async () => {
    await anotar();
    servidor.responder('anular_pago', 'se_pierde');
    await expect(anular(DIEZ.id)).resolves.toEqual({ estado: 'sin_conexion' });
    await expect(anular(DIEZ.id)).resolves.toMatchObject({ estado: 'anulado', cliente: { deuda: 1250 } });
    expect(servidor.cuentas(CARMEN.id).filter((m) => m.tipo === 'anulacion')).toHaveLength(1);
    // No es un pago por anotar.
    expect(enDuda()).toBeNull();
  });

  it('el que ya anuló otro celular se ve anulado, sin asustar', async () => {
    await anotar();
    servidor.otroCelularAnulaPago(DIEZ.id);
    await expect(anular(DIEZ.id)).resolves.toMatchObject({ estado: 'anulado' });
    expect(deuda()).toBe(1250);
  });

  it('dos toques hacen un solo pedido', async () => {
    await anotar();
    const dos = [app.pagos.anularUnPago(DIEZ.id), app.pagos.anularUnPago(DIEZ.id)];
    const [uno, otro] = (await terminar(Promise.all(dos))) as object[];
    expect(uno).toMatchObject({ estado: 'anulado' });
    expect(otro).toEqual(uno);
    expect(servidor.de('anular_pago')).toHaveLength(1);
  });

  it.each<[string, Respuesta, string]>([
    // El del servidor habla de ver, y aquí se anula.
    ['403', error(403, 'solo_dueno', MENSAJE.soloDueno), 'Solo el dueño puede anular un pago.'],
    ['404', error(404, 'pago_no_existe', MENSAJE.pagoNoExiste), 'Ese pago no está en tu bodega.'],
    ['503', NO_DISPONIBLE, 'El servidor no responde. Prueba de nuevo en un minuto.'],
  ])('un %s: «fallo» con su texto, y la deuda sigue', async (_, respuesta, mensaje) => {
    await anotar();
    servidor.responder('anular_pago', respuesta);
    await expect(anular(DIEZ.id)).resolves.toEqual({ estado: 'fallo', mensaje });
    expect(deuda()).toBe(250);
  });
});

describe('CA-24 y CA-28 · `anular` una venta fiada', () => {
  const anularVenta = (id: string) => terminar(app.hechas.anular(id));

  it('entrega a su cliente, y la deuda y el stock vuelven en ese instante', async () => {
    const id = await fiar(CARMEN, ...CO_01_COMPLETO);
    const deudas = seguirDeuda(app, CARMEN);
    sinBajadas();
    await expect(anularVenta(id)).resolves.toMatchObject({
      estado: 'anulada',
      venta: { id, pago: fiadoA(CARMEN), total: 1700 },
      cliente: { id: CARMEN.id, deuda: 1250 },
    });
    expect(guardado(app, CARMEN)!.deuda).toBe(1250);
    expect(app.catalogo.verCatalogo().productos.find((p) => p.id === LECHE.id)!.stock).toBe(24);
    expect(app.ventas.verVentas().ultima).toMatchObject({ id, fiado: true, anulada: true });
    await avanzar(200_000);
    expect(deudas()).toEqual([2950, 1250]);
  });

  it('con otro fiado suyo trabado también', async () => {
    const id = await fiar(CARMEN, [LECHE, 1]);
    await conUnoTrabado();
    // 12.50, 4.50 y 17.00 por enviar.
    expect(deuda()).toBe(3400);
    await expect(anularVenta(id)).resolves.toMatchObject({ cliente: { deuda: 1250 } });
    expect(deuda()).toBe(2950);
  });

  it('CO-07 · si ya había pagado una parte, queda a favor', async () => {
    servidor.clientes = [{ ...LUCIA, deuda: 0, version: 2000 }];
    await avanzar(31_000);
    const id = await fiar(LUCIA, ...CO_01_COMPLETO);
    await anotar(unPago(1, LUCIA, 1000));
    expect(deuda(LUCIA)).toBe(700);
    await expect(anularVenta(id)).resolves.toMatchObject({ cliente: { id: LUCIA.id, deuda: -1000 } });
    expect(deuda(LUCIA)).toBe(-1000);
  });

  it('una que no es fiada no trae a nadie', async () => {
    await llevar(app.ventas, [LECHE, 1]);
    const id = await confirmada(app.ventas, YAPE);
    const quedo = await anularVenta(id);
    expect(quedo).toMatchObject({ estado: 'anulada' });
    expect((quedo as { cliente?: Cliente }).cliente).toBeUndefined();
  });

  it('CA-28 · en la cola: ni la pide ni habla de devolver', async () => {
    const id = await conUnoTrabado();
    await expect(anularVenta(id)).resolves.toEqual({
      estado: 'fallo',
      mensaje: 'Este fiado todavía no llegó a internet. Lo podrás anular cuando llegue.',
    });
    expect(servidor.de('anular_venta')).toEqual([]);
  });

  it('CA-28 · no aceptada: tampoco', async () => {
    servidor.responder('vender', error(404, 'cliente_no_existe', MENSAJE.clienteNoExiste));
    const id = await fiar(CARMEN, ...CO_01_COMPLETO);
    await expect(anularVenta(id)).resolves.toEqual({
      estado: 'fallo',
      mensaje: 'Este fiado no entró a tus cuentas ni a su deuda. Táchalo de tu cuaderno.',
    });
  });
});

describe('CA-31 · la sesión se cierra', () => {
  const HACER: [string, 'registrar_pago' | 'anular_pago', () => Promise<unknown>][] = [
    ['anotar', 'registrar_pago', () => app.pagos.anotarPago(unPago(2, CARMEN, 100))],
    ['anular', 'anular_pago', () => app.pagos.anularUnPago(DIEZ.id)],
  ];
  const entrarConOtra = async () => {
    servidor.clientes = [];
    void app.catalogo.abrirCatalogo(AJENA, app.ventas.abrirVentas(AJENA));
    await correr();
  };
  const CERRAR: [string, () => Promise<void>][] = [
    ['«Salir»', () => salirEntera(app)],
    ['entrar con otra bodega', entrarConOtra],
  ];

  it.each(HACER)('%s con `sesion_cerrada`: borra a los clientes, como en cualquier otra ruta', async (_, ruta, hacer) => {
    await anotar();
    servidor.responder(ruta, SESION_CERRADA);
    await expect(terminar(hacer())).resolves.toEqual({ estado: 'cerrada' });
    await correr();
    expect(app.catalogo.verCatalogo()).toMatchObject({
      clientes: [], fallo: { codigo: 'sesion_cerrada' },
    });
    expect(rastrosDe('Carmen')).toEqual([]);
  });

  it.each(HACER)('%s sin sesión no pide nada', async (_, ruta, hacer) => {
    await anotar();
    await salirEntera(app);
    servidor.pedidos.length = 0;
    await expect(terminar(hacer())).resolves.toEqual({ estado: 'cerrada' });
    expect(servidor.de(ruta)).toEqual([]);
  });

  it.each(HACER.flatMap(([que, ruta, hacer]) => CERRAR.map(([como, cerrar]) => ({ que, ruta, hacer, como, cerrar }))))(
    '$que: la respuesta que llega después de $como se descarta',
    async ({ ruta, hacer, cerrar }) => {
      await anotar();
      const soltar = servidor.retener(ruta);
      const haciendo = hacer();
      await correr();
      const cliente = servidor.cliente(CARMEN.id);
      const { movimientos } = (servidor.cuentaDe(CARMEN.id) as { cuerpo: { movimientos: object[] } }).cuerpo;
      await cerrar();
      const [suyo] = movimientos;
      const pago =
        ruta === 'anular_pago'
          ? { ...suyo, anulado: Date.now() }
          : { ...suyo, id: idDePago(2), cambio: -100 };
      soltar({ status: 201, cuerpo: { pago, cliente } });
      await expect(terminar(haciendo)).resolves.toEqual({ estado: 'cerrada' });
      await correr();
      expect(app.catalogo.verCatalogo().clientes).toEqual([]);
      expect(rastrosDe('Carmen')).toEqual([]);
    },
  );

  it('una caída que se sabe tarde, ya fuera, no deja un pago en duda', async () => {
    const soltar = servidor.retener('registrar_pago');
    const anotando = app.pagos.anotarPago(DIEZ);
    await correr();
    await salirEntera(app);
    soltar('sin_conexion');
    await expect(terminar(anotando)).resolves.toEqual({ estado: 'cerrada' });
    // Otra persona de la misma bodega entra en el mismo celular.
    const otraVez = { ...SESION, token: AJENA.token };
    void app.catalogo.abrirCatalogo(otraVez, app.ventas.abrirVentas(otraVez));
    await correr();
    expect(enDuda()).toBeNull();
  });
});
