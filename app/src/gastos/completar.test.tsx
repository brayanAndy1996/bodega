// CA-19 y CA-23 en la app (spec 023): «Compras» con lo que anotó un vendedor y con lo que falta pagar, y la hoja
// «Compra» para escribirlo (contrato/valores.md, «Textos», desde «Compras»; pantallas 35b y 52). Los montos son
// los de «La lista de compras».
import {
  avanzar,
  cambiarEstado,
  escribir,
  escrito,
  prepararCelular,
  uuid,
  volverDelFondo,
} from '../acceso/tests/apoyo';
import { MENSAJE_GASTO } from '../acceso/tests/gastos';
import { elMartes } from '../acceso/tests/resumen';
import { medidasDeSiempre, medirDe } from '../clientes/tests/pantallas';
import { cumpleLosLimites } from '../clientes/tests/pantallas-pagos';
import { cerrarApp } from '../productos/tests/catalogo';
import { nombreLeido, PAN, teclaAtras } from '../productos/tests/stock';
import { abrirCon } from '../resumen/tests/apoyo';
import { dice, diceEnOrden, noDice, toqueSeco } from '../ventas/tests/anular';
import { boton, botones, HOY, pulsar } from '../ventas/tests/pantallas';
import { irA, LECHE, TIENDA_POR_KILO } from '../ventas/tests/ventas';
import {
  abrirCompra,
  abrirGastos,
  apagado,
  C,
  lado,
  lasComprasDe023,
  losGastos,
  paginas,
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
  servidor.comprasDelDueno = lasComprasDe023(LECHE.id);
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

afterEach(medidasDeSiempre);

const GASEOSA_DE_MARIA = uuid(400_005);
const PEDIDO = `PUT /v1/dueno/compras/${GASEOSA_DE_MARIA}/pagado`;
const LISTO = 'Listo. Pagaste S/ 15.00 por 6 de Gaseosa 500 ml.';

/** `[método y ruta, pagado, proveedor]` de cada pedido. Sin proveedor puede ir vacío o no ir. */
const completados = () =>
  servidor.de('completar_compra').map((p) => {
    const { pagado, proveedor, ...sobra } = p.cuerpo as Record<string, unknown>;
    expect(sobra).toEqual({});
    return [`${p.metodo} ${p.ruta}`, pagado, proveedor ?? null];
  });

async function verCompras() {
  await abrirGastos(servidor);
  await lado('Compras');
}

/** La hoja de las gaseosas, con S/ 15.00 escritos. */
async function conQuince() {
  await verCompras();
  await abrirCompra(/^Gaseosa/);
  await escribir(C.cuanto, '15');
}

describe('la lista (35b)', () => {
  it('con lo de María: 5 compras, S/ 97.00 y 2 sin lo que se pagó', async () => {
    await verCompras();
    diceEnOrden('Compraste', 'S/ 97.00', '5 compras', '2 sin lo que pagaste');
    diceEnOrden(
      'Leche Gloria 400 g', 'S/ 42.00',
      'Gaseosa 500 ml', '· 6', `20 de diciembre · ${C.laAnoto}`,
      'Papa amarilla',
    );
    // Falta en dos: la de María y los jabones del dueño, que no dicen que los anotó nadie.
    expect(nombreLeido(await boton(/^Jabón/))).not.toContain('anotó');
    noDice('La anotó null');
  });

  it('dice que falta lo pagado, y solo donde falta', async () => {
    await verCompras();
    dice(C.falta);
    servidor.comprasDelDueno = servidor.comprasDelDueno.filter((c) => c.pagado != null);
    await volverDelFondo(61);
    noDice(C.falta);
  });

  it('el lector dice quién la anotó y que falta lo pagado', async () => {
    await verCompras();
    const dicho = nombreLeido(await boton(/^Gaseosa/));
    for (const parte of ['Gaseosa 500 ml', '6', '20 de diciembre', C.laAnoto, 'Falta lo que pagaste']) {
      expect(dicho).toContain(parte);
    }
  });
});

describe('completar (52)', () => {
  it('la hoja, con sus textos en su orden, y todavía no pide nada', async () => {
    await verCompras();
    await abrirCompra(/^Gaseosa/);
    diceEnOrden(
      C.titulo, 'Gaseosa 500 ml', '· 6', '20 de diciembre', C.laAnoto,
      C.cuanto, C.aQuien, C.vale, C.guardar, C.anular,
    );
    expect(servidor.de('completar_compra')).toEqual([]);
  });

  it('se guarda con el proveedor: lo dice, y la suma y la fila son otras', async () => {
    await conQuince();
    await escribir(C.aQuien, 'Distribuidora de ejemplo');
    await tocarY(C.guardar);
    expect(completados()).toEqual([[PEDIDO, 1500, 'Distribuidora de ejemplo']]);
    dice(LISTO, 'S/ 112.00', '5 compras', '1 sin lo que pagaste');
    noDice(C.cuanto, 'S/ 97.00');
    expect(nombreLeido(await boton(/^Gaseosa/))).toContain('S/ 15.00');
  });

  it('sin decir a quién se compró, no se envía un texto vacío', async () => {
    await conQuince();
    await tocarY(C.guardar);
    expect(completados()).toEqual([[PEDIDO, 1500, null]]);
    dice(LISTO);
  });

  it.each([
    ['como estaba', null, 'Distribuidora de ejemplo'],
    ['cambiado', 'Molino inventado', 'Molino inventado'],
    ['solo espacios', '   ', null],
  ])('la casilla trae a quién se le compró, y se manda lo que dice: %s', async (_, escrita, va) => {
    await verCompras();
    await abrirCompra(/^Jabón/);
    expect(await escrito(C.aQuien)).toBe('Distribuidora de ejemplo');
    if (escrita !== null) await escribir(C.aQuien, escrita);
    await escribir(C.cuanto, '10');
    await tocarY(C.guardar);
    expect(completados()).toEqual([[`PUT /v1/dueno/compras/${uuid(400_004)}/pagado`, 1000, va]]);
    expect(servidor.comprasDelDueno.find((c) => c.nombre === 'Jabón')!.proveedor).toBe(va);
  });

  it('una por kilo dice sus kilos', async () => {
    const papa = servidor.comprasDelDueno[3]!;
    servidor.comprasDelDueno = [{ ...papa, pagado: null }];
    await verCompras();
    await abrirCompra(/^Papa amarilla/);
    await escribir(C.cuanto, '45.00');
    await tocarY(C.guardar);
    dice('Listo. Pagaste S/ 45.00 por 20 kg de Papa amarilla.');
  });

  it.each(['', '0', '0.00', '100000', '1.234'])('con «%s» de monto no sale ningún pedido', async (monto) => {
    await verCompras();
    await abrirCompra(/^Gaseosa/);
    if (monto) await escribir(C.cuanto, monto);
    await tocarY(C.guardar);
    expect(servidor.de('completar_compra')).toEqual([]);
    dice(C.cuanto);
    noDice('Listo.');
  });

  it('una que ya dice cuánto se pagó no lo pide otra vez: solo se anula', async () => {
    await verCompras();
    await abrirCompra(/^Pan francés/);
    diceEnOrden(
      C.titulo, 'Pan francés', '· 50', 'Hoy', 'Panadería San Juan', 'S/ 10.00',
      C.verProducto, C.anular,
    );
    noDice(C.cuanto, C.aQuien, C.vale);
    expect(botones(C.guardar)).toEqual([]);
  });

  it('«Ver el producto» lleva a su producto, sin pedir nada de la compra', async () => {
    const app = await abrirGastos(servidor);
    await lado('Compras');
    await abrirCompra(/^Pan francés/);
    await tocarY(C.verProducto);
    expect(app.getPathname()).toBe(`/producto/${PAN.id}`);
    expect([...servidor.de('completar_compra'), ...servidor.de('anular_compra')]).toEqual([]);
  });

  it('en «Solo ver», una con monto deja ver su producto y no anular', async () => {
    servidor.soloVer = true;
    await verCompras();
    await abrirCompra(/^Pan francés/);
    expect(apagado(await boton(C.verProducto))).toBe(false);
    expect(apagado(await boton(C.anular))).toBe(true);
  });

  it('dos toques seguidos piden una vez, y mientras se guarda no se cierra', async () => {
    const atras = teclaAtras();
    await conQuince();
    const soltar = servidor.retener('completar_compra');
    const guardar = await boton(C.guardar);
    await toqueSeco(guardar);
    await toqueSeco(guardar);
    await avanzar(300);
    await atras();
    dice(C.cuanto);
    expect(servidor.de('completar_compra')).toHaveLength(1);
    soltar('normal');
    await avanzar(300);
    dice(LISTO);
  });

  it.each(['sin_conexion', 'se_pierde'] as const)(
    '%s: lo dice, no borra lo escrito, y repetir lleva lo mismo y se guarda una vez',
    async (falla) => {
      await conQuince();
      servidor.responder('completar_compra', falla);
      await tocarY(C.guardar);
      dice(C.sinRespuestaAlGuardar);
      noDice('Listo.');
      expect(await escrito(C.cuanto)).toBe('15');
      await tocarY(C.guardar);
      expect(completados()).toEqual([[PEDIDO, 1500, null], [PEDIDO, 1500, null]]);
      dice(LISTO, 'S/ 112.00');
    },
  );

  it('la cerró con la duda: la lista se pide otra vez y dice la verdad', async () => {
    await conQuince();
    servidor.responder('completar_compra', 'se_pierde');
    await tocarY(C.guardar);
    const antes = paginas(servidor, 'ver_compras').length;
    await tocarY('Cerrar');
    expect(paginas(servidor, 'ver_compras').length).toBeGreaterThan(antes);
    dice('S/ 112.00');
  });

  it('409, porque la completó desde otro celular: el mensaje del servidor y la lista al día', async () => {
    await conQuince();
    servidor.comprasDelDueno = servidor.comprasDelDueno.map((c) =>
      c.id === GASEOSA_DE_MARIA ? { ...c, pagado: 1600 } : c,
    );
    await tocarY(C.guardar);
    dice(MENSAJE_GASTO.compraYaCompletada);
    noDice('Listo.');
    if (botones('Cerrar').length) await tocarY('Cerrar');
    dice('S/ 113.00');
  });

  it('409, porque la anuló desde otro celular: el mensaje del servidor, y ya no está', async () => {
    await conQuince();
    const compra = servidor.comprasDelDueno.find((c) => c.id === GASEOSA_DE_MARIA)!;
    servidor.comprasAnuladas.set(compra.id, { compra, resto: true });
    servidor.comprasDelDueno = servidor.comprasDelDueno.filter((c) => c !== compra);
    await tocarY(C.guardar);
    dice(MENSAJE_GASTO.compraAnulada);
    if (botones('Cerrar').length) await tocarY('Cerrar');
    expect(botones(/^Gaseosa/)).toEqual([]);
  });

  it('403: queda el mensaje del servidor y ninguna compra a la vista', async () => {
    await conQuince();
    servidor.esVendedor = true;
    await tocarY(C.guardar);
    dice('dueño');
    noDice('Compraste', C.cuanto, 'Pan francés');
  });

  it('«Cerrar» y «atrás» la cierran sin guardar, y lo escrito no queda para otra', async () => {
    const atras = teclaAtras();
    await conQuince();
    await tocarY('Cerrar');
    noDice(C.cuanto);
    await abrirCompra(/^Jabón/);
    expect(await escrito(C.cuanto)).toBe('');
    await atras();
    noDice(C.cuanto);
    dice('Compraste', 'S/ 97.00');
    expect(servidor.de('completar_compra')).toEqual([]);
  });

  it('sin internet lo dice antes de que falle: «Guardar» se apaga, y se enciende al volver', async () => {
    await conQuince();
    servidor.cortado = true;
    await volverDelFondo(61);
    dice(T.necesita);
    expect(apagado(await boton(C.guardar))).toBe(true);
    await tocarY(C.guardar);
    expect(servidor.de('completar_compra')).toEqual([]);
    servidor.cortado = false;
    await avanzar(31_000);
    expect(apagado(await boton(C.guardar))).toBe(false);
    expect(await escrito(C.cuanto)).toBe('15');
  });

  it('en «Solo ver» se lee, y no se guarda ni se anula', async () => {
    servidor.soloVer = true;
    await verCompras();
    await abrirCompra(/^Gaseosa/);
    dice('En «Solo ver» no se puede anotar.');
    expect(apagado(await boton(C.guardar))).toBe(true);
    expect(apagado(await boton(C.anular))).toBe(true);
  });

  it('el «Resumen» que se había visto se pide otra vez, sin esperar', async () => {
    await abrirCon(servidor);
    await pulsar(T.ver);
    await lado('Compras');
    await abrirCompra(/^Gaseosa/);
    await escribir(C.cuanto, '15');
    await tocarY(C.guardar);
    const antes = servidor.de('ver_resumen_dueno').length;
    await pulsar('Volver');
    expect(servidor.de('ver_resumen_dueno').length).toBe(antes + 1);
  });

  it('al fondo y de vuelta, lo escrito sigue', async () => {
    await conQuince();
    await cambiarEstado('background');
    await avanzar(5_000);
    await cambiarEstado('active');
    await avanzar(300);
    expect(await escrito(C.cuanto)).toBe('15');
  });
});

describe.each([
  [360, 640],
  [390, 844],
])('a %i × %i', (ancho, alto) => {
  beforeEach(() => medirDe(ancho, alto));

  it('la lista y la hoja cumplen los límites, también con textos largos', async () => {
    const [pan, , gaseosa] = servidor.comprasDelDueno;
    servidor.comprasDelDueno = [
      {
        ...gaseosa!,
        nombre: 'Aceite vegetal de un litro en botella de plástico',
        cantidad: 99_999,
        anoto: 'María de los Ángeles Inventada Apellidos',
      },
      { ...pan!, pagado: 9_999_999 },
    ];
    await verCompras();
    cumpleLosLimites();
    await abrirCompra(/^Aceite/);
    cumpleLosLimites();
    await escribir(C.cuanto, '99999.99');
    servidor.responder('completar_compra', 'sin_conexion');
    await tocarY(C.guardar);
    cumpleLosLimites();
  });
});
