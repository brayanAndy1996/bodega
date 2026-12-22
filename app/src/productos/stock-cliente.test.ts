// Stock y costo desde el cliente (spec 005, plan.md, «Contratos»; contrato/valores.md). Primero,
// lo que envía y entrega cada función. Después, las reglas de guardar, recibir y corregir contra
// el servidor simulado, del que dependen las pruebas de las pantallas.
import {
  bajarProductos,
  corregirStock,
  type DatosCorreccion,
  type DatosLlegadaDueno,
  type DatosProducto,
  type DatosProductoDueno,
  guardarProducto,
  guardarProductoDueno,
  listarProductos,
  type Producto,
  recibirMercaderia,
  type Resultado,
  verProductoDueno,
} from '@mi-bodega/cliente';

import {
  choque,
  error,
  expuestoEnAlgunLado,
  MENSAJE,
  prepararCelular,
  TOKEN,
  uuid,
  type OperacionDeStock,
  type Respuesta,
} from '../acceso/tests/apoyo';
import { idDeProducto, unProducto } from './tests/datos';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const URL_BASE = 'http://servidor.prueba';
const PAN = unProducto(20, { nombre: 'Pan francés', precio: 30, stock: 46, contado: true });
const ID = uuid(123);

const LLEGADA: DatosLlegadaDueno = {
  llegada: { producto_id: PAN.id, se_vende_por: 'unidad', cantidad: 50 },
  pagado: 1000,
  proveedor: 'Distribuidora de ejemplo',
};
const CORRECCION: DatosCorreccion = {
  producto_id: PAN.id,
  se_vende_por: 'unidad',
  habia: 46,
  hay: 40,
  motivo: 'conteo',
};
const DATOS: DatosProducto = {
  codigo: PAN.codigo,
  nombre: PAN.nombre,
  se_vende_por: 'unidad',
  precio: 30,
};
const PARA_EL_DUENO: DatosProductoDueno = { datos: { ...DATOS, edicion: 1 }, costo: 20 };

const ver = (id = PAN.id) => verProductoDueno(URL_BASE, TOKEN, id);
const guardar = (datos = PARA_EL_DUENO, id = PAN.id) =>
  guardarProductoDueno(URL_BASE, TOKEN, id, datos);
const recibir = (datos = LLEGADA, id = ID) => recibirMercaderia(URL_BASE, TOKEN, id, datos);
const corregir = (datos = CORRECCION, id = ID) => corregirStock(URL_BASE, TOKEN, id, datos);

const LAS_CUATRO: Record<string, [OperacionDeStock, () => Promise<Resultado<unknown>>]> = {
  verProductoDueno: ['ver_producto_dueno', () => ver()],
  guardarProductoDueno: ['guardar_producto_dueno', () => guardar()],
  recibirMercaderia: ['recibir_mercaderia_dueno', () => recibir()],
  corregirStock: ['corregir_stock', () => corregir()],
};

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
  servidor.productos = [PAN];
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  expect(expuestoEnAlgunLado(TOKEN)).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

async function listo<T>(pedido: Promise<Resultado<T>>): Promise<T> {
  const resultado = await pedido;
  if (resultado.estado !== 'listo') throw new Error(JSON.stringify(resultado));
  return resultado.datos;
}

const elPedido = () => {
  expect(servidor.pedidos).toHaveLength(1);
  return servidor.pedidos[0]!;
};

// ---------------------------------------------------------------- lo que envía y entrega

describe('verProductoDueno', () => {
  it('CA-2 · pide ese producto a la ruta del dueño, con el token y sin cuerpo', async () => {
    servidor.ponerCosto(PAN.id, 1000, 50);
    await expect(ver()).resolves.toEqual({
      estado: 'listo',
      datos: { producto: PAN, costo: { pagado: 1000, cantidad: 50 } },
    });
    expect(elPedido()).toMatchObject({
      metodo: 'GET',
      url: `${URL_BASE}/v1/dueno/productos/${PAN.id}`,
      autorizacion: `Bearer ${TOKEN}`,
      cuerpo: null,
    });
  });

  it.each<[string, unknown]>([
    ['en `null`', { producto: PAN, costo: null }],
    ['ausente', { producto: PAN }],
  ])('CA-19 · sin costo todavía, con `costo` %s, entrega el producto', async (_, cuerpo) => {
    servidor.responder('ver_producto_dueno', { status: 200, cuerpo });
    const datos = await listo(ver());
    expect(datos.producto).toEqual(PAN);
    expect(datos.costo ?? null).toBeNull();
  });

  it.each<[string, unknown]>([
    ['sin `producto`', { costo: null }],
    ['con el producto suelto', PAN],
    ['con un producto sin stock', { producto: { ...PAN, stock: undefined } }],
    ['con un costo sin cantidad', { producto: PAN, costo: { pagado: 1000 } }],
    ['con un costo sin lo pagado', { producto: PAN, costo: { cantidad: 3 } }],
    ['con un costo de cantidad 0', { producto: PAN, costo: { pagado: 1000, cantidad: 0 } }],
    ['con lo pagado en texto', { producto: PAN, costo: { pagado: '1000', cantidad: 3 } }],
    ['con un costo que es un número', { producto: PAN, costo: 333 }],
  ])('CA-2 · una respuesta %s da «sin_conexion»', async (_, cuerpo) => {
    servidor.responder('ver_producto_dueno', { status: 200, cuerpo });
    await expect(ver()).resolves.toEqual({ estado: 'sin_conexion' });
  });
});

describe('las tres que guardan', () => {
  it.each<[string, DatosProductoDueno]>([
    ['nuevo, con stock y costo', { datos: { ...DATOS, stock: 60 }, costo: 55 }],
    ['nuevo, sin código, stock ni costo', { datos: { nombre: 'Pan', se_vende_por: 'unidad', precio: 30 } }],
    ['nuevo, con 0 de stock', { datos: { ...DATOS, stock: 0 } }],
    ['editado, por kilo', { datos: { ...DATOS, se_vende_por: 'kilo', edicion: 3 }, costo: 225 }],
  ])('CA-10 · guardarProductoDueno %s envía esos datos', async (_, datos) => {
    const cuerpo = { producto: PAN, costo: { pagado: 55, cantidad: 1 } };
    servidor.responder('guardar_producto_dueno', { status: 201, cuerpo });
    await expect(guardar(datos)).resolves.toStrictEqual({ estado: 'listo', datos: cuerpo });
    expect(elPedido()).toMatchObject({
      metodo: 'PUT',
      url: `${URL_BASE}/v1/dueno/productos/${PAN.id}`,
      autorizacion: `Bearer ${TOKEN}`,
    });
    expect(servidor.pedidos[0]!.cuerpo).toStrictEqual(datos);
  });

  it.each<[string, DatosLlegadaDueno]>([
    ['con todo', { ...LLEGADA, llegada: { ...LLEGADA.llegada, precio: 40 } }],
    ['sin lo pagado ni proveedor', { llegada: LLEGADA.llegada }],
  ])('CA-4 · recibirMercaderia %s envía esos datos a la ruta del dueño', async (_, datos) => {
    const cuerpo = { producto: PAN, costo: null };
    servidor.responder('recibir_mercaderia_dueno', { status: 201, cuerpo });
    await expect(recibir(datos)).resolves.toStrictEqual({ estado: 'listo', datos: cuerpo });
    expect(elPedido()).toMatchObject({
      metodo: 'PUT',
      url: `${URL_BASE}/v1/dueno/llegadas/${ID}`,
      autorizacion: `Bearer ${TOKEN}`,
    });
    expect(servidor.pedidos[0]!.cuerpo).toStrictEqual(datos);
  });

  it.each<[string, DatosCorreccion]>([
    ['con motivo', CORRECCION],
    ['sin motivo (primer conteo)', { producto_id: PAN.id, se_vende_por: 'unidad', habia: -2, hay: 0 }],
  ])('CA-8 · corregirStock %s envía esos datos y entrega el producto', async (_, datos) => {
    servidor.responder('corregir_stock', { status: 201, cuerpo: PAN });
    await expect(corregir(datos)).resolves.toStrictEqual({ estado: 'listo', datos: PAN });
    expect(elPedido()).toMatchObject({
      metodo: 'PUT',
      url: `${URL_BASE}/v1/correcciones/${ID}`,
      autorizacion: `Bearer ${TOKEN}`,
    });
    expect(servidor.pedidos[0]!.cuerpo).toStrictEqual(datos);
  });

  // En un producto, el 200 también es el de cambiarlo: no quiere decir que ya estaba.
  it.each<[OperacionDeStock, unknown, object]>([
    ['guardar_producto_dueno', { producto: PAN, costo: null }, {}],
    ['recibir_mercaderia_dueno', { producto: PAN, costo: null }, { repetido: true }],
    ['corregir_stock', PAN, { repetido: true }],
  ])('CA-4 · %s: un 200 entrega lo mismo que un 201', async (operacion, cuerpo, repetido) => {
    const pedir = Object.values(LAS_CUATRO).find(([o]) => o === operacion)![1];
    servidor.responder(operacion, { status: 200, cuerpo });
    await expect(pedir()).resolves.toStrictEqual({ estado: 'listo', datos: cuerpo, ...repetido });
  });
});

describe('los 409 traen el producto de ahora', () => {
  const DE_AHORA = { ...PAN, stock: 51, version: 30 };

  it.each<[keyof typeof LAS_CUATRO, Parameters<typeof choque>[0]]>([
    ['guardarProductoDueno', 'codigo_repetido'],
    ['guardarProductoDueno', 'producto_cambiado'],
    ['recibirMercaderia', 'ya_guardado'],
    ['recibirMercaderia', 'forma_cambiada'],
    ['corregirStock', 'ya_guardado'],
    ['corregirStock', 'forma_cambiada'],
    ['corregirStock', 'stock_cambiado'],
  ])('CA-5 y CA-9 · %s con 409 %s', async (cual, codigo) => {
    const [operacion, pedir] = LAS_CUATRO[cual]!;
    const respuesta = choque(codigo, DE_AHORA) as { cuerpo: { mensaje: string } };
    servidor.responder(operacion, choque(codigo, DE_AHORA));
    await expect(pedir()).resolves.toStrictEqual({
      estado: 'rechazado',
      codigo,
      mensaje: respuesta.cuerpo.mensaje,
      producto: DE_AHORA,
    });
  });

  it.each<[string, unknown]>([
    ['sin producto', undefined],
    ['con un producto sin stock', { ...PAN, stock: undefined }],
    ['con un producto sin contado', { ...PAN, contado: undefined }],
  ])('CA-9 · un 409 %s no entrega ese producto', async (_, producto) => {
    servidor.responder('corregir_stock', choque('stock_cambiado', producto));
    const resultado = await corregir();
    expect(resultado).toMatchObject({ estado: 'rechazado', codigo: 'stock_cambiado' });
    expect(resultado).not.toHaveProperty('producto');
  });
});

describe('los demás errores', () => {
  const DEL_DUENO = ['verProductoDueno', 'guardarProductoDueno', 'recibirMercaderia'];
  const TODAS = [...DEL_DUENO, 'corregirStock'];
  const ERRORES: [number, string, string, string[]][] = [
    [400, 'pedido_invalido', 'La app envió algo que el servidor no entiende. Actualiza la app.', TODAS],
    [401, 'sesion_cerrada', MENSAJE.sesionCerrada, TODAS],
    [403, 'solo_dueno', MENSAJE.soloDueno, DEL_DUENO],
    [404, 'producto_no_existe', MENSAJE.productoNoExiste, TODAS],
    [422, 'precio_invalido', MENSAJE.precioInvalido, ['guardarProductoDueno', 'recibirMercaderia']],
    [422, 'cantidad_invalida', MENSAJE.cantidadInvalida, ['guardarProductoDueno', 'recibirMercaderia', 'corregirStock']],
    [422, 'costo_invalido', MENSAJE.costoInvalido, ['guardarProductoDueno', 'recibirMercaderia']],
    [422, 'proveedor_invalido', MENSAJE.proveedorInvalido, ['recibirMercaderia']],
    [503, 'no_disponible', MENSAJE.noDisponible, TODAS],
  ];

  it.each(
    ERRORES.flatMap(([status, codigo, mensaje, donde]) =>
      donde.map((cual) => ({ cual, status, codigo, mensaje })),
    ),
  )('CA-20 · $cual con $status $codigo da «rechazado»', async ({ cual, status, codigo, mensaje }) => {
    const [operacion, pedir] = LAS_CUATRO[cual]!;
    servidor.responder(operacion, error(status, codigo, mensaje));
    await expect(pedir()).resolves.toStrictEqual({ estado: 'rechazado', codigo, mensaje });
  });
});

describe.each(Object.keys(LAS_CUATRO))('%s con mala señal', (cual) => {
  const [operacion, pedir] = LAS_CUATRO[cual]!;

  it.each<[string, Respuesta]>([
    ['sin red', 'sin_conexion'],
    ['una página web con 200', { status: 200, texto: '<html></html>' }],
    ['un producto a medias', { status: 200, cuerpo: { id: PAN.id, nombre: 'Pan' } }],
    ['un 204', { status: 204 }],
    ['un 500 sin formato', { status: 500, texto: 'error' }],
  ])('CA-20 · %s da «sin_conexion» y no lanza', async (_, respuesta) => {
    servidor.responder(operacion, respuesta);
    await expect(pedir()).resolves.toEqual({ estado: 'sin_conexion' });
  });

  it('CA-20 · espera 10 segundos y no más', async () => {
    jest.useFakeTimers();
    servidor.responder(operacion, 'colgado');
    let resultado: unknown = 'esperando';
    void pedir().then((r) => {
      resultado = r;
    });
    await jest.advanceTimersByTimeAsync(9_999);
    expect(resultado).toBe('esperando');
    await jest.advanceTimersByTimeAsync(1);
    expect(resultado).toEqual({ estado: 'sin_conexion' });
  });
});

describe('CA-24 · un producto de la lista o de la ruta de todos lleva `stock` y `contado`', () => {
  const guardarSinCosto = () => guardarProducto(URL_BASE, TOKEN, PAN.id, DATOS);

  it.each<[string, object]>([
    ['sin `stock`', { stock: undefined }],
    ['sin `contado`', { contado: undefined }],
    ['con `stock` en texto', { stock: '46' }],
    ['con `stock` con decimales', { stock: 2.5 }],
    ['con `contado` en texto', { contado: 'si' }],
  ])('%s da «sin_conexion»', async (_, cambio) => {
    const mal = { ...PAN, ...cambio };
    const pagina: Respuesta = { status: 200, cuerpo: { productos: [mal], hay_mas: false } };
    servidor.responder('listar_productos', pagina, pagina);
    servidor.responder('guardar_producto', { status: 200, cuerpo: mal });
    await expect(bajarProductos(URL_BASE, TOKEN)).resolves.toEqual({ estado: 'sin_conexion' });
    await expect(listarProductos(URL_BASE, TOKEN)).resolves.toEqual({ estado: 'sin_conexion' });
    await expect(guardarSinCosto()).resolves.toEqual({ estado: 'sin_conexion' });
  });

  it('un stock negativo y sin contar son válidos', async () => {
    servidor.productos = [{ ...PAN, stock: -2, contado: false }];
    await expect(listarProductos(URL_BASE, TOKEN)).resolves.toEqual({
      estado: 'listo',
      datos: servidor.productos,
    });
  });
});

// ---------------------------------------------------------------- las reglas, de punta a punta

/** El producto y su costo, como los ve el dueño. */
const dueno = (id = PAN.id) => listo(ver(id));
const ahora = () => servidor.producto(PAN.id);

const llega = (
  cantidad: number,
  extra: Partial<DatosLlegadaDueno> = {},
  llegada: Partial<DatosLlegadaDueno['llegada']> = {},
  id = ID,
) =>
  recibir(
    { llegada: { producto_id: PAN.id, se_vende_por: 'unidad', cantidad, ...llegada }, ...extra },
    id,
  );

const cuenta = (habia: number, hay: number, extra: Partial<DatosCorreccion> = {}, id = ID) =>
  corregir({ producto_id: PAN.id, se_vende_por: 'unidad', habia, hay, ...extra }, id);

const rechazo = (codigo: string, producto?: Partial<Producto>) => ({
  estado: 'rechazado',
  codigo,
  ...(producto ? { producto: expect.objectContaining(producto) as unknown } : {}),
});

describe('recibir', () => {
  it('CA-2 · 3 gaseosas por S/ 10.00 se guardan como 1000 y 3', async () => {
    const datos = await listo(llega(3, { pagado: 1000 }, { precio: 350 }));
    expect(datos.costo).toEqual({ pagado: 1000, cantidad: 3 });
    expect(datos.producto.precio).toBe(350);
  });

  it('CA-3 · una llegada con lo pagado cambia el costo; una sin él, no', async () => {
    servidor.ponerCosto(PAN.id, 380, 1);
    await listo(llega(10, { pagado: 4200 }));
    expect((await dueno()).costo).toEqual({ pagado: 4200, cantidad: 10 });
    await listo(llega(5, {}, {}, uuid(124)));
    expect((await dueno()).costo).toEqual({ pagado: 4200, cantidad: 10 });
    expect(ahora().stock).toBe(61);
    expect(servidor.compras()).toHaveLength(2);
  });

  it('CA-4 · suma una sola vez, también si se repite después de otra llegada', async () => {
    expect((await listo(recibir())).producto).toMatchObject({ stock: 96, contado: true });
    expect((await listo(recibir())).producto.stock).toBe(96);
    servidor.otroCelularRecibe(PAN.id, { cantidad: 5 });
    expect((await listo(recibir())).producto.stock).toBe(101);
    expect(servidor.movimientos(PAN.id).map((m) => m.cantidad)).toEqual([50, 5]);
    expect(servidor.compras()).toHaveLength(2);
    expect((await dueno()).costo).toEqual({ pagado: 1000, cantidad: 50 });
  });

  it.each<[string, DatosLlegadaDueno]>([
    ['cantidad', { ...LLEGADA, llegada: { ...LLEGADA.llegada, cantidad: 51 } }],
    ['producto', { ...LLEGADA, llegada: { ...LLEGADA.llegada, producto_id: idDeProducto(21) } }],
    ['pago', { ...LLEGADA, pagado: 1001 }],
    ['pago, que ya no va', { ...LLEGADA, pagado: undefined }],
    ['proveedor', { ...LLEGADA, proveedor: 'Otro inventado' }],
    ['precio', { ...LLEGADA, llegada: { ...LLEGADA.llegada, precio: 40 } }],
  ])('CA-5 · el mismo identificador con otro %s da «ya_guardado»', async (_, otra) => {
    servidor.productos = [PAN, unProducto(21)];
    await listo(recibir());
    const antes = [...servidor.productos];
    await expect(recibir(otra)).resolves.toMatchObject(rechazo('ya_guardado', {}));
    expect(servidor.productos).toEqual(antes);
    expect(servidor.compras()).toHaveLength(1);
  });

  it.each<[number, number, number]>([
    [46, 10, 56],
    [-2, 10, 8],
  ])('CA-6 (CO-08) · con %i llegan %i: quedan %i', async (stock, cantidad, queda) => {
    servidor.productos = [{ ...PAN, stock }];
    expect((await listo(llega(cantidad))).producto.stock).toBe(queda);
  });

  it.each<[number, number, number[]]>([
    [-14, 50, [14, 50]],
    [-2, 10, [2, 10]],
    [0, 50, [50]],
  ])('CA-31 (006) · sin contar en %i llegan %i: queda lo que llegó, contado', async (stock, cantidad, libro) => {
    servidor.productos = [{ ...PAN, stock, contado: false }];
    const { producto } = await listo(llega(cantidad));
    expect(producto).toMatchObject({ stock: cantidad, contado: true, edicion: 1 });
    expect(servidor.movimientos(PAN.id).map((m) => m.cantidad)).toEqual(libro);
    if (stock < 0) {
      expect(servidor.movimientos(PAN.id)[0]).toMatchObject({
        tipo: 'correccion',
        motivo: 'al_recibir',
      });
    }
    // Repetirla no agrega ninguna de las dos.
    expect((await listo(llega(cantidad))).producto.stock).toBe(cantidad);
    expect(servidor.movimientos(PAN.id)).toHaveLength(libro.length);
  });

  it('CA-6 · dos celulares reciben 10 y 5 sobre 46: quedan 61', async () => {
    servidor.otroCelularRecibe(PAN.id, { cantidad: 10 });
    expect((await listo(llega(5))).producto.stock).toBe(61);
  });

  it('CA-7 · un precio nuevo sube `edicion` y editar con la de antes da 409', async () => {
    const datos = await listo(llega(1, {}, { precio: 10 }));
    expect(datos.producto).toMatchObject({ precio: 10, edicion: 2 });
    await expect(
      guardar({ datos: { ...DATOS, nombre: 'Pan de ayer', edicion: 1 } }),
    ).resolves.toMatchObject(rechazo('producto_cambiado', { edicion: 2 }));
  });

  it('CA-7 · si solo se movió el stock, editar no choca', async () => {
    servidor.otroCelularRecibe(PAN.id, { cantidad: 5 });
    await listo(guardar({ datos: { ...DATOS, nombre: 'Pan de ayer', edicion: 1 } }));
    expect(ahora()).toMatchObject({ nombre: 'Pan de ayer', stock: 51, edicion: 2 });
  });
});

describe('corregir', () => {
  it('CA-8 · cuenta 40 sobre 46; repetirlo no cambia nada aunque el stock ya sea otro', async () => {
    await expect(listo(cuenta(46, 40, { motivo: 'conteo' }))).resolves.toMatchObject({ stock: 40 });
    servidor.otroCelularRecibe(PAN.id, { cantidad: 2 });
    await expect(listo(cuenta(46, 40, { motivo: 'conteo' }))).resolves.toMatchObject({ stock: 42 });
    expect(servidor.movimientos(PAN.id).map((m) => m.cantidad)).toEqual([-6, 2]);
    await expect(cuenta(46, 40, { motivo: 'uso_propio' })).resolves.toMatchObject(
      rechazo('ya_guardado', { stock: 42 }),
    );
  });

  it('CA-9 · si llegaron 5 mientras contaba, se pregunta; con «había 51» queda en 40', async () => {
    servidor.otroCelularRecibe(PAN.id, { cantidad: 5 });
    await expect(cuenta(46, 40, { motivo: 'conteo' })).resolves.toMatchObject(
      rechazo('stock_cambiado', { stock: 51 }),
    );
    expect(ahora().stock).toBe(51);
    await expect(listo(cuenta(51, 40, { motivo: 'conteo' }))).resolves.toMatchObject({ stock: 40 });
  });

  it('CA-9 · dos celulares corrigen desde 46: el segundo recibe 409', async () => {
    servidor.otroCelularCuenta(PAN.id, 44);
    await expect(cuenta(46, 40, { motivo: 'conteo' })).resolves.toMatchObject(
      rechazo('stock_cambiado', { stock: 44 }),
    );
  });

  it.each([46, 0])('CA-9 · sin motivo sobre uno ya contado en %i: 409', async (stock) => {
    servidor.productos = [{ ...PAN, stock }];
    await expect(cuenta(stock, 10)).resolves.toMatchObject(rechazo('stock_cambiado', { stock }));
    expect(servidor.movimientos()).toEqual([]);
  });

  it('CA-9 · sin motivo sobre uno sin contar se guarda, también sin diferencia', async () => {
    servidor.productos = [{ ...PAN, stock: 0, contado: false }];
    await expect(listo(cuenta(0, 0))).resolves.toMatchObject({ stock: 0, contado: true });
    expect(servidor.movimientos(PAN.id)).toHaveLength(1);
  });
});

describe('guardar un producto', () => {
  const NUEVO = idDeProducto(30);
  const crear = (stock?: number, costo?: number) =>
    guardar(
      { datos: { nombre: 'Huevo suelto', se_vende_por: 'unidad', precio: 70, stock }, costo },
      NUEVO,
    );

  it('CA-10 · crear con stock 60 y costo 0.55 deja las dos cosas; repetirlo, igual', async () => {
    const datos = await listo(crear(60, 55));
    expect(datos.producto).toMatchObject({ stock: 60, contado: true });
    expect(datos.costo).toEqual({ pagado: 55, cantidad: 1 });
    await expect(listo(crear(60, 55))).resolves.toEqual(datos);
    expect(servidor.movimientos(NUEVO)).toHaveLength(1);
    for (const otro of [50, undefined]) {
      await expect(crear(otro, 55)).resolves.toMatchObject(
        rechazo('producto_cambiado', { stock: 60 }),
      );
    }
  });

  it.each<[string, number | undefined, boolean]>([
    ['sin stock', undefined, false],
    ['con 0', 0, true],
  ])('CA-25 · crear %s: contado %s', async (_, stock, contado) => {
    const { producto, costo } = await listo(crear(stock));
    expect(producto).toMatchObject({ stock: 0, contado });
    expect(costo ?? null).toBeNull();
  });

  it('CA-11 · editar el nombre no toca el costo exacto, aunque se envíe 0.83', async () => {
    servidor.ponerCosto(PAN.id, 1000, 12);
    const editar = (nombre: string, edicion: number, costo?: number) =>
      listo(
        guardar({
          datos: { ...DATOS, nombre, edicion },
          ...(costo ? { costo, costo_visto: { pagado: 1000, cantidad: 12 } } : {}),
        }),
      );
    expect((await editar('Uno', 1, 83)).costo).toEqual({ pagado: 1000, cantidad: 12 });
    expect((await editar('Dos', 2)).costo).toEqual({ pagado: 1000, cantidad: 12 });
    const cambiado = await editar('Dos', 3, 84);
    expect(cambiado.costo).toEqual({ pagado: 84, cantidad: 1 });
    // Cambiar solo el costo no sube la edición: un vendedor no se entera.
    expect(cambiado.producto.edicion).toBe(3);
  });

  it('CA-12 · de unidad a kilo queda sin contar y sin costo; al volver, solo vuelve el costo', async () => {
    servidor.productos = [{ ...PAN, stock: 24 }];
    servidor.ponerCosto(PAN.id, 20, 1);
    const aKilo = await listo(
      guardar({ datos: { ...DATOS, se_vende_por: 'kilo', precio: 350, edicion: 1 } }),
    );
    expect(aKilo.producto).toMatchObject({ stock: 0, contado: false });
    expect(aKilo.costo ?? null).toBeNull();
    expect(servidor.movimientos(PAN.id).map((m) => m.cantidad)).toEqual([-24]);
    await expect(llega(3)).resolves.toMatchObject(
      rechazo('forma_cambiada', { se_vende_por: 'kilo' }),
    );
    await expect(cuenta(0, 3)).resolves.toMatchObject(rechazo('forma_cambiada', {}));
    const deVuelta = await listo(guardar({ datos: { ...DATOS, edicion: 2 } }));
    expect(deVuelta.producto).toMatchObject({ stock: 0, contado: false });
    expect(deVuelta.costo).toEqual({ pagado: 20, cantidad: 1 });
  });
});

it('CA-25 · `contado` sigue su tabla: vender, anular, contar y vender todo', async () => {
  servidor.productos = [{ ...PAN, stock: 0, contado: false }];
  const estado = () => [ahora().stock, ahora().contado];
  servidor.otroCelularMueve(PAN.id, { stock: -2 });
  expect(estado()).toEqual([-2, false]);
  servidor.otroCelularMueve(PAN.id, { stock: 0 });
  expect(estado()).toEqual([0, false]);
  await listo(cuenta(0, 10));
  expect(estado()).toEqual([10, true]);
  servidor.otroCelularMueve(PAN.id, { stock: 0 });
  expect(estado()).toEqual([0, true]);
  await expect(cuenta(0, 5, {}, uuid(124))).resolves.toMatchObject(rechazo('stock_cambiado', {}));
});
