// El catálogo guardado con stock (spec 005, CA-24 y CA-23; contrato/valores.md, «Catálogo
// guardado»). Las pantallas de CA-23 se prueban aparte.
import {
  guardarProductoDueno,
  recibirMercaderia,
  verProductoDueno,
  type Producto,
  type ProductoDueno,
  type Resultado,
} from '@mi-bodega/cliente';

import { almacenado, prepararCelular, TOKEN, uuid, type Respuesta } from '../acceso/tests/apoyo';
import { recibido } from '../tests/expo-sqlite';
import { actualizarCatalogo, cerrarCatalogo, guardarEnCatalogo, verCatalogo } from './catalogo';
import {
  abrirComo,
  cerrarApp,
  comoLa004,
  correr,
  delDuenoEnElCelular,
  enElArchivo,
  enMemoria,
  escribirCatalogoAnterior,
  reabrir,
  restosDe,
  salirDeLaCuenta,
} from './tests/catalogo';
import { unProducto } from './tests/datos';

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
  servidor = prepararCelular();
});
afterEach(async () => {
  cerrarCatalogo();
  await correr();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const sinRed = () =>
  servidor.responder('listar_productos', ...Array<Respuesta>(9).fill('sin_conexion'));

/** Los mismos tres, ya migrados: con stock y sin que la migración les suba la versión. */
const MIGRADOS: Producto[] = [
  unProducto(1, { stock: 46, contado: true }),
  unProducto(2, { stock: -2, contado: false }),
  unProducto(3),
];
const VIEJOS = MIGRADOS.map(comoLa004);

describe('CA-24 · un catálogo guardado por la app anterior', () => {
  it('se baja todo desde 0, aunque las versiones no hayan cambiado', async () => {
    escribirCatalogoAnterior(VIEJOS);
    servidor.productos = MIGRADOS;
    await abrirComo();
    expect(servidor.desdes()[0]).toBe(0);
    expect(enMemoria()).toStrictEqual(MIGRADOS);
    expect(verCatalogo()).toMatchObject({ completo: true, fallo: null, perdido: false });
  });

  it('queda rehecho: la vez siguiente, sin internet, está todo y no se vuelve a borrar', async () => {
    escribirCatalogoAnterior(VIEJOS);
    servidor.productos = MIGRADOS;
    await abrirComo();
    sinRed();
    await reabrir();
    expect(enMemoria()).toStrictEqual(MIGRADOS);
    expect(servidor.desdes().at(-1)).toBe(3);
  });

  it('vale como dañado: sin internet no se ve nada de lo viejo y lo dice', async () => {
    escribirCatalogoAnterior(VIEJOS);
    servidor.productos = MIGRADOS;
    servidor.responder('listar_productos', 'sin_conexion');
    await abrirComo();
    expect(verCatalogo()).toMatchObject({ productos: [], completo: false, perdido: true });
    expect(restosDe(MIGRADOS)).toEqual([]);
    void actualizarCatalogo();
    await correr();
    expect(enMemoria()).toStrictEqual(MIGRADOS);
    expect(verCatalogo()).toMatchObject({ completo: true, perdido: false });
  });

  it('lo que ya no manda el servidor no queda ni en el archivo', async () => {
    const sobra = unProducto(8, { nombre: 'Solo en el catálogo viejo' });
    escribirCatalogoAnterior([...VIEJOS, comoLa004(sobra)]);
    servidor.productos = MIGRADOS;
    await abrirComo();
    expect(enMemoria()).toStrictEqual(MIGRADOS);
    expect(restosDe([sobra])).toEqual([]);
  });

  it.each(['stock', 'contado'] as const)(
    'basta que a un solo producto le falte «%s»',
    async (falta) => {
      const cojo: Partial<Producto> = { ...MIGRADOS[1]! };
      delete cojo[falta];
      escribirCatalogoAnterior([MIGRADOS[0]!, cojo as Producto, MIGRADOS[2]!]);
      servidor.productos = MIGRADOS;
      await abrirComo();
      expect(servidor.desdes()[0]).toBe(0);
      expect(enMemoria()).toStrictEqual(MIGRADOS);
    },
  );

  it('uno nuevo con stock 0 sin contar, o negativo, no se toma por viejo', async () => {
    servidor.productos = MIGRADOS;
    await abrirComo();
    sinRed();
    await reabrir();
    expect(enMemoria()).toStrictEqual(MIGRADOS);
    expect(servidor.desdes()).toEqual([0, 3]);
    expect(verCatalogo().perdido).toBe(false);
  });

  it('un cambio solo de stock llega como cualquier otro y queda guardado', async () => {
    servidor.productos = MIGRADOS;
    await abrirComo();
    const quedo = servidor.otroCelularMueve(MIGRADOS[0]!.id, { stock: 51 });
    void actualizarCatalogo();
    await correr();
    sinRed();
    await reabrir();
    expect(enMemoria().find((p) => p.id === quedo.id)).toStrictEqual(quedo);
  });
});

describe('CA-23 · lo del dueño no se guarda en el celular', () => {
  const PROVEEDOR = 'Distribuidora Zeta inventada';
  const PAGADO = 987654;
  const COSTO = 876543;
  const SUYO = [PROVEEDOR, PAGADO, COSTO];
  const PAN = unProducto(20, { nombre: 'Pan francés', precio: 30, stock: 46, contado: true });

  async function listo(pedido: Promise<Resultado<ProductoDueno>>): Promise<ProductoDueno> {
    const resultado = await pedido;
    if (resultado.estado !== 'listo') throw new Error(JSON.stringify(resultado));
    return resultado.datos;
  }

  it('tras recibir, editar y ver el costo, guardando solo `producto`; tampoco tras «Salir»', async () => {
    const url = 'http://servidor.prueba';
    servidor.productos = [PAN];
    await abrirComo();

    const tras = await listo(
      recibirMercaderia(url, TOKEN, uuid(1), {
        llegada: { producto_id: PAN.id, se_vende_por: 'unidad', cantidad: 50 },
        pagado: PAGADO,
        proveedor: PROVEEDOR,
      }),
    );
    void guardarEnCatalogo(TOKEN, tras.producto);
    await correr();
    const editado = await listo(
      guardarProductoDueno(url, TOKEN, PAN.id, {
        datos: {
          codigo: PAN.codigo,
          nombre: PAN.nombre,
          se_vende_por: 'unidad',
          precio: 30,
          edicion: 1,
        },
        costo: COSTO,
        costo_visto: tras.costo,
      }),
    );
    void guardarEnCatalogo(TOKEN, editado.producto);
    await correr();
    expect((await listo(verProductoDueno(url, TOKEN, PAN.id))).costo).toEqual({
      pagado: COSTO,
      cantidad: 1,
    });

    // La prueba sí ve lo que se escribe: el stock nuevo pasó por SQLite.
    expect(recibido.join('\n')).toContain('Pan francés');
    expect(enElArchivo()).toMatch(/stock\\*":96/);
    expect(delDuenoEnElCelular(SUYO)).toEqual([]);

    await cerrarApp();
    await salirDeLaCuenta();
    expect(delDuenoEnElCelular(SUYO)).toEqual([]);
    expect(almacenado.join('\n')).not.toContain(PROVEEDOR);
  });
});
