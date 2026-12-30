// «Gastos y compras» (spec 016: CA-8, CA-9, CA-11 y CA-15 en la app; contrato/valores.md, «Textos»,
// «Ver un mes», «Los gastos de la bodega» y «Las compras de la bodega»).
import {
  aLaVista,
  avanzar,
  escribir,
  escrito,
  prepararCelular,
  uuid,
  volverDelFondo,
} from '../acceso/tests/apoyo';
import { elMartes } from '../acceso/tests/resumen';
import { cerrarApp } from '../productos/tests/catalogo';
import { nombreLeido } from '../productos/tests/stock';
import { alFondo, dice, diceEnOrden, noDice } from '../ventas/tests/anular';
import { boton, botones, HOY, marcada, opcion, opciones, pulsar } from '../ventas/tests/pantallas';
import { irA, TIENDA_POR_KILO } from '../ventas/tests/ventas';
import {
  abrirGastos,
  abrirHoja,
  ANOTAR,
  apagado,
  C,
  filasDeGasto,
  gasto,
  lado,
  lasCompras,
  losGastos,
  paginas,
  preguntar,
  T,
  tocarY,
} from './tests/apoyo';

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
  servidor.productos = TIENDA_POR_KILO;
  servidor.resumen = elMartes();
  servidor.gastos = losGastos();
  servidor.comprasDelDueno = lasCompras();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const flecha = async (cual: 'Mes anterior' | 'Mes siguiente') => apagado(await boton(cual));
/** Las filas que tiene la lista, estén o no dibujadas. */
const enLaLista = () =>
  (aLaVista().find((e) => typeof e.props.onEndReached === 'function')!.props.data as {
    id: string;
  }[]).map((f) => f.id);

it('los gastos de diciembre: la suma, los cuatro de mayor a menor y sin el quitado', async () => {
  await abrirGastos(servidor);
  expect(marcada(await opcion(/^Gastos$/))).toBe(true);
  diceEnOrden(T.titulo, 'Gastos', 'Compras', 'Este mes', 'Gastaste', 'S/ 462.90', '4 gastos');
  diceEnOrden(
    'Bolsas', 'Hoy', 'S/ 12.00',
    'Pasajes al mercado', '20 de diciembre', 'S/ 14.50',
    'Luz', '15 de diciembre', 'S/ 86.40',
    'Alquiler', '1 de diciembre', 'S/ 350.00',
  );
  expect(filasDeGasto()).toEqual([
    'Quitar Bolsas, S/ 12.00, Hoy',
    'Quitar Pasajes al mercado, S/ 14.50, 20 de diciembre',
    'Quitar Luz, S/ 86.40, 15 de diciembre',
    'Quitar Alquiler, S/ 350.00, 1 de diciembre',
  ]);
  noDice('mal escrito', 'S/ 8.64', 'S/ 41.30', T.llegoMas);
});

it('«Mes anterior» y «Mes siguiente»: noviembre y de vuelta, sin salirse de lo que hay', async () => {
  await abrirGastos(servidor);
  expect([await flecha('Mes anterior'), await flecha('Mes siguiente')]).toEqual([false, true]);
  await tocarY('Mes anterior');
  diceEnOrden('Noviembre', 'Gastaste', 'S/ 41.30', '1 gasto', 'Agua', '30 de noviembre');
  noDice('1 gastos', 'Alquiler', 'S/ 462.90');
  expect([await flecha('Mes anterior'), await flecha('Mes siguiente')]).toEqual([true, false]);
  await tocarY('Mes siguiente');
  dice('Este mes', 'S/ 462.90', '4 gastos');
  expect(paginas(servidor, 'ver_gastos').map(([mes]) => mes)).toEqual([null, '2026-11', null]);
});

it('mientras llega el otro mes, las flechas no responden', async () => {
  await abrirGastos(servidor);
  const soltar = servidor.retener('ver_gastos');
  await tocarY('Mes anterior');
  expect([await flecha('Mes anterior'), await flecha('Mes siguiente')]).toEqual([true, true]);
  noDice('Alquiler');
  soltar('normal');
  await avanzar(300);
  dice('Noviembre', 'Agua');
});

it('un mes de otro año se nombra con su año', async () => {
  servidor.gastos = [gasto(9, '2025-12-10', 'Pintura', 2500), ...losGastos()];
  await abrirGastos(servidor);
  await tocarY('Mes anterior');
  await tocarY('Mes anterior');
  diceEnOrden('Diciembre de 2025', 'S/ 25.00', '1 gasto', 'Pintura');
});

it('sin gastos: «Este mes…» y, en otro mes, «En noviembre…»', async () => {
  servidor.gastos = [gasto(1, '2026-11-30', 'Agua', 4130)];
  await abrirGastos(servidor);
  dice('Este mes no anotaste gastos.');
  noDice('Gastaste');
  await tocarY('Mes anterior');
  await preguntar('Agua');
  await tocarY(T.si);
  dice('En noviembre no anotaste gastos.');
  noDice('Gastaste', 'S/ 41.30');
});

it('las compras de diciembre: la suma, cada una como en la tabla y cómo se anota', async () => {
  await abrirGastos(servidor);
  await lado('Compras');
  expect(marcada(await opcion(/^Compras$/))).toBe(true);
  diceEnOrden('Este mes', 'Compraste', 'S/ 97.00', '4 compras', '1 sin lo que pagaste');
  diceEnOrden(
    'Pan francés', '· 50', 'Hoy · Panadería San Juan', 'S/ 10.00',
    'Leche Gloria 400 g', '· 10', 'Distribuidora de ejemplo', 'S/ 42.00',
    'Papa amarilla', '· 20 kg', '19 de diciembre', 'S/ 45.00',
    'Jabón', '· 12', '18 de diciembre · Distribuidora de ejemplo', '—',
    T.llegoMas,
  );
  expect(botones(ANOTAR)).toEqual([]);
  expect(botones(/^Quitar /)).toEqual([]);
});

it.each([
  ['Pan francés', ['50', 'Hoy', 'S/ 10.00', 'Panadería San Juan']],
  ['Leche Gloria', ['10', 'Hoy', 'S/ 42.00', 'Distribuidora de ejemplo']],
  ['Jabón', ['12', '18 de diciembre', '—', 'Distribuidora de ejemplo']],
])('el lector de «%s» dice cantidad, día, monto y proveedor', async (nombre, partes) => {
  await abrirGastos(servidor);
  await lado('Compras');
  const dicho = nombreLeido(await boton(new RegExp(`^${nombre}`)));
  for (const parte of partes) expect(dicho).toContain(parte);
});

it('sin proveedor, el lector no dice nada de más', async () => {
  await abrirGastos(servidor);
  await lado('Compras');
  expect(nombreLeido(await boton(/^Papa amarilla/))).toBe(
    'Papa amarilla, 20 kg, 19 de diciembre, S/ 45.00',
  );
});

// Hasta la 023 abría su producto. Ahora, la hoja «Compra»: es la única puerta para anular también una que ya
// dice lo que se pagó.
it('al tocar una compra se abre su hoja, y no se va a otra pantalla', async () => {
  const app = await abrirGastos(servidor);
  await lado('Compras');
  await pulsar(/^Pan francés/);
  await boton(C.anular);
  expect(app.getPathname()).toBe('/gastos');
});

it('sin compras, y con las compras todas con monto', async () => {
  servidor.comprasDelDueno = lasCompras().slice(0, 1);
  await abrirGastos(servidor);
  await lado('Compras');
  dice('1 compra', 'S/ 10.00');
  noDice('1 compras', 'sin lo que pagaste');
  servidor.comprasDelDueno = [];
  await volverDelFondo(61);
  dice('Este mes no anotaste compras.', T.llegoMas);
  noDice('Compraste');
});

it.each(['gastos', 'compras'] as const)(
  'CA-9 · 120 %s llegan de 50 en 50, cada uno una vez y con la suma del mes',
  async (cual) => {
    servidor.gastos = Array.from({ length: 120 }, (_, i) => gasto(i, '2026-12-10', `Gasto ${i}`, 100));
    servidor.comprasDelDueno = Array.from({ length: 120 }, (_, i) => ({
      ...lasCompras()[0]!,
      id: uuid(410_000 + i),
    }));
    await abrirGastos(servidor);
    if (cual === 'compras') await lado('Compras');
    const suma = cual === 'gastos' ? ['S/ 120.00', '120 gastos'] : ['S/ 1200.00', '120 compras'];
    dice(...suma);
    expect(enLaLista()).toHaveLength(50);
    await alFondo();
    expect(enLaLista()).toHaveLength(100);
    await alFondo();
    await alFondo();
    expect(enLaLista()).toHaveLength(120);
    expect(new Set(enLaLista()).size).toBe(120);
    dice(...suma);
    const ruta = cual === 'gastos' ? 'ver_gastos' : 'ver_compras';
    expect(paginas(servidor, ruta)).toHaveLength(3);
  },
);

it('si no llegan más, lo dice y al tocarlo prueba otra vez', async () => {
  servidor.gastos = Array.from({ length: 60 }, (_, i) => gasto(i, '2026-12-10', `Gasto ${i}`, 100));
  await abrirGastos(servidor);
  servidor.responder('ver_gastos', 'sin_conexion');
  await alFondo();
  const noMas = 'No se pudieron traer más. Toca para probar otra vez.';
  expect(enLaLista()).toHaveLength(50);
  // Llegar otra vez al final no prueba solo: solo quien lo toca.
  await alFondo();
  expect(paginas(servidor, 'ver_gastos')).toHaveLength(2);
  await tocarY(noMas);
  expect(enLaLista()).toHaveLength(60);
  noDice(noMas);
});

it('con 403 muestra el mensaje del servidor y nada más', async () => {
  servidor.esVendedor = true;
  await abrirGastos(servidor);
  dice(T.titulo, 'dueño');
  noDice('Gastaste', 'Este mes', 'Bolsas', T.necesita);
  expect(botones(ANOTAR)).toEqual([]);
  expect(opciones(/^(Gastos|Compras)$/)).toEqual([]);
});

it.each([
  ['Gastos', T.paraVerGastos],
  ['Compras', T.paraVerCompras],
] as const)('CA-15 · %s sin internet ni lista: lo dice, «Probar de nuevo», y se trae solo', async (cual, texto) => {
  servidor.cortado = true;
  await abrirGastos(servidor);
  await lado(cual);
  dice(texto);
  await boton(T.probar);
  if (cual === 'Gastos') {
    expect(apagado(await boton(ANOTAR))).toBe(true);
    dice(T.necesita);
  }
  noDice('Gastaste', 'Compraste', T.puedeFaltar);
  servidor.cortado = false;
  await avanzar(31_000);
  noDice(texto, T.necesita);
  dice(cual === 'Gastos' ? 'S/ 462.90' : 'S/ 97.00');
});

it('CA-15 · con lista y sin internet: se queda, lo avisa y el botón lo dice', async () => {
  await abrirGastos(servidor);
  servidor.cortado = true;
  await volverDelFondo(61);
  dice(T.puedeFaltar, 'S/ 462.90', 'Bolsas', T.necesita);
  noDice(T.paraVerGastos);
  expect(apagado(await boton(ANOTAR))).toBe(true);
  await tocarY(ANOTAR);
  noDice(T.enQue);
  servidor.cortado = false;
  await avanzar(31_000);
  noDice(T.puedeFaltar, T.necesita);
  expect(apagado(await boton(ANOTAR))).toBe(false);
});

it('CA-15 · en la hoja, lo escrito sigue, el botón se apaga con su aviso y se enciende solo', async () => {
  await abrirGastos(servidor);
  await abrirHoja();
  await escribir(T.enQue, 'Luz');
  await escribir(T.cuanto, '86.40');
  servidor.cortado = true;
  await volverDelFondo(61);
  dice(T.necesita);
  expect(apagado(await boton(ANOTAR))).toBe(true);
  expect([await escrito(T.enQue), await escrito(T.cuanto)]).toEqual(['Luz', '86.40']);
  await tocarY(ANOTAR);
  expect(servidor.de('anotar_gasto')).toEqual([]);
  servidor.cortado = false;
  await avanzar(31_000);
  noDice(T.necesita);
  expect(apagado(await boton(ANOTAR))).toBe(false);
  expect([await escrito(T.enQue), await escrito(T.cuanto)]).toEqual(['Luz', '86.40']);
});
