// CA-5 (spec 023) · el dueño usa todo en un celular, sale y entra María: ni los archivos, ni el almacén, ni la
// memoria, ni la pantalla tienen un costo, un gasto, una compra, un código o el token del dueño. Y si ella entra
// sin que él salga, la sesión de él se cierra (contrato/valores.md, «Salir»).
//
// Los montos y nombres son raros a propósito: no pueden salir de otra cosa.
import { router } from 'expo-router';
import { act } from 'expo-router/testing-library';

import {
  almacen,
  almacenado,
  avanzar,
  BODEGA,
  escribir,
  expuestoEnAlgunLado,
  fallas,
  irAIngreso,
  llenarIngreso,
  llenarRegistro,
  OTRO_TOKEN,
  pasesGuardados,
  prepararCelular,
  TOKEN,
  tocar,
} from '../acceso/tests/apoyo';
import { TEXTO_021 } from '../acceso/tests/pin-olvidado';
import { TERMINA_PRONTO } from '../acceso/tests/plan';
import { conHoy } from '../acceso/tests/resumen';
import { EL_28, LOS_VENDEDORES, MARIA } from '../acceso/tests/vendedores';
import { rastrosDe } from '../clientes/tests/clientes';
import { cerrarApp, delDuenoEnElCelular, enElArchivo } from '../productos/tests/catalogo';
import { enviar, escribirCuanto } from '../productos/tests/stock';
import { recibido } from '../tests/expo-sqlite';
import { noDice } from '../ventas/tests/anular';
import { colaDe, escribirVentasDeLa006 } from '../ventas/tests/archivos';
import { unaMarcada } from '../ventas/tests/marcadas';
import { arrancar, cerrar, elegir, leido, pulsar, reiniciar, seLee } from '../ventas/tests/pantallas';
import { GASEOSA, irA, LECHE, TIENDA_POR_KILO } from '../ventas/tests/ventas';
import {
  abrirComoDueno,
  clavesCon,
  CODIGO,
  llenarVendedor,
  mensajeAlVendedor,
  salidas,
  type Servidor,
  T,
} from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: Servidor;
beforeEach(() => {
  jest.useFakeTimers();
  irA(EL_28);
  servidor = prepararCelular();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const PROVEEDOR = 'Distribuidora Zafiro';
const GASTO = 'Luz de Topacio';
/** En céntimos y como se leen: lo pagado, el costo de cada una, la ganancia, el gasto y la compra. */
const MONTOS = [987654, 123457, 87654, 76543, 6543];
const LEIDOS = ['9876.54', '1234.57', '876.54', '765.43', '65.43', 'Zafiro', 'Topacio'];

const ir = async (ruta: string) => {
  await act(() => router.navigate(ruta));
  await avanzar(500);
};

/** Nada de eso en lo guardado, ni en todo lo que alguna vez se le pidió guardar al celular. */
function nadaGuardado() {
  expect(delDuenoEnElCelular([...MONTOS, ...LEIDOS, CODIGO, '1234 5678 9012'])).toEqual([]);
  expect(rastrosDe(...LEIDOS, ...MONTOS.map(String), CODIGO, '1234 5678 9012')).toEqual([]);
}
const nadaALaVista = () => {
  for (const dato of [...LEIDOS, CODIGO]) expect(expuestoEnAlgunLado(dato)).toEqual([]);
};

beforeEach(() => {
  servidor.vendedores = LOS_VENDEDORES;
  servidor.productos = TIENDA_POR_KILO;
  const resumen = conHoy({}, 87654);
  servidor.resumen = { ...resumen, de_hoy: { ...resumen.de_hoy, gastos: 76543 } };
  servidor.suscripcion = TERMINA_PRONTO;
  servidor.marcadas = [unaMarcada(1)];
  servidor.comprasDelDueno = [
    {
      id: MARIA.id, producto_id: LECHE.id, nombre: LECHE.nombre, se_vende_por: 'unidad',
      cantidad: 8, pagado: 123457, proveedor: PROVEEDOR, dia: '2026-12-27',
    },
  ];
});

/** El dueño, por todas sus pantallas: ve, escribe y deja algo a medias en cada una. */
async function elDuenoUsaTodo() {
  const app = await abrirComoDueno(servidor, { ruta: '/inicio' });
  await seLee('Hoy vendiste');
  await ir(`/llegada/${LECHE.id}`);
  await escribirCuanto('8');
  await escribir('¿Cuánto pagaste por todo? (opcional)', '9876.54');
  await escribir('¿A quién le compraste? (opcional)', PROVEEDOR);
  await enviar();
  await ir(`/producto/${LECHE.id}`);
  // 9876.54 entre 8 son 1234.57.
  await seLee('S/ 1234.57', 'te cuesta');
  await ir(`/editar/${LECHE.id}`);
  await escribir('Te costó', '876.54');
  await ir('/resumen');
  await seLee('S/ 876.54', 'ganancia');
  await ir('/gastos');
  await pulsar('Anotar gasto');
  await escribir('¿En qué gastaste?', GASTO);
  await escribir('¿Cuánto?', '65.43');
  await pulsar(/^Anotar gasto de S\//);
  await avanzar(500);
  await seLee(GASTO, 'S/ 65.43');
  await elegir(/^Compras$/);
  await avanzar(500);
  await seLee(PROVEEDOR);
  await ir('/marcadas');
  await ir('/mi-plan');
  await ir('/celulares');
  await ir('/vendedores/nuevo');
  await llenarVendedor({ nombre: 'Ana', celular: '900000005' });
  await pulsar(T.crearCodigo);
  await seLee(T.codigo);
  await pulsar(T.listo);
  return app;
}

const DEL_DUENO = [
  '/inicio', '/resumen', '/gastos', '/marcadas', '/mi-plan', '/celulares', '/vendedores',
  `/vendedores/${MARIA.id}`, `/producto/${LECHE.id}`, `/editar/${LECHE.id}`, `/llegada/${LECHE.id}`,
  '/producto/nuevo', '/ajustes', '/ventas',
];

/** María recorre todo, también lo que no es suyo. Sin internet se ve lo que quede en memoria. */
async function mariaMiraTodo(cortado: boolean) {
  servidor.pedidos.splice(0);
  servidor.cortado = cortado;
  await avanzar(1000);
  for (const ruta of DEL_DUENO) {
    await ir(ruta);
    nadaALaVista();
    noDice('Maximiliano', 'Rosa', 'te cuesta', 'ganancia');
  }
  expect(servidor.delDueno()).toEqual([]);
}

/** Pasan por muchas pantallas: en una máquina ocupada, los 15 segundos de siempre no alcanzan. */
const LARGA_MS = 120_000;
const SENAL = [
  ['con internet', false],
  ['sin internet', true],
] as const;

async function entraMaria() {
  await llenarIngreso(MARIA.celular, '135790');
  await tocar('Ingresar');
  await avanzar(1000);
}

describe('el dueño usa todo, sale y entra María', () => {
  it.each(SENAL)(
    'ni en los archivos, ni en el almacén, ni en la memoria, ni en la pantalla: %s',
    async (_, cortado) => {
      const app = await elDuenoUsaTodo();
      nadaGuardado();
      await ir('/ajustes');
      await pulsar('Salir');
      await avanzar(1000);
      expect(app.getPathname()).toBe('/');
      nadaGuardado();
      nadaALaVista();
      // El celular sí guardaba lo de todos: el catálogo.
      expect(recibido.join()).toContain(LECHE.nombre);

      await tocar('Ya tengo cuenta');
      await entraMaria();
      expect(app.getPathname()).toBe('/inicio');
      await mariaMiraTodo(cortado);
      nadaGuardado();
      expect(enElArchivo()).toContain(LECHE.nombre);
    },
    LARGA_MS,
  );

  it('el token del dueño queda solo en su pase, que es con lo que saldrían sus ventas', async () => {
    almacen.set('pases', JSON.stringify([['900000001', TOKEN, BODEGA.id]]));
    await abrirComoDueno(servidor, { ruta: '/ajustes' });
    await pulsar('Salir');
    await avanzar(1000);
    await tocar('Ya tengo cuenta');
    await entraMaria();
    expect(clavesCon(TOKEN)).toEqual(['pases']);
    expect(clavesCon(OTRO_TOKEN).sort()).toEqual(['pases', 'sesion']);
    expect(rastrosDe(TOKEN).filter((rastro) => !rastro.startsWith('pases'))).toEqual([]);
    expect(expuestoEnAlgunLado(TOKEN)).toEqual([]);
    // Después de entrar ella, la app no lo usa para nada: no hay ventas de él por enviar.
    servidor.pedidos.splice(0);
    await avanzar(61_000);
    expect(servidor.pedidos.filter((p) => p.autorizacion?.includes(TOKEN))).toEqual([]);
  });

  it.each(SENAL)(
    'se cierra la app sin salir, entra ella por un enlace y se abre otra vez: sigue siendo la de ella, %s',
    async (_, cortado) => {
      await elDuenoUsaTodo();
      await cerrar();
      const app = await arrancar(EL_28 + 60_000, '/ingreso');
      await entraMaria();
      expect(app.getPathname()).toBe('/inicio');
      nadaALaVista();
      await reiniciar(EL_28 + 120_000);
      await avanzar(1000);
      await mariaMiraTodo(cortado);
      nadaGuardado();
    },
    LARGA_MS,
  );
});

// ---------------------------------------------------------------- «Salir», sin tocar «Salir»

describe('alguien entra sin que el anterior saliera', () => {
  /** `[qué hace, dónde]`: al terminar, la sesión guardada es otra. */
  const COMO: [string, () => Promise<{ getPathname(): string }>][] = [
    [
      'ingresando',
      async () => {
        const app = await arrancar(EL_28, '/ingreso');
        await entraMaria();
        return app;
      },
    ],
    [
      'creando su PIN con un código',
      async () => {
        servidor.crearCodigo(MARIA.celular, CODIGO, EL_28);
        const app = await arrancar(EL_28, '/crear-pin');
        await escribir(TEXTO_021.celular, MARIA.celular);
        await escribir(TEXTO_021.codigo, mensajeAlVendedor());
        await escribir(TEXTO_021.pin, '135790');
        await escribir(TEXTO_021.repite, '135790');
        await pulsar(TEXTO_021.boton);
        await avanzar(1000);
        return app;
      },
    ],
    [
      'registrando otra bodega',
      async () => {
        servidor.responder('registrar_bodega', {
          status: 201,
          cuerpo: { token: OTRO_TOKEN, bodega: BODEGA, rol: 'dueno' },
        });
        const app = await arrancar(EL_28, '/registro');
        await llenarRegistro();
        await pulsar('Crear mi bodega');
        await avanzar(1000);
        return app;
      },
    ],
  ];
  const conLaDelDueno = async (entrar: (typeof COMO)[number][1]) => {
    almacen.set('dispositivo', MARIA.id);
    almacen.set('sesion', JSON.stringify({ token: TOKEN, bodega: BODEGA, rol: 'dueno' }));
    almacen.set('pases', JSON.stringify([['900000001', TOKEN, BODEGA.id]]));
    return entrar();
  };
  const laDeAhora = () => (JSON.parse(almacen.get('sesion')!) as { token: string }).token;

  it.each(COMO)('%s: la de él se cierra, una vez y sin `todas`', async (_, entrar) => {
    const app = await conLaDelDueno(entrar);
    expect(app.getPathname()).toBe('/inicio');
    expect(laDeAhora()).not.toBe(TOKEN);
    expect(salidas(servidor)).toEqual([[TOKEN, null]]);
    // Su pase queda: con él saldrían sus ventas.
    expect(pasesGuardados()).toContainEqual(['900000001', TOKEN, BODEGA.id]);
    await avanzar(61_000);
    expect(salidas(servidor)).toHaveLength(1);
  });

  it.each(COMO)('%s: no espera la respuesta, y si falla no dice nada', async (_, entrar) => {
    for (const respuesta of ['colgado', 'sin_conexion'] as const) {
      servidor.responder('salir', respuesta);
      const app = await conLaDelDueno(entrar);
      expect(app.getPathname()).toBe('/inicio');
      expect(leido()).not.toMatch(/No hay conexión|no pudo/);
      await avanzar(15_000);
      expect(app.getPathname()).toBe('/inicio');
      expect(leido()).not.toMatch(/No hay conexión|no pudo/);
      expect(salidas(servidor)).toEqual([[TOKEN, null]]);
      await cerrar();
      servidor.pedidos.splice(0);
      servidor.crearCodigo(MARIA.celular, CODIGO, EL_28);
    }
  });

  it.each(COMO)('%s, y no había nadie: no se cierra nada', async (_, entrar) => {
    await entrar();
    await avanzar(61_000);
    expect(salidas(servidor)).toEqual([]);
  });

  it.each(COMO)(
    '%s, y el celular no puede guardar la sesión: se cierra la recién abierta, y la de él sigue',
    async (_, entrar) => {
      fallas.guardar.add('sesion');
      const app = await conLaDelDueno(entrar);
      await seLee('Tu celular no pudo guardar los datos. Prueba de nuevo.');
      expect(app.getPathname()).not.toBe('/inicio');
      expect(laDeAhora()).toBe(TOKEN);
      const [[suyo, todas] = [], ...otras] = salidas(servidor);
      expect({ suyo, todas, otras }).toEqual({
        suyo: expect.stringMatching(/^[0-9a-f]{64}$/) as string,
        todas: null,
        otras: [],
      });
      expect(suyo).not.toBe(TOKEN);
      // Ni se le pidió guardarla en otro sitio.
      expect(almacenado.join()).not.toContain(String(suyo));
    },
  );

  it('las ventas de él por enviar salen igual, y a María no se le cuentan', async () => {
    const cola = colaDe(3, GASEOSA, EL_28);
    cola.forEach(({ id }) => servidor.trabadas.add(id));
    await conLaDelDueno(async () => {
      escribirVentasDeLa006({ cola });
      return COMO[0]![1]();
    });
    servidor.trabadas.clear();
    await avanzar(61_000);
    expect(servidor.ventas()).toHaveLength(3);
    expect(servidor.enviadas().length).toBeGreaterThanOrEqual(3);
  });
});

it('un ingreso que llega tarde se descarta cerrando solo ese', async () => {
  const soltar = servidor.retener('ingresar');
  await irAIngreso();
  await llenarIngreso(MARIA.celular, '135790');
  await pulsar('Ingresar');
  await pulsar('Volver');
  await tocar('Empezar');
  servidor.responder('registrar_bodega', {
    status: 201,
    cuerpo: { token: '7a'.repeat(32), bodega: BODEGA, rol: 'dueno' },
  });
  await llenarRegistro();
  await pulsar('Crear mi bodega');
  await avanzar(1000);
  soltar({ status: 201, cuerpo: { token: OTRO_TOKEN, bodega: BODEGA, rol: 'vendedor' } });
  await avanzar(1000);
  expect(salidas(servidor)).toEqual([[OTRO_TOKEN, null]]);
  expect(clavesCon(OTRO_TOKEN)).toEqual([]);
  // Quedó como dueño: no se le pega el rol del que llegó tarde.
  await pulsar('Ajustes');
  await seLee('Mi plan', T.titulo);
});

it.each(['dueno', 'vendedor'] as const)('«Salir» cierra todas las de este celular: %s', async (rol) => {
  servidor.esVendedor = rol === 'vendedor';
  const app = await abrirComoDueno(servidor, { ruta: '/ajustes', rol });
  await pulsar('Salir');
  await avanzar(1000);
  expect(app.getPathname()).toBe('/');
  expect(salidas(servidor)).toEqual([[TOKEN, 'si']]);
});
