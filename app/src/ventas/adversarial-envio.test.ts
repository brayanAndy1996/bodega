// Ataques al envío, al stock que se ve, al dinero y al reloj (spec 006, tarea A1): respuestas
// tardías o de otra venta, cambio de cuenta con un pedido en camino, topes y horas que saltan.
import { DatabaseSync } from 'node:sqlite';

import {
  almacen,
  avanzar,
  error,
  MENSAJE,
  prepararCelular,
  type Respuesta,
} from '../acceso/tests/apoyo';
import { centimos } from '../calculo';
import { billetesPara, cuentaDe } from '../calculo/cobro';
import { verCatalogo } from '../productos/catalogo';
import {
  AJENA,
  abrirComo,
  correr,
  enElArchivo,
  salirDeLaCuenta,
  SESION,
} from '../productos/tests/catalogo';
import { falla } from '../tests/expo-sqlite';
import { crearLector } from './lector';
import { abrirPantalla, seVe, stocksVistos } from './tests/app';
import { encender, entrar, reencender, salir } from './tests/proceso';
import {
  confirmada,
  efectivo,
  GASEOSA,
  irA,
  laVenta,
  LECHE,
  linea,
  llenar,
  PAN,
  rutaDeVentas,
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
const DE_NUEVO = { ...SESION, token: 'ab'.repeat(32) };

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(AHORA);
  servidor = prepararCelular();
  servidor.productos = TIENDA;
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const guardadas = () => servidor.ventas().map((v) => v.id);
const SESION_CERRADA = error(401, 'sesion_cerrada', MENSAJE.sesionCerrada);

describe('respuestas que no son las que se esperaban', () => {
  it.each<[string, (id: string) => Respuesta]>([
    ['de otra venta', () => ({ status: 201, cuerpo: { id: LECHE.id, total: 900, productos: [LECHE] } })],
    ['sin productos', (id) => ({ status: 200, cuerpo: { id, total: 900 } })],
    ['de un aviso del wifi con 200', () => ({ status: 200, cuerpo: { ok: true } })],
    ['404 sin código', () => ({ status: 404, texto: 'Not Found' })],
    ['400 de un intermediario', () => ({ status: 400, cuerpo: { error: 'bad request' } })],
    ['401 de un intermediario', () => ({ status: 401, texto: 'login' })],
  ])('%s: la venta no se da por enviada ni por rechazada', async (_, respuesta) => {
    let app = await encender();
    await llenar(app.ventas, [LECHE, 2]);
    const soltar = servidor.retener('vender');
    const id = await confirmada(app.ventas, YAPE);
    soltar(respuesta(id));
    await correr();
    expect(app.ventas.verVentas()).toMatchObject({ porEnviar: [{ id }], noAceptadas: [] });
    expect(almacen.has('sesion')).toBe(true);
    app = await reencender(app);
    expect(guardadas()).toEqual([id]);
    expect(app.ventas.verVentas().porEnviar).toEqual([]);
  });

  it('una respuesta vieja, tras una bajada más nueva, no devuelve el stock de antes', async () => {
    await abrirPantalla();
    const soltar = servidor.retener('vender');
    await llenar(laVenta(), [LECHE, 2]);
    const id = await confirmada(laVenta(), YAPE);
    // El servidor la guardó y contestó 22, pero la respuesta viene lenta.
    const contesto = { ...LECHE, stock: 22, version: 1000 };
    // Mientras tanto otro celular vende 5 más: 17, y el celular lo baja.
    servidor.otroCelular({ id: LECHE.id, stock: 17, contado: true, version: 1001 });
    servidor.productos = [
      ...TIENDA.filter((p) => p.id !== LECHE.id),
      { ...LECHE, stock: 17, version: 1001 },
    ];
    await avanzar(5000);
    await terminar(laVenta().enviarPendientes().then(() => {}));
    await avanzar(4000);
    soltar({ status: 201, cuerpo: { id, total: 900, productos: [contesto] } });
    await correr();
    await avanzar(31_000);
    expect(laVenta().verVentas().porEnviar).toEqual([]);
    expect(seVe(LECHE)?.stock).toBe(17);
  });

  it('una bajada que llega entre la venta y su respuesta no hace saltar el stock', async () => {
    await abrirPantalla();
    // La respuesta de la venta se demora; la bajada de cada 30 segundos llega antes.
    await avanzar(25_000);
    let soltar: (r: Respuesta) => void = () => {};
    await llenar(laVenta(), [LECHE, 2]);
    servidor.responder('vender', new Promise<Respuesta>((r) => (soltar = r)));
    const id = await confirmada(laVenta(), YAPE);
    // Ya entró: el servidor tiene 22.
    servidor.otroCelularMueve(LECHE.id, { stock: 22 });
    const datos = servidor.producto(LECHE.id);
    await avanzar(7_000);
    soltar({ status: 201, cuerpo: { id, total: 900, productos: [datos] } });
    await correr();
    expect(seVe(LECHE)?.stock).toBe(22);
    expect(stocksVistos(LECHE)).toEqual([24, 22]);
  });
});

describe('cambia la cuenta con un pedido en camino', () => {
  it.each<[string, Respuesta | 'normal']>([
    ['la acepta', 'normal'],
    ['dice que la sesión se cerró', SESION_CERRADA],
    ['no la acepta', error(404, 'producto_no_existe', MENSAJE.productoNoExiste)],
  ])('y entra otra bodega cuando el servidor %s', async (_, respuesta) => {
    await abrirPantalla();
    await abrirComo(SESION);
    const soltar = servidor.retener('vender');
    await llenar(laVenta(), [LECHE, 2]);
    const id = await confirmada(laVenta(), YAPE);
    // «Salir», y entra la otra, que no tiene ningún producto.
    await salirDeLaCuenta();
    await terminar(laVenta().olvidarVentaActual());
    laVenta().cerrarVentas();
    servidor.responder('listar_productos', { status: 200, cuerpo: { productos: [], hay_mas: false } });
    await abrirComo(AJENA);
    void laVenta().abrirVentas(AJENA);
    await correr();
    soltar(respuesta);
    await correr();
    // La sesión nueva sigue, y nada de la primera se ve ni se guarda.
    expect(JSON.parse(almacen.get('sesion') ?? 'null')).toEqual(AJENA);
    expect(verCatalogo().productos).toEqual([]);
    expect(enElArchivo()).not.toContain(LECHE.nombre);
    expect(laVenta().verVentas()).toMatchObject({
      lineas: [],
      porEnviar: [],
      noAceptadas: [],
      ultima: null,
    });
    const tokens = servidor.de('vender').map((p) => p.autorizacion);
    expect(tokens).toEqual([`Bearer ${SESION.token}`]);
    expect(servidor.enviadas()).toEqual([id]);
  });

  it('un rechazo tardío del token viejo no cierra la sesión nueva de la misma bodega', async () => {
    const app = await encender();
    const soltar = servidor.retener('vender');
    await llenar(app.ventas, [LECHE, 2]);
    const id = await confirmada(app.ventas, YAPE);
    await salir(app);
    await entrar(app, DE_NUEVO);
    soltar(SESION_CERRADA);
    await correr();
    expect(JSON.parse(almacen.get('sesion') ?? 'null')).toEqual(DE_NUEVO);
    await terminar(app.ventas.enviarPendientes());
    expect(guardadas()).toEqual([id]);
    expect(app.ventas.verVentas()).toMatchObject({ porEnviar: [], noAceptadas: [] });
    expect(servidor.producto(LECHE.id).stock).toBe(22);
  });
});

describe('dinero', () => {
  it('`usarPrecio` no cobra por unidad el precio de un kilo', async () => {
    const app = await encender();
    await llenar(app.ventas, [GASEOSA, 1]);
    app.ventas.usarPrecio({ ...GASEOSA, se_vende_por: 'kilo', precio: 900 });
    expect(app.ventas.verVentas().lineas).toEqual([linea(GASEOSA, 1)]);
  });

  it.each([
    ['en S/ 0.00, que el servidor nunca acepta', 5, 100],
    ['pagada con menos: lo que falta no es vuelto', 900, 500],
  ])('confirmar no da por hecha una venta %s', async (_, precio, pagaCon) => {
    const app = await encender();
    await llenar(app.ventas, [{ ...LECHE, precio }, 1]);
    expect(await terminar(app.ventas.confirmar(efectivo(pagaCon)))).toBe('fallo');
    expect(app.ventas.verVentas()).toMatchObject({ lineas: [{ precio }], ultima: null });
  });

  it('la cuenta y los billetes son los de `valores.md`, recalculados aparte', () => {
    const DEL_PERU = [50, 100, 200, 500, 1000, 2000, 5000, 10_000, 20_000];
    const esperados = (total: number) => {
      const lista = DEL_PERU.filter((b) => b > total).slice(0, 3);
      if (lista.length < 3) {
        for (const paso of [5_000, 10_000]) {
          const siguiente = (Math.floor(total / paso) + 1) * paso;
          if (!lista.includes(siguiente)) lista.push(siguiente);
        }
      }
      return lista
        .sort((a, b) => a - b)
        .slice(0, 3)
        .filter((b) => b <= 99_999_999);
    };
    const malos: unknown[] = [];
    const totales = [
      ...Array.from({ length: 6_000 }, (_, i) => (i + 1) * 10),
      99_989_990, 99_990_000, 99_994_990, 99_995_000, 99_999_990,
    ];
    for (const total of totales) {
      const dados = billetesPara(centimos(total));
      if (JSON.stringify(dados) !== JSON.stringify(esperados(total))) malos.push([total, dados, esperados(total)]);
    }
    expect(malos.slice(0, 5)).toEqual([]);
    // El importe más grande y muchas líneas que terminan en 9: ni un céntimo de coma flotante.
    for (const importes of [Array<number>(200).fill(499_999), [99_999_999], [9]]) {
      const exacto = importes.reduce((a, b) => a + b, 0);
      expect(cuentaDe(importes.map(centimos), 'efectivo')).toEqual({
        montoExacto: exacto,
        redondeo: exacto % 10,
        total: exacto - (exacto % 10),
      });
    }
  });
});

describe('el reloj del celular salta', () => {
  it('para atrás con la etiqueta en la mano: la siguiente leche igual se cuenta', () => {
    let hora = AHORA;
    const cuenta = crearLector(() => hora);
    expect(cuenta(LECHE.codigo)).toBe(true);
    // La red corrige la hora 1 hora atrás; 5 segundos después pasa la segunda leche.
    hora += 5_000 - 3_600_000;
    expect(cuenta(LECHE.codigo)).toBe(true);
    // Quieta ante la cámara, no se repite.
    hora += 40;
    expect(cuenta(LECHE.codigo)).toBe(false);
  });
});

describe('una tarde cualquiera, al azar', () => {
  /** Azar repetible. */
  const azar = (semilla: number) => () => {
    semilla = (semilla * 1_103_515_245 + 12_345) % 2_147_483_648;
    return semilla / 2_147_483_648;
  };

  it.each(Array.from({ length: 25 }, (_, i) => i + 1))('la número %i cuadra', async (semilla) => {
    const sale = azar(semilla * 7919);
    const uno = <T,>(de: readonly T[]) => de[Math.floor(sale() * de.length)]!;
    let sesion = SESION;
    let app = await encender(sesion);
    /** Lo que dijo «Venta registrada», y lo que se confirmó sin saber en qué quedó. */
    const dichas = new Map<string, { de: string; lineas: unknown }>();
    const dudosas: string[] = [];
    const comoTexto = (lineas: { producto_id: string; cantidad: number; precio: number }[]) =>
      JSON.stringify(lineas.map((l) => [l.producto_id, l.cantidad, l.precio]));

    for (let paso = 0; paso < 25; paso += 1) {
      const que = sale();
      if (que < 0.35) {
        app.ventas.agregar(uno([LECHE, GASEOSA, PAN]));
        if (sale() < 0.5) await correr();
      } else if (que < 0.65) {
        const lineas = comoTexto(app.ventas.verVentas().lineas);
        const muere = sale() < 0.3;
        if (muere) falla.tras = Math.floor(sale() * 12);
        const confirmando = app.ventas.confirmar(uno([YAPE, efectivo(5000)]));
        if (sale() < 0.3) app.ventas.agregar(PAN);
        const resultado = await terminar(confirmando);
        if (typeof resultado === 'object') dichas.set(resultado.id, { de: sesion.token, lineas });
        else dudosas.push(lineas);
        if (muere) {
          app.matar();
          falla.tras = null;
          app = await encender(sesion);
        }
      } else if (que < 0.75) {
        servidor.cortado = !servidor.cortado;
      } else if (que < 0.85) {
        servidor.responder('vender', uno<Respuesta>(['se_pierde', 'sin_conexion', { status: 502, texto: '' }]));
      } else if (que < 0.92) {
        app = await reencender(app, sesion);
      } else {
        // Sin esperar a lo que haya en camino.
        app.ventas.cerrarVentas();
        sesion = sesion === SESION ? AJENA : SESION;
        await entrar(app, sesion);
      }
      await avanzar(Math.floor(sale() * 2000));
    }

    servidor.cortado = false;
    // Ya nada falla: cada cuenta vuelve a entrar y envía lo suyo.
    for (const quien of [SESION, AJENA, SESION, AJENA]) {
      app = await reencender(app, quien);
      for (let i = 0; i < 12; i += 1) await terminar(app.ventas.enviarPendientes());
      expect(app.ventas.verVentas()).toMatchObject({ porEnviar: [], noAceptadas: [], ilegible: false });
    }
    const quedaron = new Map(servidor.ventas().map((v) => [v.id, comoTexto(v.datos.lineas)]));
    for (const [id, { lineas }] of dichas) expect(quedaron.get(id)).toBe(lineas);
    for (const [id, lineas] of quedaron) if (!dichas.has(id)) expect(dudosas).toContain(lineas);
    for (const p of servidor.de('vender')) {
      const venta = dichas.get(p.ruta.split('/').pop()!);
      if (venta) expect(p.autorizacion).toBe(`Bearer ${venta.de}`);
    }
    for (const p of [LECHE, GASEOSA, PAN]) {
      const vendidas = servidor
        .ventas()
        .flatMap((v) => v.datos.lineas)
        .filter((l) => l.producto_id === p.id)
        .reduce((suma, l) => suma + l.cantidad, 0);
      expect(servidor.producto(p.id).stock).toBe(p.stock - vendidas);
    }
  });
});

it('mil ventas en cola: se abre, se vende en medio y llegan todas una vez', async () => {
  servidor.cortado = true;
  let app = await encender();
  await llenar(app.ventas, [PAN, 1]);
  const modelo = await confirmada(app.ventas, YAPE);
  await correr();
  app.matar();
  const base = new DatabaseSync(rutaDeVentas());
  const columnas = (base.prepare('PRAGMA table_info(cola)').all() as { name: string }[]).map((c) => c.name);
  const fila = base.prepare('SELECT * FROM cola').get() as Record<string, string | number | null>;
  const poner = base.prepare(
    `INSERT INTO cola (${columnas.join()}) VALUES (${columnas.map(() => '?').join()})`,
  );
  const id = (n: number) => `00000000-0000-4000-a000-${String(n).padStart(12, '0')}`;
  for (let n = 1; n < 1000; n += 1) {
    poner.run(
      ...columnas.map((c) => {
        const v = fila[c]!;
        return typeof v === 'string' ? v.replaceAll(modelo, id(n)) : v;
      }),
    );
  }
  base.close();
  servidor.cortado = false;
  app = await encender();
  await llenar(app.ventas, [GASEOSA, 1]);
  const nueva = await confirmada(app.ventas, YAPE);
  for (let i = 0; i < 100 && app.ventas.verVentas().porEnviar.length > 0; i += 1) await correr();
  expect(app.ventas.verVentas().porEnviar).toEqual([]);
  expect(new Set(guardadas()).size).toBe(1001);
  expect(guardadas()).toContain(nueva);
  expect(servidor.enviadas()).toHaveLength(1002);
  expect(servidor.producto(PAN.id).stock).toBe(46 - 1000);
  await reencender(app);
  expect(servidor.enviadas()).toHaveLength(1002);
});

it('una fila de la cola que no se entiende no tumba las pantallas de productos', async () => {
  servidor.cortado = true;
  const app = await encender();
  await llenar(app.ventas, [LECHE, 1]);
  await confirmada(app.ventas, YAPE);
  app.matar();
  const base = new DatabaseSync(rutaDeVentas());
  base.exec("UPDATE cola SET datos = '{}'");
  base.close();
  servidor.cortado = false;
  await abrirPantalla();
  expect(seVe(GASEOSA)?.stock).toBe(24);
});
