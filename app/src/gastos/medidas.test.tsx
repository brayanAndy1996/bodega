// Los límites de siempre (spec 016; CA-12; contrato/valores.md, «En el celular»): a 360 × 640 y 390 × 844,
// lo que se toca mide 48, la letra 14 o más, y nada queda cortado ni tapado.
import { prepararCelular, volverDelFondo } from '../acceso/tests/apoyo';
import { elMartes } from '../acceso/tests/resumen';
import { medidasDeSiempre, medirDe } from '../clientes/tests/pantallas';
import { cumpleLosLimites } from '../clientes/tests/pantallas-pagos';
import { cerrarApp } from '../productos/tests/catalogo';
import { abrirCon } from '../resumen/tests/apoyo';
import { dice } from '../ventas/tests/anular';
import { HOY } from '../ventas/tests/pantallas';
import { irA, TIENDA_POR_KILO } from '../ventas/tests/ventas';
import {
  abrirGastos,
  abrirHoja,
  enviar,
  gasto,
  lado,
  lasCompras,
  llenar,
  losGastos,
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

afterEach(medidasDeSiempre);

/** 40 letras y el monto más alto. */
const LARGO = 'Arreglo del techo y pintura de la puerta';
const grandes = () => {
  servidor.gastos = [gasto(1, '2026-12-15', LARGO, 9999999), gasto(2, '2025-09-10', 'Luz', 100)];
  servidor.comprasDelDueno = [
    {
      ...lasCompras()[0]!,
      nombre: 'Aceite vegetal de un litro en botella de plástico',
      cantidad: 99999,
      pagado: 9999999,
      proveedor: 'Distribuidora mayorista de ejemplo del mercado central',
    },
  ];
};

describe.each([
  [360, 640],
  [390, 844],
])('a %i × %i', (ancho, alto) => {
  beforeEach(() => medirDe(ancho, alto));

  it.each([
    ['con gastos', 46290],
    ['sin gastos', 0],
    ['con un monto grande', 999999999],
  ])('la tarjeta de «Resumen», %s', async (_, gastos) => {
    const r = elMartes();
    r.de_hoy.gastos = gastos;
    servidor.resumen = r;
    await abrirCon(servidor);
    cumpleLosLimites();
  });

  it('«Gastos», con los de la tabla', async () => {
    await abrirGastos(servidor);
    cumpleLosLimites();
  });

  it('«Compras», con las de la tabla', async () => {
    await abrirGastos(servidor);
    await lado('Compras');
    cumpleLosLimites();
  });

  it('«Gastos» y «Compras» con textos largos y montos grandes', async () => {
    grandes();
    await abrirGastos(servidor);
    dice(LARGO, 'S/ 99999.99');
    cumpleLosLimites();
    await lado('Compras');
    cumpleLosLimites();
  });

  it('sin nada anotado', async () => {
    servidor.gastos = [];
    await abrirGastos(servidor);
    cumpleLosLimites();
  });

  it('sin internet ni lista, y con lista', async () => {
    servidor.cortado = true;
    await abrirGastos(servidor);
    dice(T.paraVerGastos);
    cumpleLosLimites();
    servidor.cortado = false;
    await volverDelFondo(61);
    servidor.cortado = true;
    await volverDelFondo(61);
    dice(T.puedeFaltar);
    cumpleLosLimites();
  });

  it('«Anotar gasto», con monto y con un aviso', async () => {
    await abrirGastos(servidor);
    await abrirHoja();
    cumpleLosLimites();
    await llenar('', '99999.99');
    await enviar();
    dice(T.sinConcepto);
    cumpleLosLimites();
  });

  it('la pregunta, con un concepto largo y sin respuesta', async () => {
    grandes();
    await abrirGastos(servidor);
    await preguntar('Arreglo del techo y pintura de la puerta');
    cumpleLosLimites();
    servidor.responder('quitar_gasto', 'sin_conexion');
    await tocarY(T.si);
    dice(T.sinRespuestaAlQuitar);
    cumpleLosLimites();
  });
});
