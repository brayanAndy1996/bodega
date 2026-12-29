// «Quién decide» (spec 022, CA-14 a CA-17; contrato/valores.md, «La app en «Solo ver»» y «En el celular»).
// La app entera menos las pantallas: el catálogo y las ventas en un proceso que puede morir.
import { DatabaseSync } from 'node:sqlite';

import { avanzar, error, MENSAJE, prepararCelular } from '../acceso/tests/apoyo';
import { AL_DIA, VENCIDA } from '../acceso/tests/plan';
import { centimos } from '../calculo';
import {
  AJENA,
  correr,
  enElArchivo,
  escribirCatalogoAnterior,
  rutaDelArchivo,
} from '../productos/tests/catalogo';
import { DIA, HORA, LUNES } from '../productos/tests/conexion';
import { falla } from '../tests/expo-sqlite';
import { permisoDe } from '../ventas/permiso';
import {
  encenderEntera,
  entrar,
  type Proceso,
  reencenderEntera,
  salirEntera,
} from '../ventas/tests/proceso';
import {
  confirmada,
  GASEOSA,
  irA,
  LECHE,
  llenar,
  PAPA,
  por,
  terminar,
  TIENDA,
  YAPE,
} from '../ventas/tests/ventas';
import { estaEnSoloVer } from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const PUEDE = { estado: 'puede', hasta: null };
const SOLO_VER = { estado: 'solo_ver' };
const DOS_ANIOS = 730 * DIA;

let servidor: ReturnType<typeof prepararCelular>;
let app: Proceso;
beforeEach(() => {
  jest.useFakeTimers();
  irA(LUNES);
  servidor = prepararCelular();
  servidor.productos = TIENDA;
});
afterEach(async () => {
  falla.sinEspacio = false;
  await correr();
  app?.matar();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const soloVer = () => estaEnSoloVer(app.catalogo.verCatalogo());
const permiso = () => app.ventas.verVentas().permiso;
const bajar = () => terminar(app.catalogo.actualizarCatalogo());
const guardadas = () => servidor.ventas().map((v) => v.id);

/** No se empieza ninguna venta, de ningún modo. */
function bloqueada() {
  expect(soloVer()).toBe(true);
  expect(permiso()).toEqual(SOLO_VER);
  expect(app.ventas.agregar(LECHE)).toBe('sin_permiso');
  expect(app.ventas.guardarPesada('a', PAPA, por(200))).toBe('sin_permiso');
  expect(app.ventas.guardarOtroMonto('b', centimos(200))).toBe('sin_permiso');
  expect(app.ventas.verVentas().lineas).toEqual([]);
}
/** Se empieza una, y se deja otra vez vacía. */
async function vende() {
  expect(soloVer()).toBe(false);
  expect(permiso()).toEqual(PUEDE);
  expect(app.ventas.agregar(LECHE)).toBe('listo');
  app.ventas.vaciar();
  await correr();
}

describe('CA-14 · el permiso', () => {
  const ahora = LUNES + 80 * HORA;
  const conSoloVer = permisoDe as (
    ...datos: [...Parameters<typeof permisoDe>, soloVer?: boolean]
  ) => object;
  it.each<[string, Parameters<typeof permisoDe>]>([
    ['con internet', [{ lista: LUNES, contacto: LUNES, visto: LUNES }, false, LUNES]],
    ['sin saber del último contacto', [null, true, LUNES]],
    ['sobre los 3 días sin internet', [{ lista: LUNES, contacto: LUNES, visto: LUNES }, true, ahora]],
    ['sobre el reloj', [{ lista: LUNES, contacto: LUNES, visto: LUNES + HORA }, true, LUNES]],
  ])('«Solo ver» manda %s', (_, datos) => {
    expect(conSoloVer(...datos, true)).toEqual(SOLO_VER);
    expect(conSoloVer(...datos, false)).toEqual(permisoDe(...datos));
    expect(permisoDe(...datos)).not.toEqual(SOLO_VER);
  });
});

describe('CA-14 · quién decide', () => {
  it('`solo_ver: true`: no deja empezar otra venta, y nada más cambia en la lista', async () => {
    app = await encenderEntera();
    await vende();
    servidor.vence(VENCIDA);
    await bajar();
    bloqueada();
    expect(app.catalogo.verCatalogo().productos).toHaveLength(TIENDA.length);
    expect(app.catalogo.verCatalogo().fallo).toBeNull();
  });

  it('`solo_ver: false`: vuelve solo, en 30 segundos o menos con la app a la vista', async () => {
    servidor.vence(VENCIDA);
    app = await encenderEntera();
    bloqueada();
    servidor.activan(AL_DIA);
    await avanzar(30_000);
    await correr();
    await vende();
  });

  it('la que está a medias se termina: se le agrega, se cobra, entra una vez, y la siguiente no empieza', async () => {
    app = await encenderEntera();
    await llenar(app.ventas, [LECHE, 1]);
    servidor.vence(VENCIDA);
    await bajar();
    expect(permiso()).toEqual(SOLO_VER);
    expect(app.ventas.agregar(GASEOSA)).toBe('listo');
    expect(app.ventas.cambiarCantidad(LECHE.id, 2)).toBe('listo');
    const id = await confirmada(app.ventas, YAPE);
    await correr();
    expect(guardadas()).toEqual([id]);
    expect(servidor.enviadas()).toEqual([id]);
    expect(app.ventas.verVentas().porEnviar).toEqual([]);
    bloqueada();
  });

  it('la que está a medias sigue ahí al cerrar la app y abrirla, y se cobra', async () => {
    app = await encenderEntera();
    await llenar(app.ventas, [LECHE, 1]);
    servidor.vence(VENCIDA);
    await bajar();
    app = await reencenderEntera(app);
    expect(soloVer()).toBe(true);
    expect(app.ventas.verVentas().lineas).toHaveLength(1);
    const id = await confirmada(app.ventas, YAPE);
    await correr();
    expect(guardadas()).toEqual([id]);
  });

  it('sin internet cuando vence: sigue vendiendo; al volver, entra todo una vez y se entera', async () => {
    app = await encenderEntera();
    servidor.cortado = true;
    servidor.vence(VENCIDA);
    await bajar();
    const ids: string[] = [];
    for (let i = 0; i < 3; i += 1) {
      await llenar(app.ventas, [GASEOSA, 1]);
      ids.push(await confirmada(app.ventas, YAPE));
    }
    expect(app.ventas.verVentas().porEnviar.map((v) => v.id)).toEqual(ids);
    servidor.cortado = false;
    await avanzar(31_000);
    expect(guardadas()).toEqual(ids);
    expect(app.ventas.verVentas().porEnviar).toEqual([]);
    bloqueada();
  });

  it('una respuesta de un servidor anterior, sin `solo_ver`, vale `false`', async () => {
    servidor.sinPlan = true;
    app = await encenderEntera();
    await vende();
    // También si antes dijo otra cosa.
    servidor.sinPlan = false;
    servidor.vence(VENCIDA);
    await bajar();
    bloqueada();
    servidor.sinPlan = true;
    await bajar();
    await vende();
  });

  it('un 503 o una respuesta que no llega no cambian nada', async () => {
    servidor.vence(VENCIDA);
    app = await encenderEntera();
    const { noDisponible } = MENSAJE;
    for (const respuesta of [error(503, 'no_disponible', noDisponible), 'sin_conexion'] as const) {
      servidor.responder('listar_productos', respuesta);
      await bajar();
      bloqueada();
    }
  });

  it('con una venta por enviar que no termina de salir, se entera sin esperarla', async () => {
    app = await encenderEntera();
    servidor.responder('vender', 'colgado');
    await llenar(app.ventas, [GASEOSA, 1]);
    await confirmada(app.ventas, YAPE);
    servidor.vence(VENCIDA);
    void app.catalogo.actualizarCatalogo();
    await correr();
    expect(servidor.ventas()).toEqual([]);
    bloqueada();
    // Y al rato la venta entra: no se perdió.
    await avanzar(60_000);
    expect(guardadas()).toHaveLength(1);
  });
});

describe('CA-17 · guardado en el celular', () => {
  it('cerrar la app y abrirla sin internet no desbloquea, ni cinco días después', async () => {
    servidor.vence(VENCIDA);
    app = await encenderEntera();
    bloqueada();
    servidor.cortado = true;
    for (const dias of [0, 1, 5]) {
      app = await reencenderEntera(app, LUNES + dias * DIA);
      bloqueada();
    }
  });

  it('tampoco al revés: con el plan al día, abrirla sin internet no la bloquea', async () => {
    app = await encenderEntera();
    servidor.vence(VENCIDA);
    servidor.cortado = true;
    app = await reencenderEntera(app);
    await vende();
  });

  it('activada, se olvida: al abrirla sin internet se vende', async () => {
    servidor.vence(VENCIDA);
    app = await encenderEntera();
    servidor.activan(AL_DIA);
    await bajar();
    servidor.cortado = true;
    app = await reencenderEntera(app);
    await vende();
  });

  it('si el celular está lleno y no lo puede guardar, vale mientras la app esté abierta', async () => {
    app = await encenderEntera();
    falla.sinEspacio = true;
    servidor.vence(VENCIDA);
    await bajar();
    bloqueada();
  });

  it('viene de la app anterior, sin la tabla: vale `false`, sin volver a bajar la lista', async () => {
    escribirCatalogoAnterior(TIENDA);
    servidor.cortado = true;
    app = await encenderEntera();
    expect(app.catalogo.verCatalogo().productos).toHaveLength(TIENDA.length);
    await vende();
  });

  it('va en una tabla nueva: las que ya lee la app anterior no cambian', async () => {
    servidor.vence(VENCIDA);
    app = await encenderEntera();
    bloqueada();
    const base = new DatabaseSync(rutaDelArchivo(), { readOnly: true });
    const columnas = (tabla: string) =>
      base.prepare(`PRAGMA table_info(${tabla})`).all().map(({ name }) => name);
    try {
      expect(['estado', 'productos', 'conexion', 'estado_clientes'].map(columnas)).toEqual([
        ['bodega', 'desde', 'completo'],
        ['id', 'version', 'datos'],
        ['bodega', 'lista', 'contacto', 'visto'],
        ['bodega', 'desde', 'completo'],
      ]);
    } finally {
      base.close();
    }
  });

  it('ni las fechas ni el plan quedan en el celular', async () => {
    servidor.vence(VENCIDA);
    app = await encenderEntera();
    bloqueada();
    expect(enElArchivo()).not.toMatch(/2027-|negocio|ultimo_dia|vende_hasta/);
  });
});

describe('CA-21 · con otra cuenta', () => {
  it('al salir se va: la que entra vende, aunque no haya internet', async () => {
    servidor.vence(VENCIDA);
    app = await encenderEntera();
    bloqueada();
    await salirEntera(app);
    expect(soloVer()).toBe(false);
    servidor.cortado = true;
    void app.catalogo.abrirCatalogo(AJENA, app.ventas.abrirVentas(AJENA));
    await correr();
    await vende();
  });

  it('al cambiar de cuenta sin salir, no pasa a la otra bodega', async () => {
    servidor.vence(VENCIDA);
    app = await encenderEntera();
    servidor.cortado = true;
    void app.catalogo.abrirCatalogo(AJENA);
    await entrar(app, AJENA);
    expect(soloVer()).toBe(false);
    expect(permiso()).toEqual(PUEDE);
  });

  it('una respuesta tardía de la anterior no bloquea a la que entró', async () => {
    app = await encenderEntera();
    const soltar = servidor.retener('listar_productos');
    void app.catalogo.actualizarCatalogo();
    await correr();
    await salirEntera(app);
    void app.catalogo.abrirCatalogo(AJENA, app.ventas.abrirVentas(AJENA));
    await correr();
    soltar({ status: 200, cuerpo: { productos: [], hay_mas: false, solo_ver: true } });
    await correr();
    await vende();
  });
});

describe('CA-15 · el reloj del celular no decide', () => {
  it.each([
    ['adelantado', DOS_ANIOS],
    ['atrasado', -DOS_ANIOS],
  ])('2 años %s: con el plan al día vende, y vencida no', async (_, corrido) => {
    irA(LUNES + corrido);
    app = await encenderEntera();
    await vende();
    servidor.vence(VENCIDA);
    await bajar();
    bloqueada();
    servidor.activan(AL_DIA);
    await bajar();
    await vende();
  });

  it.each([
    ['adelantarlo', DOS_ANIOS],
    ['atrasarlo', -DOS_ANIOS],
  ])('%s 2 años en «Solo ver» y sin internet no desbloquea', async (_, corrido) => {
    servidor.vence(VENCIDA);
    app = await encenderEntera();
    servidor.cortado = true;
    irA(LUNES + corrido);
    await bajar();
    app.ventas.revisarVenta();
    bloqueada();
    app = await reencenderEntera(app, LUNES + corrido);
    bloqueada();
  });
});
