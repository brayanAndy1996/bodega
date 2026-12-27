// «Ventas por revisar» y sus dos entradas, en «Inicio» y en «Ventas» (spec 014, CA-21 a CA-23 y CA-25;
// contrato/valores.md, «La pantalla y sus avisos»; docs/diseno 02h, 25b y 34). Cada motivo, letra por
// letra, en `marcadas-textos.test.ts`; las medidas, en `marcadas-medidas.test.tsx`.
import { router } from 'expo-router';
import { act, screen } from 'expo-router/testing-library';

import {
  almacen,
  avanzar,
  cambiarEstado,
  error,
  expuestoEnAlgunLado,
  guardarSesion,
  MENSAJE,
  montosQueSeCortan,
  prepararCelular,
  TOKEN,
} from '../acceso/tests/apoyo';
import { EL_23, SOLO_DEL_SERVIDOR } from '../acceso/tests/celulares';
import { cerrarApp } from '../productos/tests/catalogo';
import { nombreLeido } from '../productos/tests/stock';
import {
  alFondo,
  dice,
  diceEnOrden,
  girando,
  hayBoton,
  noDice,
  tachados,
  toqueSeco,
} from './tests/anular';
import { escribirVentasDeLa006, idDeVenta } from './tests/archivos';
import { yaVendida } from './tests/hechas';
import {
  DESCONOCIDO,
  enLima,
  lasDelDibujo,
  LLEGO_TRAS_CONTAR,
  muchasMarcadas,
  rechazada,
  tarjetaDe,
  tarjetas,
  TEXTO_014 as T,
  TRAS_UN_CIERRE,
  unaMarcada,
  yaGuardada,
} from './tests/marcadas';
import { arrancar, boton, botones, leido, pulsar, seLee } from './tests/pantallas';
import { apagado } from './tests/sin-senal';
import { CO_01_COMPLETO, irA, LECHE, TIENDA_POR_KILO } from './tests/ventas';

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
  irA(EL_23);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
  guardarSesion();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  expect(montosQueSeCortan()).toEqual([]);
  // CA-25: ninguna dirección lleva un token.
  expect(expuestoEnAlgunLado(TOKEN)).toEqual([]);
  expect(servidor.pedidos.filter((p) => p.url.includes(TOKEN))).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const abrir = async (ruta = '/marcadas') => {
  const app = await arrancar(EL_23, ruta);
  await avanzar(500);
  return app;
};
const YA_LAS_3 = T.yaRevise(3);
const pedidas = () => servidor.de('ver_ventas_marcadas').length;
/** Desde cuál se pidió cada página, menos las primeras. */
const siguientes = () => servidor.paginasDeMarcadas().filter((desde) => desde !== null);

describe('CA-21 · «Inicio» avisa solo si hay nuevas', () => {
  it('con tres lo dice, y se toca', async () => {
    lasDelDibujo(servidor);
    const app = await abrir('/inicio');
    await seLee(T.porRevisar(3));
    await pulsar(/^3 ventas por revisar\./);
    expect(app.getPathname()).toBe('/marcadas');
    await seLee(T.titulo, YA_LAS_3);
  });

  it('con una, en singular', async () => {
    servidor.marcadas = [unaMarcada(1)];
    await abrir('/inicio');
    await seLee(T.unaPorRevisar);
  });

  it('si ya las revisó todas, o no hay ninguna, no dice nada', async () => {
    servidor.marcadas = muchasMarcadas(2);
    servidor.revisadasHasta = 2;
    await abrir('/inicio');
    expect(pedidas()).toBe(1);
    noDice('por revisar', 'revisaste');
  });

  it('va debajo de la de no aceptadas', async () => {
    lasDelDibujo(servidor);
    escribirVentasDeLa006({ cola: [rechazada(8)] });
    await abrir('/inicio');
    await seLee(T.porRevisar(3));
    diceEnOrden('1 venta de S/ 12.00 no entró a tus cuentas', T.porRevisar(3));
  });

  it('va debajo de la de las que ya estaban en las cuentas, y cada una abre lo suyo', async () => {
    lasDelDibujo(servidor);
    escribirVentasDeLa006({ cola: [yaGuardada(8)] });
    const app = await abrir('/inicio');
    await seLee(T.unaYaEstaba, T.porRevisar(3));
    diceEnOrden(T.unaYaEstaba, T.porRevisar(3));
    await pulsar(T.unaYaEstaba);
    expect(app.getPathname()).toBe('/por-enviar');
    await pulsar('Volver');
    await pulsar(T.porRevisar(3));
    expect(app.getPathname()).toBe('/marcadas');
  });

  it('al llegar una con la app en otra pantalla, se ve al volver a «Inicio» pasado un minuto', async () => {
    await abrir('/inicio');
    await pulsar('Productos');
    servidor.marcadas = [unaMarcada(1)];
    await avanzar(61_000);
    await pulsar('Inicio');
    await seLee(T.unaPorRevisar);
  });

  it('sin internet no dice nada de esto', async () => {
    lasDelDibujo(servidor);
    servidor.cortado = true;
    await abrir('/inicio');
    noDice('por revisar', T.paraVer);
  });
});

describe('CA-21 · «Ventas» lleva a ellas si hay alguna', () => {
  it.each<[string, number, number, string]>([
    ['tres nuevas', 4, 1, '3 nuevas'],
    ['una nueva', 4, 3, '1 nueva'],
    ['ya revisadas', 4, 4, 'Ya las revisaste'],
  ])('%s', async (_, cuantas, revisadas, texto) => {
    servidor.marcadas = muchasMarcadas(cuantas);
    servidor.revisadasHasta = revisadas;
    yaVendida(servidor, 1, 450, [[LECHE, 1]]);
    const app = await abrir('/ventas');
    await seLee('Vendiste');
    // Bajo la suma y antes de las ventas del día.
    diceEnOrden('Vendiste', T.titulo, texto, '10:45 a. m.');
    if (revisadas === 3) noDice('1 nuevas');
    await pulsar(/^Ventas por revisar/);
    expect(app.getPathname()).toBe('/marcadas');
  });

  it('también un día sin ventas', async () => {
    servidor.marcadas = [unaMarcada(1)];
    await abrir('/ventas');
    await seLee('Hoy todavía no hay ventas.', T.titulo, '1 nueva');
  });

  it('sin ninguna marcada no sale', async () => {
    yaVendida(servidor, 1, 450, [[LECHE, 1]]);
    await abrir('/ventas');
    await seLee('Vendiste');
    noDice('revisar', 'revisaste');
  });
});

describe('CA-21 · a un vendedor, nada', () => {
  it.each(['/inicio', '/ventas'])('en %s, y no se vuelve a pedir', async (ruta) => {
    lasDelDibujo(servidor);
    servidor.esVendedor = true;
    await abrir(ruta);
    noDice('por revisar', 'revisaste', MENSAJE.soloDueno);
    expect(pedidas()).toBe(1);
    await avanzar(5 * 60_000);
    await act(() => router.push(ruta === '/inicio' ? '/ventas' : '/inicio'));
    await avanzar(500);
    noDice('por revisar', 'revisaste', MENSAJE.soloDueno);
    expect(pedidas()).toBe(1);
  });

  it('por un enlace, «Ventas por revisar» dice lo del servidor, sin botón', async () => {
    lasDelDibujo(servidor);
    servidor.esVendedor = true;
    await abrir();
    await seLee(MENSAJE.soloDueno);
    noDice('Ya revisé', 'Ya la revisé', T.ninguna, T.nuevas);
    expect(tarjetas()).toEqual([]);
    await boton('Volver');
  });
});

describe('CA-22 · la pantalla', () => {
  it('las nuevas y las revisadas, cada una con su motivo, como en el dibujo', async () => {
    lasDelDibujo(servidor);
    await abrir();
    await seLee(T.titulo, YA_LAS_3);
    diceEnOrden(
      T.titulo,
      T.nuevas,
      'Leche Gloria 400 g y 3 más',
      'ayer, 6:40 p. m. · Yape / Plin',
      'S/ 17.00',
      'Se hizo después de cerrarse la sesión de ese celular, que fue ayer, 6:00 p. m. Si no la conoces, anúlala.',
      'Leche Gloria 400 g',
      'hoy, 9:00 a. m. · Efectivo',
      'S/ 9.00',
      'Se hizo antes de que contaras y llegó después: restó 2 de Leche Gloria 400 g. Si al contar ya no estaban, corrige el stock.',
      'Pan francés',
      'hoy, 10:42 a. m. · Efectivo',
      'S/ 1.50',
      'La hora de ese celular estaba mal: decía 20 de diciembre de 2028, 10:42 a. m. La app puso hoy, 10:42 a. m.',
      T.revisadas,
      'Papa amarilla',
      'ayer, 10:40 a. m. · Efectivo',
      'S/ 2.30',
      'Se cobró Papa amarilla a S/ 3.50 el kilo y en tu lista estaba a S/ 4.00.',
    );
    noDice('y 0 más');
  });

  it('con lector de pantalla se oye cuál es y sus motivos', async () => {
    servidor.marcadas = [
      unaMarcada(1, { lineas: 4, total: 1700 }, [TRAS_UN_CIERRE, LLEGO_TRAS_CONTAR]),
    ];
    await abrir();
    const [suena, ...otras] = tarjetas();
    expect(otras).toEqual([]);
    expect(suena).toMatch(/^Venta por revisar, S\/ 17\.00, hoy, 10:42 a\.\sm\./);
    expect(suena).toContain('Se hizo después de cerrarse la sesión');
    expect(suena).toContain('restó 2 de Leche Gloria 400 g');
  });

  it('solo nuevas, o solo revisadas: la otra parte no sale', async () => {
    servidor.marcadas = [unaMarcada(1)];
    await abrir();
    await seLee(T.nuevas, T.yaLaRevise);
    noDice(T.revisadas);
    await pulsar(T.yaLaRevise);
    await avanzar(500);
    await seLee(T.revisadas);
    expect(screen.queryAllByText(T.nuevas)).toEqual([]);
    expect(botones(/^Ya (la revisé|revisé las)/)).toEqual([]);
  });

  it('una anulada va tachada, lo dice, y no pide anularla', async () => {
    servidor.marcadas = [
      unaMarcada(1, { primero: 'Queso fresco', total: 500, anulada: true }, [TRAS_UN_CIERRE]),
    ];
    await abrir();
    await seLee('Anulada', 'que fue ayer, 6:00 p. m.');
    noDice('Si no la conoces');
    expect(tachados('S/ 5.00')).toEqual([true]);
  });

  it('un motivo que la app no conoce no la deja sin pantalla', async () => {
    servidor.marcadas = [unaMarcada(1, {}, [DESCONOCIDO])];
    await abrir();
    await seLee('Revísala: la app no sabe decir por qué. Actualiza la app.');
  });

  it('ninguna', async () => {
    await abrir();
    await seLee(T.ninguna, T.siLlega);
    expect(botones(/^Ya (la revisé|revisé las)/)).toEqual([]);
    noDice(T.nuevas, T.revisadas);
  });

  it('mientras carga gira, y no dice que no hay', async () => {
    servidor.responder('ver_ventas_marcadas', 'colgado', 'colgado');
    await abrir();
    expect(girando()).toBe(true);
    noDice(T.ninguna);
  });

  it('tocar una abre «Venta»; «Volver» regresa a la lista, y no se revisó nada', async () => {
    lasDelDibujo(servidor);
    yaVendida(servidor, 4, 1700, CO_01_COMPLETO, { hora: enLima('2026-12-22T18:40') });
    const app = await abrir();
    await pulsar(tarjetaDe('17.00'));
    expect(app.getPathname()).toBe(`/ventas/${idDeVenta(4)}`);
    await avanzar(500);
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/marcadas');
    await seLee(YA_LAS_3);
    expect(servidor.revisiones()).toEqual([]);
    expect(servidor.anulaciones()).toEqual([]);
  });

  it('al anularla y volver antes de un minuto, la tarjeta ya dice «Anulada»', async () => {
    servidor.marcadas = [unaMarcada(4, { lineas: 4, total: 1700 }, [TRAS_UN_CIERRE])];
    yaVendida(servidor, 4, 1700, CO_01_COMPLETO, { hora: enLima('2026-12-22T18:40') });
    const app = await abrir();
    await seLee('Si no la conoces, anúlala.');
    await pulsar(tarjetaDe('17.00'));
    const antes = pedidas();
    await pulsar('Anular venta');
    await avanzar(700);
    await pulsar('Sí, anular');
    await avanzar(500);
    expect(servidor.anulaciones()).toHaveLength(1);
    await pulsar('Volver');
    await avanzar(500);
    expect(app.getPathname()).toBe('/marcadas');
    expect(pedidas()).toBeGreaterThan(antes);
    await seLee('Anulada');
    noDice('Si no la conoces');
    expect(tachados('S/ 17.00')).toEqual([true]);
  });

  it('dos toques seguidos en una abren una sola', async () => {
    lasDelDibujo(servidor);
    yaVendida(servidor, 4, 1700, CO_01_COMPLETO, { hora: enLima('2026-12-22T18:40') });
    const app = await abrir();
    const una = await boton(tarjetaDe('17.00'));
    await toqueSeco(una);
    await toqueSeco(una);
    await avanzar(500);
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/marcadas');
  });

  it('con 45 trae más al bajar: 20, 20 y 5', async () => {
    servidor.marcadas = muchasMarcadas(45);
    await abrir();
    await seLee(T.yaRevise(45));
    expect(siguientes()).toEqual([]);
    await alFondo();
    await alFondo();
    await alFondo();
    expect(siguientes()).toEqual([idDeVenta(26), idDeVenta(6)]);
  });

  it('si no se pueden traer más, se toca para probar otra vez', async () => {
    servidor.marcadas = muchasMarcadas(25);
    await abrir();
    servidor.responder('ver_ventas_marcadas', 'sin_conexion');
    await alFondo();
    await pulsar('No se pudieron traer más. Toca para probar otra vez.');
    expect(siguientes()).toEqual([idDeVenta(6), idDeVenta(6)]);
    noDice('No se pudieron traer más');
  });

  it('CA-22 · llegan 25 con la siguiente en camino y falla el nuevo pedido: lo dice, y se toca', async () => {
    servidor.marcadas = muchasMarcadas(45);
    await abrir();
    const soltar = servidor.retener('ver_ventas_marcadas');
    await alFondo();
    servidor.marcadas = muchasMarcadas(70);
    servidor.responder('ver_ventas_marcadas', 'normal', 'sin_conexion');
    await cambiarEstado('background');
    irA(Date.now() + 61_000);
    await cambiarEstado('active');
    await avanzar(500);
    soltar('normal');
    await avanzar(500);
    await seLee(T.yaRevise(70), 'No se pudieron traer más. Toca para probar otra vez.');
    await pulsar('No se pudieron traer más. Toca para probar otra vez.');
    expect(siguientes()).toEqual([idDeVenta(26), idDeVenta(51), idDeVenta(51)]);
    noDice('No se pudieron traer más');
  });

  it('se pide siempre al abrirla, aunque «Inicio» la acabe de pedir', async () => {
    servidor.marcadas = [unaMarcada(1)];
    await abrir('/inicio');
    await seLee(T.unaPorRevisar);
    servidor.marcadas = [unaMarcada(1), unaMarcada(2)];
    await pulsar(/^1 venta por revisar\./);
    await seLee(T.yaRevise(2));
    expect(pedidas()).toBe(2);
  });
});

describe('CA-23 · «Ya revisé las 3»', () => {
  it('las pasa abajo, se va el botón y se quita el aviso de «Inicio»', async () => {
    lasDelDibujo(servidor);
    const app = await abrir('/inicio');
    await pulsar(/^3 ventas por revisar\./);
    await pulsar(YA_LAS_3);
    await avanzar(500);
    expect(servidor.revisiones()).toEqual([4]);
    expect(botones(/^Ya (la revisé|revisé las)/)).toEqual([]);
    expect(screen.queryAllByText(T.nuevas)).toEqual([]);
    await seLee(T.revisadas);
    expect(tarjetas()).toHaveLength(4);
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/inicio');
    noDice('por revisar');
  });

  it('dos toques hacen un pedido, y mientras dice «Guardando…»', async () => {
    lasDelDibujo(servidor);
    await abrir();
    const soltar = servidor.retener('revisar_ventas_marcadas');
    const elBoton = await boton(YA_LAS_3);
    await toqueSeco(elBoton);
    await toqueSeco(elBoton);
    await avanzar(300);
    await seLee(T.guardando);
    noDice(YA_LAS_3);
    expect(servidor.revisiones()).toEqual([4]);
    soltar('normal');
    await avanzar(500);
    noDice(T.guardando, YA_LAS_3);
    expect(servidor.revisiones()).toEqual([4]);
  });

  it.each(['sin_conexion', 'se_pierde'] as const)(
    'sin respuesta (%s) lo dice, y repetir sirve',
    async (como) => {
      lasDelDibujo(servidor);
      await abrir();
      servidor.responder('revisar_ventas_marcadas', como);
      await pulsar(YA_LAS_3);
      await seLee(T.sinRespuesta);
      await pulsar(YA_LAS_3);
      await avanzar(500);
      noDice(T.sinRespuesta);
      expect(botones(YA_LAS_3)).toEqual([]);
      expect(servidor.revisadasHasta).toBe(4);
    },
  );

  it('con 503 dice lo del servidor, y siguen nuevas', async () => {
    lasDelDibujo(servidor);
    await abrir();
    servidor.responder(
      'revisar_ventas_marcadas',
      error(503, 'no_disponible', MENSAJE.noDisponible),
    );
    await pulsar(YA_LAS_3);
    await seLee(MENSAJE.noDisponible, YA_LAS_3, T.nuevas);
  });

  it('CA-11 · si llegó otra antes de tocar, esa queda nueva y a la vista', async () => {
    lasDelDibujo(servidor);
    await abrir();
    servidor.marcadas = [...servidor.marcadas, unaMarcada(9, { total: 990 })];
    await pulsar(YA_LAS_3);
    await avanzar(500);
    await seLee(T.nuevas, 'S/ 9.90', T.yaLaRevise);
    diceEnOrden(T.nuevas, 'S/ 9.90', T.revisadas, 'S/ 17.00');
  });

  it('sin internet, con la lista: el botón está apagado y se dice por qué', async () => {
    lasDelDibujo(servidor);
    await abrir();
    servidor.cortado = true;
    await avanzar(31_000);
    await seLee(T.puedeHaberMas, 'S/ 17.00');
    expect(apagado(YA_LAS_3)).toBe(true);
    await toqueSeco(await boton(YA_LAS_3));
    await avanzar(300);
    expect(servidor.revisiones()).toEqual([]);
    servidor.cortado = false;
    await avanzar(31_000);
    noDice(T.puedeHaberMas);
    expect(apagado(YA_LAS_3)).toBe(false);
  });

  it('sin internet y sin lista: lo dice, y «Probar de nuevo» la trae', async () => {
    lasDelDibujo(servidor);
    servidor.cortado = true;
    await abrir();
    await seLee(T.paraVer);
    noDice(T.ninguna);
    expect(hayBoton(YA_LAS_3)).toBe(false);
    servidor.cortado = false;
    await pulsar(T.probar);
    await avanzar(500);
    await seLee(YA_LAS_3);
    noDice(T.paraVer);
  });
});

describe('CA-25 · por un enlace', () => {
  it('abre la lista y no revisa nada', async () => {
    lasDelDibujo(servidor);
    const ID = idDeVenta(4);
    await abrir(`/marcadas?revisar=si&hasta=9000000000000000000&ya=si&id=${ID}&nuevas=0&token=x`);
    await avanzar(2000);
    await seLee(YA_LAS_3);
    expect(servidor.revisiones()).toEqual([]);
    expect(servidor.revisadasHasta).toBe(1);
    await act(() => router.navigate('/marcadas?revisar=si&confirmar=si'));
    await avanzar(2000);
    expect(servidor.revisiones()).toEqual([]);
  });

  it('sin sesión va a la bienvenida y no pide nada', async () => {
    almacen.delete('sesion');
    const app = await abrir('/marcadas?revisar=si');
    await avanzar(1000);
    expect(app.getPathname()).toBe('/');
    expect(servidor.pedidos).toEqual([]);
  });

  it('si cierran la sesión con ella a la vista, a «Ingreso» con su mensaje', async () => {
    lasDelDibujo(servidor);
    const app = await abrir();
    await seLee(YA_LAS_3);
    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    await avanzar(60_000);
    expect(app.getPathname()).toBe('/ingreso');
    dice(SOLO_DEL_SERVIDOR);
    expect(leido()).not.toContain('S/ 17.00');
  });
});

it('las tarjetas se tocan enteras: el motivo va dentro del botón', async () => {
  servidor.marcadas = [unaMarcada(1)];
  await abrir();
  const una = await boton(tarjetaDe('4.50'));
  expect(nombreLeido(una)).toContain('La hora de ese celular estaba mal');
  expect(una.queryAll((e) => e.type === 'Text').map(nombreLeido).join(' ')).toContain(
    'La hora de ese celular estaba mal',
  );
});
