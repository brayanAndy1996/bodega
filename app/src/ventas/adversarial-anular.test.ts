// Ataques a la lista y a anular en el celular, sin pantallas (spec 009, tarea A1): respuestas que
// llegan en desorden o no llegan, el mismo identificador con otros datos, enlaces escritos de otra
// forma, el disco que falla y vuelve, y salir y entrar con la anulación en camino.
import { Stack } from 'expo-router';
import { act, renderRouter } from 'expo-router/testing-library';
import { createElement } from 'react';

import { almacen, avanzar, error, MENSAJE, prepararCelular } from '../acceso/tests/apoyo';
import { diaEnLima } from '../acceso/tests/ventas';
import { correr, SESION } from '../productos/tests/catalogo';
import { useCatalogo } from '../productos/useCatalogo';
import { falla } from '../tests/expo-sqlite';
import { suscribirAnuladas } from './hechas';
import { AHORA, datosDe, DIA_MS, lasHechas, MINUTO, yaVendida } from './tests/hechas';
import { encender, encenderEntera, entrar, type Proceso, sesionCerrada } from './tests/proceso';
import {
  confirmada,
  irA,
  LECHE,
  llevar,
  PAPA_3,
  type Pedida,
  terminar,
  TIENDA_POR_KILO,
  YAPE,
} from './tests/ventas';
import { NO_HACE_FALTA_ANULARLA } from './textos';
import { useVentasDelDia } from './useVentasDelDia';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const DE_NUEVO = { ...SESION, token: 'ab'.repeat(32) };
const OTRO_MONTO: Pedida[] = [['otro', 100]];

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(AHORA);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
});
afterEach(() => {
  falla.error = null;
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

// ---------------------------------------------------------------- la lista, con todo en desorden

/** Azar que se repite: el mismo en cada corrida. */
function crearAzar(semilla: number) {
  let n = BigInt(semilla);
  return (tope: number) => {
    n = (n * 6_364_136_223_846_793_005n + 1_442_695_040_888_963_407n) % 2n ** 64n;
    return Number((n >> 33n) % BigInt(tope));
  };
}

type DelDia = ReturnType<typeof useVentasDelDia>;

/**
 * Las respuestas de la lista llegan cuando se diga, no cuando el servidor las hizo, y en el orden que
 * toque. Las que se pierden no llegan nunca.
 */
function conRetrasos(azar: (tope: number) => number) {
  const enCamino: (() => void)[] = [];
  const red = globalThis.fetch;
  globalThis.fetch = async (...pedido) => {
    const { url, method } = pedido[0] as Request;
    const respuesta = await red(...pedido);
    if (method !== 'GET' || !/\/v1\/ventas(\?|$)/.test(url)) return respuesta;
    const que = azar(10);
    if (que < 5) await new Promise<void>((llega) => enCamino.push(llega));
    if (que === 9) throw new TypeError('Network request failed');
    return respuesta;
  };
  return {
    llegaUna: () => enCamino.splice(azar(Math.max(1, enCamino.length)), 1)[0]?.(),
    lleganTodas: () => enCamino.splice(0).forEach((llega) => llega()),
    volver: () => {
      globalThis.fetch = red;
    },
  };
}

it.each([1, 2, 3, 4, 5, 6])(
  'azar %i: días, páginas y anulaciones en desorden; nunca mezcla días ni revive una anulada',
  async (semilla) => {
    const azar = crearAzar(semilla);
    let siguiente = 1;
    const nueva = (hora: number) =>
      yaVendida(servidor, (siguiente += 1), 100, OTRO_MONTO, { hora });
    // Hoy 130, ayer 70 y anteayer 3; muchas en el mismo instante.
    for (const [atras, cuantas] of [[0, 130], [1, 70], [2, 3]] as const) {
      for (let i = 0; i < cuantas; i += 1) {
        nueva(AHORA - atras * DIA_MS - Math.floor(i / 4) * MINUTO);
      }
    }
    const dias = [0, 1, 2].map((atras) => diaEnLima(AHORA - atras * DIA_MS));

    /** Las que este celular sabe anuladas. */
    const sabidas = new Set<string>();
    const fallas: string[] = [];
    let ver!: DelDia;
    function Ventas() {
      useCatalogo();
      ver = useVentasDelDia();
      const { pagina, ventas } = ver;
      const orden = ventas.map((v) => `${v.hora} ${v.id}`);
      if (String(orden) !== String([...new Set(orden)].sort().reverse())) fallas.push('orden');
      for (const { id, hora, anulada } of ventas) {
        if (diaEnLima(hora) !== pagina?.dia) fallas.push(`${id} no es de ${pagina?.dia}`);
        if (sabidas.has(id) && !anulada) fallas.push(`${id} vale otra vez`);
      }
      const { suma } = pagina ?? { suma: null };
      if (suma && ventas.length > suma.ventas + suma.anuladas) fallas.push('más filas que ventas');
      return null;
    }
    almacen.set('sesion', JSON.stringify(SESION));
    const red = conRetrasos(azar);
    const dejar = suscribirAnuladas((id) => sabidas.add(id));
    await renderRouter({
      _layout: () => createElement(Stack),
      index: Ventas,
      ingreso: () => null,
    });
    await correr();
    for (let paso = 0; paso < 120; paso += 1) {
      const que = azar(12);
      const valen = servidor
        .ventas()
        .map((v) => v.id)
        .filter((id) => !servidor.anulaciones().some((a) => a.venta === id));
      if (que < 2) await act(() => ver.irA(dias[azar(3)]!));
      else if (que < 5) await act(() => ver.traerMas());
      else if (que < 6) await act(() => ver.refrescar());
      else if (que < 7) servidor.otroCelularAnula(valen[azar(valen.length)]!);
      else if (que < 8) nueva(AHORA - azar(3) * DIA_MS - azar(40) * MINUTO);
      else if (que < 9) {
        // Una de las que se ven, y a veces la respuesta no llega.
        const vistas = ver.ventas.filter((v) => valen.includes(v.id));
        if (vistas.length > 0) {
          if (azar(3) === 0) servidor.responder('anular_venta', 'se_pierde');
          await act(() => void lasHechas().anular(vistas[azar(vistas.length)]!.id));
        }
      } else await act(() => red.llegaUna());
      await correr();
    }
    // Se calma todo: la lista termina igual que en el servidor, hasta la última página.
    red.volver();
    await act(() => red.lleganTodas());
    await correr();
    await act(() => ver.refrescar());
    await correr();
    for (let i = 0; i < 6 && ver.pagina!.hay_mas; i += 1) {
      await act(() => ver.traerMas());
      await correr();
    }
    dejar();
    expect(fallas).toEqual([]);
    expect(ver).toMatchObject({ estado: 'lista', masFallo: false });
    const { dia } = ver.pagina!;
    const anuladas = new Set(servidor.anulaciones().map((a) => a.venta));
    const suyas = servidor
      .ventas()
      .filter((v) => diaEnLima(v.hora) === dia)
      .map((v) => `${v.hora} ${v.id} ${anuladas.has(v.id)}`)
      .sort()
      .reverse();
    expect(ver.ventas.map((v) => `${v.hora} ${v.id} ${v.anulada}`)).toEqual(suyas);
    expect(ver.pagina!.suma).toEqual(servidor.listaDe(dia).cuerpo.suma);
    expect(sabidas.size).toBeGreaterThan(0);
  },
);

// ---------------------------------------------------------------- abrir y anular

describe('una venta', () => {
  let app: Proceso;
  const abrir = (id: string) => terminar(app.hechas.abrirVenta(id));
  const anular = (id: string) => terminar(app.hechas.anular(id));
  const enCatalogo = ({ id }: { id: string }) =>
    app.catalogo.verCatalogo().productos.find((p) => p.id === id);
  async function vendida(...pedidas: Pedida[]) {
    await llevar(app.ventas, ...pedidas);
    return confirmada(app.ventas, YAPE);
  }
  beforeEach(async () => {
    app = await encenderEntera();
  });
  afterEach(async () => {
    falla.error = null;
    await correr();
    app.matar();
  });

  it('un enlace en mayúsculas se abre, y al anularla dice que quedó anulada', async () => {
    const id = yaVendida(servidor, 1, 900, [[LECHE, 2]]);
    expect(id.toUpperCase()).not.toBe(id);
    // El servidor de verdad lee igual los dos (`pedidos_con_trampa_no_anulan`); el simulado, no.
    const red = globalThis.fetch;
    globalThis.fetch = (pedido, opciones) => {
      const { url } = pedido as Request;
      return red(new Request(url.toLowerCase(), pedido as Request), opciones);
    };
    await expect(abrir(id.toUpperCase())).resolves.toMatchObject({ estado: 'guardada' });
    const quedo = await anular(id.toUpperCase());
    expect(servidor.anulaciones()).toHaveLength(1);
    expect(quedo).toMatchObject({ estado: 'anulada', venta: { id } });
  });

  it('una que sí está en las cuentas con otros datos no dice que no hace falta anularla', async () => {
    // El servidor ya tenía ese identificador: contesta «ya se había guardado con otros datos».
    servidor.cortado = true;
    const id = await vendida([LECHE, 1]);
    servidor.yaTenia(id, datosDe(900, [[LECHE, 2]]));
    servidor.cortado = false;
    await terminar(app.ventas.enviarPendientes());
    expect(app.ventas.verVentas().noAceptadas).toMatchObject([{ id }]);
    // Sale en la lista del día, y suma.
    expect(servidor.listaDe().cuerpo.ventas).toMatchObject([{ id, total: 900, anulada: false }]);
    await expect(abrir(id)).resolves.toMatchObject({ estado: 'guardada', venta: { total: 900 } });
    await expect(anular(id)).resolves.not.toMatchObject({ mensaje: NO_HACE_FALTA_ANULARLA });
  });

  it('la respuesta que llega después de un conteo no pisa lo contado', async () => {
    const id = await vendida([LECHE, 4]);
    const soltar = servidor.retener('anular_venta');
    const anulando = app.hechas.anular(id);
    await correr();
    // El servidor la anuló; mientras su respuesta venía, otro celular contó 7 y esta app lo bajó.
    servidor.otroCelularMueve(LECHE.id, { stock: 24 });
    const respuesta = servidor.producto(LECHE.id);
    servidor.otroCelularCuenta(LECHE.id, 7);
    await terminar(app.catalogo.actualizarCatalogo());
    expect(enCatalogo(LECHE)?.stock).toBe(7);
    soltar({
      status: 201,
      cuerpo: {
        venta: {
          id, hora: AHORA, lineas: [], pago: YAPE, monto_exacto: 1800, redondeo: 0, total: 1800,
          anulada: AHORA,
        },
        productos: [respuesta],
      },
    });
    await correr();
    await expect(terminar(anulando)).resolves.toMatchObject({ estado: 'anulada' });
    expect(enCatalogo(LECHE)?.stock).toBe(7);
  });

  it('salir y entrar con la anulación en camino: queda una, y al abrirla lo dice', async () => {
    const id = await vendida([LECHE, 2]);
    const soltar = servidor.retener('anular_venta');
    const anulando = app.hechas.anular(id);
    await correr();
    await sesionCerrada(app);
    await entrar(app, DE_NUEVO);
    void app.catalogo.abrirCatalogo(DE_NUEVO);
    // La misma persona, otra sesión: no se queda con el pedido de la anterior.
    const otraVez = anular(id);
    soltar('normal');
    await expect(terminar(anulando)).resolves.toEqual({ estado: 'cerrada' });
    await expect(otraVez).resolves.toMatchObject({ estado: 'anulada' });
    await expect(abrir(id)).resolves.toMatchObject({
      venta: { anulada: expect.any(Number) as number },
    });
    expect(servidor.anulaciones()).toHaveLength(1);
    expect(servidor.producto(LECHE.id).stock).toBe(24);
  });

  it('se cae el internet entre cada toque: diez veces, una anulación y el stock una vez', async () => {
    const id = await vendida([LECHE, 2], ['papa', PAPA_3, { modo: 'peso', gramos: 677 as never }]);
    const CAIDAS = ['se_pierde', 'sin_conexion', 'se_pierde', 'colgado'] as const;
    for (const caida of [...CAIDAS, ...CAIDAS]) {
      servidor.responder('anular_venta', caida);
      const una = app.hechas.anular(id);
      const dos = app.hechas.anular(id);
      await avanzar(10_100);
      await expect(terminar(una)).resolves.toEqual({ estado: 'sin_conexion' });
      await expect(terminar(dos)).resolves.toEqual({ estado: 'sin_conexion' });
    }
    // Entre medio el servidor contesta algo que no es de aquí.
    servidor.responder('anular_venta', error(503, 'no_disponible', MENSAJE.noDisponible));
    await expect(anular(id)).resolves.toMatchObject({ estado: 'fallo' });
    await expect(anular(id)).resolves.toMatchObject({ estado: 'anulada' });
    expect(servidor.de('anular_venta')).toHaveLength(10);
    expect(servidor.anulaciones()).toHaveLength(1);
    expect(servidor.producto(LECHE.id).stock).toBe(24);
    expect(enCatalogo(PAPA_3)?.stock).toBe(3000);
    expect(app.ventas.verVentas().ultima).toMatchObject({ id, anulada: true });
  });

  it('el disco falla al abrir la app, se anula la última y el disco vuelve: sigue anulada', async () => {
    const id = await vendida([LECHE, 1]);
    await correr();
    app.matar();
    falla.error = new Error('disco');
    app = await encender();
    await expect(anular(id)).resolves.toMatchObject({ estado: 'anulada' });
    falla.error = null;
    // Cualquier cosa que toque el archivo lo lee otra vez.
    await llevar(app.ventas, [LECHE, 1]);
    await correr();
    expect(app.ventas.verVentas().ultima).toMatchObject({ id, anulada: true });
  });
});
