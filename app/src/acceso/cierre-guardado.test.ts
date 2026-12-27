// CA-23 (spec 013; contrato/valores.md, «En el celular»): qué queda en el celular cuando el servidor
// cierra la sesión, aunque la app muera en medio; que las ventas por enviar salen al volver a entrar,
// una vez cada una; y que una respuesta tardía no repone nada. La mayor parte ya la hacían la 002, la
// 007 y la 010: aquí se cuida que siga siendo así. Desde la 014 las ventas salen sin volver a entrar, desde
// «Ingreso», y el pase dice su bodega: por dentro, en `ventas/entrega.test.ts`. Lo que se lee lo prueba `cierre-pantallas.test.tsx`.
import { act } from 'expo-router/testing-library';

import { CARMEN, CLIENTES, losClientes, rastrosDe } from '../clientes/tests/clientes';
import { losPagos, unPago } from '../clientes/tests/pagos';
import { fiar } from '../clientes/tests/pantallas';
import { guardarClientes, verCatalogo } from '../productos/catalogo';
import { cerrarApp, enElArchivo, SESION } from '../productos/tests/catalogo';
import { olvidarRecados } from '../productos/recados';
import { disco, falla } from '../tests/expo-sqlite';
import { filasDeCola, textosGuardados } from '../ventas/tests/archivos';
import { arrancar, cerrar, HOY, lineas, vender, venta, ventaTrabada } from '../ventas/tests/pantallas';
import {
  CO_01_COMPLETO,
  confirmada,
  GASEOSA,
  irA,
  laVenta,
  LECHE,
  llevar,
  PAN,
  TIENDA_POR_KILO,
  YAPE,
} from '../ventas/tests/ventas';
import {
  almacen,
  avanzar,
  BODEGA,
  demora,
  DISPOSITIVO,
  guardarSesion,
  llenarIngreso,
  olvidarElProceso,
  OTRO_TOKEN,
  prepararCelular,
  tocable,
  tocar,
  TOKEN,
} from './tests/apoyo';
import { SOLO_DEL_SERVIDOR } from './tests/celulares';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').cripto,
);

const PASES = JSON.stringify([['900480317', TOKEN, BODEGA.id]]);
/** El que dejó la app anterior: recibe su bodega al cerrarse la sesión (014, CA-26). */
const PASES_DE_ANTES = JSON.stringify([['900480317', TOKEN]]);
const TIQUETERA = JSON.stringify({ inventada: 'la elegida' });

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(HOY);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
  servidor.clientes = CLIENTES;
  guardarSesion();
  almacen.set('pases', PASES_DE_ANTES);
  almacen.set('tiquetera', TIQUETERA);
});
afterEach(async () => {
  disco.espera = null;
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const abrir = async (ruta = '/inicio') => {
  const app = await arrancar(Date.now(), ruta);
  await avanzar(500);
  return app;
};
const enLaCola = () => filasDeCola().map((f) => f.id);

/** Una venta por enviar que no entra, y otra a medias con tres panes. */
async function conVentas() {
  const trabada = await ventaTrabada(servidor, [GASEOSA, 1]);
  await vender([PAN, 3]);
  return trabada;
}
const ventasGuardadas = () => ({
  cola: enLaCola(),
  actual: textosGuardados('actual'),
  ultima: textosGuardados('ultima'),
});

/** Se fue lo de la cuenta y quedó lo del celular. */
function quedaLoDeLaTabla(ventas: ReturnType<typeof ventasGuardadas>) {
  expect(almacen.has('sesion')).toBe(false);
  expect(enElArchivo()).toBe('');
  expect(rastrosDe(CARMEN.nombre, CARMEN.celular!)).toEqual([]);
  expect(verCatalogo()).toMatchObject({ productos: [], clientes: [], conexion: null });
  expect(ventasGuardadas()).toEqual(ventas);
  expect(almacen.get('dispositivo')).toBe(DISPOSITIVO);
  expect(almacen.get('pases')).toBe(PASES);
  expect(almacen.get('tiquetera')).toBe(TIQUETERA);
}

async function volverAEntrar() {
  await llenarIngreso();
  await tocar('Ingresar');
  await avanzar(1000);
  await tocable('Ajustes');
  await avanzar(1000);
}

describe('CA-23 · lo que queda', () => {
  it('se borra la cuenta y quedan las ventas, el celular, sus pases y la tiquetera', async () => {
    const app = await abrir();
    await conVentas();
    const antes = ventasGuardadas();
    expect(antes.cola).toHaveLength(1);
    expect(antes.actual).toHaveLength(1);
    expect(antes.ultima).toHaveLength(1);
    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    await avanzar(31_000);
    expect(app.getPathname()).toBe('/ingreso');
    quedaLoDeLaTabla(antes);
  });

  it('un pago sin confirmar se olvida', async () => {
    await abrir();
    const pago = unPago(1, CARMEN, 1000);
    servidor.responder('registrar_pago', 'se_pierde');
    await act(() => void losPagos().anotarPago(pago));
    await avanzar(300);
    expect(losPagos().pagoEnDuda(CARMEN.id)).toEqual(pago);
    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    await avanzar(31_000);
    expect(losPagos().pagoEnDuda(CARMEN.id)).toBeNull();
    expect(rastrosDe(pago.id)).toEqual([]);
  });
});

describe('CA-23 · la app muere en medio', () => {
  /** Muere ya: nada de lo que estaba por hacerse se hace, y se pierde la memoria. */
  async function morir() {
    olvidarElProceso();
    falla.error = new Error('La app se cerró');
    if (disco.espera) seguirDisco();
    disco.espera = null;
    demora.ms = 0;
    await cerrar();
    falla.error = null;
    olvidarRecados();
  }
  let seguirDisco = () => {};
  const trabarDisco = () => {
    disco.espera = new Promise((resolver) => {
      seguirDisco = resolver;
    });
  };

  it('antes de borrar la sesión: al abrirla vuelve a recibir el 401 y termina de borrar', async () => {
    await abrir();
    await conVentas();
    const antes = ventasGuardadas();
    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    // El almacén tarda: el 401 ya llegó y la sesión todavía está.
    demora.ms = 5000;
    await avanzar(32_000);
    await morir();
    expect(almacen.has('sesion')).toBe(true);
    const app = await abrir('/');
    await avanzar(1000);
    expect(app.getPathname()).toBe('/ingreso');
    quedaLoDeLaTabla(antes);
  });

  it('después de borrarla y antes que el catálogo: abre en la bienvenida y lo borra', async () => {
    await abrir();
    await conVentas();
    const antes = ventasGuardadas();
    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    trabarDisco();
    await avanzar(32_000);
    await morir();
    expect(almacen.has('sesion')).toBe(false);
    expect(enElArchivo()).toContain(CARMEN.nombre);
    const app = await abrir('/');
    await tocable('Empezar');
    expect(app.getPathname()).toBe('/');
    quedaLoDeLaTabla(antes);
  });

  it.each([0, 15, 45, 75, 105, 135, 200])(
    'a los %i ms de enterarse: quede como quede, no se pierde una venta ni queda un cliente',
    async (corte) => {
      await abrir();
      const id = await conVentas();
      const antes = ventasGuardadas();
      servidor.cerrarEste(SOLO_DEL_SERVIDOR);
      const pedidos = servidor.pedidos.length;
      demora.ms = 30;
      while (servidor.pedidos.length === pedidos) await avanzar(5);
      await avanzar(corte);
      await morir();
      const app = await abrir('/');
      await avanzar(1000);
      if (app.getPathname() === '/') await tocar('Ya tengo cuenta');
      expect(app.getPathname()).toBe('/ingreso');
      quedaLoDeLaTabla(antes);

      servidor.trabadas.clear();
      await volverAEntrar();
      expect(servidor.ventas().map((v) => v.id)).toEqual([id]);
      expect(lineas()).toEqual([[PAN.nombre, 3]]);
    },
  );
});

describe('CA-23 · al volver a entrar', () => {
  it('ya habían salido las ventas, una vez cada una; stock y deuda exactos, con un fiado cuya respuesta se perdió', async () => {
    const app = await abrir();
    // El servidor guardó este fiado y el celular no lo supo.
    servidor.responder('vender', 'se_pierde');
    const fiado = await fiar(CARMEN, ...CO_01_COMPLETO);
    servidor.cortado = true;
    await llevar(laVenta(), [LECHE, 2]);
    const contado = await confirmada(laVenta(), YAPE);
    await avanzar(100);
    expect(new Set(enLaCola())).toEqual(new Set([fiado, contado]));

    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    servidor.cortado = false;
    await avanzar(60_000);
    expect(app.getPathname()).toBe('/ingreso');
    // 014: con la sesión cerrada se entregan igual, y al celular no vuelve nada de la bodega.
    expect(servidor.ventas().map((v) => v.id)).toEqual([fiado, contado]);
    expect(enLaCola()).toEqual([]);
    expect(verCatalogo()).toMatchObject({ productos: [], clientes: [] });
    const enviadas = servidor.enviadas().length;

    await volverAEntrar();
    await avanzar(31_000);
    expect(servidor.enviadas()).toHaveLength(enviadas);
    expect(servidor.ventas().map((v) => v.id)).toEqual([fiado, contado]);
    // Leche 24 − 1 − 2, gaseosa 24 − 3 y pan 46 − 5; y S/ 12.50 + S/ 17.00.
    const stockDe = (lista: { id: string; stock: number }[]) =>
      [LECHE, GASEOSA, PAN].map(({ id }) => lista.find((p) => p.id === id)?.stock);
    expect(stockDe(servidor.productos as { id: string; stock: number }[])).toEqual([21, 21, 41]);
    expect(stockDe(verCatalogo().productos)).toEqual([21, 21, 41]);
    expect(servidor.cliente(CARMEN.id).deuda).toBe(2950);
    expect(verCatalogo().clientes.find((c) => c.id === CARMEN.id)?.deuda).toBe(2950);
    expect(venta().porEnviar).toEqual([]);
  });

  const TARDE = { ...CARMEN, nombre: 'Copia Tardía', deuda: 777_700, version: 9_999, edicion: 9 };

  it.each<[string, () => void]>([
    ['`guardarClientes`', () => void guardarClientes(TOKEN, TARDE)],
    ['`recibirCliente`', () => losClientes().recibirCliente(SESION, TARDE)],
  ])('la copia de un cliente que llega tarde por %s no repone nada', async (_, llega) => {
    await abrir();
    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    await avanzar(31_000);
    await act(llega);
    await avanzar(300);
    expect(verCatalogo().clientes).toEqual([]);
    expect(enElArchivo()).toBe('');

    await volverAEntrar();
    await act(llega);
    await avanzar(300);
    expect(verCatalogo().clientes.find((c) => c.id === CARMEN.id)).toMatchObject({
      nombre: CARMEN.nombre,
      deuda: 1250,
    });
    expect(rastrosDe('Copia Tardía')).toEqual([]);
  });

  it('una lista de productos pedida antes del cierre, tampoco', async () => {
    await abrir();
    const soltar = servidor.retener('listar_productos');
    await avanzar(30_000);
    // La lista sigue en camino. 014: una venta entra y ya no dice que se cerró. 015: al entrar se pide el
    // resumen sin esperar el minuto (CA-17), y es quien se entera (CA-7).
    const antes = servidor.resumenes().length;
    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    await llevar(laVenta(), [LECHE, 1]);
    const entro = await confirmada(laVenta(), YAPE);
    await avanzar(1000);
    expect(servidor.ventas().map((v) => v.id)).toEqual([entro]);
    expect(servidor.resumenes()).toHaveLength(antes + 1);
    expect(servidor.de('ver_resumen_dueno').at(-1)!.autorizacion).toBe(`Bearer ${TOKEN}`);
    expect(almacen.has('sesion')).toBe(false);
    const viejo = { ...LECHE, nombre: 'Leche de antes', version: 9_999 };
    soltar({ status: 200, cuerpo: { productos: [viejo], hay_mas: false } });
    await avanzar(300);
    expect(verCatalogo().productos).toEqual([]);
    expect(enElArchivo()).toBe('');
    await volverAEntrar();
    expect(verCatalogo().productos.map((p) => p.nombre)).not.toContain('Leche de antes');
    expect(rastrosDe('Leche de antes')).toEqual([]);
    expect(servidor.pedidos.at(-1)!.autorizacion).toBe(`Bearer ${OTRO_TOKEN}`);
  });
});
