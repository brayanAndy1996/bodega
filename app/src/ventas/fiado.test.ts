// Fiar desde el celular (spec 010, CA-2, CA-18, CA-21, CA-22 y CA-26 a CA-28; plan.md,
// «Contratos»; contrato/valores.md, «Vender fiado», «En el celular» y «La deuda que se ve»). Sin
// pantallas. La deuda que se ve se suma aparte en `clientes/tests/clientes.ts`; los montos están
// escritos a mano.
import type { Cliente } from '@mi-bodega/cliente';

import {
  avanzar,
  error,
  expuestoEnAlgunLado,
  MENSAJE,
  prepararCelular,
  type Respuesta,
} from '../acceso/tests/apoyo';
import {
  ANGEL,
  CARMEN,
  CLIENTES,
  deudaVista,
  guardado,
  idDeCliente,
  LUCIA,
  rastrosDe,
  seguirDeuda,
} from '../clientes/tests/clientes';
import { AJENA, correr, delDuenoEnElCelular, SESION } from '../productos/tests/catalogo';
import { falla } from '../tests/expo-sqlite';
import { filasDeCola, textosGuardados } from './tests/archivos';
import { AHORA, datosDe, DIA_MS } from './tests/hechas';
import { encenderEntera, type Proceso, reencenderEntera, salirEntera } from './tests/proceso';
import {
  CINCO_LECHES,
  CO_01_COMPLETO,
  comoSeGuardan,
  comoViajan,
  confirmada,
  efectivo,
  fiadoA,
  irA,
  LECHE,
  llevar,
  PAPA_3,
  type Pedida,
  pesa,
  terminar,
  TIENDA_POR_KILO,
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
let app: Proceso;
beforeEach(() => {
  jest.useFakeTimers();
  irA(AHORA);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
  servidor.clientes = CLIENTES;
});
afterEach(async () => {
  Object.assign(falla, { sinEspacio: false, tras: null });
  await correr();
  app.matar();
  expect(servidor.violaciones).toEqual([]);
  expect(delDuenoEnElCelular()).toEqual([]);
  expect(expuestoEnAlgunLado('Carmen')).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const ver = () => app.ventas.verVentas();
const deuda = (cliente: Cliente) => deudaVista(app, cliente);
/** Le fía eso y devuelve el identificador de la venta. */
async function fiar(cliente: Cliente, ...pedidas: Pedida[]): Promise<string> {
  await llevar(app.ventas, ...pedidas);
  return confirmada(app.ventas, fiadoA(cliente));
}
const vuelveLaSenal = async () => {
  servidor.cortado = false;
  await avanzar(31_000);
};

describe('`confirmar`', () => {
  it('CA-2 y CA-22 · CO-06: 22.50 y luego 39.50, con lo que viaja y lo que se recuerda', async () => {
    servidor.clientes = [{ ...CARMEN, deuda: 0, ultima_vez: null }];
    app = await encenderEntera();
    const una = await fiar(CARMEN, ...CINCO_LECHES);
    const { reloj, ...datos } = servidor.de('vender')[0]!.cuerpo as unknown as Record<string, unknown>;
    expect(datos).toStrictEqual({
      lineas: comoViajan(...CINCO_LECHES),
      pago: { medio: 'fiado', cliente_id: CARMEN.id },
      total: 2250,
      hora: expect.any(Number) as number,
    });
    expect(reloj).toEqual(expect.any(Number));
    expect(deuda(CARMEN)).toBe(2250);
    const otra = await fiar(CARMEN, ...CO_01_COMPLETO);
    expect(deuda(CARMEN)).toBe(3950);
    expect(servidor.ventas()).toMatchObject([
      { id: una, total: 2250, redondeo: 0, marcas: [] },
      { id: otra, total: 1700, redondeo: 0, marcas: [] },
    ]);
    expect(servidor.cuentas(CARMEN.id).map((m) => [m.venta_id, m.cambio])).toEqual([
      [una, 2250], [otra, 1700],
    ]);
    expect(ver()).toMatchObject({ lineas: [], porEnviar: [], noAceptadas: [] });
    expect(ver().ultima).toStrictEqual({
      id: otra, total: 1700, vuelto: 0, hora: expect.any(Number) as number, fiado: true,
    });
  });

  it('CA-1 · 2.37 fiados son 2.37: no se redondea', async () => {
    app = await encenderEntera();
    await fiar(ANGEL, ['a', PAPA_3, pesa(677)]);
    expect(servidor.ventas()).toMatchObject([{ total: 237, marcas: [] }]);
    expect(deuda(ANGEL)).toBe(237);
  });

  it('«Última venta» dice que fue un fiado, sin decir a quién, también al reabrir', async () => {
    app = await encenderEntera();
    const id = await fiar(CARMEN, [LECHE, 1]);
    const ultima = { id, total: 450, vuelto: 0, hora: expect.any(Number) as number, fiado: true };
    expect(textosGuardados('ultima').map((t) => JSON.parse(t) as object)).toStrictEqual([ultima]);
    app = await reencenderEntera(app);
    expect(ver().ultima).toStrictEqual(ultima);
    // La que sigue, si se paga, no hereda nada del fiado.
    await llevar(app.ventas, [LECHE, 1]);
    const pagada = await confirmada(app.ventas, efectivo(500));
    expect(ver().ultima).toStrictEqual({
      id: pagada, total: 450, vuelto: 50, hora: expect.any(Number) as number,
    });
  });

  it.each<[string, () => void]>([
    ['no está en la lista', () => {}],
    ['la lista todavía no baja', () => servidor.responder('listar_clientes', 'colgado')],
  ])('CA-21 · si ese cliente %s, no se fía y la venta sigue a medias', async (_, armar) => {
    armar();
    app = await encenderEntera();
    await llevar(app.ventas, ...CINCO_LECHES);
    const nadie = { id: idDeCliente(99) };
    await expect(terminar(app.ventas.confirmar(fiadoA(nadie)))).resolves.toBe('fallo');
    expect(ver()).toMatchObject({ porEnviar: [], ultima: null });
    expect(ver().lineas).toEqual(comoSeGuardan(...CINCO_LECHES));
    expect(textosGuardados('cola')).toEqual([]);
    expect(servidor.de('vender')).toEqual([]);
    // De otra forma sí se cobra.
    await confirmada(app.ventas, YAPE);
    expect(servidor.ventas()).toHaveLength(1);
  });

  it('CA-28 · dos toques en «Fiar» guardan uno', async () => {
    app = await encenderEntera();
    await llevar(app.ventas, ...CO_01_COMPLETO);
    const dos = [fiadoA(CARMEN), fiadoA(CARMEN)].map((pago) => app.ventas.confirmar(pago));
    const [una, otra] = await terminar(Promise.all(dos));
    expect(una).toEqual({ id: expect.any(String) as string });
    expect(otra).toEqual(una);
    expect(servidor.ventas()).toHaveLength(1);
    expect(deuda(CARMEN)).toBe(2950);
  });

  it('CA-18 · no hay tope: el fiado más grande entra', async () => {
    servidor.clientes = [{ ...CARMEN, deuda: 99_999_999 }];
    app = await encenderEntera();
    const caro = Array.from({ length: 10 }, (_, i): Pedida => [`m${i}`, 9_999_999]);
    await fiar(CARMEN, ...caro, ['resto', 9]);
    expect(servidor.ventas()).toMatchObject([{ total: 99_999_999, marcas: [] }]);
    expect(deuda(CARMEN)).toBe(199_999_998);
  });
});

describe('CA-22 · la deuda que se ve, fila por fila', () => {
  it('12.50 y 17.00 por enviar son 29.50, y no salta al llegar la respuesta', async () => {
    app = await encenderEntera();
    const deudas = seguirDeuda(app, CARMEN);
    const soltar = servidor.retener('vender');
    const id = await fiar(CARMEN, ...CO_01_COMPLETO);
    expect(ver().porEnviar).toMatchObject([{ id, total: 1700, pago: fiadoA(CARMEN) }]);
    expect([guardado(app, CARMEN)!.deuda, deuda(CARMEN)]).toEqual([1250, 2950]);
    // Una bajada en medio no lo estropea.
    await avanzar(5_000);
    soltar('normal');
    await correr();
    expect(ver().porEnviar).toEqual([]);
    expect(guardado(app, CARMEN)!.deuda).toBe(2950);
    expect(deudas()).toEqual([1250, 2950]);
  });

  it('si otro celular le fió 5.00, la respuesta la deja en 34.50', async () => {
    app = await encenderEntera();
    const deudas = seguirDeuda(app, CARMEN);
    const soltar = servidor.retener('vender');
    servidor.otroCelularFia(CARMEN.id, 500);
    await fiar(CARMEN, ...CO_01_COMPLETO);
    soltar('normal');
    await correr();
    expect(deudas()).toEqual([1250, 2950, 3450]);
  });

  it('la venta ya entró pero la bajada llega antes que su respuesta: no se suma dos veces', async () => {
    app = await encenderEntera();
    const deudas = seguirDeuda(app, CARMEN);
    await avanzar(25_000);
    const soltar = servidor.retener('vender');
    const id = await fiar(CARMEN, ...CO_01_COMPLETO);
    // El servidor ya la tiene, y la bajada de cada 30 segundos trae la deuda nueva.
    const { pago, hora, total } = ver().porEnviar[0]!;
    servidor.yaTenia(id, datosDe(total, CO_01_COMPLETO, hora, pago));
    await avanzar(7_000);
    expect(servidor.desdesDeClientes().length + servidor.desdes().length).toBeGreaterThan(2);
    soltar('normal');
    await correr();
    await avanzar(31_000);
    expect(deudas()).toEqual([1250, 2950]);
    expect(guardado(app, CARMEN)!.deuda).toBe(2950);
    expect(servidor.cuentas(CARMEN.id)).toHaveLength(1);
  });

  it('se fía mientras baja la lista de clientes, y esa página ya lo trae: espera al envío', async () => {
    app = await encenderEntera();
    const deudas = seguirDeuda(app, CARMEN);
    const soltarLista = servidor.retener('listar_clientes');
    await avanzar(30_000);
    expect(servidor.de('listar_clientes')).toHaveLength(2);
    const soltarVenta = servidor.retener('vender');
    const id = await fiar(CARMEN, ...CO_01_COMPLETO);
    const { pago, hora, total } = ver().porEnviar[0]!;
    servidor.yaTenia(id, datosDe(total, CO_01_COMPLETO, hora, pago));
    soltarLista('normal');
    await correr();
    expect(deuda(CARMEN)).toBe(2950);
    soltarVenta('normal');
    await correr();
    expect(guardado(app, CARMEN)!.deuda).toBe(2950);
    expect(deudas()).toEqual([1250, 2950]);
  });

  it('si el servidor sacó otro total, vale el suyo', async () => {
    app = await encenderEntera();
    const deudas = seguirDeuda(app, CARMEN);
    const soltar = servidor.retener('vender');
    const id = await fiar(CARMEN, ...CO_01_COMPLETO);
    const productos = [servidor.producto(LECHE.id)];
    const cliente = { ...CARMEN, deuda: 2960, version: 5000 };
    soltar({ status: 201, cuerpo: { id, total: 1710, productos, cliente } });
    await correr();
    expect(deudas()).toEqual([1250, 2950, 2960]);
  });

  it('una respuesta más vieja que lo que ya bajó no la devuelve atrás', async () => {
    app = await encenderEntera();
    const soltar = servidor.retener('vender');
    const id = await fiar(CARMEN, ...CO_01_COMPLETO);
    await terminar(
      app.catalogo.guardarClientes(SESION.token, { ...CARMEN, deuda: 3450, version: 6000 }),
    );
    const cliente = { ...CARMEN, deuda: 2950, version: 5000 };
    soltar({ status: 201, cuerpo: { id, total: 1700, productos: [], cliente } });
    await correr();
    expect(ver().porEnviar).toEqual([]);
    expect(deuda(CARMEN)).toBe(3450);
  });

  it('un fiado no aceptado no suma, sigue a la vista y no frena a los demás', async () => {
    app = await encenderEntera();
    servidor.cortado = true;
    const noEntra = await fiar(CARMEN, ...CO_01_COMPLETO);
    const entra = await fiar(LUCIA, [LECHE, 1]);
    expect([deuda(CARMEN), deuda(LUCIA)]).toEqual([2950, 1270]);
    servidor.responder('vender', error(404, 'cliente_no_existe', MENSAJE.clienteNoExiste));
    await vuelveLaSenal();
    expect(ver()).toMatchObject({
      porEnviar: [],
      noAceptadas: [
        {
          id: noEntra, total: 1700, pago: fiadoA(CARMEN), anotada: false,
          mensaje: 'Ese cliente no está en tu bodega.',
        },
      ],
    });
    expect([deuda(CARMEN), deuda(LUCIA)]).toEqual([1250, 1270]);
    expect(servidor.ventas()).toMatchObject([{ id: entra }]);
    // Es definitivo: no se envía otra vez sola, tampoco al abrir la app.
    const enviadas = servidor.enviadas().length;
    app = await reencenderEntera(app);
    await avanzar(31_000);
    expect(servidor.enviadas()).toHaveLength(enviadas);
    expect(ver().noAceptadas).toMatchObject([{ id: noEntra, pago: fiadoA(CARMEN) }]);
    expect(deuda(CARMEN)).toBe(1250);
  });

  it('«Probar otra vez» la vuelve a sumar, y entra una vez', async () => {
    app = await encenderEntera();
    servidor.responder('vender', error(404, 'cliente_no_existe', MENSAJE.clienteNoExiste));
    const id = await fiar(CARMEN, ...CO_01_COMPLETO);
    expect(deuda(CARMEN)).toBe(1250);
    await expect(terminar(app.ventas.probarOtraVez(id))).resolves.toBe('listo');
    expect(deuda(CARMEN)).toBe(2950);
    expect(servidor.cuentas(CARMEN.id)).toMatchObject([{ venta_id: id, cambio: 1700 }]);
  });
});

describe('CA-27 · la respuesta con otro cliente es como la de otra venta', () => {
  it.each<[string, Partial<{ cliente: Cliente }>]>([
    ['de otra persona', { cliente: { ...LUCIA, deuda: 99_900, version: 9000 } }],
  ])('%s: la venta no se da por enviada, y se envía otra vez', async (_, que) => {
    app = await encenderEntera();
    const soltar = servidor.retener('vender');
    const id = await fiar(CARMEN, ...CO_01_COMPLETO);
    soltar({ status: 201, cuerpo: { id, total: 1700, productos: [], ...que } });
    await correr();
    expect(ver()).toMatchObject({ porEnviar: [{ id, trabada: true }], noAceptadas: [] });
    expect([deuda(CARMEN), deuda(LUCIA)]).toEqual([2950, 820]);
    await avanzar(31_000);
    expect(ver().porEnviar).toEqual([]);
    expect(servidor.cuentas()).toMatchObject([{ cliente_id: CARMEN.id, cambio: 1700 }]);
    expect(deuda(CARMEN)).toBe(2950);
  });
});

describe('014, CA-5 · la respuesta sin nadie', () => {
  it('la venta entró: no se envía otra vez, y la deuda llega con la lista', async () => {
    app = await encenderEntera();
    const soltar = servidor.retener('vender');
    const id = await fiar(CARMEN, ...CO_01_COMPLETO);
    servidor.yaTenia(id, servidor.de('vender')[0]!.cuerpo as never);
    soltar({ status: 201, cuerpo: { id, total: 1700, productos: [] } });
    await correr();
    expect(ver()).toMatchObject({ porEnviar: [], noAceptadas: [] });
    await avanzar(31_000);
    expect(servidor.enviadas()).toEqual([id]);
    expect([deuda(CARMEN), deuda(LUCIA)]).toEqual([2950, 820]);
  });
});

describe('CA-21 · sin internet', () => {
  it('se fía a los guardados, la deuda sube cada vez y no salta al volver la señal', async () => {
    app = await encenderEntera();
    servidor.cortado = true;
    app = await reencenderEntera(app, AHORA + DIA_MS);
    const deudas = seguirDeuda(app, CARMEN);
    const ids = [await fiar(CARMEN, ...CO_01_COMPLETO), await fiar(CARMEN, [LECHE, 1])];
    expect(deudas()).toEqual([1250, 2950, 3400]);
    expect(servidor.ventas()).toEqual([]);
    await vuelveLaSenal();
    expect(servidor.ventas().map((v) => v.id)).toEqual(ids);
    expect(servidor.cliente(CARMEN.id).deuda).toBe(3400);
    // Entre las dos respuestas la suma es la misma.
    expect(deudas()).toEqual([1250, 2950, 3400]);
  });

  it('CA-3 · la respuesta se pierde: al repetirla no suma dos veces', async () => {
    app = await encenderEntera();
    servidor.responder('vender', 'se_pierde');
    // Sin bajadas en medio: esas ya podrían traerla contada.
    servidor.responder('listar_productos', ...Array<Respuesta>(2).fill('sin_conexion'));
    const id = await fiar(CARMEN, ...CO_01_COMPLETO);
    expect(ver().porEnviar).toMatchObject([{ id }]);
    await avanzar(95_000);
    expect(servidor.enviadas().filter((enviada) => enviada === id).length).toBeGreaterThan(1);
    expect(servidor.cuentas(CARMEN.id)).toHaveLength(1);
    expect(ver().porEnviar).toEqual([]);
    expect(deuda(CARMEN)).toBe(2950);
  });

  it('si lo corrigieron mientras tanto, entra y llega con el nombre de ahora', async () => {
    app = await encenderEntera();
    servidor.cortado = true;
    await fiar(CARMEN, ...CO_01_COMPLETO);
    servidor.otroCelularCorrige(CARMEN.id, { nombre: 'Doña Carmen' });
    await vuelveLaSenal();
    expect(guardado(app, CARMEN)).toMatchObject({ nombre: 'Doña Carmen', deuda: 2950 });
  });
});

describe('CA-26 y CA-27 · en `ventas.db` va a quién, y nunca su nombre', () => {
  /** Uno por enviar y uno no aceptado. */
  async function dosFiados() {
    app = await encenderEntera();
    servidor.responder('vender', error(404, 'cliente_no_existe', MENSAJE.clienteNoExiste));
    const noEntro = await fiar(LUCIA, [LECHE, 1]);
    servidor.cortado = true;
    return { noEntro, falta: await fiar(CARMEN, ...CO_01_COMPLETO) };
  }

  it('la cola guarda solo el `cliente_id`', async () => {
    const { noEntro, falta } = await dosFiados();
    expect(filasDeCola().map((f) => [f.id, f.datos.pago])).toStrictEqual([
      [noEntro, { medio: 'fiado', cliente_id: LUCIA.id }],
      [falta, { medio: 'fiado', cliente_id: CARMEN.id }],
    ]);
    const enVentas = rastrosDe('Carmen', '987654321', 'Peña', '912345678').filter((r) =>
      r.startsWith('ventas'),
    );
    expect(enVentas).toEqual([]);
  });

  it('«Salir»: ningún nombre queda; al volver a entrar se envía una vez y otra vez dice a quién', async () => {
    const { noEntro, falta } = await dosFiados();
    await salirEntera(app);
    expect(rastrosDe('Carmen', '987654321', 'Peña', '912345678')).toEqual([]);
    expect(textosGuardados('ultima')).toEqual([]);
    app.matar();
    servidor.cortado = false;
    servidor.retener('vender');
    app = await encenderEntera({ ...SESION, token: AJENA.token });
    expect(ver()).toMatchObject({
      porEnviar: [{ id: falta, pago: fiadoA(CARMEN) }],
      noAceptadas: [{ id: noEntro, pago: fiadoA(LUCIA) }],
    });
    expect([guardado(app, CARMEN)!.nombre, guardado(app, LUCIA)!.nombre]).toEqual([
      'Sra. Carmen', 'Lucía Peña',
    ]);
    expect(deuda(CARMEN)).toBe(2950);
    app = await reencenderEntera(app);
    await avanzar(31_000);
    expect(servidor.ventas()).toMatchObject([{ id: falta }]);
    expect(servidor.cuentas()).toMatchObject([{ cliente_id: CARMEN.id, cambio: 1700 }]);
    expect(deuda(CARMEN)).toBe(2950);
  });

  it('`sesion_cerrada` al enviar: igual, y el fiado sigue por enviar', async () => {
    app = await encenderEntera();
    servidor.responder('vender', error(401, 'sesion_cerrada', MENSAJE.sesionCerrada));
    const id = await fiar(CARMEN, ...CO_01_COMPLETO);
    expect(rastrosDe('Carmen', '987654321', 'Peña', '912345678')).toEqual([]);
    expect(filasDeCola()).toMatchObject([{ id, rechazo: null }]);
  });

  it('con otra bodega no se ven ni se envían', async () => {
    const { falta } = await dosFiados();
    await salirEntera(app);
    app.matar();
    servidor.clientes = [LUCIA];
    servidor.cortado = false;
    const antes = servidor.enviadas().length;
    app = await encenderEntera(AJENA);
    await avanzar(31_000);
    expect(ver()).toMatchObject({ porEnviar: [], noAceptadas: [], ultima: null });
    expect(deuda(LUCIA)).toBe(820);
    expect(servidor.enviadas()).toHaveLength(antes);
    expect(filasDeCola().map((f) => f.id)).toContain(falta);
  });
});

/** Más operaciones de disco de las que hace este recorrido: lo dice la última. */
const PASOS = 70;

describe('CA-28 · la app muere al fiar', () => {
  async function morir(operaciones: number, respuesta: 'normal' | 'se_pierde' | 'sin_conexion') {
    app = await encenderEntera();
    await llevar(app.ventas, ...CO_01_COMPLETO);
    servidor.responder('vender', respuesta);
    falla.tras = operaciones;
    const resultado = await terminar(app.ventas.confirmar(fiadoA(CARMEN)));
    await correr();
    app.matar();
    const sobraron = falla.tras;
    falla.tras = null;
    return { resultado, sobraron };
  }

  describe.each(['normal', 'se_pierde', 'sin_conexion'] as const)('respuesta: %s', (respuesta) => {
    it.each(Array.from({ length: PASOS }, (_, i) => i))('tras %i operaciones', async (operaciones) => {
      const { resultado, sobraron } = await morir(operaciones, respuesta);
      servidor.cortado = true;
      app = await encenderEntera();
      const { lineas, porEnviar, ilegible } = ver();
      expect(ilegible).toBe(false);
      if (lineas.length > 0) {
        // A medias: entera, en ningún otro lado, y nunca se dijo que estaba guardada.
        expect(lineas).toEqual(comoSeGuardan(...CO_01_COMPLETO));
        expect({ porEnviar, llegaron: servidor.ventas() }).toEqual({ porEnviar: [], llegaron: [] });
        expect(typeof resultado).not.toBe('object');
        await vuelveLaSenal();
        await confirmada(app.ventas, fiadoA(CARMEN));
        // La respuesta que falla pudo quedar sin usar: se envía otra vez.
        await avanzar(31_000);
      } else {
        expect(porEnviar.length + servidor.ventas().length).toBeGreaterThan(0);
        await vuelveLaSenal();
      }
      expect(servidor.ventas()).toMatchObject([{ total: 1700, marcas: [] }]);
      expect(servidor.cuentas()).toMatchObject([{ cliente_id: CARMEN.id, cambio: 1700 }]);
      expect(ver()).toMatchObject({
        lineas: [], porEnviar: [], noAceptadas: [], ultima: { total: 1700, vuelto: 0, fiado: true },
      });
      expect([guardado(app, CARMEN)!.deuda, deuda(CARMEN)]).toEqual([2950, 2950]);
      if (operaciones === PASOS - 1) {
        // Con todas las operaciones llegó a terminar: no faltan puntos donde morir.
        expect(typeof resultado).toBe('object');
        expect(sobraron).toBeGreaterThan(0);
      }
    });
  });
});
