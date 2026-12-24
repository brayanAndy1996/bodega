// Ataques a pagar un fiado desde el celular, sin pantallas (spec 011, A1; CA-21, CA-22, CA-24 y
// CA-31): que un pago reste dos veces o ninguna, que la deuda que se ve no sea la del servidor más lo
// que falta enviar, y que quede algo de una persona después de salir. La deuda se suma aparte.
import type { Cliente } from '@mi-bodega/cliente';

import {
  almacen,
  avanzar,
  error,
  expuestoEnAlgunLado,
  MENSAJE,
  prepararCelular,
  type Respuesta,
} from '../acceso/tests/apoyo';
import { correr } from '../productos/tests/catalogo';
import { falla } from '../tests/expo-sqlite';
import { AHORA, MINUTO } from '../ventas/tests/hechas';
import { encenderEntera, type Proceso, reencenderEntera, salirEntera } from '../ventas/tests/proceso';
import {
  CO_01_COMPLETO,
  confirmada,
  fiadoA,
  irA,
  LECHE,
  llevar,
  type Pedida,
  terminar,
  TIENDA_POR_KILO,
} from '../ventas/tests/ventas';
import { CARMEN, CLIENTES, deudaVista, guardado, JULIO, LUCIA, rastrosDe } from './tests/clientes';
import { idDePago, type PagoPorAnotar, unPago } from './tests/pagos';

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
  expect(expuestoEnAlgunLado('Carmen')).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

type Puesta = Respuesta | 'normal';
const NO_DISPONIBLE = error(503, 'no_disponible', MENSAJE.noDisponible);
const DIEZ = unPago(1, CARMEN, 1000);
const anotar = (pago: PagoPorAnotar = DIEZ) => terminar(app.pagos.anotarPago(pago));
const enDuda = (cliente: { id: string } = CARMEN) => app.pagos.pagoEnDuda(cliente.id);
const deuda = (cliente: Cliente = CARMEN) => deudaVista(app, cliente);
const enElServidor = (cliente: Cliente = CARMEN) => servidor.cliente(cliente.id).deuda;
const pagosDe = (cliente: Cliente = CARMEN) =>
  servidor.cuentas(cliente.id).filter((m) => m.tipo === 'pago').map((m) => m.cambio);
const porEnviar = () => app.ventas.verVentas().porEnviar.map((v) => v.id);
async function fiar(cliente: Cliente, ...pedidas: Pedida[]): Promise<string> {
  await llevar(app.ventas, ...pedidas);
  return confirmada(app.ventas, fiadoA(cliente));
}

describe('un fiado que ya entró y cuya respuesta se perdió, y un pago en medio', () => {
  // La 010 y la 011 aceptan que se vea sumado dos veces hasta el reenvío: no puede costar dinero.
  it('se paga y se anula contra lo que sabe el servidor, y al reenviarse cuadra', async () => {
    servidor.responder('vender', 'se_pierde', ...Array<Puesta>(6).fill(NO_DISPONIBLE));
    const id = await fiar(CARMEN, ...CO_01_COMPLETO);
    expect(porEnviar()).toEqual([id]);
    await anotar();
    expect([guardado(app, CARMEN)!.deuda, enElServidor()]).toEqual([1950, 1950]);
    // Lo que se ve de más no se puede cobrar.
    await expect(anotar(unPago(2, CARMEN, 3650))).resolves.toMatchObject({ estado: 'debe_menos' });
    await terminar(app.pagos.anularUnPago(DIEZ.id));
    expect([guardado(app, CARMEN)!.deuda, enElServidor()]).toEqual([2950, 2950]);
    await avanzar(200_000);
    expect(porEnviar()).toEqual([]);
    expect([enElServidor(), deuda()]).toEqual([2950, 2950]);
    expect(pagosDe()).toEqual([-1000]);
  });
});

describe('cambiar de idea con un pago sin respuesta', () => {
  it('otro monto mientras el primero está en camino: lo que se contesta es lo que se anotó', async () => {
    const soltar = servidor.retener('registrar_pago');
    const primero = app.pagos.anotarPago(DIEZ);
    const segundo = app.pagos.anotarPago(unPago(1, CARMEN, 200));
    await correr();
    soltar('normal');
    const quedaron = await terminar(Promise.all([primero, segundo]));
    expect(pagosDe()).toEqual([-1000]);
    expect(deuda()).toBe(250);
    // Nunca «Pago anotado» por los 2.00 que no se anotaron.
    for (const quedo of quedaron as object[]) {
      if ('estado' in quedo && quedo.estado === 'anotado') {
        expect(quedo).toMatchObject({ pago: { cambio: -1000 } });
      }
    }
  });

  it('el que no llegó y el cambiado, también perdido: queda uno solo, y se dice', async () => {
    servidor.responder('registrar_pago', 'se_pierde', NO_DISPONIBLE, 'sin_conexion', NO_DISPONIBLE);
    for (const monto of [1000, 200, 300, 400]) await anotar(unPago(1, CARMEN, monto));
    expect(enDuda()).toMatchObject({ id: DIEZ.id });
    const quedo = await anotar(enDuda()!);
    expect(['anotado', 'ya_habia']).toContain((quedo as { estado: string }).estado);
    expect(pagosDe()).toEqual([-1000]);
    expect([enElServidor(), deuda()]).toEqual([250, 250]);
    expect(enDuda()).toBeNull();
  });

  // Dos «Registrar pago» abiertas de la misma persona, cada una con su identificador.
  it('anotar otro pago suyo no hace olvidar el que sigue sin respuesta y nunca llegó', async () => {
    servidor.responder('registrar_pago', 'sin_conexion');
    await expect(anotar()).resolves.toEqual({ estado: 'sin_conexion' });
    await expect(anotar(unPago(2, CARMEN, 100))).resolves.toMatchObject({ estado: 'anotado' });
    // Los 10.00 que entregó no están en su cuenta: si la app tampoco los recuerda, se perdieron.
    expect(pagosDe()).toEqual([-100]);
    expect(enDuda()).toEqual(DIEZ);
  });
});

describe('de quién queda algo en el celular', () => {
  const RAROS = { deuda: 7_654_310, monto: 1_234_560, queda: 6_419_750 };
  const ROSA: Cliente = { ...LUCIA, nombre: 'Doña Rosa Inventada', deuda: RAROS.deuda, version: 5000 };
  const suyos = ['Rosa Inventada', '7654310', '1234560', '6419750', idDePago(7)];

  it('morir en cada paso de guardar el pago y salir después: ni nombre, ni monto, ni deuda', async () => {
    const quedaron: string[] = [];
    for (let pasos = 0; pasos < 10; pasos += 1) {
      servidor.clientes = [{ ...ROSA, version: 5000 + pasos }];
      app = await reencenderEntera(app);
      falla.tras = pasos;
      await anotar(unPago(7 + pasos, ROSA, RAROS.monto));
      falla.tras = null;
      app = await reencenderEntera(app);
      expect([pasos, guardado(app, ROSA)?.deuda]).toEqual([pasos, 6_419_750]);
      // Antes de salir sí están: la búsqueda sirve.
      expect(rastrosDe('Rosa Inventada', '6419750')).not.toEqual([]);
      await salirEntera(app);
      quedaron.push(...rastrosDe(...suyos).map((r) => `tras ${pasos}: ${r}`));
    }
    expect(quedaron).toEqual([]);
  });

  it('salir con un pago y una anulación en camino, y sus respuestas con el disco ocupado: nada', async () => {
    servidor.clientes = [ROSA];
    app = await reencenderEntera(app);
    await anotar(unPago(6, ROSA, 10));
    const soltarPago = servidor.retener('registrar_pago');
    const soltarAnular = servidor.retener('anular_pago');
    const haciendo = [
      app.pagos.anotarPago(unPago(7, ROSA, RAROS.monto)),
      app.pagos.anularUnPago(idDePago(6)),
    ];
    await correr();
    // Las respuestas llegan en el mismo instante en que se toca «Salir».
    soltarPago('normal');
    soltarAnular('normal');
    await salirEntera(app);
    await terminar(Promise.all(haciendo));
    await avanzar(31_000);
    expect(almacen.has('sesion')).toBe(false);
    expect(rastrosDe(...suyos, '7654300')).toEqual([]);
    expect(app.catalogo.verCatalogo().clientes).toEqual([]);
    expect(app.pagos.pagoEnDuda(ROSA.id)).toBeNull();
  });
});

describe('una tarde cualquiera: fiar, pagar y anular con dos celulares y mala señal', () => {
  /** Siempre los mismos números para la misma semilla. */
  const azar = (semilla: number) => {
    let x = Math.imul(semilla, 2_654_435_761) >>> 0;
    return (hasta: number) => {
      x = (Math.imul(x, 1_664_525) + 1_013_904_223) >>> 0;
      return Math.floor((x / 4_294_967_296) * hasta);
    };
  };

  it.each(Array.from({ length: 25 }, (_, i) => i + 1))('la número %i cuadra', async (semilla) => {
    const hasta = azar(semilla);
    const elegir = <T,>(de: readonly T[]): T | undefined => de[hasta(de.length)];
    const mala = (): Puesta =>
      elegir<Puesta>(['normal', 'normal', 'se_pierde', 'sin_conexion', NO_DISPONIBLE])!;
    const pagos: string[] = [];
    const ventas: string[] = [];
    const dichos = new Map<string, number>();
    let retenida: ((r: Puesta) => void) | null = null;
    const sueltos: Promise<unknown>[] = [];
    for (let paso = 0; paso < 18; paso += 1) {
      irA(Date.now() + 1000);
      switch (hasta(9)) {
        case 0:
          servidor.responder('vender', mala());
          ventas.push(await fiar(CARMEN, [LECHE, 1]));
          // A veces no termina de entrar hasta mucho después.
          if (hasta(2) === 0) servidor.trabadas.add(ventas.at(-1)!);
          else servidor.trabadas.clear();
          break;
        case 1: {
          const pago = enDuda() ?? unPago(100 + paso, CARMEN, elegir([100, 200, 350, 850, 1250])!);
          servidor.responder('registrar_pago', mala());
          const quedo = await anotar(pago);
          pagos.push(pago.id);
          if (typeof quedo === 'object' && quedo.estado === 'anotado') dichos.set(pago.id, Number(quedo.pago.cambio));
          break;
        }
        case 2: {
          const id = elegir(pagos);
          if (id === undefined) break;
          servidor.responder('anular_pago', mala());
          await terminar(app.pagos.anularUnPago(id));
          break;
        }
        case 3: {
          const id = elegir(ventas);
          if (id === undefined) break;
          servidor.responder('anular_venta', mala());
          await terminar(app.hechas.anular(id));
          break;
        }
        case 4:
          ventas.push(servidor.otroCelularFia(CARMEN.id, 500));
          break;
        case 5:
          if (enElServidor() >= 100) pagos.push(servidor.otroCelularPaga(CARMEN.id, 100));
          break;
        case 6: {
          // Una respuesta que llega cuando ya pasaron otras cosas.
          if (retenida) {
            retenida('normal');
            retenida = null;
          } else if (!enDuda()) {
            const id = idDePago(200 + paso);
            pagos.push(id);
            retenida = servidor.retener('registrar_pago');
            sueltos.push(app.pagos.anotarPago({ ...unPago(1, CARMEN, 100), id }));
          }
          await correr();
          break;
        }
        case 7:
          await avanzar(31_000);
          // Con una bajada en medio, el celular sabe lo mismo que el servidor.
          expect([paso, guardado(app, CARMEN)!.deuda]).toEqual([paso, enElServidor()]);
          break;
        default:
          if (retenida) break;
          app = await reencenderEntera(app);
      }
      await correr();
    }
    retenida?.('normal');
    servidor.trabadas.clear();
    await terminar(Promise.all(sueltos));
    await avanzar(5 * MINUTO);
    await terminar(app.catalogo.actualizarCatalogo());
    // Todo entró: lo que se ve es lo del servidor, y los clientes de al lado no cambiaron.
    expect(porEnviar()).toEqual([]);
    expect(deuda()).toBe(enElServidor());
    expect([deuda(JULIO), deuda(LUCIA)]).toEqual([850, 820]);
    const filas = servidor.cuentas(CARMEN.id).filter((m) => m.tipo === 'pago');
    expect(new Set(filas.map((m) => m.id)).size).toBe(filas.length);
    for (const [id, cambio] of dichos) expect(filas.find((m) => m.id === id)?.cambio).toBe(cambio);
  });
});
