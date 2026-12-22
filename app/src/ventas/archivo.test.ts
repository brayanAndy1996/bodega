// El archivo `ventas.db` (spec 006, CA-24 y CA-30; contrato/valores.md, «En el celular»): la app
// muere después de cada operación, el archivo se daña o el disco se llena. Sin pantallas.
import { existsSync, readFileSync, writeFileSync } from 'node:fs';

import { almacenado, error, MENSAJE, prepararCelular, TOKEN } from '../acceso/tests/apoyo';
import { correr, ensuciarArchivo, romperPaginas, SESION } from '../productos/tests/catalogo';
import { falla, recibido } from '../tests/expo-sqlite';
import {
  encender,
  encenderSola,
  type Proceso,
  reencender,
  sesionCerrada,
  entrar,
} from './tests/proceso';
import {
  archivosDeVentas,
  bytesDeVentas,
  confirmada,
  efectivo,
  enVentas,
  GASEOSA,
  LECHE,
  linea,
  llenar,
  PAN,
  rutaDeVentas,
  terminar,
  TIENDA,
  YAPE,
} from './tests/ventas';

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
  servidor.productos = TIENDA;
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const LINEAS = [linea(LECHE, 2), linea(GASEOSA, 1)];
const ULTIMA = { total: 1200, vuelto: 800 };
const stock = (id: string) => servidor.producto(id).stock;

/** La venta de `LINEAS`, S/ 12.00, llegó una sola vez y el celular ya no la tiene. */
function llegoUnaVez(app: Proceso) {
  expect(servidor.ventas()).toMatchObject([{ total: 1200, marcas: [] }]);
  expect([stock(LECHE.id), stock(GASEOSA.id)]).toEqual([22, 23]);
  expect(app.ventas.verVentas()).toMatchObject({
    lineas: [],
    ultima: ULTIMA,
    porEnviar: [],
    noAceptadas: [],
    ilegible: false,
  });
}

/** Más de las que hace cualquiera de estos recorridos: lo comprueba la última de cada grupo. */
const PASOS = 45;
const pasos = Array.from({ length: PASOS }, (_, i) => i);

describe('CA-24 · la app muere al confirmar', () => {
  const servidores: [string, () => void][] = [
    ['el servidor contesta', () => {}],
    ['la respuesta se pierde', () => servidor.responder('vender', 'se_pierde')],
    ['no hay señal', () => servidor.responder('vender', 'sin_conexion')],
    ['el servidor da 503', () => servidor.responder('vender', error(503, 'no_disponible', MENSAJE.noDisponible))],
  ];

  async function morirAlConfirmar(operaciones: number, preparar: () => void) {
    const app = await encender();
    await llenar(app.ventas, [LECHE, 2], [GASEOSA, 1]);
    preparar();
    falla.tras = operaciones;
    const resultado = await terminar(app.ventas.confirmar(efectivo(2000)));
    await correr();
    app.matar();
    const sobraron = falla.tras;
    falla.tras = null;
    return { resultado, sobraron };
  }

  describe.each(servidores)('%s', (_, preparar) => {
    it.each(pasos)('tras %i operaciones', async (operaciones) => {
      const { resultado } = await morirAlConfirmar(operaciones, preparar);

      // Se vuelve a abrir sin señal: se ve lo que quedó en el celular.
      servidor.cortado = true;
      let app = await encender();
      const { lineas, porEnviar, ultima, ilegible } = app.ventas.verVentas();
      const llegaron = servidor.ventas().map((v) => v.id);
      expect(ilegible).toBe(false);
      servidor.cortado = false;
      if (lineas.length > 0) {
        // A medias: entera, y no está en ningún otro lado.
        expect(lineas).toEqual(LINEAS);
        expect({ porEnviar, llegaron, ultima }).toEqual({ porEnviar: [], llegaron: [], ultima: null });
        // Y nunca se le dijo a la persona que ya estaba guardada.
        expect(typeof resultado).not.toBe('object');
        await confirmada(app.ventas, efectivo(2000));
      } else {
        // Confirmada: por enviar, o ya en el servidor.
        expect(porEnviar.length + llegaron.length).toBeGreaterThan(0);
        for (const venta of porEnviar) expect(venta.lineas).toEqual(LINEAS);
        expect(new Set([...porEnviar.map((v) => v.id), ...llegaron]).size).toBe(1);
        expect(ultima).toMatchObject(ULTIMA);
      }
      // Dos veces: la respuesta puesta arriba pudo quedar sin usar.
      await terminar(app.ventas.enviarPendientes());
      await terminar(app.ventas.enviarPendientes());
      llegoUnaVez(app);
      app = await reencender(app);
      llegoUnaVez(app);
      expect(archivosDeVentas()).toEqual(['ventas.db']);
    });

    it('con todas las operaciones, llega a terminar', async () => {
      const { resultado, sobraron } = await morirAlConfirmar(PASOS, preparar);
      expect(typeof resultado).toBe('object');
      expect(sobraron).toBeGreaterThan(0);
      expect(sobraron).toBeLessThan(PASOS);
    });
  });
});

describe('CA-24 · la app muere al estrenar el archivo y al agregar', () => {
  async function morirAlAgregar(operaciones: number) {
    falla.tras = operaciones;
    const app = await encender();
    await llenar(app.ventas, [LECHE, 2]);
    await llenar(app.ventas, [GASEOSA, 1], [PAN, 1]);
    app.ventas.cambiarCantidad(PAN.id, 5);
    await correr();
    app.matar();
    const sobraron = falla.tras;
    falla.tras = null;
    return sobraron;
  }

  it.each(pasos)('tras %i operaciones: queda la venta hasta algún cambio', async (operaciones) => {
    await morirAlAgregar(operaciones);
    let app = await encender();
    const { lineas, ilegible } = app.ventas.verVentas();
    expect(ilegible).toBe(false);
    expect(archivosDeVentas()).toEqual(['ventas.db']);
    expect([
      [],
      [linea(LECHE, 1)],
      [linea(LECHE, 2)],
      [linea(LECHE, 2), linea(GASEOSA, 1)],
      [linea(LECHE, 2), linea(GASEOSA, 1), linea(PAN, 1)],
      [linea(LECHE, 2), linea(GASEOSA, 1), linea(PAN, 5)],
    ]).toContainEqual(lineas);

    // Se sigue vendiendo como si nada.
    app.ventas.vaciar();
    await llenar(app.ventas, [LECHE, 2], [GASEOSA, 1]);
    app = await reencender(app);
    expect(app.ventas.verVentas().lineas).toEqual(LINEAS);
    await confirmada(app.ventas, efectivo(2000));
    llegoUnaVez(app);
  });

  it('con todas las operaciones, llega a terminar', async () => {
    const sobraron = await morirAlAgregar(PASOS);
    expect(sobraron).toBeGreaterThan(0);
    expect(sobraron).toBeLessThan(PASOS);
  });
});

describe('CA-24 · la app muere mientras envía varias', () => {
  it.each(pasos.slice(0, 25))('tras %i operaciones: llega cada una, una vez', async (operaciones) => {
    servidor.cortado = true;
    let app = await encender();
    const ids: string[] = [];
    for (const producto of [LECHE, GASEOSA, PAN]) {
      await llenar(app.ventas, [producto, 1]);
      ids.push(await confirmada(app.ventas, YAPE));
    }
    app.matar();
    servidor.cortado = false;
    servidor.responder('vender', 'se_pierde');
    falla.tras = operaciones;
    app = await encender();
    app.matar();
    falla.tras = null;
    app = await encender();
    await terminar(app.ventas.enviarPendientes());
    expect(servidor.ventas().map((v) => v.id).sort()).toEqual(ids);
    expect([stock(LECHE.id), stock(GASEOSA.id), stock(PAN.id)]).toEqual([23, 23, 45]);
    expect(app.ventas.verVentas()).toMatchObject({ porEnviar: [], noAceptadas: [], ilegible: false });
  });
});

describe('CA-24 · el archivo dañado', () => {
  const danos: [string, (ruta: string) => void][] = [
    ['no es una base de datos', ensuciarArchivo],
    ['tiene las páginas rotas', romperPaginas],
  ];

  it.each(danos)('%s: no se borra, se usa otro y se dice', async (_, danar) => {
    servidor.cortado = true;
    let app = await encender();
    await llenar(app.ventas, [LECHE, 1]);
    await confirmada(app.ventas, YAPE);
    await llenar(app.ventas, [LECHE, 2], [GASEOSA, 1]);
    app.matar();
    danar(rutaDeVentas());
    const bytes = bytesDeVentas();
    servidor.cortado = false;

    app = await encender();
    expect(app.ventas.verVentas()).toMatchObject({ lineas: [], porEnviar: [], ilegible: true });
    await llenar(app.ventas, [LECHE, 2], [GASEOSA, 1]);
    expect(app.ventas.verVentas().ilegible).toBe(true);

    // En el otro archivo todo funciona igual, también tras cerrar la app.
    app = await reencender(app);
    expect(app.ventas.verVentas()).toMatchObject({ lineas: LINEAS, ilegible: true });
    servidor.cortado = true;
    await confirmada(app.ventas, efectivo(2000));
    app = await reencender(app);
    expect(app.ventas.verVentas().porEnviar).toHaveLength(1);
    servidor.cortado = false;
    app = await reencender(app);
    expect(servidor.ventas()).toMatchObject([{ total: 1200 }]);
    expect(app.ventas.verVentas()).toMatchObject({ porEnviar: [], ilegible: true });

    expect(archivosDeVentas()).toEqual(['ventas-2.db', 'ventas.db']);
    expect(bytesDeVentas()).toBe(bytes);
  });

  it('con los dos dañados se usa el tercero, y ninguno se borra', async () => {
    ensuciarArchivo(rutaDeVentas(1));
    ensuciarArchivo(rutaDeVentas(2));
    const bytes = [bytesDeVentas(1), bytesDeVentas(2)];
    let app = await encender();
    await llenar(app.ventas, [LECHE, 2], [GASEOSA, 1]);
    app = await reencender(app);
    expect(app.ventas.verVentas()).toMatchObject({ lineas: LINEAS, ilegible: true });
    expect(archivosDeVentas()).toEqual(['ventas-2.db', 'ventas-3.db', 'ventas.db']);
    expect([bytesDeVentas(1), bytesDeVentas(2)]).toEqual(bytes);
  });

  // Una falla de una sola vez: el primero vuelve a abrir y el segundo ya tiene una venta.
  it.each([null, ...pasos.slice(0, 30)])(
    'si el primero vuelve a abrir, se envían las ventas de los dos (muriendo tras %p operaciones)',
    async (operaciones) => {
      servidor.cortado = true;
      let app = await encender();
      await llenar(app.ventas, [LECHE, 1]);
      const ids = [await confirmada(app.ventas, YAPE)];
      await correr();
      app.matar();
      const bueno = readFileSync(rutaDeVentas());
      ensuciarArchivo(rutaDeVentas());
      app = await encender();
      await llenar(app.ventas, [GASEOSA, 1]);
      ids.push(await confirmada(app.ventas, YAPE));
      await correr();
      app.matar();
      writeFileSync(rutaDeVentas(), bueno);

      falla.tras = operaciones;
      app = await encender();
      app.matar();
      falla.tras = null;

      app = await encender();
      const { porEnviar, ilegible } = app.ventas.verVentas();
      expect(porEnviar.map((v) => v.id)).toEqual(ids);
      expect(ilegible).toBe(false);
      servidor.cortado = false;
      app = await reencender(app);
      app = await reencender(app);
      expect(servidor.ventas().map((v) => v.id)).toEqual(ids);
      expect([stock(LECHE.id), stock(GASEOSA.id)]).toEqual([23, 23]);
      expect(app.ventas.verVentas()).toMatchObject({ porEnviar: [], noAceptadas: [] });
    },
  );

  it('sigue dicho al cambiar de sesión sin cerrar la app', async () => {
    ensuciarArchivo(rutaDeVentas());
    const app = await encender();
    await sesionCerrada(app);
    await entrar(app, SESION);
    expect(app.ventas.verVentas().ilegible).toBe(true);
  });
});

describe('CA-24 · el disco lleno', () => {
  it('al confirmar dice que no pudo, la venta sigue a medias y al hacer lugar se guarda una', async () => {
    let app = await encender();
    await llenar(app.ventas, [LECHE, 2]);
    falla.sinEspacio = true;
    // Lo que se agrega con el disco lleno sigue en memoria.
    await llenar(app.ventas, [GASEOSA, 1]);
    for (let toques = 0; toques < 3; toques += 1) {
      expect(await terminar(app.ventas.confirmar(efectivo(2000)))).toBe('fallo');
    }
    expect(app.ventas.verVentas()).toMatchObject({ lineas: LINEAS, ultima: null, porEnviar: [] });
    expect(servidor.pedidos).toEqual([]);

    falla.sinEspacio = false;
    await confirmada(app.ventas, efectivo(2000));
    llegoUnaVez(app);
    app = await reencender(app);
    llegoUnaVez(app);
  });

  it('si la app se cierra con el disco lleno, queda lo último que se pudo guardar', async () => {
    let app = await encender();
    await llenar(app.ventas, [LECHE, 2], [GASEOSA, 1]);
    falla.sinEspacio = true;
    await llenar(app.ventas, [PAN, 1]);
    expect(await terminar(app.ventas.confirmar(YAPE))).toBe('fallo');
    app.matar();
    falla.sinEspacio = false;
    app = await encender();
    expect(app.ventas.verVentas()).toMatchObject({ lineas: LINEAS, porEnviar: [], ilegible: false });
  });

  it('si no se puede borrar la que ya llegó, no se guarda dos veces', async () => {
    const app = await encender();
    await llenar(app.ventas, [LECHE, 2], [GASEOSA, 1]);
    const soltar = servidor.retener('vender');
    const id = await confirmada(app.ventas, efectivo(2000));
    falla.sinEspacio = true;
    soltar('normal');
    await correr();
    expect(servidor.ventas()).toMatchObject([{ id }]);
    app.matar();
    falla.sinEspacio = false;
    llegoUnaVez(await encender());
  });

  it('si no se puede ni abrir, se arma la venta igual y confirmar dice que no pudo', async () => {
    falla.error = new Error('disk I/O error');
    let app = await encender();
    await llenar(app.ventas, [LECHE, 2], [GASEOSA, 1]);
    expect(app.ventas.verVentas().lineas).toEqual(LINEAS);
    expect(await terminar(app.ventas.confirmar(efectivo(2000)))).toBe('fallo');
    expect(app.ventas.verVentas().lineas).toEqual(LINEAS);
    expect(servidor.pedidos).toEqual([]);
    app.matar();
    falla.error = null;
    app = await encender();
    expect(app.ventas.verVentas().ilegible).toBe(false);
    expect(archivosDeVentas()).toEqual(['ventas.db']);
  });

  it('«Salir» no lanza aunque el disco falle, y otra bodega no ve la venta', async () => {
    const app = await encender();
    await llenar(app.ventas, [LECHE, 2]);
    falla.error = new Error('disk I/O error');
    expect(await terminar(app.ventas.olvidarVentaActual())).toBeUndefined();
    expect(app.ventas.verVentas().lineas).toEqual([]);
  });
});

it('`ventas.db` espera al disco en cada venta', async () => {
  await encender();
  expect(recibido.join('\n')).toMatch(/PRAGMA\s+synchronous\s*=\s*(FULL|2)\b/i);
});

it('encender la app sin sesión no enseña ni envía nada', async () => {
  let app = await encender();
  await llenar(app.ventas, [LECHE, 2]);
  app.matar();
  app = encenderSola();
  await correr();
  expect(app.ventas.verVentas()).toMatchObject({ lineas: [], porEnviar: [] });
  await terminar(app.ventas.enviarPendientes());
  expect(servidor.pedidos).toEqual([]);
});

it('CA-30 · nada de costos en `ventas.db`, ni el token', async () => {
  servidor.cortado = true;
  const app = await encender();
  // Aunque lo que se agrega traiga lo del dueño.
  const delDueno = {
    ...LECHE,
    costo: { pagado: 87654, cantidad: 10 },
    proveedor: 'Distribuidora Zafiro',
  };
  app.ventas.agregar(delDueno);
  app.ventas.usarPrecio({ ...delDueno, precio: 500 });
  app.ventas.agregar(GASEOSA);
  await correr();
  const aMedias = enVentas();
  await confirmada(app.ventas, efectivo(1000));
  await llenar(app.ventas, [delDueno, 1]);
  servidor.cortado = false;
  servidor.responder('vender', error(422, 'venta_invalida', MENSAJE.ventaInvalida));
  await terminar(app.ventas.enviarPendientes());
  expect(existsSync(rutaDeVentas())).toBe(true);
  // Sí guardó lo que vende.
  expect(aMedias).toContain(LECHE.nombre);
  for (const texto of [...recibido, aMedias, enVentas(), ...almacenado]) {
    expect(texto).not.toMatch(/costo|pagado|proveedor|ganancia|87654|Zafiro/i);
    expect(texto).not.toContain(TOKEN);
  }
});
