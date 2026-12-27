// Las ventas junto al catálogo (spec 006, CA-25, CA-26, CA-27 y CA-28; contrato/valores.md,
// «Envío» y «Stock que se ve»; por kilo, spec 008, CA-23): lo que ve cualquier pantalla y cuándo se envía solo. Al final, la
// app de verdad: abrirla, «Salir» y `sesion_cerrada`.
import { corregirStock, type Producto } from '@mi-bodega/cliente';
import { screen } from 'expo-router/testing-library';

import {
  abrirApp,
  almacen,
  avanzar,
  error,
  expuestoEnAlgunLado,
  guardarSesion,
  irALaLista,
  irAAjustes,
  llenarIngreso,
  MENSAJE,
  montosQueSeCortan,
  OTRO_TOKEN,
  prepararCelular,
  TOKEN,
  tocable,
  tocar,
  uuid,
  volverDelFondo,
} from '../acceso/tests/apoyo';
import { textoDeStock } from '../calculo';
import { guardarEnCatalogo, verCatalogo } from '../productos/catalogo';
import { AJENA, cerrarApp, correr, enElArchivo } from '../productos/tests/catalogo';
import { falla } from '../tests/expo-sqlite';
import { abrirPantalla, seVe, stocksPintados, stocksVistos } from './tests/app';
import {
  COMPRA,
  confirmada,
  GASEOSA,
  laVenta,
  LECHE,
  linea,
  llenar,
  llevar,
  PAN,
  PAPA,
  PAPA_3,
  PAPA_TRAS_COMPRA,
  type Pedida,
  pesa,
  por,
  QUESO,
  terminar,
  TIENDA,
  TIENDA_POR_KILO,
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

const SESION_CERRADA = error(401, 'sesion_cerrada', MENSAJE.sesionCerrada);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  servidor = prepararCelular();
  servidor.productos = TIENDA;
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const venta = () => laVenta().verVentas();
const pendientes = () => venta().porEnviar.map((v) => v.id);
const guardadas = () => servidor.ventas().map((v) => v.id);

async function vende(...lineas: [Producto, number][]): Promise<string> {
  await llenar(laVenta(), ...lineas);
  return confirmada(laVenta(), YAPE);
}

describe('CA-27 · el stock que se ve', () => {
  it('baja al confirmar y no salta al llegar la respuesta', async () => {
    await abrirPantalla();
    const soltar = servidor.retener('vender');
    await llenar(laVenta(), [LECHE, 2], [GASEOSA, 1]);
    // A medias todavía no resta.
    expect(stocksVistos(LECHE)).toEqual([24]);
    await confirmada(laVenta(), YAPE);
    expect([seVe(LECHE)?.stock, seVe(GASEOSA)?.stock, seVe(PAN)?.stock]).toEqual([22, 23, 46]);
    // El catálogo sigue diciendo lo del servidor: una bajada en medio no lo estropea.
    expect(enElArchivo()).toMatch(/stock\\*":24/);
    await avanzar(5_000);
    expect(pendientes()).toHaveLength(1);
    soltar('normal');
    await correr();
    expect(guardadas()).toHaveLength(1);
    expect(pendientes()).toEqual([]);
    expect(stocksVistos(LECHE)).toEqual([24, 22]);
    expect(stocksVistos(GASEOSA)).toEqual([24, 23]);
  });

  it('con la respuesta, los productos entran al catálogo y a su archivo', async () => {
    await abrirPantalla();
    // Sin más bajadas: lo nuevo solo puede venir de la respuesta.
    servidor.responder('listar_productos', 'sin_conexion', 'sin_conexion', 'sin_conexion');
    await vende([LECHE, 2], [GASEOSA, 1]);
    const enCatalogo = (p: Producto) => verCatalogo().productos.find((q) => q.id === p.id);
    expect(enCatalogo(LECHE)).toEqual(servidor.producto(LECHE.id));
    expect(enCatalogo(GASEOSA)).toEqual(servidor.producto(GASEOSA.id));
    expect(servidor.producto(LECHE.id).stock).toBe(22);
    expect(stocksVistos(LECHE)).toEqual([24, 22]);
    await cerrarApp();
    expect(enElArchivo()).toMatch(/stock\\*":22/);
    expect(enElArchivo()).toMatch(/stock\\*":23/);
  });

  it('si otro celular vendió, queda el del servidor', async () => {
    await abrirPantalla();
    const soltar = servidor.retener('vender');
    servidor.otroCelularVende(LECHE.id, 5);
    await vende([LECHE, 2]);
    soltar('normal');
    await correr();
    expect(stocksVistos(LECHE)).toEqual([24, 22, 17]);
  });

  it('suma todas las ventas por enviar, también tras cerrar la app sin señal', async () => {
    await abrirPantalla();
    servidor.cortado = true;
    await vende([LECHE, 2], [PAN, 5]);
    await vende([LECHE, 3]);
    expect([seVe(LECHE)?.stock, seVe(PAN)?.stock]).toEqual([19, 41]);
    await screen.unmount();
    await cerrarApp();
    await abrirPantalla();
    expect([seVe(LECHE)?.stock, seVe(PAN)?.stock]).toEqual([19, 41]);
    // Una bajada en medio no lo mueve.
    servidor.cortado = false;
    servidor.responder('vender', 'sin_conexion');
    await avanzar(31_000);
    servidor.cortado = true;
    await avanzar(1_000);
    expect(stocksVistos(PAN)).toEqual([41]);
  });

  it('no cambia `contado`: uno sin contar queda bajo cero y sigue sin contar', async () => {
    await abrirPantalla();
    servidor.cortado = true;
    await vende([VELA, 2]);
    expect(seVe(VELA)).toEqual({ ...VELA, stock: -2, contado: false });
    expect(seVe(PAN)).toEqual(PAN);
  });

  it('lo que pasó a kilo no se resta de sus gramos', async () => {
    await abrirPantalla();
    servidor.responder('vender', 'sin_conexion', 'sin_conexion');
    const id = await vende([LECHE, 2]);
    servidor.otroCelular({ id: LECHE.id, se_vende_por: 'kilo', stock: 5000, contado: true });
    await avanzar(31_000);
    expect(seVe(LECHE)).toMatchObject({ se_vende_por: 'kilo', stock: 5000 });
    // Al llegar se cobra y no mueve stock.
    await avanzar(31_000);
    expect(servidor.ventas()).toMatchObject([{ id, marcas: ['forma_cambiada'] }]);
    expect(seVe(LECHE)?.stock).toBe(5000);
  });

  it('CA-28 · una no aceptada deja de restar', async () => {
    await abrirPantalla();
    const soltar = servidor.retener('vender');
    await vende([LECHE, 2]);
    soltar(error(422, 'venta_invalida', MENSAJE.ventaInvalida));
    await correr();
    expect(venta()).toMatchObject({ porEnviar: [], noAceptadas: [{ mensaje: MENSAJE.ventaInvalida }] });
    expect(stocksVistos(LECHE)).toEqual([24, 22, 24]);
  });

  it('la venta por enviar de otra bodega no se resta', async () => {
    await abrirPantalla();
    servidor.cortado = true;
    await vende([LECHE, 2]);
    servidor.cortado = false;
    await screen.unmount();
    await cerrarApp();
    await abrirPantalla(AJENA);
    expect(seVe(LECHE)?.stock).toBe(24);
  });

  it('si no se puede borrar del archivo la que ya llegó, no se resta dos veces', async () => {
    await abrirPantalla();
    const soltar = servidor.retener('vender');
    await vende([LECHE, 2]);
    falla.sinEspacio = true;
    soltar('normal');
    await correr();
    expect(servidor.producto(LECHE.id).stock).toBe(22);
    expect(stocksVistos(LECHE)).toEqual([24, 22]);
  });

  it('contar con una venta por enviar: 46 se ve 44, se cuentan 40 y quedan 40', async () => {
    await abrirPantalla();
    servidor.cortado = true;
    await vende([PAN, 2]);
    expect(seVe(PAN)?.stock).toBe(44);
    servidor.cortado = false;

    // Lo que hace la hoja: primero envía y después corrige lo que se veía.
    await terminar(laVenta().enviarPendientes());
    expect(pendientes()).toEqual([]);
    await contar(44, 40);
  });

  it('también si ya había entrado sin que el celular lo supiera', async () => {
    await abrirPantalla();
    servidor.responder('vender', 'se_pierde');
    const id = await vende([PAN, 2]);
    expect(servidor.producto(PAN.id).stock).toBe(44);
    await terminar(laVenta().enviarPendientes());
    expect(guardadas()).toEqual([id]);
    expect(pendientes()).toEqual([]);
    expect(seVe(PAN)?.stock).toBe(44);
    await contar(44, 40);
  });

  async function contar(habia: number, hay: number) {
    const datos = { producto_id: PAN.id, se_vende_por: 'unidad' as const, habia, hay };
    const resultado = await terminar(
      corregirStock('http://servidor.prueba', TOKEN, uuid(777), { ...datos, motivo: 'conteo' }),
    );
    expect(resultado).toMatchObject({ estado: 'listo', datos: { stock: hay } });
    void guardarEnCatalogo(TOKEN, servidor.producto(PAN.id));
    await avanzar(31_000);
    expect(servidor.producto(PAN.id).stock).toBe(hay);
    expect(seVe(PAN)?.stock).toBe(hay);
  }
});

describe('008 · CA-23 · el stock que se ve, por kilo', () => {
  beforeEach(() => {
    servidor.productos = TIENDA_POR_KILO;
  });

  async function vendeDeTodo(...pedidas: Pedida[]): Promise<string> {
    await llevar(laVenta(), ...pedidas);
    return confirmada(laVenta(), YAPE);
  }

  it('3 kilos y «2 soles» por enviar: 2.429 kg, y no salta al llegar la respuesta', async () => {
    await abrirPantalla();
    const soltar = servidor.retener('vender');
    await llevar(laVenta(), ['a', PAPA_3, por(200)]);
    // A medias todavía no resta.
    expect(seVe(PAPA_3)).toEqual(PAPA_3);
    await confirmada(laVenta(), YAPE);
    expect(seVe(PAPA_3)?.stock).toBe(2429);
    expect(textoDeStock(seVe(PAPA_3)!)).toEqual({ texto: 'Quedan 2.429 kg', tono: 'normal' });
    await avanzar(5_000);
    soltar('normal');
    await correr();
    expect(guardadas()).toHaveLength(1);
    expect(servidor.producto(PAPA_3.id).stock).toBe(2429);
    expect(stocksVistos(PAPA_3)).toEqual([3000, 2429]);
    expect(stocksPintados(PAPA_3)).toEqual([3000, 2429]);
  });

  it('dos pesadas y un monto se restan sumados, también en varias ventas y tras cerrar', async () => {
    await abrirPantalla();
    servidor.cortado = true;
    await vendeDeTodo(...COMPRA);
    expect(seVe(PAPA_3)?.stock).toBe(PAPA_TRAS_COMPRA);
    await vendeDeTodo(['a', PAPA_3, pesa(150)], ['b', PAPA_3, pesa(150)], ['c', QUESO, por(500)]);
    const esperados = [1452, 2773, 23];
    const seVen = () => [PAPA_3, QUESO, LECHE].map((p) => seVe(p)?.stock);
    expect(seVen()).toEqual(esperados);
    await screen.unmount();
    await cerrarApp();
    await abrirPantalla();
    expect(seVen()).toEqual(esperados);
    servidor.cortado = false;
    await avanzar(31_000);
    expect(pendientes()).toEqual([]);
    expect(seVen()).toEqual(esperados);
    expect([PAPA_3, QUESO, LECHE].map((p) => servidor.producto(p.id).stock)).toEqual(esperados);
    expect(stocksPintados(PAPA_3)).toEqual([1452]);
  });

  it('«Otro monto» no cambia ningún stock', async () => {
    await abrirPantalla();
    servidor.cortado = true;
    await vendeDeTodo(['a', 305]);
    for (const producto of TIENDA_POR_KILO) expect(seVe(producto)).toEqual(producto);
  });

  it('más de lo que hay queda bajo cero, y uno sin contar sigue sin contar', async () => {
    const sinContar = { ...QUESO, stock: 0, contado: false };
    servidor.productos = [PAPA_3, sinContar];
    await abrirPantalla();
    servidor.cortado = true;
    await vendeDeTodo(['a', PAPA_3, pesa(3500)], ['b', sinContar, pesa(500)]);
    expect(textoDeStock(seVe(PAPA_3)!).texto).toBe('Faltan registrar 0.5 kg');
    expect(seVe(QUESO)).toEqual({ ...sinContar, stock: -500 });
    expect(textoDeStock(seVe(QUESO)!).texto).toBe('Sin contar');
  });

  it('las líneas de la otra forma no restan, en ningún sentido', async () => {
    await abrirPantalla();
    servidor.responder('vender', 'sin_conexion', 'sin_conexion');
    const id = await vendeDeTodo(['a', PAPA_3, por(200)], ['b', PAPA_3, pesa(677)], [GASEOSA, 2]);
    servidor.otroCelular({ id: PAPA_3.id, se_vende_por: 'unidad', stock: 30, contado: true });
    servidor.otroCelular({ id: GASEOSA.id, se_vende_por: 'kilo', stock: 5000, contado: true });
    await avanzar(31_000);
    expect(pendientes()).toEqual([id]);
    expect([seVe(PAPA_3)?.stock, seVe(GASEOSA)?.stock]).toEqual([30, 5000]);
    // Al llegar se cobra y no mueve ninguno.
    await avanzar(31_000);
    expect(servidor.ventas()).toMatchObject([{ id, marcas: ['forma_cambiada'] }]);
    expect([seVe(PAPA_3)?.stock, seVe(GASEOSA)?.stock]).toEqual([30, 5000]);
  });

  it('con las dos formas en la misma venta resta solo la de ahora', async () => {
    const porUnidad = { ...PAPA_3, se_vende_por: 'unidad' as const, precio: 60, stock: 30 };
    servidor.productos = [porUnidad];
    await abrirPantalla();
    servidor.cortado = true;
    await vendeDeTodo(['a', PAPA_3, pesa(677)], [porUnidad, 4], ['b', PAPA_3, por(200)]);
    expect(seVe(PAPA_3)?.stock).toBe(26);
    servidor.cortado = false;
    await avanzar(31_000);
    expect(servidor.producto(PAPA_3.id).stock).toBe(26);
    expect(seVe(PAPA_3)?.stock).toBe(26);
  });

  it('una no aceptada deja de restar', async () => {
    await abrirPantalla();
    const soltar = servidor.retener('vender');
    await vendeDeTodo(['a', PAPA_3, por(200)]);
    soltar(error(422, 'venta_invalida', MENSAJE.ventaInvalida));
    await correr();
    expect(venta()).toMatchObject({ porEnviar: [], noAceptadas: [{ total: 200 }] });
    expect(stocksPintados(PAPA_3)).toEqual([3000, 2429, 3000]);
  });
});

describe('CA-25 · se envía sola', () => {
  it('al volver la señal con la app abierta, con la siguiente bajada', async () => {
    await abrirPantalla();
    servidor.cortado = true;
    const ids = [await vende([LECHE, 1]), await vende([GASEOSA, 1])];
    await avanzar(65_000);
    expect(pendientes()).toEqual(ids);
    servidor.cortado = false;
    await avanzar(31_000);
    expect(guardadas().sort()).toEqual(ids);
    expect(pendientes()).toEqual([]);
  });

  it('al volver a la app', async () => {
    await abrirPantalla();
    servidor.responder('vender', 'sin_conexion');
    const id = await vende([LECHE, 1]);
    expect(guardadas()).toEqual([]);
    await volverDelFondo(5);
    expect(guardadas()).toEqual([id]);
  });

  it('CA-32 · una trabada vuelve a probarse cada 30 segundos, una vez por bajada', async () => {
    await abrirPantalla();
    servidor.cortado = true;
    const id = await vende([LECHE, 1]);
    servidor.cortado = false;
    servidor.trabadas.add(id);
    servidor.pedidos.length = 0;
    await avanzar(89_000);
    const bajadas = servidor.de('listar_productos').length;
    expect(bajadas).toBeGreaterThanOrEqual(2);
    expect(servidor.enviadas()).toEqual(Array<string>(bajadas).fill(id));
  });
});

describe('con la app de verdad', () => {
  /** Vende 1 leche sin señal, arma otra venta de 2 gaseosas y cierra la app. */
  async function dejarVentas(): Promise<string> {
    await abrirPantalla();
    servidor.cortado = true;
    const id = await vende([LECHE, 1]);
    await llenar(laVenta(), [GASEOSA, 2]);
    await screen.unmount();
    await cerrarApp();
    servidor.cortado = false;
    servidor.pedidos.length = 0;
    return id;
  }

  it('CA-25 y CA-15 · al abrirla se envía lo pendiente, y la venta a medias sigue', async () => {
    const id = await dejarVentas();
    await abrirApp();
    await avanzar(1000);
    expect(guardadas()).toEqual([id]);
    expect(servidor.de('vender')).toHaveLength(1);
    expect(venta()).toMatchObject({ lineas: [linea(GASEOSA, 2)], porEnviar: [] });
  });

  it('CA-15 · «Salir» borra la venta a medias', async () => {
    guardarSesion();
    await irAAjustes();
    await avanzar(500);
    await llenar(laVenta(), [GASEOSA, 2]);
    await tocar('Salir');
    await tocable('Empezar');
    await avanzar(500);
    expect(venta().lineas).toEqual([]);
    await tocar('Ya tengo cuenta');
    await llenarIngreso();
    await tocar('Ingresar');
    await avanzar(1000);
    expect(almacen.has('sesion')).toBe(true);
    expect(venta().lineas).toEqual([]);
  });

  /** Vuelve a entrar: la leche entró una vez, y se ve restada una vez. */
  async function volverAEntrar(id: string) {
    await llenarIngreso();
    await tocar('Ingresar');
    await avanzar(1000);
    expect(almacen.has('sesion')).toBe(true);
    expect(guardadas()).toEqual([id]);
    expect(servidor.producto(LECHE.id).stock).toBe(23);
    expect(verCatalogo().productos.find((p) => p.id === LECHE.id)?.stock).toBe(23);
    expect(venta().porEnviar).toEqual([]);
  }

  it('CA-26 · si el servidor cerró la sesión va al ingreso; lo pendiente sale solo (014), y la venta a medias sigue', async () => {
    const id = await dejarVentas();
    servidor.cerrarEste(MENSAJE.sesionCerrada);
    await abrirApp();
    expect(await screen.findByText(MENSAJE.sesionCerrada)).toBeOnTheScreen();
    await avanzar(65_000);
    expect(almacen.has('sesion')).toBe(false);
    expect(guardadas()).toEqual([id]);
    expect(servidor.entregadas()).toEqual([[id, TOKEN]]);

    await volverAEntrar(id);
    expect(servidor.de('vender')).toHaveLength(1);
    expect(venta().lineas).toEqual([linea(GASEOSA, 2)]);
  });

  it('CA-26 · si el servidor ya no recibe nada con ella, lo pendiente espera, y al volver a entrar llega todo', async () => {
    const id = await dejarVentas();
    servidor.cerrarEste(MENSAJE.sesionCerrada);
    servidor.olvidarToken(TOKEN);
    await abrirApp();
    expect(await screen.findByText(MENSAJE.sesionCerrada)).toBeOnTheScreen();
    await avanzar(65_000);
    expect(guardadas()).toEqual([]);
    expect(almacen.has('sesion')).toBe(false);
    servidor.pedidos.length = 0;

    await volverAEntrar(id);
    expect(servidor.entregadas()).toEqual([[id, OTRO_TOKEN]]);
    expect(venta().lineas).toEqual([linea(GASEOSA, 2)]);
  });

  it('CA-26 · también si quien se entera es la venta, y no la bajada', async () => {
    guardarSesion();
    await abrirApp();
    await avanzar(1000);
    servidor.responder('vender', SESION_CERRADA);
    servidor.responder('listar_productos', SESION_CERRADA);
    const id = await vende([LECHE, 1]);
    // Sin esperar a los 30 segundos de la siguiente bajada.
    await avanzar(1000);
    expect(await screen.findByText(MENSAJE.sesionCerrada)).toBeOnTheScreen();
    expect(almacen.has('sesion')).toBe(false);
    // 014: desde «Ingreso» prueba otra vez con su pase, y entra sin que nadie vuelva a entrar.
    expect(servidor.entregadas()).toEqual([
      [id, TOKEN],
      [id, TOKEN],
    ]);
    expect(guardadas()).toEqual([id]);
    // La lista ya no se pidió: que su 401 no le toque a la sesión nueva.
    servidor.sinRespuestasPuestas();
    await volverAEntrar(id);
    expect(servidor.de('vender')).toHaveLength(2);
  });

  it('CA-26 · nada de lo pendiente sale con la sesión de otra bodega', async () => {
    await dejarVentas();
    almacen.set('sesion', JSON.stringify(AJENA));
    await abrirApp();
    await avanzar(65_000);
    expect(servidor.enviadas()).toEqual([]);
    expect(venta()).toMatchObject({ lineas: [], ultima: null, porEnviar: [] });
  });
});

it('CA-21 · los montos de la lista llevan el espacio que no corta', async () => {
  guardarSesion();
  await abrirApp();
  await irALaLista();
  await avanzar(1000);
  // Sin contar espacios de ninguna clase.
  expect(expuestoEnAlgunLado('S/4.50')).not.toEqual([]);
  expect(montosQueSeCortan()).toEqual([]);
});

// `PAPA` está en la tienda para que haya uno por kilo a la vista.
it('CA-27 · los productos sin ventas por enviar se ven tal cual', async () => {
  await abrirPantalla();
  servidor.cortado = true;
  await vende([LECHE, 1]);
  for (const producto of [GASEOSA, PAN, VELA, PAPA]) expect(seVe(producto)).toEqual(producto);
});
