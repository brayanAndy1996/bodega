// De «Cobrar» a «Cliente nuevo» y de vuelta (spec 010: CA-17, CA-20, CA-21, CA-25 y CA-29; plan.md,
// «Pantallas»). Junta las pantallas de F2 y las de F3: pasa cuando están las dos.
import { avanzar, campo, escribir, escrito, MENSAJE, prepararCelular } from '../acceso/tests/apoyo';
import { cerrarApp } from '../productos/tests/catalogo';
import { dice, noDice } from '../ventas/tests/anular';
import { boton, elegir, HOY, irACobrar, lineas, pulsar, seLee, venderDeTodo } from '../ventas/tests/pantallas';
import { CO_01_COMPLETO, irA } from '../ventas/tests/ventas';
import { CARMEN, CLIENTES } from './tests/clientes';
import {
  BUSCAR_CLIENTE,
  CLIENTE_NUEVO,
  direccion,
  elegidos,
  FIADO,
  fiandoCo01,
  hay,
  medidasDeSiempre,
  medioElegido,
  NOMBRE,
  persona,
  quienes,
  TEXTO_010 as T,
} from './tests/pantallas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(HOY);
  servidor = prepararCelular();
});
afterEach(async () => {
  medidasDeSiempre();
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const GUARDAR = 'Guardar cliente';
const nuevos = () => servidor.clientes.filter((c) => !CLIENTES.some(({ id }) => id === c.id));

/** Volvió a «Cobrar» con esa persona elegida, la primera, y la venta como estaba. */
function volvioCon(app: Awaited<ReturnType<typeof fiandoCo01>>, nombre: string) {
  expect(app.getPathname()).toBe('/cobrar');
  expect(medioElegido()).toEqual([expect.stringMatching(FIADO)]);
  expect(elegidos()).toEqual([nombre]);
  expect(lineas()).toHaveLength(4);
  dice('Total a cobrar S/ 17.00');
}

describe('CA-20 · alguien nuevo en plena venta', () => {
  it('se guarda, vuelve elegido y se le fía', async () => {
    const app = await fiandoCo01(servidor);
    await pulsar(CLIENTE_NUEVO);
    expect(app.getPathname()).toBe('/cliente/nuevo');
    await escribir(NOMBRE, 'Doña Rosa');
    await pulsar(GUARDAR);
    volvioCon(app, 'Doña Rosa');
    expect(quienes()[0]).toBe('Doña Rosa');
    dice('Sin deuda', 'Con esta deberá S/ 17.00');
    // Ningún nombre viaja en una dirección.
    expect(direccion(app)).not.toMatch(/Rosa/);
    await pulsar('Fiar S/ 17.00 a Doña Rosa');
    dice('Le fiaste a Doña Rosa', 'Ahora debe S/ 17.00');
    expect(servidor.cuentas()).toMatchObject([{ cliente_id: nuevos()[0]!.id, cambio: 1700 }]);
  });

  it('reemplaza a quien estaba elegido', async () => {
    const app = await fiandoCo01(servidor);
    await elegir(persona('Lucía Peña'));
    await pulsar(CLIENTE_NUEVO);
    await escribir(NOMBRE, 'Doña Rosa');
    await pulsar(GUARDAR);
    volvioCon(app, 'Doña Rosa');
  });

  it('volver sin guardar deja a quien estaba', async () => {
    const app = await fiandoCo01(servidor);
    await elegir(persona('Lucía Peña'));
    await pulsar(CLIENTE_NUEVO);
    await escribir(NOMBRE, 'Doña Rosa');
    await pulsar('Volver');
    volvioCon(app, 'Lucía Peña');
    expect(nuevos()).toEqual([]);
  });

  it('con un nombre que ya está ofrece elegirla, y no crea a nadie', async () => {
    const app = await fiandoCo01(servidor);
    await pulsar(CLIENTE_NUEVO);
    await escribir(NOMBRE, 'SRA. CARMEN');
    await pulsar(GUARDAR);
    dice(T.nombreRepetido('Sra. Carmen'));
    expect(hay(T.verCuenta)).toBe(0);
    await pulsar('Elegir a Sra. Carmen');
    volvioCon(app, 'Sra. Carmen');
    await boton('Fiar S/ 17.00 a Sra. Carmen');
    expect(servidor.de('crear_cliente')).toEqual([]);
  });

  it('sin respuesta, y luego con otro nombre: se elige al que quedó, y se le puede fiar', async () => {
    const app = await fiandoCo01(servidor);
    await pulsar(CLIENTE_NUEVO);
    await escribir(NOMBRE, 'Doña Rosa');
    servidor.responder('crear_cliente', 'se_pierde');
    await pulsar(GUARDAR);
    dice(T.sinRespuesta);
    await escribir(NOMBRE, 'Doña Rosa del 101');
    await pulsar(GUARDAR);
    dice(MENSAJE.clienteYaGuardado);
    await pulsar('Elegir a Doña Rosa');
    volvioCon(app, 'Doña Rosa');
    await pulsar('Fiar S/ 17.00 a Doña Rosa');
    await seLee('Le fiaste a');
    expect(nuevos()).toMatchObject([{ nombre: 'Doña Rosa', deuda: 1700 }]);
  });

  it('desde la hoja, «Agregar cliente nuevo» lleva lo que se buscó', async () => {
    const app = await fiandoCo01(servidor);
    await pulsar(T.buscarOtro);
    await escribir(BUSCAR_CLIENTE, 'juana');
    await avanzar(300);
    await pulsar(T.agregarNuevo);
    expect(app.getPathname()).toBe('/cliente/nuevo');
    expect(await escrito(NOMBRE)).toBe('juana');
    expect(direccion(app)).not.toMatch(/juana/i);
    await pulsar(GUARDAR);
    volvioCon(app, 'juana');
    // La hoja no queda abierta detrás.
    noDice('No encuentro a');
  });

  it('lo que se buscó una vez no llena el formulario la siguiente', async () => {
    await fiandoCo01(servidor);
    await pulsar(T.buscarOtro);
    await escribir(BUSCAR_CLIENTE, 'juana');
    await avanzar(300);
    await pulsar(T.agregarNuevo);
    await campo(NOMBRE);
    await pulsar('Volver');
    if (hay('Cerrar')) await pulsar('Cerrar');
    await pulsar(CLIENTE_NUEVO);
    expect(await escrito(NOMBRE)).toBeFalsy();
  });

  it('sin clientes, «Agregar cliente» crea al primero y vuelve con él', async () => {
    const app = await fiandoCo01(servidor, []);
    await pulsar('Agregar cliente');
    await escribir(NOMBRE, 'Doña Rosa');
    await pulsar(GUARDAR);
    volvioCon(app, 'Doña Rosa');
    expect(servidor.clientes).toHaveLength(1);
  });

  it('CA-21 · si se va la señal al escribir, la venta no se pierde y al volver se guarda', async () => {
    const app = await fiandoCo01(servidor);
    await pulsar(CLIENTE_NUEVO);
    await escribir(NOMBRE, 'Doña Rosa');
    servidor.cortado = true;
    await avanzar(31_000);
    dice(T.paraGuardar);
    expect(await boton(GUARDAR)).toBeDisabled();
    servidor.cortado = false;
    await avanzar(31_000);
    await pulsar(GUARDAR);
    volvioCon(app, 'Doña Rosa');
  });

  it('un cliente creado desde «Fiados» no viene elegido en la venta siguiente', async () => {
    const app = await fiandoCo01(servidor);
    await pulsar('Volver');
    await pulsar('Volver');
    await pulsar('Fiados');
    await pulsar(CLIENTE_NUEVO);
    await escribir(NOMBRE, 'Doña Rosa');
    await pulsar(GUARDAR);
    expect(app.getPathname()).toBe(`/cuenta/${nuevos()[0]!.id}`);
    await pulsar('Inicio');
    await irACobrar();
    await elegir(FIADO);
    expect(elegidos()).toEqual([]);
  });
});

it('CA-25 · el nombre corregido se ve al cobrar y en «Venta lista»', async () => {
  await fiandoCo01(servidor);
  await pulsar('Volver');
  await pulsar('Volver');
  await pulsar('Fiados');
  await pulsar(persona('Sra. Carmen'));
  await pulsar('Corregir a Sra. Carmen');
  await escribir(NOMBRE, 'Sra. Carmen del 302');
  servidor.responder('listar_clientes', ...Array.from({ length: 5 }, () => 'sin_conexion' as const));
  await pulsar('Guardar cambios');
  await pulsar('Inicio');
  await irACobrar();
  await elegir(FIADO);
  await elegir(persona('Sra. Carmen del 302'));
  await pulsar('Fiar S/ 17.00 a Sra. Carmen del 302');
  dice('Le fiaste a Sra. Carmen del 302');
  expect(servidor.cuentas()).toMatchObject([{ cliente_id: CARMEN.id }]);
});

it('CA-22 · lo fiado se ve igual en «Cobrar», «Fiados» y «Cuenta», antes y después de enviarse', async () => {
  await fiandoCo01(servidor);
  await elegir(persona('Sra. Carmen'));
  const soltar = servidor.retener('vender');
  await pulsar('Fiar S/ 17.00 a Sra. Carmen');
  dice('Ahora debe S/ 29.50');
  await pulsar('Volver al inicio');
  await pulsar('Fiados');
  dice('S/ 46.20', 'S/ 29.50');
  await pulsar(persona('Sra. Carmen'));
  dice('Te debe S/ 29.50', 'Por enviar');
  soltar('normal');
  await avanzar(31_000);
  dice('Te debe S/ 29.50');
  noDice('Por enviar');
  await pulsar('Inicio');
  await venderDeTodo(...CO_01_COMPLETO);
  await irACobrar();
  await elegir(FIADO);
  dice('Ya debe S/ 29.50');
});
