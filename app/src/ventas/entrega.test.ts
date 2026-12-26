// Lo que entrega un celular al que le cerraron la sesión (spec 014, CA-16 a CA-20 y CA-26;
// contrato/valores.md, «En el celular»). Sin pantallas: en procesos que se pueden cortar de golpe. Lo que
// dice «Ingreso», en `acceso/entrega-ingreso.test.tsx`.
import { CARMEN, CLIENTES, idDeCliente } from '../clientes/tests/clientes';
import {
  almacen,
  avanzar,
  BODEGA,
  error,
  expuestoEnAlgunLado,
  fallas,
  guardarSesion,
  MENSAJE,
  OTRO_TOKEN,
  prepararCelular,
  type Puesta,
  TOKEN,
  token,
} from '../acceso/tests/apoyo';
import { EL_23, SOLO_DEL_SERVIDOR } from '../acceso/tests/celulares';
import { AJENA, SESION } from '../productos/tests/catalogo';
import { falla } from '../tests/expo-sqlite';
import {
  escribirVentasDeLa006,
  filasDeCola,
  idDeVenta,
  textosGuardados,
  ventaGuardada,
} from './tests/archivos';
import { celularCerrado, IDS, NUMERO, PASE, PASE_ANTERIOR, SEIS } from './tests/marcadas';
import {
  correrLaCola,
  encenderCerrada,
  encenderEntera,
  encenderSola,
  entrar,
  type Proceso,
} from './tests/proceso';
import { fiadoA, GASEOSA, irA, LECHE, PAN, rutaDeVentas, TIENDA } from './tests/ventas';
import { writeFileSync } from 'node:fs';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
let app: Proceso | undefined;
beforeEach(() => {
  jest.useFakeTimers();
  irA(EL_23);
  servidor = prepararCelular();
  servidor.clientes = CLIENTES;
  app = undefined;
});
afterEach(async () => {
  falla.tras = null;
  falla.error = null;
  await correrLaCola();
  app?.matar();
  expect(servidor.violaciones).toEqual([]);
  expect(expuestoEnAlgunLado(TOKEN)).toEqual([]);
  // CA-25: ninguna dirección lleva un token.
  expect(servidor.pedidos.filter((p) => /[0-9a-f]{64}/.test(p.url))).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const enLaCola = () => filasDeCola().map((f) => f.id);
const entraron = () => servidor.ventas().map((v) => v.id);
const stock = () => servidor.producto(GASEOSA.id).stock;
const ver = () => app!.ventas.verVentas();
/** Muere y se enciende otra vez, sin sesión, en «Ingreso». */
async function otraVez() {
  await correrLaCola();
  app?.matar();
  app = await encenderCerrada();
}

describe('CA-16 · con la sesión cerrada por el servidor y 6 ventas en cola', () => {
  it('las envía sin escribir el PIN, de la más antigua a la más nueva, con el token cerrado', async () => {
    celularCerrado(servidor);
    app = await encenderCerrada();
    expect(servidor.entregadas()).toEqual(IDS.map((id) => [id, TOKEN]));
    expect(servidor.pedidos.map((p) => p.operacion)).toEqual(Array(6).fill('vender'));
    expect(entraron()).toEqual(IDS);
    expect(stock()).toBe(18);
    expect(enLaCola()).toEqual([]);
    expect(ver()).toMatchObject({ porEnviar: [], noAceptadas: [] });
  });

  it('mientras faltan, `verVentas` las da también sin sesión', async () => {
    celularCerrado(servidor);
    servidor.cortado = true;
    app = await encenderCerrada();
    expect(ver().porEnviar.map((v) => v.id)).toEqual(IDS);
    expect(enLaCola()).toEqual(IDS);
  });

  it('abrirla dos veces a la vez no envía ninguna dos veces', async () => {
    celularCerrado(servidor);
    app = await encenderCerrada();
    void app.entrega.abrirEntrega();
    void app.entrega.abrirEntrega();
    await avanzar(61_000);
    expect(servidor.enviadas()).toEqual(IDS);
  });

  it('un fiado entra sin que vuelva nada de la persona', async () => {
    const fiada = ventaGuardada(1, 900, [[LECHE, 2]], { hora: EL_23 - 60_000, pago: fiadoA(CARMEN) });
    celularCerrado(servidor, [fiada]);
    app = await encenderCerrada();
    expect(entraron()).toEqual([fiada.id]);
    expect(servidor.cliente(CARMEN.id).deuda).toBe(2150);
    expect(enLaCola()).toEqual([]);
    expect(ver()).toMatchObject({ porEnviar: [], noAceptadas: [] });
    expect(app.catalogo.verCatalogo().clientes).toEqual([]);
  });

  it('`cerrarEntrega` deja de enviar, y la que iba en camino no se pierde', async () => {
    celularCerrado(servidor);
    const soltar = servidor.retener('vender');
    app = await encenderCerrada();
    app.entrega.cerrarEntrega();
    soltar('normal');
    await avanzar(61_000);
    expect(servidor.enviadas()).toEqual([IDS[0]]);
    expect(entraron()).toEqual([IDS[0]]);
    expect(enLaCola()).toEqual(expect.arrayContaining(IDS.slice(1)));
    await otraVez();
    expect(entraron()).toEqual(IDS);
    expect(stock()).toBe(18);
  });
});

describe('de qué bodega y con qué token', () => {
  const DE_OTRA = idDeVenta(50);
  const pase = (numero: string, t: string, bodega: string) => [numero, t, bodega];

  /** Una venta de otra bodega que también usó este celular. */
  const conOtraBodega = () =>
    escribirVentasDeLa006(
      { cola: [ventaGuardada(50, 300, [[GASEOSA, 1]], { hora: EL_23 - 90_000_000 })] },
      AJENA.bodega.id,
    );

  it('primero las del pase más nuevo, y cada bodega con el suyo', async () => {
    celularCerrado(servidor, SEIS, [PASE, pase('911222333', AJENA.token, AJENA.bodega.id)]);
    conOtraBodega();
    servidor.cerrarEste(SOLO_DEL_SERVIDOR, AJENA.token);
    app = await encenderCerrada();
    await avanzar(61_000);
    expect(servidor.entregadas()).toEqual([
      ...IDS.map((id) => [id, TOKEN]),
      [DE_OTRA, AJENA.token],
    ]);
    expect(enLaCola()).toEqual([]);
  });

  it('las de una bodega sin pase se quedan: nunca salen con el token de otra', async () => {
    celularCerrado(servidor, SEIS, [PASE]);
    conOtraBodega();
    app = await encenderCerrada();
    await avanzar(61_000);
    expect(servidor.enviadas()).toEqual(IDS);
    expect(enLaCola()).toEqual([DE_OTRA]);
  });

  it('con dos pases de la misma bodega usa el más nuevo', async () => {
    celularCerrado(servidor, SEIS, [pase('911222333', token(3), BODEGA.id), PASE]);
    servidor.cerrarEste(SOLO_DEL_SERVIDOR, token(3));
    app = await encenderCerrada();
    expect(servidor.entregadas()).toEqual(IDS.map((id) => [id, token(3)]));
  });

  it('con una sesión guardada no entrega nada: eso lo hace la sesión', async () => {
    celularCerrado(servidor);
    guardarSesion();
    app = encenderSola();
    void app.entrega.abrirEntrega();
    await avanzar(61_000);
    expect(servidor.pedidos).toEqual([]);
    expect(enLaCola()).toEqual(IDS);
  });
});

describe('la venta a medias y la última no se tocan', () => {
  const ultima = { total: 1700, vuelto: 300, hora: EL_23 - 7_200_000 };
  const actual = (n: number) => ({
    id: idDeVenta(n),
    lineas: [{ producto_id: PAN.id, nombre: PAN.nombre, precio: 30, cantidad: 3 }],
    cambio: EL_23 - 600_000,
  });
  const loGuardado = () => [textosGuardados('actual'), textosGuardados('ultima')];

  it('ni las de esta bodega ni las de otra, y ninguna se enseña', async () => {
    celularCerrado(servidor);
    escribirVentasDeLa006({ actual: actual(900), ultima });
    escribirVentasDeLa006({ actual: actual(901), ultima: { ...ultima, total: 9900 } }, AJENA.bodega.id);
    const antes = loGuardado();
    expect(antes.map((filas) => filas.length)).toEqual([2, 2]);
    servidor.cortado = true;
    app = await encenderCerrada();
    expect(ver()).toMatchObject({ lineas: [], ultima: null, olvidada: null });
    servidor.cortado = false;
    await otraVez();
    expect(ver()).toMatchObject({ lineas: [], ultima: null, olvidada: null });
    expect(entraron()).toEqual(IDS);
    expect(loGuardado()).toEqual(antes);
  });

  it('al volver a entrar, la venta a medias sigue', async () => {
    celularCerrado(servidor);
    escribirVentasDeLa006({ actual: actual(900) });
    app = await encenderCerrada();
    await entrar(app, { ...SESION, token: OTRO_TOKEN });
    await correrLaCola();
    expect(ver().lineas).toMatchObject([{ nombre: 'Pan francés', cantidad: 3 }]);
    expect(entraron()).toEqual(IDS);
  });
});

describe('CA-17 · la app muere en cualquier momento: cada venta entra una vez', () => {
  // Una por unidad, un fiado y una de dos productos: S/ 3.00, S/ 9.00 y S/ 7.50.
  const TRES = [
    ventaGuardada(1, 300, [[GASEOSA, 1]], { hora: EL_23 - 180_000 }),
    ventaGuardada(2, 900, [[LECHE, 2]], { hora: EL_23 - 120_000, pago: fiadoA(CARMEN) }),
    ventaGuardada(3, 750, [[LECHE, 1], [GASEOSA, 1]], { hora: EL_23 - 60_000 }),
  ];
  const A_MEDIAS = {
    id: idDeVenta(900),
    lineas: [{ producto_id: PAN.id, nombre: PAN.nombre, precio: 30, cantidad: 3 }],
    cambio: EL_23 - 600_000,
  };

  function lasTresUnaVez() {
    expect(entraron().sort()).toEqual([1, 2, 3].map(idDeVenta));
    expect(servidor.ventas().map((v) => v.total).sort((a, b) => a - b)).toEqual([300, 750, 900]);
    expect([LECHE, GASEOSA].map(({ id }) => servidor.producto(id).stock)).toEqual([21, 22]);
    expect(servidor.cliente(CARMEN.id).deuda).toBe(2150);
    expect(enLaCola()).toEqual([]);
    expect(textosGuardados('actual')).toHaveLength(1);
    expect(ver()).toMatchObject({ porEnviar: [], noAceptadas: [], ilegible: false });
  }

  it.each<[string, Puesta[]]>([
    ['todo llega', []],
    ['se pierde la respuesta de la primera', ['se_pierde']],
    ['se pierde la de la segunda', ['normal', 'se_pierde']],
    ['se pierden todas', ['se_pierde', 'se_pierde', 'se_pierde']],
    ['la segunda no llega', ['normal', 'sin_conexion']],
  ])(
    'tras cada operación de `ventas.db`, y %s',
    async (_, respuestas) => {
      let corte = 0;
      for (let entera = false; !entera; corte += 1) {
        // Se cortó hasta en la última: sin tope, un envío que no termina colgaría la prueba.
        expect(corte).toBeLessThan(100);
        servidor = prepararCelular();
        servidor.clientes = CLIENTES;
        celularCerrado(servidor, TRES);
        escribirVentasDeLa006({ actual: A_MEDIAS });
        servidor.responder('vender', ...respuestas);
        falla.tras = corte;
        app = await encenderCerrada();
        await correrLaCola();
        // Le sobraron operaciones: hizo todo lo suyo sin que nada la cortara.
        entera = falla.tras > 0;
        app.matar();
        falla.tras = null;
        servidor.sinRespuestasPuestas();
        app = await encenderCerrada();
        await correrLaCola();
        lasTresUnaVez();
        app.matar();
        app = undefined;
        expect(servidor.violaciones).toEqual([]);
      }
      // Abrir, leer y borrar tres: menos que esto es que no se cortó de verdad.
      expect(corte).toBeGreaterThan(6);
    },
    60_000,
  );

  it('con el pedido en camino: el servidor la guardó y la app no llegó a saberlo', async () => {
    celularCerrado(servidor, TRES);
    escribirVentasDeLa006({ actual: A_MEDIAS });
    const soltar = servidor.retener('vender');
    app = await encenderCerrada();
    app.matar();
    soltar('se_pierde');
    await correrLaCola();
    expect(entraron()).toEqual([idDeVenta(1)]);
    app = await encenderCerrada();
    await correrLaCola();
    expect(servidor.enviadas()).toEqual([1, 1, 2, 3].map(idDeVenta));
    lasTresUnaVez();
  });

  it('muere entregando y la persona entra: lo que faltaba sale con la sesión nueva', async () => {
    celularCerrado(servidor, TRES);
    escribirVentasDeLa006({ actual: A_MEDIAS });
    servidor.responder('vender', 'normal', 'se_pierde');
    app = await encenderCerrada();
    app.matar();
    app = await encenderEntera({ ...SESION, token: OTRO_TOKEN });
    await correrLaCola();
    lasTresUnaVez();
    expect(app.catalogo.verCatalogo().clientes.find((c) => c.id === CARMEN.id)?.deuda).toBe(2150);
  });

  it('entra otra persona a esa bodega sin cerrar la app, con una venta en camino', async () => {
    celularCerrado(servidor, TRES);
    escribirVentasDeLa006({ actual: A_MEDIAS });
    const soltar = servidor.retener('vender');
    app = await encenderCerrada();
    await entrar(app, { ...SESION, token: OTRO_TOKEN });
    await correrLaCola();
    soltar('normal');
    await avanzar(61_000);
    lasTresUnaVez();
    // La que iba en camino se envió otra vez, y las demás salieron con la sesión nueva.
    expect(servidor.entregadas()).toEqual([
      [idDeVenta(1), TOKEN],
      ...[1, 2, 3].map((n) => [idDeVenta(n), OTRO_TOKEN]),
    ]);
  });
});

describe('CA-18 · con 401 no se pierde ninguna', () => {
  beforeEach(() => {
    celularCerrado(servidor);
    servidor.olvidarToken(TOKEN);
  });

  it('siguen todas en el celular, y no insiste', async () => {
    app = await encenderCerrada();
    await avanzar(5 * 60_000);
    expect(servidor.enviadas()).toEqual([IDS[0]]);
    expect(enLaCola()).toEqual(IDS);
    expect(ver().porEnviar.map((v) => v.id)).toEqual(IDS);
    expect(entraron()).toEqual([]);
  });

  it('al abrir la app otra vez prueba de nuevo', async () => {
    app = await encenderCerrada();
    await otraVez();
    expect(servidor.enviadas()).toEqual([IDS[0], IDS[0]]);
    expect(enLaCola()).toEqual(IDS);
  });

  it('al volver a entrar salen, con la sesión nueva y una vez cada una', async () => {
    app = await encenderCerrada();
    await entrar(app, { ...SESION, token: OTRO_TOKEN });
    await correrLaCola();
    expect(servidor.entregadas().slice(1)).toEqual(IDS.map((id) => [id, OTRO_TOKEN]));
    expect(entraron()).toEqual(IDS);
    expect(stock()).toBe(18);
    expect(enLaCola()).toEqual([]);
  });
});

describe('CA-19 y CA-20 · lo que el servidor no acepta', () => {
  const rechazos = () => filasDeCola().map(({ id, rechazo }) => [id, rechazo]);

  it('fuera de plazo queda en «no aceptadas» con el mensaje, y las demás entran', async () => {
    celularCerrado(servidor);
    servidor.fueraDePlazo.add(IDS[2]!);
    app = await encenderCerrada();
    expect(entraron()).toEqual(IDS.filter((id) => id !== IDS[2]));
    expect(rechazos()).toEqual([[IDS[2], MENSAJE.fueraDePlazo]]);
    expect(ver()).toMatchObject({
      porEnviar: [],
      noAceptadas: [{ id: IDS[2], mensaje: MENSAJE.fueraDePlazo, total: 300, anotada: false }],
    });
    // Ya se sabe: no se envía más.
    await otraVez();
    expect(servidor.enviadas()).toHaveLength(6);
    expect(ver().noAceptadas).toHaveLength(1);
  });

  it('CA-17 · una que ya había entrado no se rechaza aunque el plazo haya pasado', async () => {
    celularCerrado(servidor);
    servidor.responder('vender', 'se_pierde');
    app = await encenderCerrada();
    servidor.fueraDePlazo.add(IDS[0]!);
    await otraVez();
    expect(entraron()).toEqual(IDS);
    expect(ver()).toMatchObject({ porEnviar: [], noAceptadas: [] });
  });

  it('CA-20 · un código que la app no conoce: «no aceptada» con su mensaje, y sigue con las demás', async () => {
    celularCerrado(servidor);
    const FRASE = 'Actualiza la app: esta venta ya no se puede recibir así.';
    servidor.responder('vender', 'normal', error(410, 'motivo_del_futuro', FRASE));
    app = await encenderCerrada();
    expect(rechazos()).toEqual([[IDS[1], FRASE]]);
    expect(entraron()).toEqual(IDS.filter((id) => id !== IDS[1]));
    await otraVez();
    expect(servidor.enviadas()).toHaveLength(6);
  });

  it.each<[string, Puesta]>([
    ['un 503', error(503, 'no_disponible', MENSAJE.noDisponible)],
    ['una página web', { status: 200, texto: '<html>Paga tu wifi</html>' }],
    ['una página web con 403', { status: 403, texto: '<html>Paga tu wifi</html>' }],
  ])('CA-20 · %s no rechaza ninguna: sigue por enviar y entra después', async (_, respuesta) => {
    celularCerrado(servidor);
    servidor.responder('vender', ...Array<Puesta>(6).fill(respuesta));
    app = await encenderCerrada();
    expect(ver().noAceptadas).toEqual([]);
    expect(filasDeCola().filter((f) => f.rechazo !== null)).toEqual([]);
    expect(ver().porEnviar).toHaveLength(6);
    for (let i = 0; i < 4; i += 1) await otraVez();
    expect(entraron().sort()).toEqual(IDS);
    expect(stock()).toBe(18);
  });

  it('CA-20 · también con la sesión abierta', async () => {
    servidor.productos = TIENDA;
    escribirVentasDeLa006({ cola: SEIS });
    const FRASE = 'Actualiza la app: esta venta ya no se puede recibir así.';
    servidor.responder('vender', error(422, 'motivo_del_futuro', FRASE));
    app = await encenderEntera();
    await correrLaCola();
    expect(ver()).toMatchObject({ porEnviar: [], noAceptadas: [{ id: IDS[0], mensaje: FRASE }] });
    expect(entraron()).toEqual(IDS.slice(1));
  });
});

describe('nunca lanza', () => {
  const abre = async () => {
    app = encenderSola();
    let dio: unknown = 'bien';
    app.entrega.abrirEntrega().catch((fallo: unknown) => {
      dio = fallo;
    });
    await avanzar(1000);
    return dio;
  };

  it('sin nada guardado no pide nada', async () => {
    await expect(abre()).resolves.toBe('bien');
    expect(servidor.pedidos).toEqual([]);
    expect(ver()).toMatchObject({ porEnviar: [], noAceptadas: [] });
  });

  it('si el celular no puede leer sus pases, y al abrirla otra vez sí', async () => {
    celularCerrado(servidor);
    fallas.leer.add('pases');
    await expect(abre()).resolves.toBe('bien');
    expect(servidor.pedidos).toEqual([]);
    expect(enLaCola()).toEqual(IDS);
    fallas.leer.clear();
    await otraVez();
    expect(entraron()).toEqual(IDS);
  });

  it('si el disco falla, y al volver entrega', async () => {
    celularCerrado(servidor);
    falla.error = new Error('disco');
    await expect(abre()).resolves.toBe('bien');
    falla.error = null;
    await otraVez();
    expect(entraron()).toEqual(IDS);
    expect(stock()).toBe(18);
  });

  it('con `ventas.db` dañado', async () => {
    celularCerrado(servidor, []);
    writeFileSync(rutaDeVentas(), 'esto no es una base de datos '.repeat(200));
    await expect(abre()).resolves.toBe('bien');
    expect(ver().ilegible).toBe(true);
  });

  it('una venta que no se entiende no deja sin salir a las demás', async () => {
    const rota = { ...SEIS[0]!, id: idDeVenta(70), lineas: [{ raro: true }] };
    celularCerrado(servidor, [rota, ...SEIS]);
    app = await encenderCerrada();
    expect(entraron()).toEqual(IDS);
    expect(enLaCola()).toEqual([rota.id]);
  });
});

describe('`pasesConBodega`', () => {
  const leer = async (guardado: string | null) => {
    if (guardado !== null) almacen.set('pases', guardado);
    app = encenderSola();
    return app.pases.pasesConBodega();
  };

  it('del más nuevo al más antiguo, y los de la app anterior no cuentan', async () => {
    const pases = [
      ['900111222', token(1), AJENA.bodega.id],
      PASE_ANTERIOR,
      ['900333444', token(3), BODEGA.id],
    ];
    await expect(leer(JSON.stringify(pases))).resolves.toEqual([
      { bodega: AJENA.bodega.id, token: token(1) },
      { bodega: BODEGA.id, token: token(3) },
    ]);
  });

  it.each([
    null,
    'esto no es JSON',
    '{}',
    '[null]',
    JSON.stringify([[NUMERO, 'corto', BODEGA.id]]),
    JSON.stringify([[NUMERO, TOKEN, 7]]),
    JSON.stringify([[NUMERO, TOKEN, null]]),
  ])('con «%s» guardado, ninguno', async (guardado) => {
    await expect(leer(guardado)).resolves.toEqual([]);
  });

  it('si el celular no puede leerlos, ninguno', async () => {
    fallas.leer.add('pases');
    await expect(leer(JSON.stringify([PASE]))).resolves.toEqual([]);
  });
});

it('CA-19 · sin sesión nada enseña a un cliente: la cola guarda solo su identificador', async () => {
  const fiada = ventaGuardada(1, 900, [[LECHE, 2]], {
    hora: EL_23 - 60_000,
    pago: fiadoA({ id: idDeCliente(1) }),
  });
  celularCerrado(servidor, [fiada]);
  servidor.fueraDePlazo.add(fiada.id);
  app = await encenderCerrada();
  expect(ver().noAceptadas).toMatchObject([{ pago: { medio: 'fiado', cliente_id: CARMEN.id } }]);
  expect(JSON.stringify([ver(), filasDeCola()])).not.toContain(CARMEN.nombre);
});
