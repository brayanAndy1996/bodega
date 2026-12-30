// Spec 023, ataque a las compras (A2c), en la app. Las metas: que un vendedor vea o guarde algo del dueño, que un
// monto se lea mal, sumar o restar dos veces, y que el dueño pierda la forma de corregir una compra.
import { router } from 'expo-router';
import { act } from 'expo-router/testing-library';

import {
  aLaVista,
  avanzar,
  escribir,
  escrito,
  expuestoEnAlgunLado,
  llenarIngreso,
  prepararCelular,
  tocar,
  uuid,
} from '../acceso/tests/apoyo';
import { elMartes } from '../acceso/tests/resumen';
import { MARIA } from '../acceso/tests/vendedores';
import { cerrarApp, delDuenoEnElCelular } from '../productos/tests/catalogo';
import { cuerpoDe, idDeRuta, nombreLeido, PAN } from '../productos/tests/stock';
import { abrirCon } from '../resumen/tests/apoyo';
import { alFondo, dice, noDice, toqueSeco } from '../ventas/tests/anular';
import { boton, botones, HOY, pulsar } from '../ventas/tests/pantallas';
import { irA, LECHE, TIENDA_POR_KILO } from '../ventas/tests/ventas';
import {
  abrirCompra,
  C,
  enviados,
  lado,
  lasCompras,
  lasComprasDe023,
  losGastos,
  paginas,
  preguntarSiAnula,
  tocarY,
} from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const GASEOSA_DE_MARIA = uuid(400_005);
const LOS_PANES = uuid(400_001);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(HOY);
  servidor = prepararCelular();
  servidor.resumen = elMartes();
  servidor.gastos = losGastos();
  servidor.comprasDelDueno = lasComprasDe023(LECHE.id);
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const conPanes = (stock: number) =>
  TIENDA_POR_KILO.map((p) => (p.id === PAN.id ? { ...p, stock } : p));

/** El stock que tiene la app, sin pedirle nada al servidor. */
const enElCelular = (id: string) =>
  jest
    .requireActual<typeof import('../productos/catalogo')>('../productos/catalogo')
    .verCatalogo()
    .productos.find((p) => p.id === id)?.stock;

async function verCompras(lista = TIENDA_POR_KILO) {
  const app = await abrirCon(servidor, '/gastos', HOY, lista);
  await lado('Compras');
  return app;
}

const ir = async (ruta: string) => {
  await act(() => router.navigate(ruta));
  await avanzar(500);
};

/** Las filas que tiene la lista, estén o no dibujadas. */
const enLaLista = () =>
  (aLaVista().find((e) => typeof e.props.onEndReached === 'function')!.props.data as {
    id: string;
  }[]).map((f) => f.id);

describe('la respuesta al dueño llega con María ya adentro del mismo celular', () => {
  it.each(['anular_compra', 'completar_compra'] as const)(
    '%s: no la ve, no queda guardada y no le cambia el stock',
    async (operacion) => {
      servidor.vendedores = [MARIA];
      const app = await verCompras(conPanes(96));
      const soltar = servidor.retener(operacion);
      if (operacion === 'anular_compra') {
        await abrirCompra(/^Pan francés/);
        await preguntarSiAnula();
        await tocarY(C.si);
      } else {
        await abrirCompra(/^Gaseosa/);
        await escribir(C.cuanto, '9876.54');
        await escribir(C.aQuien, 'Distribuidora Topacio');
        await tocarY(C.guardar);
      }
      expect(servidor.de(operacion)).toHaveLength(1);
      await ir('/ingreso');
      await llenarIngreso(MARIA.celular, '135790');
      await tocar('Ingresar');
      await avanzar(1000);
      expect(app.getPathname()).toBe('/inicio');
      servidor.pedidos.splice(0);
      const compra = servidor.comprasDelDueno.find((c) => c.id === GASEOSA_DE_MARIA)!;
      soltar({
        status: 201,
        cuerpo:
          operacion === 'anular_compra'
            ? { producto: { ...PAN, stock: 7, version: 9_999_999 }, resto: true }
            : { ...compra, pagado: 987_654, proveedor: 'Distribuidora Topacio' },
      });
      await avanzar(1000);
      expect(enElCelular(PAN.id)).toBe(96);
      const secretos = ['9876.54', '987654', 'Topacio', '10.00 por', C.pregunta, 'Listo. '];
      for (const ruta of ['/inicio', '/productos', `/producto/${PAN.id}`, '/gastos', '/resumen']) {
        await ir(ruta);
        noDice(...secretos, 'Anular', 'Compraste', 'te cuesta');
      }
      for (const s of secretos.slice(0, 3)) expect(expuestoEnAlgunLado(s)).toEqual([]);
      expect(delDuenoEnElCelular(secretos.slice(0, 3))).toEqual([]);
      expect(servidor.delDueno()).toEqual([]);
    },
    60_000,
  );
});

it.each([
  ['0,01', 1],
  ['  42  ', 4200],
  ['42.', 4200],
  ['0042.5', 4250],
  ['S/ 42.50', 4250],
  ['99999.99', 9_999_999],
  ['1,000', null],
  ['1,000.50', null],
  ['.50', null],
  ['-42', null],
  ['4 2', null],
  ['1e3', null],
  ['42.555', null],
  ['٤٢', null],
  ['100000.00', null],
])('«%s» de monto se guarda exacto o no se envía', async (monto, centimos) => {
  await verCompras();
  await abrirCompra(/^Gaseosa/);
  await escribir(C.cuanto, monto);
  await tocarY(C.guardar);
  const pagados = servidor.de('completar_compra').map((p) => cuerpoDe(p));
  expect(pagados).toEqual(centimos === null ? [] : [{ pagado: centimos }]);
  if (centimos === null) {
    noDice('Listo.');
    expect(await escrito(C.cuanto)).toBe(monto);
  }
});

it('sin señal al guardar, y desde ahí la anula: nada queda dos veces, y la lista dice la verdad', async () => {
  await verCompras();
  await abrirCompra(/^Gaseosa/);
  await escribir(C.cuanto, '15');
  servidor.responder('completar_compra', 'se_pierde');
  await tocarY(C.guardar);
  dice(C.sinRespuestaAlGuardar);
  // Se arrepiente de anular: vuelve a la hoja con lo escrito, y al cerrarla la lista se pide otra vez.
  await preguntarSiAnula();
  await tocarY(C.no);
  expect(await escrito(C.cuanto)).toBe('15');
  const antes = paginas(servidor, 'ver_compras').length;
  await tocarY('Cerrar');
  expect(paginas(servidor, 'ver_compras').length).toBe(antes + 1);
  dice('S/ 112.00', '5 compras');
  expect(nombreLeido(await boton(/^Gaseosa/))).toContain('S/ 15.00');
  // Ahora sí, con la respuesta perdida y dos toques seguidos al repetir.
  await abrirCompra(/^Gaseosa/);
  await preguntarSiAnula();
  servidor.responder('anular_compra', 'se_pierde');
  await tocarY(C.si);
  const si = await boton(C.si);
  await toqueSeco(si);
  await toqueSeco(si);
  await avanzar(300);
  expect(enviados(servidor, 'anular_compra')).toHaveLength(2);
  dice(C.hay('18'), 'S/ 97.00', '4 compras');
});

it('se anula mientras baja la segunda página: ninguna sale dos veces, ni vuelve la anulada', async () => {
  servidor.comprasDelDueno = Array.from({ length: 120 }, (_, i) => ({
    ...lasCompras()[0]!,
    producto_id: PAN.id,
    id: uuid(410_000 + i),
    nombre: i === 0 ? 'Leche repetida' : 'Pan francés',
    cantidad: 1,
    pagado: 100,
  }));
  await verCompras(conPanes(120));
  const [laPrimera] = enLaLista();
  const segunda = {
    status: 200,
    cuerpo: {
      mes: '2026-12', hoy: '2026-12-22', anterior: null, siguiente: null,
      suma: { compras: 120, pagado: 12_000, sin_monto: 0 },
      compras: servidor.comprasDelDueno.slice(50, 100),
      hay_mas: true,
    },
  };
  const soltar = servidor.retener('ver_compras');
  await alFondo();
  // La que se va a anular está arriba, y la última recibida se anula desde otro celular.
  await abrirCompra(/^Leche repetida/);
  await preguntarSiAnula();
  servidor.comprasDelDueno = servidor.comprasDelDueno.filter((c) => c.id !== uuid(410_049));
  await tocarY(C.si);
  soltar(segunda);
  await avanzar(500);
  dice('S/ 118.00', '118 compras');
  for (let vez = 0; vez < 4; vez += 1) await alFondo();
  const filas = enLaLista();
  expect([filas.length, new Set(filas).size]).toEqual([118, 118]);
  expect(filas).not.toContain(laPrimera);
  dice('S/ 118.00', '118 compras');
});

// «Está mal: anúlala y anótala otra vez.» La llegada quedó sin respuesta y sí había entrado; el dueño la ve en
// «Compras», la anula y la anota de nuevo con «Llegó más». Antes, la hoja la enviaba con el mismo identificador: el
// servidor contestaba 200 sin sumar, y la app decía que «ya estaba guardado».
it('después de anular una llegada que quedó en duda, anotarla otra vez es otra llegada', async () => {
  servidor.comprasDelDueno = [];
  await abrirCon(servidor, `/producto/${PAN.id}`, HOY, conPanes(46));
  const llego = async (perdida: boolean) => {
    await ir(`/llegada/${PAN.id}`);
    await escribir('¿Cuánto llegó?', '50');
    await escribir('¿Cuánto pagaste por todo? (opcional)', '10');
    if (perdida) servidor.responder('recibir_mercaderia_dueno', 'se_pierde');
    await tocarY('Sumar 50 al stock');
  };
  await llego(true);
  const primera = idDeRuta(servidor.de('recibir_mercaderia_dueno')[0]!);
  // Entró: sale en «Compras».
  servidor.comprasDelDueno = [
    { ...lasCompras()[0]!, id: primera, producto_id: PAN.id, cantidad: 50, pagado: 1000 },
  ];
  await tocarY('Cerrar');
  await ir('/gastos');
  await lado('Compras');
  await abrirCompra(/^Pan francés/);
  await preguntarSiAnula();
  await tocarY(C.si);
  dice(C.hay('46'));
  await ir(`/producto/${PAN.id}`);
  await llego(false);
  await avanzar(500);
  const ids = servidor.de('recibir_mercaderia_dueno').map(idDeRuta);
  expect(ids).toHaveLength(2);
  expect(ids[1]).not.toBe(primera);
  noDice('Ya estaba guardado de antes');
  expect(enElCelular(PAN.id)).toBe(96);
});

// La casilla deja borrar a quién se le compró. Antes, al guardar volvía sin decirlo, y ya no se podía corregir.
it('si borra a quién le compró, no se guarda ese nombre a sus espaldas', async () => {
  await verCompras();
  await abrirCompra(/^Jabón/);
  expect(await escrito(C.aQuien)).toBe('Distribuidora de ejemplo');
  await escribir(C.aQuien, '');
  await escribir(C.cuanto, '10');
  await tocarY(C.guardar);
  const jabon = servidor.comprasDelDueno.find((c) => c.nombre === 'Jabón')!;
  expect(nombreLeido(await boton(/^Jabón/))).not.toContain('Distribuidora de ejemplo');
  expect(jabon.proveedor).toBeNull();
});

it('la hoja abierta sin monto, completada en otro celular: anular dice lo que pasó y resta una vez', async () => {
  await verCompras(conPanes(96));
  servidor.comprasDelDueno = servidor.comprasDelDueno.map((c) =>
    c.id === LOS_PANES ? { ...c, pagado: null } : c,
  );
  await lado('Gastos');
  await lado('Compras');
  await abrirCompra(/^Pan francés/);
  servidor.comprasDelDueno = servidor.comprasDelDueno.map((c) =>
    c.id === LOS_PANES ? { ...c, pagado: 1200 } : c,
  );
  await escribir(C.cuanto, '10');
  await preguntarSiAnula();
  await tocarY(C.si);
  expect(servidor.de('completar_compra')).toEqual([]);
  dice(C.hay('46'), 'S/ 87.00', '4 compras');
  expect(enElCelular(PAN.id)).toBe(46);
  await pulsar('Volver');
  expect(botones(C.si)).toEqual([]);
});

/** Llegan 50 panes por la hoja, y la respuesta se pierde o no. Da el identificador que salió. */
async function llegan50(operacion: 'recibir_mercaderia' | 'recibir_mercaderia_dueno', perdida: boolean) {
  await ir(`/producto/${PAN.id}`);
  await ir(`/llegada/${PAN.id}`);
  await escribir('¿Cuánto llegó?', '50');
  if (perdida) servidor.responder(operacion, 'se_pierde');
  await tocarY('Sumar 50 al stock');
  await avanzar(500);
  if (perdida) await tocarY('Cerrar');
  return idDeRuta(servidor.de(operacion).at(-1)!);
}

const losPanes = (id: string) => [
  { ...lasCompras()[0]!, id, producto_id: PAN.id, cantidad: 50, pagado: 1000 },
];

it('la anulación del dueño llega con María adentro: no olvida la llegada que ella tiene pendiente', async () => {
  servidor.vendedores = [MARIA];
  servidor.comprasDelDueno = losPanes(LOS_PANES);
  await verCompras(conPanes(96));
  const soltar = servidor.retener('anular_compra');
  await abrirCompra(/^Pan francés/);
  await preguntarSiAnula();
  await tocarY(C.si);
  await ir('/ingreso');
  await llenarIngreso(MARIA.celular, '135790');
  await tocar('Ingresar');
  await avanzar(1000);
  const suya = await llegan50('recibir_mercaderia', true);
  soltar({ status: 201, cuerpo: { producto: { ...PAN, stock: 46, version: 2 }, resto: true } });
  await avanzar(1000);
  expect(await llegan50('recibir_mercaderia', false)).toBe(suya);
  dice('Ya estaba guardado de antes');
  // Sumó una sola vez.
  expect(enElCelular(PAN.id)).toBe(146);
});

it('se perdieron la respuesta de la llegada y la de anularla: el segundo intento ya la suma', async () => {
  servidor.comprasDelDueno = [];
  await abrirCon(servidor, `/producto/${PAN.id}`, HOY, conPanes(46));
  const primera = await llegan50('recibir_mercaderia_dueno', true);
  servidor.comprasDelDueno = losPanes(primera);
  await ir('/gastos');
  await lado('Compras');
  await abrirCompra(/^Pan francés/);
  await preguntarSiAnula();
  servidor.responder('anular_compra', 'se_pierde');
  await tocarY(C.si);
  await tocarY(C.no);
  // Aceptado: este celular no sabe que se anuló. Lo dice y ofrece anotarla otra vez.
  expect(await llegan50('recibir_mercaderia_dueno', false)).toBe(primera);
  dice('Ya estaba guardado de antes', 'toca «Llegó más» otra vez');
  expect(enElCelular(PAN.id)).toBe(46);
  expect(await llegan50('recibir_mercaderia_dueno', false)).not.toBe(primera);
  dice('Listo. Ahora hay 96.');
});

// HALLAZGO (A2c, segunda ronda). Sin el nombre quiere decir «sin él» la primera vez, y «el que haya» al repetir.
it('se guardó sin respuesta, borra a quién le compró y repite: no dice «Listo.» si el nombre quedó', async () => {
  await verCompras();
  await abrirCompra(/^Jabón/);
  await escribir(C.cuanto, '10');
  servidor.responder('completar_compra', 'se_pierde');
  await tocarY(C.guardar);
  dice(C.sinRespuestaAlGuardar);
  await escribir(C.aQuien, '');
  await tocarY(C.guardar);
  const quedo = servidor.comprasDelDueno.find((c) => c.nombre === 'Jabón')!.proveedor;
  if (quedo !== null) noDice('Listo.');
});
