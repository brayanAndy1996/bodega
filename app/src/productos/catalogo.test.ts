// El catálogo guardado (spec 004, CA-12 a CA-15; valores.md, «Catálogo guardado» y «Lo que
// cambió»). Se prueba por lo que se ve en memoria, lo que queda en `catalogo.db` y lo que se pide.
import { SIN_CONEXION } from '@mi-bodega/cliente';

import {
  avanzar,
  cambiarEstado,
  error,
  expuestoEnAlgunLado,
  MENSAJE,
  OTRO_TOKEN,
  prepararCelular,
  TOKEN,
  volverDelFondo,
  type Respuesta,
} from '../acceso/tests/apoyo';
import { falla } from '../tests/expo-sqlite';
import {
  actualizarCatalogo,
  borrarCatalogo,
  cerrarCatalogo,
  guardarEnCatalogo,
  suscribirCatalogo,
  verCatalogo,
} from './catalogo';
import {
  abrirComo,
  AJENA,
  cerrarApp,
  correr,
  enElArchivo,
  enMemoria,
  ensuciarArchivo,
  ids,
  reabrir,
  restosDe,
  romperPaginas,
  salirDeLaCuenta,
} from './tests/catalogo';
import { productos, unProducto } from './tests/datos';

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
  servidor = prepararCelular();
});
afterEach(async () => {
  cerrarCatalogo();
  await correr();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const pagina = (lista: unknown[], hayMas = false): Respuesta => ({
  status: 200,
  cuerpo: { productos: lista, hay_mas: hayMas },
});
const sesionCerrada = error(401, 'sesion_cerrada', MENSAJE.sesionCerrada);
const pedidas = () => servidor.de('listar_productos').length;
const tokens = () => servidor.de('listar_productos').map((p) => p.autorizacion);

/** La bodega tiene estos productos y el celular ya los bajó. */
async function conCatalogo(lista = productos(3)) {
  servidor.productos = lista;
  await abrirComo();
  expect(enMemoria()).toEqual(lista);
  return lista;
}

const sinRed = () => servidor.responder('listar_productos', ...Array<Respuesta>(9).fill('sin_conexion'));

describe('bajar', () => {
  it('CA-13 · al abrir pide desde 0 con el token y deja los productos a la vista', async () => {
    servidor.productos = productos(3);
    await abrirComo();
    expect(servidor.desdes()).toEqual([0]);
    expect(tokens()).toEqual([`Bearer ${TOKEN}`]);
    expect(verCatalogo()).toMatchObject({
      completo: true,
      bajando: false,
      fallo: null,
      perdido: false,
    });
    expect(enMemoria()).toStrictEqual(productos(3));
  });

  it('CA-13 · con «hay_mas» sigue hasta terminar, desde la versión del último', async () => {
    servidor.porPagina = 2;
    await conCatalogo(productos(7));
    expect(servidor.desdes()).toEqual([0, 2, 4, 6]);
    expect(verCatalogo().completo).toBe(true);
  });

  it('CA-13 · los que empatan en versión llegan en la misma página y no se pierden', async () => {
    servidor.porPagina = 2;
    const lista = [1, 2, 2, 2, 3].map((version, i) => unProducto(i + 1, { version }));
    servidor.productos = lista;
    await abrirComo();
    expect(enMemoria()).toStrictEqual(lista);
    expect(servidor.desdes()).toEqual([0, 2]);
  });

  it('CA-13 · mientras baja por primera vez no está completo', async () => {
    servidor.porPagina = 2;
    servidor.productos = productos(3);
    const soltar = servidor.retener('listar_productos');
    await abrirComo();
    expect(verCatalogo()).toMatchObject({ completo: false, bajando: true, productos: [] });
    soltar(pagina(productos(2), true));
    await correr();
    expect(verCatalogo()).toMatchObject({ completo: true, bajando: false });
    expect(ids(verCatalogo().productos)).toEqual(ids(productos(3)));
  });

  it('CA-12 · tras cerrar la app, lo guardado se ve sin esperar al servidor', async () => {
    const lista = await conCatalogo();
    servidor.responder('listar_productos', 'colgado');
    await reabrir();
    expect(enMemoria()).toStrictEqual(lista);
    expect(verCatalogo()).toMatchObject({ completo: true, bajando: true, fallo: null });
    expect(servidor.desdes()).toEqual([0, 3]);
  });

  it('CA-12 · sin internet se ve lo guardado y dice que no hay conexión', async () => {
    const lista = await conCatalogo();
    sinRed();
    await reabrir();
    expect(enMemoria()).toStrictEqual(lista);
    expect(verCatalogo()).toMatchObject({
      completo: true,
      bajando: false,
      fallo: { estado: 'sin_conexion' },
      perdido: false,
    });
  });

  it('CA-12 · sin catálogo ni internet no hay productos; al volver la conexión llegan', async () => {
    servidor.productos = productos(3);
    servidor.responder('listar_productos', 'sin_conexion');
    await abrirComo();
    expect(verCatalogo()).toMatchObject({
      completo: false,
      bajando: false,
      productos: [],
      fallo: { estado: 'sin_conexion' },
    });
    await actualizarCatalogo();
    expect(enMemoria()).toStrictEqual(productos(3));
    expect(verCatalogo()).toMatchObject({ completo: true, fallo: null });
  });

  it('CA-12 · un 503 deja su mensaje y no toca lo guardado', async () => {
    const lista = await conCatalogo();
    servidor.responder('listar_productos', error(503, 'no_disponible', MENSAJE.noDisponible));
    void actualizarCatalogo();
    await correr();
    expect(verCatalogo().fallo).toEqual({
      estado: 'rechazado',
      codigo: 'no_disponible',
      mensaje: MENSAJE.noDisponible,
    });
    expect(enMemoria()).toStrictEqual(lista);
    expect(restosDe(lista)).not.toEqual([]);
  });

  it('CA-13 · un servidor que no contesta se da por perdido a los 10 segundos', async () => {
    const lista = await conCatalogo();
    servidor.responder('listar_productos', 'colgado');
    void actualizarCatalogo();
    await avanzar(9_000);
    expect(verCatalogo().bajando).toBe(true);
    await avanzar(1_100);
    expect(verCatalogo()).toMatchObject({ bajando: false, fallo: { estado: 'sin_conexion' } });
    expect(enMemoria()).toStrictEqual(lista);
    expect(SIN_CONEXION).toBe(MENSAJE.sinConexion);
  });

  it('CA-13 · una bajada cortada sigue desde la última página, aun tras cerrar la app', async () => {
    servidor.porPagina = 2;
    servidor.productos = productos(5);
    servidor.responder('listar_productos', pagina(productos(2), true), 'sin_conexion');
    await abrirComo();
    expect(enMemoria()).toStrictEqual(productos(2));
    expect(verCatalogo()).toMatchObject({ completo: false, fallo: { estado: 'sin_conexion' } });

    await reabrir();
    expect(servidor.desdes().slice(2)).toEqual([2, 4]);
    expect(enMemoria()).toStrictEqual(productos(5));
    expect(verCatalogo()).toMatchObject({ completo: true, fallo: null });
  });

  it.each(Array.from({ length: 41 }, (_, i) => i))(
    'CA-13 · si la app muere tras %i operaciones del disco, al volver no falta ninguno',
    async (operaciones) => {
      servidor.porPagina = 2;
      servidor.productos = productos(5);
      falla.tras = operaciones;
      await abrirComo();
      await cerrarApp();
      falla.tras = null;
      await abrirComo();
      // Lo que no esté en el archivo se vuelve a pedir: `desde` no puede ir por delante.
      expect(enMemoria()).toStrictEqual(productos(5));
      await reabrir();
      expect(enMemoria()).toStrictEqual(productos(5));
      expect(verCatalogo().completo).toBe(true);
    },
  );
});

describe('cuándo baja', () => {
  it('CA-13 · cada 30 segundos con la app a la vista, lo de otro celular aparece', async () => {
    await conCatalogo();
    servidor.otroCelular(unProducto(9, { nombre: 'Creado en otro celular' }));
    await avanzar(28_000);
    expect(pedidas()).toBe(1);
    await avanzar(2_100);
    expect(pedidas()).toBe(2);
    expect(servidor.desdes()).toEqual([0, 3]);
    expect(verCatalogo().productos.map((p) => p.nombre)).toContain('Creado en otro celular');
    await avanzar(30_000);
    expect(pedidas()).toBe(3);
  });

  it('CA-13 · al volver a la app baja enseguida', async () => {
    await conCatalogo();
    servidor.otroCelular({ id: unProducto(1).id, precio: 999 });
    await volverDelFondo(5);
    expect(pedidas()).toBe(2);
    expect(verCatalogo().productos.find((p) => p.id === unProducto(1).id)?.precio).toBe(999);
    expect(verCatalogo().productos).toHaveLength(3);
  });

  it('CA-13 · en segundo plano no pide nada', async () => {
    await conCatalogo();
    await cambiarEstado('background');
    await avanzar(120_000);
    expect(pedidas()).toBe(1);
  });

  it('CA-13 · abrir dos veces la misma sesión no duplica las bajadas', async () => {
    await conCatalogo();
    await abrirComo();
    const antes = pedidas();
    await avanzar(31_000);
    expect(pedidas()).toBe(antes + 1);
  });

  it('CA-14 · después de «Salir» no vuelve a pedir nada', async () => {
    await conCatalogo();
    await salirDeLaCuenta();
    await avanzar(65_000);
    await volverDelFondo(60);
    expect(pedidas()).toBe(1);
  });

  it('CA-13 · hay una sola bajada a la vez, y «actualizar» termina cuando ella termina', async () => {
    await conCatalogo();
    const soltar = servidor.retener('listar_productos');
    let terminadas = 0;
    void actualizarCatalogo().then(() => (terminadas += 1));
    await correr();
    void actualizarCatalogo().then(() => (terminadas += 1));
    void guardarEnCatalogo(TOKEN, unProducto(4));
    await volverDelFondo(40);
    await avanzar(3_000);
    expect(pedidas()).toBe(2);
    expect(terminadas).toBe(0);
    soltar(pagina([]));
    await correr();
    expect(terminadas).toBe(2);
    expect(verCatalogo().bajando).toBe(false);
  });

  it('CA-13 · quien se suscribe se entera de los cambios, hasta que se borra', async () => {
    let avisos = 0;
    const dejar = suscribirCatalogo(() => (avisos += 1));
    await conCatalogo();
    expect(avisos).toBeGreaterThan(0);
    // La misma referencia mientras nada cambie: sirve con `useSyncExternalStore`.
    expect(verCatalogo()).toBe(verCatalogo());
    const antes = verCatalogo();
    servidor.otroCelular(unProducto(9));
    await volverDelFondo(1);
    expect(verCatalogo()).not.toBe(antes);
    expect(antes.productos).toHaveLength(3);

    dejar();
    const despues = avisos;
    servidor.otroCelular(unProducto(10));
    await volverDelFondo(1);
    expect(avisos).toBe(despues);
  });
});

describe('copias y escrituras', () => {
  const v = (version: number, precio: number) => unProducto(1, { version, precio });

  it('CA-13 · lo que devuelve un PUT se guarda, sin mover «desde», y después se baja', async () => {
    await conCatalogo();
    servidor.responder('listar_productos', pagina([]));
    void guardarEnCatalogo(TOKEN, unProducto(50, { nombre: 'Recién guardado' }));
    await correr();
    expect(servidor.desdes()).toEqual([0, 3]);
    expect(verCatalogo().productos).toHaveLength(4);
    sinRed();
    await reabrir();
    expect(verCatalogo().productos.map((p) => p.nombre)).toContain('Recién guardado');
    expect(servidor.desdes().at(-1)).toBe(3);
  });

  it('CA-13 · una bajada que trae una copia más vieja no reemplaza a la del PUT', async () => {
    await conCatalogo([v(1, 100)]);
    const soltar = servidor.retener('listar_productos');
    void actualizarCatalogo();
    await correr();
    void guardarEnCatalogo(TOKEN, v(5, 500));
    await correr();
    soltar(pagina([v(3, 300)]));
    await correr();
    expect(enMemoria()).toStrictEqual([v(5, 500)]);
    sinRed();
    await reabrir();
    expect(enMemoria()).toStrictEqual([v(5, 500)]);
  });

  it('CA-13 · un PUT que llega tarde no reemplaza a una copia más nueva ya bajada', async () => {
    await conCatalogo([v(7, 700)]);
    void guardarEnCatalogo(TOKEN, v(4, 400));
    await correr();
    expect(enMemoria()).toStrictEqual([v(7, 700)]);
    sinRed();
    await reabrir();
    expect(enMemoria()).toStrictEqual([v(7, 700)]);
  });

  it('CA-13 · una copia más nueva reemplaza a la vieja, con su código nuevo', async () => {
    await conCatalogo([v(1, 100)]);
    const nueva = { ...v(2, 200), codigo: '96385074', edicion: 2 };
    servidor.otroCelular(nueva);
    await volverDelFondo(1);
    expect(verCatalogo().productos).toStrictEqual([nueva]);
    expect(enElArchivo()).not.toContain(v(1, 100).codigo);
  });

  it('CA-13 · veinte escrituras a la vez, en plena bajada, quedan todas', async () => {
    servidor.porPagina = 2;
    servidor.productos = productos(8);
    const guardados = Array.from({ length: 20 }, (_, i) => unProducto(101 + i));
    const soltar = servidor.retener('listar_productos');
    await abrirComo();
    soltar(pagina(productos(2), true));
    for (const p of guardados) void guardarEnCatalogo(TOKEN, p);
    await avanzar(500);
    const esperados = ids([...productos(8), ...guardados]);
    expect(ids(verCatalogo().productos)).toEqual(esperados);
    sinRed();
    await reabrir();
    expect(ids(verCatalogo().productos)).toEqual(esperados);
  });
});

describe('cambio de cuenta', () => {
  const ajenos = [unProducto(201, { nombre: 'Producto de la otra bodega' })];

  it('CA-14 · «Salir» deja `catalogo.db` sin productos y la memoria vacía', async () => {
    const lista = await conCatalogo();
    expect(restosDe(lista)).toHaveLength(6);
    await salirDeLaCuenta();
    expect(verCatalogo()).toMatchObject({ productos: [], completo: false });
    expect(restosDe(lista)).toEqual([]);
  });

  it('CA-14 · se borra aunque en esta visita no se haya abierto el catálogo', async () => {
    const lista = await conCatalogo();
    await cerrarApp();
    await salirDeLaCuenta();
    expect(restosDe(lista)).toEqual([]);
  });

  it('CA-14 · borrar no espera a una bajada en curso, y su respuesta se descarta', async () => {
    const lista = await conCatalogo();
    const soltar = servidor.retener('listar_productos');
    void actualizarCatalogo();
    await correr();
    await salirDeLaCuenta();
    soltar(pagina([unProducto(8)], true));
    await correr();
    expect(restosDe([...lista, unProducto(8)])).toEqual([]);
    expect(verCatalogo().productos).toEqual([]);
    // Con «hay_mas» tampoco sigue pidiendo con la sesión que ya no está.
    expect(pedidas()).toBe(2);
  });

  it('CA-14 · otra cuenta empieza desde 0 y no ve ninguno de la anterior', async () => {
    const lista = await conCatalogo();
    await salirDeLaCuenta();
    servidor.productos = ajenos;
    await abrirComo(AJENA);
    expect(servidor.desdes().at(-1)).toBe(0);
    expect(tokens().at(-1)).toBe(`Bearer ${OTRO_TOKEN}`);
    expect(verCatalogo().productos).toStrictEqual(ajenos);
    expect(restosDe(lista)).toEqual([]);
  });

  it('CA-14 · si el catálogo es de otra bodega se vacía antes de mostrar nada', async () => {
    const lista = await conCatalogo();
    servidor.responder('listar_productos', 'colgado');
    await reabrir(AJENA);
    expect(verCatalogo()).toMatchObject({ productos: [], completo: false });
    expect(servidor.desdes().at(-1)).toBe(0);
    expect(restosDe(lista)).toEqual([]);
  });

  it('CA-14 · tampoco ve ninguno si no se pudieron borrar', async () => {
    const lista = await conCatalogo();
    falla.error = new Error('disk I/O error');
    // No lanza: salir sigue su camino.
    await salirDeLaCuenta();
    falla.error = null;
    sinRed();
    await abrirComo(AJENA);
    expect(verCatalogo()).toMatchObject({ productos: [], completo: false });
    expect(restosDe(lista)).toEqual([]);
  });

  it('CA-14 · con el disco fallando, la otra cuenta solo ve lo suyo', async () => {
    await conCatalogo();
    falla.error = new Error('disk I/O error');
    await salirDeLaCuenta();
    servidor.productos = ajenos;
    await abrirComo(AJENA);
    expect(verCatalogo().productos).toStrictEqual(ajenos);
  });

  it.each<[string, () => Respuesta]>([
    ['con productos', () => pagina(productos(3), true)],
    ['con «sesion_cerrada»', () => sesionCerrada],
  ])('CA-14 · una respuesta atrasada de la cuenta anterior, %s, se descarta', async (_, tarde) => {
    servidor.productos = productos(3);
    const soltar = servidor.retener('listar_productos');
    await abrirComo();
    await salirDeLaCuenta();
    servidor.productos = ajenos;
    await abrirComo(AJENA);
    soltar(tarde());
    await correr();
    expect(verCatalogo()).toMatchObject({ productos: ajenos, fallo: null, completo: true });
    expect(restosDe(productos(3))).toEqual([]);
    expect(restosDe(ajenos)).toHaveLength(2);
    expect(tokens().filter((t) => t === `Bearer ${TOKEN}`)).toHaveLength(1);
  });

  it('CA-14 · el PUT de una sesión que ya no está no se guarda', async () => {
    await conCatalogo();
    await salirDeLaCuenta();
    void guardarEnCatalogo(TOKEN, unProducto(60));
    await correr();
    expect(restosDe([unProducto(60)])).toEqual([]);
    servidor.productos = ajenos;
    await abrirComo(AJENA);
    void guardarEnCatalogo(TOKEN, unProducto(61));
    await correr();
    expect(verCatalogo().productos).toStrictEqual(ajenos);
    expect(restosDe([unProducto(60), unProducto(61)])).toEqual([]);
  });

  it('CA-14 · con «sesion_cerrada» se borra el catálogo y se avisa en el fallo', async () => {
    const lista = await conCatalogo();
    servidor.responder('listar_productos', sesionCerrada);
    void actualizarCatalogo();
    await correr();
    expect(verCatalogo().productos).toEqual([]);
    expect(verCatalogo().fallo).toMatchObject({ estado: 'rechazado', codigo: 'sesion_cerrada' });
    expect(restosDe(lista)).toEqual([]);
    expect(expuestoEnAlgunLado(TOKEN)).toEqual([]);
  });
});

describe('archivo dañado o sin espacio', () => {
  it.each([
    ['no es una base de datos', ensuciarArchivo],
    ['tiene las páginas rotas', romperPaginas],
  ])('CA-15 · si `catalogo.db` %s, se rehace y se baja todo', async (_, danar) => {
    const lista = await conCatalogo(productos(60));
    await cerrarApp();
    danar();
    await abrirComo();
    expect(servidor.desdes().at(-1)).toBe(0);
    expect(enMemoria()).toStrictEqual(lista);
    expect(verCatalogo()).toMatchObject({ completo: true, fallo: null, perdido: false });
    // El archivo quedó bueno: la siguiente vez, sin internet, está todo.
    sinRed();
    await reabrir();
    expect(enMemoria()).toStrictEqual(lista);
  });

  it('CA-15 · dañado y sin internet lo dice; al volver la conexión baja todo', async () => {
    const lista = await conCatalogo();
    await cerrarApp();
    ensuciarArchivo();
    servidor.responder('listar_productos', 'sin_conexion');
    await abrirComo();
    expect(verCatalogo()).toMatchObject({
      perdido: true,
      completo: false,
      productos: [],
      fallo: { estado: 'sin_conexion' },
    });
    void actualizarCatalogo();
    await correr();
    expect(verCatalogo()).toMatchObject({ perdido: false, completo: true, fallo: null });
    expect(enMemoria()).toStrictEqual(lista);
  });

  it('CA-15 · en un celular nuevo sin internet no dice que perdió la lista', async () => {
    sinRed();
    await abrirComo();
    expect(verCatalogo().perdido).toBe(false);
  });

  it.each([
    ['no deja escribir', () => (falla.sinEspacio = true)],
    ['no deja ni abrir', () => (falla.error = new Error('database or disk is full'))],
  ])('CA-15 · si el celular %s, la lista se ve igual mientras la app siga', async (_, llenar) => {
    llenar();
    servidor.porPagina = 2;
    servidor.productos = productos(5);
    await abrirComo();
    expect(enMemoria()).toStrictEqual(productos(5));
    expect(verCatalogo()).toMatchObject({ completo: true, fallo: null });
    servidor.otroCelular(unProducto(9));
    await volverDelFondo(1);
    expect(verCatalogo().productos).toHaveLength(6);
  });

  it('CA-15 · si se llena con la app abierta, lo nuevo entra y lo anterior sigue', async () => {
    await conCatalogo();
    falla.sinEspacio = true;
    servidor.otroCelular(unProducto(9));
    await volverDelFondo(1);
    void guardarEnCatalogo(TOKEN, unProducto(20, { version: 30 }));
    await correr();
    expect(ids(verCatalogo().productos)).toEqual(
      ids([...productos(3), unProducto(9), unProducto(20)]),
    );
    expect(verCatalogo().fallo).toBeNull();
  });

  it('CA-15 · borrar con el celular lleno igual deja el archivo sin productos', async () => {
    const lista = await conCatalogo();
    falla.sinEspacio = true;
    const borrado = borrarCatalogo();
    await correr();
    await borrado;
    expect(restosDe(lista)).toEqual([]);
  });
});
