// CA-16 (spec 023) · lo que no ve un vendedor: una fila por pantalla y por enlace (contrato/valores.md, «Lo que
// no ve un vendedor»; docs/diseno 10i, 11i, 12e, 16d y 18h). Su app no pide ninguna ruta de `/v1/dueno/`: lo
// comprueba el `afterEach`, en todas las pruebas de este archivo. Lo que guarda sin costo, en
// `guarda-sin-costo.test.tsx`; lo que queda en el celular, en `mismo-celular.test.tsx`.
import { readdirSync } from 'node:fs';
import path from 'node:path';

import { StyleSheet } from 'react-native';
import type { TestInstance } from 'test-renderer';

import {
  almacen,
  avanzar,
  BODEGA,
  DISPOSITIVO,
  llenarIngreso,
  MENSAJE,
  nombresTocables,
  prepararCelular,
  TOKEN,
  tocar,
  volverDelFondo,
} from '../acceso/tests/apoyo';
import { EN_GRACIA, RECIEN_BASICO, TERMINA_PRONTO, VENCIDA } from '../acceso/tests/plan';
import { elMartes } from '../acceso/tests/resumen';
import { EL_28, LOS_VENDEDORES, MARIA } from '../acceso/tests/vendedores';
import { CARMEN, JULIO } from '../clientes/tests/clientes';
import { T as PLAN, UN_AVISO } from '../plan/tests/apoyo';
import { cerrarApp } from '../productos/tests/catalogo';
import { laPantalla, nombreLeido, seLeen } from '../productos/tests/stock';
import { hasta, hayBoton, noDice } from '../ventas/tests/anular';
import { yaVendida } from '../ventas/tests/hechas';
import { TEXTO_014, unaMarcada } from '../ventas/tests/marcadas';
import {
  arrancar,
  boton,
  botones,
  confirmar,
  elegir,
  HUEVO,
  irACobrar,
  leido,
  pulsar,
  seLee,
  vender,
} from '../ventas/tests/pantallas';
import { fiadoA, irA, LECHE, PAPA_3, TIENDA_POR_KILO, YAPE } from '../ventas/tests/ventas';
import { abrirComoDueno, abrirComoVendedor, type Servidor, T } from './tests/apoyo';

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

/** Ninguna ruta de `/v1/dueno/`, en ningún momento de la prueba. */
afterEach(() => expect(servidor.delDueno()).toEqual([]));

const LISTA = [...TIENDA_POR_KILO, HUEVO];
const PAGO = /^Pagó en efectivo/;
/** Todo lo que un dueño vería en esta bodega: costos, gastos, marcadas, celulares y un plan por terminar. */
beforeEach(() => {
  servidor.vendedores = LOS_VENDEDORES;
  servidor.productos = LISTA;
  servidor.ponerCosto(LECHE.id, 380, 1);
  servidor.ponerCosto(PAPA_3.id, 200, 1000);
  servidor.resumen = elMartes();
  servidor.suscripcion = TERMINA_PRONTO;
  servidor.marcadas = [1, 2].map((n) => unaMarcada(n));
  servidor.clientes = [CARMEN, JULIO];
  servidor.gastos = [{ id: MARIA.id, concepto: 'Luz inventada', monto: 4321, fecha: '2026-12-20' }];
});

const DE_COSTOS = /cuesta|costó|costo|gana(s|r|ncia|ste)|pierdes (?!o cambias)|pérdida|pagaste|compraste|[Gg]asto|S\/\s3\.80|S\/\s14\.25/;
/** «Gastos y compras» puede ser el título de la pantalla que dice que es del dueño. */
const sinCostos = () =>
  expect(leido().replace('Gastos y compras', '').match(DE_COSTOS)).toBeNull();
const abrir = (ruta?: string) => abrirComoVendedor(servidor, ruta);

// ---------------------------------------------------------------- pantalla por pantalla

describe('«Inicio»', () => {
  it.each([
    ['le quedan 5 días', TERMINA_PRONTO],
    ['en gracia', EN_GRACIA],
    ['recién cambiado', RECIEN_BASICO],
  ])('sin «Ventas por revisar» ni avisos del plan: %s', async (_, suscripcion) => {
    servidor.suscripcion = suscripcion;
    await abrir();
    await seLee('Hoy vendiste', 'S/ 57.50');
    expect(botones(UN_AVISO).map(nombreLeido)).toEqual([]);
    noDice(TEXTO_014.porRevisar(2), 'por revisar', 'Toca para ver tu plan');
    sinCostos();
  });

  it('una hora después, y al volver del fondo, tampoco los pide', async () => {
    await abrir();
    await avanzar(120_000);
    await volverDelFondo(3600);
    await avanzar(120_000);
    await seLee('Hoy vendiste');
    noDice('por revisar');
  });
});

describe('la tarjeta de «Solo ver»', () => {
  const bien = () => {
    // Desde la primera vez que sale: ni un instante con lo del dueño.
    noDice(PLAN.duenoSinFecha, 'Tu plan', PLAN.verMiPlan, 'febrero');
    return leido().includes(PLAN.titulo);
  };

  it.each(['/inicio', '/escanear'])('en %s, desde que se pinta', async (ruta) => {
    servidor.vence(VENCIDA);
    almacen.set('dispositivo', DISPOSITIVO);
    almacen.set('sesion', JSON.stringify({ token: TOKEN, bodega: BODEGA, rol: 'vendedor' }));
    servidor.esVendedor = true;
    await arrancar(EL_28, ruta);
    await hasta(bien);
    await seLee(PLAN.titulo, PLAN.noEsDueno);
    for (let i = 0; i < 100; i += 1) {
      await avanzar(10);
      expect(bien()).toBe(true);
    }
    expect([hayBoton(PLAN.verMiPlan), hayBoton(PLAN.probar)]).toEqual([false, true]);
  });

  it('desde el ingreso: María entra a una bodega que ya venció', async () => {
    servidor.vence(VENCIDA);
    const app = await arrancar(EL_28);
    await tocar('Ya tengo cuenta');
    await llenarIngreso(MARIA.celular, '135790');
    await tocar('Ingresar');
    await hasta(() => app.getPathname() === '/inicio' && bien());
    await seLee(PLAN.titulo, PLAN.noEsDueno);
    await avanzar(1000);
    expect(bien()).toBe(true);
  });

  it('«Probar de nuevo» sigue sirviendo', async () => {
    servidor.vence(VENCIDA);
    await abrir();
    await pulsar(PLAN.probar);
    await seLee(PLAN.noEsDueno, PLAN.todaviaNo);
    servidor.activan(TERMINA_PRONTO);
    await pulsar(PLAN.probar);
    noDice(PLAN.titulo);
    expect(botones(/^Agregar Huevo/)).toHaveLength(1);
  });
});

describe('«Detalle del producto»', () => {
  const estiloDe = (e: TestInstance) =>
    (StyleSheet.flatten(e.props.style as never) ?? {}) as Record<string, unknown>;
  /** Cuántos cuadros hay en la fila del stock: con uno solo ocupa todo el ancho. */
  function cuadrosJuntoAl(rotulo: string): number {
    const pantalla = laPantalla();
    const todos: TestInstance[] = [];
    const andar = (e: TestInstance) => {
      todos.push(e);
      for (const h of e.children) if (typeof h !== 'string') andar(h);
    };
    andar(pantalla);
    const texto = todos.find((e) => e.type === 'Text' && nombreLeido(e) === rotulo)!;
    for (let e: TestInstance | null = texto.parent; e && e !== pantalla; e = e.parent) {
      if (estiloDe(e).flexDirection === 'row') return e.children.length;
    }
    return 1;
  }

  it.each([
    ['con costo', LECHE, '24', 'en stock'],
    ['sin costo', HUEVO, '—', 'sin contar'],
    ['por kilo', PAPA_3, '3 kg', 'en stock'],
  ])('%s: solo el cuadro del stock, a todo lo ancho', async (_, producto, cuanto, rotulo) => {
    await abrir(`/producto/${producto.id}`);
    await seLeen(cuanto, rotulo);
    expect(cuadrosJuntoAl(rotulo)).toBe(1);
    sinCostos();
    // Lo demás sigue.
    await boton('Editar producto');
    await boton('Llegó más');
    await boton(producto.contado ? 'Corregir' : 'Contar');
    await boton('Imprimir etiqueta');
  });

  it('sin internet tampoco dice que hace falta para ver el costo', async () => {
    await abrir(`/producto/${LECHE.id}`);
    servidor.cortado = true;
    await avanzar(61_000);
    await seLeen('24', 'en stock');
    sinCostos();
  });

  it('con el stock bajo cero, la nota de siempre', async () => {
    servidor.productos = [{ ...LECHE, stock: -2 }];
    await abrir(`/producto/${LECHE.id}`);
    await seLeen('2', 'faltan registrar');
    await seLee('Vendiste más de lo que tenías anotado.');
    sinCostos();
  });
});

it.each([
  ['«Producto nuevo»', '/producto/nuevo', 'Precio de venta'],
  ['«Editar»', `/editar/${LECHE.id}`, 'Precio de venta'],
  ['«Llegó mercadería»', `/llegada/${LECHE.id}`, '¿Cuánto llegó?'],
])('%s: sin nada de lo que cuesta', async (_, ruta, seVe) => {
  await abrir(ruta);
  await seLee(seVe);
  sinCostos();
  // Tampoco con el precio escrito, que es cuando se dice lo que se gana.
  await avanzar(1000);
  sinCostos();
});

describe('«Resumen»', () => {
  it.each(['Hoy', '7 días', 'Este mes'])('%s: lo vendido y el efectivo; ni ganancia, ni gastos, ni que falta un costo', async (periodo) => {
    await abrir('/resumen');
    await seLee('S/ 57.50', 'ventas', 'en efectivo');
    await elegir(new RegExp(`^${periodo}$`));
    await seLee('Lo que más vendiste', 'Para cuadrar tu caja');
    sinCostos();
    expect(servidor.resumenes()).toEqual(['ver_resumen']);
  });

  it('desde el primer instante, y sin internet', async () => {
    servidor.cortado = true;
    await abrir('/resumen');
    sinCostos();
    servidor.cortado = false;
    await avanzar(61_000);
    await seLee('S/ 57.50');
    sinCostos();
    expect(new Set(servidor.resumenes())).toEqual(new Set(['ver_resumen']));
  });
});

it('«Ventas»: sin la fila «Ventas por revisar»', async () => {
  yaVendida(servidor, 9, 450, [[LECHE, 1]], { hora: EL_28 - 60_000 });
  await abrir('/ventas');
  await seLee('Ventas', 'S/ 4.50');
  noDice('por revisar', TEXTO_014.titulo);
  sinCostos();
});

describe('«Cuenta» y «Pago»', () => {
  const conUnPago = () => servidor.otroCelularPaga(CARMEN.id, 1000, 'efectivo', EL_28 - 3_600_000);

  it('sin el lápiz; registrar un pago y recordarle siguen', async () => {
    await abrir(`/cuenta/${CARMEN.id}`);
    await seLee('Sra. Carmen');
    expect(botones(/Corregir/).map(nombreLeido)).toEqual([]);
    await boton('Registrar pago');
    await boton('Recordar por WhatsApp');
  });

  it.each([
    ['con internet', false],
    ['sin internet', true],
  ])('la hoja del pago dice cuánto y cuándo, sin «Anular pago»: %s', async (_, cortado) => {
    conUnPago();
    await abrir(`/cuenta/${CARMEN.id}`);
    servidor.cortado = cortado;
    await avanzar(31_000);
    await pulsar(PAGO);
    await seLee('S/ 10.00', 'En efectivo');
    noDice('Anular pago', 'para anular');
    await pulsar('Cerrar');
  });

  it('en «Solo ver», la hoja no explica por qué está apagado un botón que no hay', async () => {
    conUnPago();
    servidor.vence(VENCIDA);
    await abrir(`/cuenta/${CARMEN.id}`);
    await pulsar(PAGO);
    const { children } = laPantalla();
    expect(children.length).toBeGreaterThan(0);
    noDice('Anular pago');
    // La de «Registrar pago», detrás, sigue: una vez.
    expect(leido().split(PLAN.noSeAnota).length - 1).toBe(1);
  });
});

it('«Ajustes»: sin «Vendedores», «Celulares con tu cuenta» ni «Mi plan»; lo demás sigue', async () => {
  await abrir('/ajustes');
  await seLee('Bodega inventada', 'Cambiar mi PIN');
  expect(nombresTocables().sort()).toEqual([
    'Cambiar mi PIN', 'Nombres automáticos', 'ODbL', 'Open Food Facts', 'Salir', 'Tamaño de etiquetas',
    'Tiquetera', 'Volver',
  ]);
  sinCostos();
});

// ---------------------------------------------------------------- por un enlace

describe('una pantalla del dueño, por un enlace', () => {
  const DEL_DUENO: [string, string][] = [
    ['Vendedores', '/vendedores'],
    ['Agregar vendedor', '/vendedores/nuevo'],
    ['un vendedor', `/vendedores/${MARIA.id}`],
    ['Celulares con tu cuenta', '/celulares'],
    ['Mi plan', '/mi-plan'],
    ['Gastos y compras', '/gastos'],
    ['Ventas por revisar', '/marcadas'],
    ['Corregir cliente', `/cliente/${CARMEN.id}`],
  ];

  it.each(DEL_DUENO)('%s: el mensaje del servidor y «Volver», sin «Probar de nuevo»', async (_, ruta) => {
    const app = await abrir(ruta);
    await seLee(MENSAJE.soloDueno);
    expect(nombresTocables()).toEqual(['Volver']);
    noDice(
      'María', '900 000 002', 'Samsung', 'Negocio', 'Luz inventada', 'S/ 43.21', 'Leche Gloria', '987 654 321',
    );
    await avanzar(120_000);
    await seLee(MENSAJE.soloDueno);
    expect(nombresTocables()).toEqual(['Volver']);
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/inicio');
  });

  it.each(DEL_DUENO)('%s sin internet: lo mismo, y no que se conecte', async (_, ruta) => {
    servidor.cortado = true;
    await abrir(ruta);
    await seLee(MENSAJE.soloDueno);
    noDice('internet', 'conexión');
    expect(nombresTocables()).toEqual(['Volver']);
  });
});

// ---------------------------------------------------------------- todas

/** Cada archivo de `app/src/app/` y su enlace. Una pantalla nueva hace fallar la primera prueba. */
const PANTALLAS: Record<string, string | null> = {
  'ajustes.tsx': '/ajustes',
  'avisos.tsx': '/avisos',
  'cambiar-pin.tsx': '/cambiar-pin',
  'celulares.tsx': '/celulares',
  'cliente/[id].tsx': `/cliente/${CARMEN.id}`,
  'cliente/nuevo.tsx': '/cliente/nuevo',
  'cobrar.tsx': '/cobrar',
  'corregir/[id].tsx': `/corregir/${LECHE.id}`,
  'crear-pin.tsx': '/crear-pin',
  'cuenta/[id].tsx': `/cuenta/${CARMEN.id}`,
  'editar/[id].tsx': `/editar/${LECHE.id}`,
  'escanear.tsx': '/escanear',
  'etiquetas.tsx': '/etiquetas',
  'fiados.tsx': '/fiados',
  'foto.tsx': '/foto',
  'gastos.tsx': '/gastos',
  'index.tsx': '/',
  'ingreso.tsx': '/ingreso',
  'inicio.tsx': '/inicio',
  'llegada/[id].tsx': `/llegada/${LECHE.id}`,
  'marcadas.tsx': '/marcadas',
  'mi-plan.tsx': '/mi-plan',
  'pagar/[cliente].tsx': `/pagar/${CARMEN.id}`,
  'pin-olvidado.tsx': '/pin-olvidado',
  'por-enviar.tsx': '/por-enviar',
  'producto/[id].tsx': `/producto/${LECHE.id}`,
  'producto/nuevo.tsx': '/producto/nuevo',
  'productos.tsx': '/productos',
  'registro.tsx': '/registro',
  'resumen.tsx': '/resumen',
  'tiquetera.tsx': '/tiquetera',
  'vendedores/[id].tsx': `/vendedores/${MARIA.id}`,
  'vendedores/index.tsx': '/vendedores',
  'vendedores/nuevo.tsx': '/vendedores/nuevo',
  'venta-lista.tsx': '/venta-lista',
  'venta.tsx': '/venta',
  'ventas/[id].tsx': '/ventas/00000000-0000-4000-a000-000000000009',
  'ventas/index.tsx': '/ventas',
};

describe('todas las pantallas de la app, abiertas por un vendedor', () => {
  it('no falta ninguna en la lista', () => {
    const raiz = path.join(process.cwd(), 'src/app');
    const hay = readdirSync(raiz, { recursive: true, withFileTypes: true })
      .filter((e) => e.isFile() && !e.name.startsWith('_') && !/\.test\./.test(e.name))
      .map((e) => path.relative(raiz, path.join(e.parentPath, e.name)));
    expect(hay.filter((archivo) => !(archivo in PANTALLAS))).toEqual([]);
  });

  it.each(Object.entries(PANTALLAS))('%s no pide nada del dueño ni enseña un costo', async (_, ruta) => {
    yaVendida(servidor, 9, 450, [[LECHE, 1]], { hora: EL_28 - 60_000 });
    await abrir(ruta!);
    await avanzar(61_000);
    await volverDelFondo(120);
    sinCostos();
    // `afterEach` mira los pedidos.
    expect(leido()).not.toBe('');
  });
});

it('un día de María: vende, fía, cobra un fiado, anula y corrige el stock', async () => {
  await abrir();
  await vender([LECHE, 2]);
  await irACobrar();
  await confirmar();
  await pulsar('Volver al inicio');
  yaVendida(servidor, 9, 450, [[LECHE, 1]], { hora: EL_28 - 60_000, pago: YAPE });
  yaVendida(servidor, 8, 450, [[LECHE, 1]], { hora: EL_28 - 60_000, pago: fiadoA(CARMEN) });
  await pulsar('Productos');
  await pulsar('Fiados');
  await pulsar(/^Sra\. Carmen/);
  await pulsar('Registrar pago');
  await pulsar(/^Todo: S\//);
  await pulsar(/^Anotar pago de S\//);
  await avanzar(1000);
  expect(servidor.cuentas(CARMEN.id).some((m) => m.tipo === 'pago')).toBe(true);
  await avanzar(61_000);
  sinCostos();
  expect(servidor.ventas()).toHaveLength(3);
});

// ---------------------------------------------------------------- otra sesión

// Con estas la app sí pide: el dueño no pierde nada.
describe('una sesión guardada sin `rol`, de antes de que hubiera vendedores', () => {
  /** Los de aquí sí son del dueño: se comprueban en la prueba y no en el `afterEach`. */
  const pidio = () => servidor.pedidos.splice(0).map((p) => p.ruta).filter((r) => r.startsWith('/v1/dueno/'));

  it.each<[string, string, string[]]>([
    ['«Inicio»', '/inicio', [TEXTO_014.porRevisar(2), 'Tu plan termina el 6 de febrero.']],
    ['el detalle', `/producto/${LECHE.id}`, ['S/ 3.80', 'te cuesta', 'S/ 0.70', 'ganas c/u']],
    ['«Resumen»', '/resumen', ['S/ 14.25', 'ganancia', 'Gastos']],
    ['«Ajustes»', '/ajustes', ['Mi plan', 'Vendedores', '2 con acceso', 'Celulares con tu cuenta']],
    ['«Gastos»', '/gastos', ['Luz inventada', 'S/ 43.21']],
    ['«Vendedores»', '/vendedores', ['María', T.uso]],
  ])('%s: todo lo del dueño', async (_, ruta, seVe) => {
    await abrirComoDueno(servidor, { ruta, rol: null });
    await avanzar(500);
    await seLee(...seVe);
    noDice(MENSAJE.soloDueno);
    expect(pidio().length).toBeGreaterThan(0);
  });

  it('en «Solo ver», la tarjeta del dueño', async () => {
    servidor.vence(VENCIDA);
    await abrirComoDueno(servidor, { ruta: '/inicio', rol: null });
    await seLee(PLAN.titulo, PLAN.dueno, PLAN.verMiPlan);
    noDice(PLAN.noEsDueno);
    expect(pidio().length).toBeGreaterThan(0);
  });
});

// Ante la duda no se enseña nada del dueño: vale como `vendedor`. Lo que se pide, en el `afterEach`.
describe('una sesión con un `rol` que la app no conoce', () => {
  async function comoCajero(ruta: string) {
    almacen.set('dispositivo', DISPOSITIVO);
    almacen.set('sesion', JSON.stringify({ token: TOKEN, bodega: BODEGA, rol: 'cajero' }));
    const app = await arrancar(EL_28, ruta);
    await avanzar(2000);
    expect(app.getPathname()).toBe(ruta);
    expect(almacen.has('sesion')).toBe(true);
    return app;
  }

  it.each([
    ['/inicio', 'Hoy vendiste'],
    [`/producto/${LECHE.id}`, 'en stock'],
    [`/editar/${LECHE.id}`, 'Precio de venta'],
    [`/llegada/${LECHE.id}`, '¿Cuánto llegó?'],
    ['/resumen', 'Para cuadrar tu caja'],
    ['/ajustes', 'Cambiar mi PIN'],
  ])('%s: como un vendedor, sin nada del dueño', async (ruta, seVe) => {
    await comoCajero(ruta);
    await seLee(seVe);
    sinCostos();
    noDice('por revisar', 'febrero', 'Mi plan', T.titulo, 'Celulares con tu cuenta');
  });

  it.each(['/vendedores', '/gastos', '/mi-plan', '/celulares', '/marcadas'])(
    '%s por un enlace: que eso es del dueño',
    async (ruta) => {
      await comoCajero(ruta);
      await seLee(MENSAJE.soloDueno);
      expect(nombresTocables()).toEqual(['Volver']);
    },
  );

  it('en «Solo ver», la tarjeta de quien no es el dueño', async () => {
    servidor.vence(VENCIDA);
    await comoCajero('/inicio');
    await seLee(PLAN.titulo, PLAN.noEsDueno);
    expect(hayBoton(PLAN.verMiPlan)).toBe(false);
  });

  it('puede vender', async () => {
    await comoCajero('/inicio');
    await vender([LECHE, 1]);
    await irACobrar();
    await confirmar();
    expect(servidor.ventas()).toHaveLength(1);
  });
});
