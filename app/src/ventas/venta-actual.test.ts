// La venta a medias (spec 006, CA-15, CA-18, CA-19 y CA-33; contrato/valores.md, «Topes», «En el
// celular» y «Venta a medias de hace rato»). Sin pantallas: lo que `ventas.ts` guarda y contesta.
import type { Producto } from '@mi-bodega/cliente';

import { OTRO_TOKEN, prepararCelular } from '../acceso/tests/apoyo';
import { AJENA, correr, SESION } from '../productos/tests/catalogo';
import { unProducto } from '../productos/tests/datos';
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
  enVentas,
  GASEOSA,
  irA,
  LECHE,
  linea,
  llenar,
  PAN,
  PAPA,
  TIENDA,
  TRES_HORAS,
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
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const ver = () => app.ventas.verVentas();
const lineas = () => ver().lineas;

/** Doscientos productos distintos a S/ 0.10. */
const DOSCIENTOS = Array.from({ length: 200 }, (_, i) => unProducto(1000 + i, { precio: 10 }));

describe('agregar', () => {
  it('sin nada, la venta está vacía', () => {
    expect(ver()).toEqual({
      lineas: [],
      ultima: null,
      olvidada: null,
      porEnviar: [],
      noAceptadas: [],
      ilegible: false,
      // Spec 014: las que esperan de otra bodega.
      deOtras: 0,
      // Spec 007: sin ningún intento fallido se puede vender, y sin límite que avisar.
      permiso: { estado: 'puede', hasta: null },
    });
  });

  it('CA-18 · suma 1 por vez, en el orden en que entraron', async () => {
    await llenar(app.ventas, [LECHE, 1], [GASEOSA, 2], [LECHE, 1], [VELA, 1]);
    expect(lineas()).toEqual([linea(LECHE, 2), linea(GASEOSA, 2), linea(VELA, 1)]);
  });

  it('se ve enseguida, sin esperar al disco', () => {
    expect(app.ventas.agregar(LECHE)).toBe('listo');
    expect(lineas()).toEqual([linea(LECHE, 1)]);
  });

  it('CA-17 · uno por kilo no entra ni toca la venta', async () => {
    await llenar(app.ventas, [LECHE, 1]);
    const antes = ver();
    expect(app.ventas.agregar(PAPA)).toBe('por_kilo');
    expect(ver()).toBe(antes);
  });

  it('CA-19 · uno que pasó a kilo con la venta abierta no suma, y su línea sigue', async () => {
    await llenar(app.ventas, [LECHE, 2]);
    expect(app.ventas.agregar({ ...LECHE, se_vende_por: 'kilo' })).toBe('por_kilo');
    expect(lineas()).toEqual([linea(LECHE, 2)]);
  });

  it('CA-20 · se puede vender lo que está en 0 o bajo cero', () => {
    expect(app.ventas.agregar({ ...LECHE, stock: 0 })).toBe('listo');
    expect(app.ventas.agregar({ ...GASEOSA, stock: -2 })).toBe('listo');
  });

  it('avisa de cada cambio, y sin cambios devuelve la misma referencia', async () => {
    let avisos = 0;
    const dejar = app.ventas.suscribirVentas(() => (avisos += 1));
    const vacia = ver();
    expect(ver()).toBe(vacia);
    await llenar(app.ventas, [LECHE, 1]);
    expect(avisos).toBeGreaterThan(0);
    const conUna = ver();
    expect(conUna).not.toBe(vacia);
    app.ventas.revisarVenta();
    expect(ver()).toBe(conUna);
    await llenar(app.ventas, [LECHE, 1]);
    // Lo que ya se entregó no cambia por dentro: así React nota la diferencia.
    expect(vacia.lineas).toEqual([]);
    expect(conUna.lineas).toEqual([linea(LECHE, 1)]);

    dejar();
    const hasta = avisos;
    await llenar(app.ventas, [LECHE, 1]);
    expect(avisos).toBe(hasta);
  });
});

describe('CA-18 · la cantidad', () => {
  it('se cambia por la escrita, sin mover las demás', async () => {
    await llenar(app.ventas, [LECHE, 1], [GASEOSA, 1]);
    expect(app.ventas.cambiarCantidad(LECHE.id, 12)).toBe('listo');
    expect(lineas()).toEqual([linea(LECHE, 12), linea(GASEOSA, 1)]);
    expect(app.ventas.cambiarCantidad(LECHE.id, 11)).toBe('listo');
    expect(lineas()).toEqual([linea(LECHE, 11), linea(GASEOSA, 1)]);
  });

  it('en 0 quita la línea; si era la única, la venta queda vacía', async () => {
    await llenar(app.ventas, [LECHE, 1], [GASEOSA, 1]);
    expect(app.ventas.cambiarCantidad(LECHE.id, 0)).toBe('listo');
    expect(lineas()).toEqual([linea(GASEOSA, 1)]);
    expect(app.ventas.cambiarCantidad(GASEOSA.id, 0)).toBe('listo');
    expect(lineas()).toEqual([]);
    app = await reencender(app);
    expect(lineas()).toEqual([]);
  });

  it('«Vaciar» quita todo, también del archivo', async () => {
    await llenar(app.ventas, ...CO_01);
    app.ventas.vaciar();
    expect(lineas()).toEqual([]);
    app = await reencender(app);
    expect(lineas()).toEqual([]);
    expect(enVentas()).not.toContain(LECHE.nombre);
  });
});

describe('CA-18 · los topes: no agrega y lo dice', () => {
  it('9 999 de un producto', async () => {
    await llenar(app.ventas, [PAN, 1]);
    expect(app.ventas.cambiarCantidad(PAN.id, 9_999)).toBe('listo');
    const antes = ver();
    expect(app.ventas.agregar(PAN)).toBe('tope_cantidad');
    expect(app.ventas.cambiarCantidad(PAN.id, 10_000)).toBe('tope_cantidad');
    expect(ver()).toBe(antes);
    expect(lineas()).toEqual([linea(PAN, 9_999)]);
  });

  it('200 productos distintos; de los que ya están, sí', async () => {
    await llenar(app.ventas, ...DOSCIENTOS.map((p): [Producto, number] => [p, 1]));
    expect(lineas()).toHaveLength(200);
    const antes = ver();
    expect(app.ventas.agregar(LECHE)).toBe('tope_lineas');
    expect(ver()).toBe(antes);
    expect(app.ventas.agregar(DOSCIENTOS[7]!)).toBe('listo');
    expect(lineas()[7]).toEqual(linea(DOSCIENTOS[7]!, 2));
  });

  it('S/ 999999.99 justos sí, y un céntimo más no', async () => {
    const caro = unProducto(50, { precio: 9_999_999 });
    const relleno = unProducto(51, { precio: 9 });
    const centimo = unProducto(52, { precio: 1 });
    await llenar(app.ventas, [caro, 10], [relleno, 1]);
    // 10 × 99 999.99 + 0.09 son 999 999.99.
    const antes = ver();
    expect(app.ventas.agregar(centimo)).toBe('tope_total');
    expect(app.ventas.agregar(relleno)).toBe('tope_total');
    expect(app.ventas.agregar(caro)).toBe('tope_total');
    expect(app.ventas.cambiarCantidad(relleno.id, 2)).toBe('tope_total');
    expect(ver()).toBe(antes);
    expect(lineas()).toEqual([linea(caro, 10), linea(relleno, 1)]);
  });
});

describe('CA-19 · el precio cambia con la venta abierta', () => {
  const MAS_CARA = { ...LECHE, precio: 500, version: 90, edicion: 2 };

  it('la línea sigue con el que tenía, también al sumar otra', async () => {
    await llenar(app.ventas, [LECHE, 1], [MAS_CARA, 1]);
    expect(lineas()).toEqual([linea(LECHE, 2, 450)]);
  });

  it('`usarPrecio` cambia solo esa línea, y la venta cobra el nuevo', async () => {
    await llenar(app.ventas, [LECHE, 2], [GASEOSA, 1]);
    app.ventas.usarPrecio(MAS_CARA);
    expect(lineas()).toEqual([linea(LECHE, 2, 500), linea(GASEOSA, 1)]);
    app = await reencender(app);
    expect(lineas()).toEqual([linea(LECHE, 2, 500), linea(GASEOSA, 1)]);
    await confirmada(app.ventas, YAPE);
    expect(servidor.ventas()[0]!.datos).toMatchObject({ total: 1300 });
  });

  it('si no se toca el aviso, se cobra el de antes', async () => {
    await llenar(app.ventas, [LECHE, 2]);
    servidor.otroCelular({ id: LECHE.id, precio: 500 });
    await confirmada(app.ventas, YAPE);
    expect(servidor.ventas()).toMatchObject([{ total: 900, marcas: ['precio_distinto'] }]);
  });
});

describe('CA-15 · sobrevive, y a quién se le muestra', () => {
  const LINEAS = [linea(LECHE, 1), linea(GASEOSA, 3), linea(PAN, 5)];

  it('sigue tras cerrar la app del todo, y se puede cobrar', async () => {
    await llenar(app.ventas, ...CO_01);
    app = await reencender(app);
    expect(lineas()).toEqual(LINEAS);
    app = await reencender(app);
    expect(lineas()).toEqual(LINEAS);
    await confirmada(app.ventas, efectivo(2000));
    expect(servidor.ventas()).toHaveLength(1);
  });

  it('muchos cambios seguidos sin esperar quedan todos', async () => {
    for (let i = 0; i < 30; i += 1) app.ventas.agregar(i % 3 ? LECHE : GASEOSA);
    app.ventas.cambiarCantidad(GASEOSA.id, 4);
    app = await reencender(app);
    expect(lineas()).toEqual([linea(GASEOSA, 4), linea(LECHE, 20)]);
  });

  it('«Salir» la borra, con la última venta', async () => {
    await llenar(app.ventas, [VELA, 1]);
    await confirmada(app.ventas, YAPE);
    await llenar(app.ventas, ...CO_01);
    await salir(app);
    expect(ver()).toMatchObject({ lineas: [], ultima: null });
    expect(enVentas()).not.toContain(LECHE.nombre);
    await entrar(app, DE_NUEVO);
    expect(ver()).toMatchObject({ lineas: [], ultima: null });
  });

  it('con `sesion_cerrada`, si vuelve la misma bodega sigue ahí', async () => {
    await llenar(app.ventas, [VELA, 1]);
    await confirmada(app.ventas, YAPE);
    await llenar(app.ventas, ...CO_01);
    const { ultima } = ver();
    expect(ultima).toMatchObject({ total: 100, vuelto: 0 });
    await sesionCerrada(app);
    // Sin sesión no se muestra nada de nadie.
    expect(ver()).toMatchObject({ lineas: [], ultima: null, porEnviar: [] });
    await entrar(app, DE_NUEVO);
    expect(ver()).toMatchObject({ lineas: LINEAS, ultima });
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
    ['sin que nadie cerrara la anterior', () => entrar(app, AJENA)],
  ])('otra bodega no la ve, %s, y se borra', async (_, cambiar) => {
    await llenar(app.ventas, [VELA, 1]);
    await confirmada(app.ventas, YAPE);
    await llenar(app.ventas, ...CO_01);
    await cambiar();
    expect(ver()).toMatchObject({ lineas: [], ultima: null });
    expect(enVentas()).not.toContain(LECHE.nombre);
    await sesionCerrada(app);
    await entrar(app, SESION);
    expect(ver()).toMatchObject({ lineas: [], ultima: null });
  });

  it('abrir otra vez la misma sesión no cambia nada', async () => {
    await llenar(app.ventas, ...CO_01);
    await entrar(app, SESION);
    expect(lineas()).toEqual(LINEAS);
    await llenar(app.ventas, [LECHE, 1]);
    app = await reencender(app);
    expect(lineas()[0]).toEqual(linea(LECHE, 2));
  });
});

describe('CA-33 · una venta a medias de hace rato', () => {
  /** Leche y gaseosa, S/ 7.50, con su último cambio a esa hora. */
  async function dosProductos(): Promise<number> {
    app.ventas.agregar(LECHE);
    await correr();
    const cambio = Date.now();
    app.ventas.agregar(GASEOSA);
    await correr();
    return cambio;
  }
  const LINEAS = [linea(LECHE, 1), linea(GASEOSA, 1)];
  const revisar = (hora: number) => {
    irA(hora);
    app.ventas.revisarVenta();
    return ver().olvidada;
  };

  it.each([
    ['2 h 59 min', 'no', TRES_HORAS - 60_000],
    ['un milisegundo antes de 3 horas', 'no', TRES_HORAS - 1],
    ['3 horas', 'sí', TRES_HORAS],
    ['al otro día', 'sí', 9 * TRES_HORAS],
    ['3 horas para atrás', 'sí', -TRES_HORAS],
    ['2 h 59 min para atrás', 'no', 60_000 - TRES_HORAS],
  ])('a %s: %s pregunta', async (_, pregunta, ms) => {
    const desde = await dosProductos();
    const esperada = pregunta === 'sí' ? { desde, productos: 2, total: 750 } : null;
    expect(revisar(desde + ms)).toEqual(esperada);
    expect(lineas()).toEqual(LINEAS);
  });

  it('cuenta productos distintos, no unidades', async () => {
    await llenar(app.ventas, ...CO_01);
    expect(revisar(Date.now() + TRES_HORAS)).toMatchObject({ productos: 3, total: 1500 });
  });

  it('nada se agrega hasta responder, aunque nadie la haya revisado', async () => {
    const desde = await dosProductos();
    irA(desde + TRES_HORAS);
    expect(app.ventas.agregar(PAN)).toBe('olvidada');
    expect(app.ventas.agregar(LECHE)).toBe('olvidada');
    expect(ver()).toMatchObject({
      lineas: LINEAS,
      olvidada: { desde, productos: 2, total: 750 },
    });
  });

  it('«Seguir con esta venta» deja las líneas igual y cuenta como un cambio', async () => {
    const desde = await dosProductos();
    revisar(desde + TRES_HORAS);
    app.ventas.seguirConLaVenta();
    expect(ver()).toMatchObject({ lineas: LINEAS, olvidada: null });
    expect(app.ventas.agregar(LECHE)).toBe('listo');
    app.ventas.cambiarCantidad(LECHE.id, 1);
    expect(revisar(desde + 2 * TRES_HORAS - 1)).toBeNull();
    expect(revisar(desde + 2 * TRES_HORAS)).toMatchObject({ desde: desde + TRES_HORAS });
  });

  it('«Seguir» también queda en el archivo', async () => {
    const desde = await dosProductos();
    revisar(desde + TRES_HORAS);
    app.ventas.seguirConLaVenta();
    app = await reencender(app);
    expect(ver()).toMatchObject({ lineas: LINEAS, olvidada: null });
    expect(app.ventas.agregar(LECHE)).toBe('listo');
  });

  it('«Empezar otra» la vacía, y la nueva empieza de cero', async () => {
    const desde = await dosProductos();
    revisar(desde + TRES_HORAS);
    app.ventas.vaciar();
    expect(ver()).toMatchObject({ lineas: [], olvidada: null });
    expect(app.ventas.agregar(PAN)).toBe('listo');
    expect(lineas()).toEqual([linea(PAN, 1)]);
    expect(revisar(desde + 2 * TRES_HORAS - 1)).toBeNull();
  });

  it('cerrar la app no la evita ni la borra', async () => {
    const desde = await dosProductos();
    await correr();
    app.matar();
    irA(desde + TRES_HORAS);
    app = await encender();
    // Se mira al abrir, sin que nadie llame a `revisarVenta`.
    expect(ver()).toMatchObject({
      lineas: LINEAS,
      olvidada: { desde, productos: 2, total: 750 },
    });
    app = await reencender(app);
    expect(ver().olvidada).toMatchObject({ desde });
    expect(app.ventas.agregar(PAN)).toBe('olvidada');
  });

  it('cerrarla antes de las 3 horas no reinicia la cuenta', async () => {
    const desde = await dosProductos();
    irA(desde + TRES_HORAS - 60_000);
    app = await reencender(app);
    expect(ver().olvidada).toBeNull();
    expect(revisar(desde + TRES_HORAS)).toMatchObject({ desde });
  });

  it.each<[string, () => void]>([
    ['agregar', () => app.ventas.agregar(PAN)],
    ['cambiar la cantidad', () => app.ventas.cambiarCantidad(LECHE.id, 3)],
    ['quitar una línea', () => app.ventas.cambiarCantidad(LECHE.id, 0)],
    ['usar otro precio', () => app.ventas.usarPrecio({ ...LECHE, precio: 500 })],
  ])('%s cuenta como cambio', async (_, cambiar) => {
    const desde = await dosProductos();
    irA(desde + TRES_HORAS - 1);
    cambiar();
    await correr();
    expect(revisar(desde + TRES_HORAS + 1000)).toBeNull();
    expect(revisar(desde + 2 * TRES_HORAS - 1)).toMatchObject({ desde: desde + TRES_HORAS - 1 });
  });

  it('mirarla no es un cambio', async () => {
    const desde = await dosProductos();
    irA(desde + TRES_HORAS - 1);
    app.ventas.revisarVenta();
    ver();
    await correr();
    expect(revisar(desde + TRES_HORAS)).toMatchObject({ desde });
  });

  it('vacía, vaciada o ya cobrada, nunca pregunta', async () => {
    expect(revisar(Date.now() + 5 * TRES_HORAS)).toBeNull();
    await dosProductos();
    app.ventas.vaciar();
    expect(revisar(Date.now() + 5 * TRES_HORAS)).toBeNull();
    await dosProductos();
    await confirmada(app.ventas, YAPE);
    expect(revisar(Date.now() + 5 * TRES_HORAS)).toBeNull();
    expect(app.ventas.agregar(LECHE)).toBe('listo');
  });
});
