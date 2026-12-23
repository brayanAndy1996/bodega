// Ataques a lo que va por peso, por monto y «Otro monto» (spec 008, tarea A1). Lo que se lee, lo
// que se cobra, lo que se guarda y lo que se envía tienen que ser lo mismo, aunque la app muera, el
// archivo venga de otra versión o alguien toque dos cosas a la vez. Sin pantallas. El stock que se
// ve está en `adversarial-kilo-stock.test.ts`.
import type { Pago, Producto, SesionAbierta } from '@mi-bodega/cliente';
import { readFileSync, writeFileSync } from 'node:fs';
import { DatabaseSync } from 'node:sqlite';

import { avanzar, prepararCelular, type Respuesta } from '../acceso/tests/apoyo';
import { calcular, gramosDeMonto, importeDePeso } from '../acceso/tests/ventas';
import {
  centimos,
  cuentaDe,
  escribirCantidad,
  gramos,
  leerPeso,
  lineaPorMonto,
  lineaPorPeso,
} from '../calculo';
import { AJENA, correr, ensuciarArchivo, SESION } from '../productos/tests/catalogo';
import { HORA, SEGUNDO } from '../productos/tests/conexion';
import { falla } from '../tests/expo-sqlite';
import {
  type EnCola,
  escribirVentasDeLa006,
  filasDeCola,
  idDeVenta,
  textosGuardados,
  ventaDeLa008,
  ventaGuardada,
} from './tests/archivos';
import {
  encender,
  encenderEntera,
  encenderSola,
  entrar,
  type Proceso,
  reencender,
} from './tests/proceso';
import {
  AZAFRAN,
  comoSeGuardan,
  comoViajan,
  COMPRA,
  confirmada,
  efectivo,
  GASEOSA,
  irA,
  LECHE,
  lineaDeLa006,
  llevar,
  PAN,
  PAPA_3,
  type Pedida,
  pesa,
  por,
  QUESO,
  rutaDeVentas,
  terminar,
  TIENDA_POR_KILO,
  TRES_HORAS,
  YAPE,
} from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const AHORA = Date.parse('2026-12-22T15:42:00Z');

let servidor: ReturnType<typeof prepararCelular>;
let app: Proceso | undefined;
beforeEach(() => {
  jest.useFakeTimers();
  irA(AHORA);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
  app = undefined;
});
afterEach(async () => {
  falla.tras = null;
  falla.sinEspacio = false;
  falla.error = null;
  await correr();
  app?.matar();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const ver = () => app!.ventas.verVentas();
/** Azar repetible. */
const azar = (semilla: number) => () => {
  semilla = (semilla * 1_103_515_245 + 12_345) % 2_147_483_648;
  return semilla / 2_147_483_648;
};
/** Lo que «Cobrar» muestra por esa venta. */
const loQueSeVe = (ventas: Proceso['ventas'], medio: Pago['medio']) =>
  cuentaDe(ventas.importesDe(ventas.verVentas().lineas), medio).total;

// ---------------------------------------------------------------- leer y calcular

describe('lo escrito por peso, leído aparte', () => {
  /** valores.md, «Por peso: lo escrito», sin números con decimales en ningún paso. */
  function leidoAparte(texto: string): unknown {
    const limpio = texto.trim();
    if (limpio === '') return 'vacio';
    const partes = /^([0-9]+)(?:([.,])([0-9]{0,3}))?$/.exec(limpio);
    if (!partes) return 'forma';
    const [, entero, punto, decimales = ''] = partes;
    const escrito = BigInt(entero!);
    const enKilos = escrito * 1000n + BigInt(decimales.padEnd(3, '0'));
    const dentro = (g: bigint) => (g === 0n ? 'cero' : g > 999_999n ? 'alto' : Number(g));
    if (punto || escrito < 10n) return dentro(enKilos);
    if (escrito < 1000n) return { gramos: Number(escrito), kilos: Number(enKilos) };
    return dentro(escrito);
  }

  it('60 000 textos al azar: el mismo peso, o ninguno', () => {
    const sale = azar(8);
    const TECLAS = [...'0123456789', ...'0123456789', '.', ',', '.', ',', ' ', '-', '+', 'e', 'k', 'g', '٣', '５', '½', '\n', '\u00a0', '\u200b', "'"];
    const malos: unknown[] = [];
    const probar = (texto: string) => {
      const [dio, va] = [leerPeso(texto), leidoAparte(texto)];
      if (JSON.stringify(dio) !== JSON.stringify(va)) malos.push([texto, dio, va]);
    };
    for (let i = 0; i < 50_000; i += 1) {
      const largo = 1 + Math.floor(sale() * 8);
      // La mitad, solo con números y un punto: lo que de verdad se escribe.
      const hasta = i % 2 ? 24 : TECLAS.length;
      probar(Array.from({ length: largo }, () => TECLAS[Math.floor(sale() * hasta)]).join(''));
    }
    for (let i = 0; i < 10_000; i += 1) probar(String(i));
    for (const raro of ['0010', '0677', '00.5', '1e3', '1E3', '0x10', '١٢', 'Infinity', 'NaN', '1_000', '1 250', '1,250,000', '2.', ',5', '.', ',', '9'.repeat(30), '0'.repeat(30) + '5']) {
      probar(raro);
    }
    expect(malos.slice(0, 8)).toEqual([]);
  });

  it('cada peso que la app escribe se vuelve a leer igual, o se pregunta: nunca otro', () => {
    const malos: unknown[] = [];
    for (let g = 1; g <= 999_999; g += g < 20_000 ? 1 : 137) {
      const texto = escribirCantidad(g, 'kilo').replace(' kg', '');
      const leido = leerPeso(texto);
      const bien = typeof leido === 'object' ? leido.kilos === g : leido === g;
      if (!bien) malos.push([g, texto, leido]);
    }
    expect(malos.slice(0, 5)).toEqual([]);
  });
});

it('80 000 líneas a un gramo o un céntimo de la mitad y de cada tope: igual que con enteros grandes', () => {
  const sale = azar(1234);
  const malos: unknown[] = [];
  const peso = (g: number, precio: number) => {
    const importe = importeDePeso(g, precio);
    const va = g === 0 || importe === 0 ? 'cero' : g > 999_999 ? 'alto' : importe;
    const dio = lineaPorPeso(gramos(g), centimos(precio));
    if (dio !== va) malos.push(['peso', g, precio, dio, va]);
  };
  const monto = (m: number, precio: number) => {
    const pesan = gramosDeMonto(m, precio);
    const va = m === 0 ? 'cero' : m > 9_999_999 || pesan > 999_999 ? 'alto' : pesan;
    const dio = lineaPorMonto(centimos(m), centimos(precio));
    if (dio !== va) malos.push(['monto', m, precio, dio, va]);
  };
  for (let i = 0; i < 20_000; i += 1) {
    // Un precio de cualquier tamaño, de S/ 0.01 a S/ 99999.99.
    const precio = Math.max(1, Math.min(9_999_999, Math.floor(10 ** (sale() * 7))));
    // El peso donde el importe pasa por medio céntimo, y el monto donde los gramos pasan por medio.
    const k = Math.floor(sale() * Math.min(2_000_000, (999_999 * precio) / 1000));
    const g = Math.floor(((2 * k + 1) * 500) / precio);
    for (const d of [0, 1]) if (g + d <= 1_000_001) peso(g + d, precio);
    const deMitad = Math.floor(((2 * Math.floor(sale() * 1_000_000) + 1) * precio) / 2000);
    for (const d of [0, 1]) if (deMitad + d <= 10_000_001) monto(deMitad + d, precio);
  }
  for (const precio of [1, 499, 500, 999, 1000, 1001, 10_000, 9_999_998, 9_999_999]) {
    for (const g of [0, 1, 2, 999_998, 999_999, 1_000_000]) peso(g, precio);
    for (const m of [0, 1, 2, 9_999_998, 9_999_999, 10_000_000]) monto(m, precio);
  }
  expect(malos.slice(0, 5)).toEqual([]);
});

// ---------------------------------------------------------------- lo que hay en el archivo

describe('un archivo escrito por varias versiones', () => {
  const hora = AHORA;
  const RARA = {
    ...ventaGuardada(3, 900, [], { hora }),
    lineas: [{ clave: 'z', modo: 'saco', producto_id: PAPA_3.id, nombre: 'Papa', precio: 900, sacos: 1 }],
  };
  /** De la 006, de la 008, una que esta app no conoce, una no aceptada y una anotada. */
  const MEZCLA: EnCola[] = [
    ventaGuardada(1, 450, [[LECHE, 1]], { hora }),
    ventaDeLa008(2, 1192, COMPRA, { hora }),
    RARA,
    {
      ...ventaGuardada(4, 650, [], { hora }),
      // Una línea de la 006 y una de ahora en la misma venta.
      lineas: [lineaDeLa006(LECHE, 1), ...comoSeGuardan(['a', PAPA_3, por(200)])],
    },
    ventaDeLa008(5, 305, [['a', 305]], { hora, rechazo: 'No se pudo.' }),
    {
      ...ventaDeLa008(6, 237, [['a', PAPA_3, pesa(677)]], { hora, rechazo: 'No se pudo.' }),
      anotada: true,
    },
    { ...RARA, id: idDeVenta(7), rechazo: 'No se pudo.' },
  ];

  it('morir en cualquier paso: llega lo que se entiende, una vez, y lo demás sigue en el archivo', async () => {
    for (let paso = 0; paso <= 40; paso += 1) {
      servidor = prepararCelular();
      servidor.productos = TIENDA_POR_KILO;
      escribirVentasDeLa006({ cola: MEZCLA });
      const raros = [2, 6].map((i) => textosGuardados('cola')[i]);
      falla.tras = paso;
      app = await encender();
      falla.tras = null;
      app = await reencender(app);
      await terminar(app.ventas.enviarPendientes());
      const llego = servidor.ventas().map((v) => [v.id, v.total, v.marcas]);
      expect([paso, llego.sort()]).toEqual([
        paso,
        [[idDeVenta(1), 450, []], [idDeVenta(2), 1192, []], [idDeVenta(4), 650, []]],
      ]);
      expect(ver()).toMatchObject({
        ilegible: true,
        porEnviar: [],
        noAceptadas: [{ id: idDeVenta(5), total: 305 }, { id: idDeVenta(6), anotada: true }],
      });
      expect(filasDeCola().map((f) => f.id)).toEqual([3, 5, 6, 7].map(idDeVenta));
      expect(textosGuardados('cola').filter((t) => t.includes('saco'))).toEqual(raros);
      app.matar();
    }
    app = undefined;
  });

  it('el archivo de repuesto trae los cuatro modos y uno que no se conoce: ninguna venta se pierde', async () => {
    // El primero se daña con una venta de la 006 dentro; se vende por kilo en el segundo.
    escribirVentasDeLa006({ cola: [MEZCLA[0]!] });
    const bueno = readFileSync(rutaDeVentas());
    servidor.cortado = true;
    ensuciarArchivo(rutaDeVentas());
    app = await encender();
    await llevar(app.ventas, ...COMPRA);
    const id = await confirmada(app.ventas, YAPE);
    await llevar(app.ventas, ['x', QUESO, por(500)], ['y', 305]);
    await correr();
    app.matar();
    const segundo = new DatabaseSync(rutaDeVentas(2));
    const { id: raro, rechazo, ...datos } = RARA;
    segundo
      .prepare('INSERT INTO cola VALUES (?, ?, ?, ?)')
      .run(raro, SESION.bodega.id, JSON.stringify(datos), rechazo);
    segundo.close();
    writeFileSync(rutaDeVentas(), bueno);

    app = await encender();
    app = await reencender(app);
    expect(ver().lineas).toEqual(comoSeGuardan(['x', QUESO, por(500)], ['y', 305]));
    servidor.cortado = false;
    app = await reencender(app);
    expect(servidor.ventas().map((v) => [v.id, v.total]).sort()).toEqual(
      [[idDeVenta(1), 450], [id, 1192]].sort(),
    );
    expect(ver().ilegible).toBe(true);
    // Sigue en alguno de los dos.
    const queda = [1, 2].flatMap((n) => {
      try {
        const base = new DatabaseSync(rutaDeVentas(n), { readOnly: true });
        const filas = base.prepare('SELECT datos FROM cola').all();
        base.close();
        return filas.map((f) => String(f.datos));
      } catch {
        return [];
      }
    });
    expect(queda).toContain(JSON.stringify(datos));
  });

  it('una línea con números que ninguna app escribe no se envía ni se cobra a ciegas', async () => {
    const [papa] = comoSeGuardan(['a', PAPA_3, pesa(677)]);
    const [soles] = comoSeGuardan(['a', PAPA_3, por(200)]);
    const malas = [
      { ...papa, gramos: -677 },
      { ...papa, gramos: 0 },
      { ...papa, gramos: '677' },
      { ...papa, precio: -350 },
      { ...papa, precio: 0 },
      { ...soles, precio: 0 },
      { ...soles, monto: -200 },
      { ...soles, monto: 0 },
      { clave: 'a', modo: 'otro', monto: -305 },
      { ...lineaDeLa006(LECHE, 1), gramos: 677 },
    ];
    for (const [i, mala] of malas.entries()) {
      escribirVentasDeLa006({
        actual: { id: idDeVenta(90), lineas: [mala, ...comoSeGuardan(['b', 305])], cambio: AHORA },
      });
      app = await encender();
      const { lineas } = ver();
      // Abrir y sumar no revienta, y nada resta a lo que se cobra.
      const importes = app.ventas.importesDe(lineas);
      expect([i, importes.every((m) => Number.isSafeInteger(m) && m >= 1)]).toEqual([i, true]);
      app.matar();
    }
    app = undefined;
  });
});

// ---------------------------------------------------------------- dos cosas a la vez

describe('tocar mientras se confirma', () => {
  const PAPA_CARA: Producto = { ...PAPA_3, precio: 400, version: 90, edicion: 2 };
  type Tocar = (v: Proceso['ventas']) => unknown;
  it.each<[string, Tocar, Pedida[] | 'nada']>([
    ['agregar otra pesada', (v) => v.guardarPesada('n', PAPA_3, pesa(150)), [['n', PAPA_3, pesa(150)]]],
    ['agregar «Otro monto»', (v) => v.guardarOtroMonto('n', centimos(100)), [['n', 100]]],
    ['quitar una pesada', (v) => v.quitarLinea('pesada'), 'nada'],
    ['usar otro precio', (v) => v.usarPrecio(PAPA_CARA), 'nada'],
    ['«Vaciar»', (v) => v.vaciar(), 'nada'],
  ])('%s: llega lo que se vio y no queda nada de más', async (_, tocar, queda) => {
    for (let pausas = 0; pausas < 12; pausas += 1) {
      servidor = prepararCelular();
      servidor.productos = TIENDA_POR_KILO;
      app = await encender();
      await llevar(app.ventas, ...COMPRA);
      const visto = loQueSeVe(app.ventas, 'efectivo');
      const confirmando = app.ventas.confirmar(efectivo(2000));
      for (let i = 0; i < pausas; i += 1) await Promise.resolve();
      tocar(app.ventas);
      expect(await terminar(confirmando)).toMatchObject({ id: expect.any(String) as string });
      expect(servidor.ventas()).toMatchObject([{ total: visto, marcas: [] }]);
      expect(servidor.ventas()[0]!.datos.lineas).toEqual(comoViajan(...COMPRA));
      expect([pausas, ver().lineas]).toEqual([
        pausas,
        queda === 'nada' ? [] : comoSeGuardan(...queda),
      ]);
      expect(ver().ultima).toMatchObject({ total: visto, vuelto: 810 });
      app = await reencender(app);
      expect(ver().lineas).toEqual(queda === 'nada' ? [] : comoSeGuardan(...queda));
      app.ventas.vaciar();
      await correr();
      app.matar();
    }
    app = undefined;
  });

  // La pantalla no deja: «Cobrar» no se cierra mientras guarda. Si algún día deja, que se vea.
  it('cambiar una pesada: lo que se cobró no cambia, y lo nuevo queda a la vista o no queda', async () => {
    for (let pausas = 0; pausas < 12; pausas += 1) {
      servidor = prepararCelular();
      servidor.productos = TIENDA_POR_KILO;
      app = await encender();
      await llevar(app.ventas, ...COMPRA);
      const confirmando = app.ventas.confirmar(YAPE);
      for (let i = 0; i < pausas; i += 1) await Promise.resolve();
      expect(app.ventas.guardarPesada('pesada', PAPA_3, pesa(150))).toBe('listo');
      await terminar(confirmando);
      expect(servidor.ventas()).toMatchObject([{ total: 1192, marcas: [] }]);
      expect(ver().lineas).toEqual(comoSeGuardan(['pesada', PAPA_3, pesa(150)]));
      app.ventas.vaciar();
      await correr();
      app.matar();
    }
    app = undefined;
  });
});

describe('la misma clave para dos cosas', () => {
  it('una pesada y «Otro monto»: una sola línea, y lo que se ve es lo que se cobra', async () => {
    app = await encender();
    await llevar(app.ventas, ['a', PAPA_3, pesa(677)], ['b', 305], [LECHE, 1]);
    app.ventas.guardarOtroMonto('a', centimos(100));
    app.ventas.guardarPesada('b', QUESO, pesa(500));
    await correr();
    expect(ver().lineas).toEqual(comoSeGuardan(['a', 100], ['b', QUESO, pesa(500)], [LECHE, 1]));
    const visto = loQueSeVe(app.ventas, 'yape_plin');
    app = await reencender(app);
    await confirmada(app.ventas, YAPE);
    expect(servidor.ventas()).toMatchObject([{ total: visto, marcas: [] }]);
  });

  it('dos productos por kilo: el queso nunca se cobra al precio de la papa', async () => {
    app = await encender();
    await llevar(app.ventas, ['a', PAPA_3, pesa(500)]);
    app.ventas.guardarPesada('a', QUESO, pesa(500));
    await correr();
    const precios = ver().lineas.map((l) => (l.modo === 'otro' ? null : [l.nombre, l.precio]));
    expect(precios).not.toContainEqual([QUESO.nombre, PAPA_3.precio]);
  });
});

describe('lo que se agrega antes de leer el archivo', () => {
  it('el disco falla al abrir y vuelve: con 200 guardadas, no queda una venta que nadie acepta', async () => {
    const llena = Array.from({ length: 200 }, (_, i): Pedida => [`p${i}`, PAPA_3, pesa(100 + i)]);
    escribirVentasDeLa006({
      actual: { id: idDeVenta(1), lineas: comoSeGuardan(...llena), cambio: AHORA },
    });
    falla.error = new Error('El disco no responde');
    app = await encender();
    expect(app.ventas.guardarPesada('nueva', PAPA_3, pesa(677))).toBe('listo');
    await correr();
    falla.error = null;
    // El siguiente toque lee lo guardado y lo junta.
    app.ventas.guardarPesada('nueva', PAPA_3, pesa(677));
    await correr();
    const resultado = await terminar(app.ventas.confirmar(YAPE));
    await correr();
    const [pedido] = servidor.de('vender');
    // O dice que no se pudo, o entra; no «Venta registrada» y después no aceptada.
    expect({
      confirmada: typeof resultado === 'object',
      lineas: (pedido?.cuerpo as unknown as { lineas: unknown[] } | undefined)?.lineas.length,
      noAceptadas: ver().noAceptadas.length,
    }).not.toEqual({ confirmada: true, lineas: 201, noAceptadas: 1 });
  });

  it('una a medias de hace 3 horas y una pesada tocada antes de leerla: no se suman calladas', async () => {
    escribirVentasDeLa006({
      actual: { id: idDeVenta(1), lineas: comoSeGuardan(...COMPRA), cambio: AHORA - TRES_HORAS },
    });
    app = encenderSola();
    void app.ventas.abrirVentas(SESION);
    app.ventas.guardarPesada('nueva', PAPA_3, pesa(150));
    await correr();
    const { lineas, olvidada } = ver();
    // Lo de ayer no se le cobra al cliente de hoy sin preguntar.
    expect({ juntas: lineas.length > 1, pregunta: olvidada !== null }).not.toEqual({
      juntas: true,
      pregunta: false,
    });
  });
});

// ---------------------------------------------------------------- 3 días y cuentas

describe('con los 3 días vencidos', () => {
  async function vencida(...pedidas: Pedida[]) {
    app = await encenderEntera();
    servidor.cortado = true;
    const { contacto } = app.catalogo.verCatalogo().conexion!;
    irA(contacto + 72 * HORA - 60 * SEGUNDO);
    if (pedidas.length > 0) await llevar(app.ventas, ...pedidas);
    irA(contacto + 72 * HORA + SEGUNDO);
    await terminar(app.catalogo.actualizarCatalogo());
    app.ventas.revisarVenta();
    expect(ver().permiso).toEqual({ estado: 'sin_contacto' });
  }
  /** Ningún camino pone la primera línea. */
  function nadaEmpieza() {
    const v = app!.ventas;
    v.cambiarCantidad(LECHE.id, 3);
    v.usarPrecio({ ...PAPA_3, precio: 400 });
    v.seguirConLaVenta();
    expect([
      v.guardarPesada('a', PAPA_3, pesa(677)),
      v.guardarPesada('nueva', PAPA_3, por(200)),
      v.guardarPesada(PAPA_3.id, PAPA_3, por(200)),
      v.guardarOtroMonto('b', centimos(305)),
      v.agregar(LECHE),
    ]).toEqual(Array(5).fill('sin_permiso'));
    expect(ver().lineas).toEqual([]);
  }

  it('ni con la clave de una línea que ya se quitó, ni tras cobrar o vaciar', async () => {
    await vencida(['a', PAPA_3, pesa(677)], ['b', 305]);
    app!.ventas.quitarLinea('a');
    app!.ventas.quitarLinea('b');
    nadaEmpieza();
    app!.ventas.vaciar();
    nadaEmpieza();
    await correr();
  });

  it('ni mientras se guarda la anterior', async () => {
    const empezaron: number[] = [];
    await vencida(['a', PAPA_3, pesa(677)]);
    const confirmando = app!.ventas.confirmar(YAPE);
    for (let pausas = 0; pausas < 12; pausas += 1) {
      if (app!.ventas.guardarPesada(`n${pausas}`, PAPA_3, por(200)) === 'listo') empezaron.push(pausas);
      await Promise.resolve();
    }
    await terminar(confirmando);
    expect({ empezaron, lineas: ver().lineas }).toEqual({ empezaron: [], lineas: [] });
  });

  it('una olvidada y vencida a la vez: se pregunta, y «Empezar otra» no abre la puerta', async () => {
    await vencida(['a', PAPA_3, pesa(677)]);
    irA(Date.now() + TRES_HORAS);
    expect(app!.ventas.guardarPesada('n', PAPA_3, por(200))).toBe('olvidada');
    app!.ventas.vaciar();
    nadaEmpieza();
    await correr();
  });
});

// ---------------------------------------------------------------- dinero

it('200 líneas de los cuatro modos, en efectivo: lo que se ve, lo guardado, lo enviado y lo cobrado', async () => {
  const sale = azar(200);
  app = await encender();
  for (let vez = 0; vez < 4; vez += 1) {
    const pedidas = Array.from({ length: 200 }, (_, i): Pedida => {
      const cual = Math.floor(sale() * 3);
      const de = [PAPA_3, QUESO, AZAFRAN][Math.floor(sale() * 3)]!;
      if (cual === 0) return [`l${i}`, de, pesa(2 + Math.floor(sale() * 300))];
      if (cual === 1) return [`l${i}`, de, por(1 + Math.floor(sale() * 999))];
      return [`l${i}`, 1 + Math.floor(sale() * 999)];
    });
    pedidas[7] = [LECHE, 1];
    await llevar(app.ventas, ...pedidas);
    const exacto = comoViajan(...pedidas).reduce((suma, l) => suma + calcular(l).importe, 0);
    const va = exacto - (exacto % 10);
    expect(loQueSeVe(app.ventas, 'efectivo')).toBe(va);
    app = await reencender(app);
    expect(loQueSeVe(app.ventas, 'efectivo')).toBe(va);
    // Con el disco lleno no se dice que se guardó, y al hacer lugar se cobra lo mismo.
    falla.sinEspacio = true;
    expect(await terminar(app.ventas.confirmar(efectivo(va)))).toBe('fallo');
    falla.sinEspacio = false;
    expect(ver().lineas).toEqual(comoSeGuardan(...pedidas));
    await confirmada(app.ventas, efectivo(va));
    expect(ver().ultima).toMatchObject({ total: va, vuelto: 0 });
    expect(servidor.ventas().at(-1)).toMatchObject({ total: va, datos: { total: va }, marcas: [] });
  }
});

describe('una tarde por kilo, al azar', () => {
  it.each(Array.from({ length: 30 }, (_, i) => i + 1))('la número %i cuadra', async (semilla) => {
    const sale = azar(semilla * 104_729);
    const uno = <T,>(de: readonly T[]) => de[Math.floor(sale() * de.length)]!;
    const texto = (ventas: Proceso['ventas']) => JSON.stringify(ventas.verVentas().lineas);
    let sesion: SesionAbierta = SESION;
    app = await encender(sesion);
    const dichas = new Map<string, { de: string; lineas: string; total: number }>();
    const dudosas: string[] = [];
    let claves = 0;
    /** Las ventas a medias que pueden aparecer si la app muere ahora: desde lo último guardado. */
    let posibles = [texto(app.ventas)];
    const tocar = () => {
      const v = app!.ventas;
      const de = servidor.producto(uno([PAPA_3, QUESO, GASEOSA]).id);
      const cual = sale() < 0.4 ? uno(v.verVentas().lineas)?.clave : undefined;
      const clave = cual ?? `c${(claves += 1)}`;
      const que = sale();
      const antes = texto(v);
      let dio: unknown;
      if (que < 0.35) dio = v.guardarPesada(clave, de, pesa(Math.floor(sale() * 3000)));
      else if (que < 0.6) dio = v.guardarPesada(clave, de, por(Math.floor(sale() * 2000)));
      else if (que < 0.7) dio = v.guardarOtroMonto(clave, centimos(Math.floor(sale() * 500)));
      else if (que < 0.8) dio = v.agregar(uno([LECHE, PAN]));
      else if (que < 0.9) v.quitarLinea(clave);
      else dio = v.usarPrecio(de);
      // Lo que no entró no cambió nada.
      if (dio !== undefined && dio !== 'listo') expect([dio, texto(v)]).toEqual([dio, antes]);
      const lineas = v.verVentas().lineas;
      expect(new Set(lineas.map((l) => l.clave)).size).toBe(lineas.length);
      posibles.push(texto(v));
    };

    for (let paso = 0; paso < 30; paso += 1) {
      const que = sale();
      if (que < 0.5) {
        tocar();
        if (sale() < 0.6) {
          await correr();
          posibles = [texto(app.ventas)];
        }
      } else if (que < 0.7) {
        const lineas = texto(app.ventas);
        const pago = uno([YAPE, efectivo(9_999_990)]);
        const total = loQueSeVe(app.ventas, pago.medio);
        const muere = sale() < 0.35;
        if (muere) falla.tras = Math.floor(sale() * 12);
        const resultado = await terminar(app.ventas.confirmar(pago));
        if (typeof resultado === 'object') {
          dichas.set(resultado.id, { de: sesion.token, lineas, total });
          expect(ver().ultima?.total).toBe(total);
        } else dudosas.push(lineas);
        posibles.push(texto(app.ventas), '[]');
        if (muere) {
          app.matar();
          falla.tras = null;
          app = await encender(sesion);
          expect(posibles).toContain(texto(app.ventas));
        }
        posibles = [texto(app.ventas)];
      } else if (que < 0.76) {
        servidor.cortado = !servidor.cortado;
      } else if (que < 0.82) {
        servidor.responder('vender', uno<Respuesta>(['se_pierde', 'sin_conexion', { status: 502, texto: '' }]));
      } else if (que < 0.88) {
        const de = uno([PAPA_3, QUESO, GASEOSA]).id;
        servidor.otroCelular(
          sale() < 0.5
            ? { id: de, precio: 1 + Math.floor(sale() * 5000) }
            : { id: de, se_vende_por: uno(['kilo', 'unidad'] as const) },
        );
      } else if (que < 0.95) {
        // Muere en medio de unos toques.
        await correr();
        posibles = [texto(app.ventas)];
        falla.tras = Math.floor(sale() * 5);
        for (let i = 0; i < 3; i += 1) tocar();
        await correr();
        app.matar();
        falla.tras = null;
        app = await encender(sesion);
        expect(posibles).toContain(texto(app.ventas));
        posibles = [texto(app.ventas)];
      } else {
        app.ventas.cerrarVentas();
        sesion = sesion === SESION ? AJENA : SESION;
        await entrar(app, sesion);
        posibles = [texto(app.ventas)];
      }
      await avanzar(Math.floor(sale() * 2000));
    }

    servidor.cortado = false;
    for (const quien of [SESION, AJENA, SESION, AJENA]) {
      app = await reencender(app, quien);
      for (let i = 0; i < 8; i += 1) await terminar(app.ventas.enviarPendientes());
      expect(ver()).toMatchObject({ porEnviar: [], noAceptadas: [], ilegible: false });
    }
    const viaja = (lineas: string) =>
      (JSON.parse(lineas) as Record<string, unknown>[]).map((l) => {
        const suyo = { ...l };
        delete suyo.clave;
        delete suyo.nombre;
        return suyo;
      });
    const llegadas = new Map(servidor.ventas().map((v) => [v.id, v]));
    for (const [id, { lineas, total }] of dichas) {
      const llego = llegadas.get(id)!;
      expect(llego.datos.lineas).toEqual(viaja(lineas));
      expect([llego.datos.total, llego.total]).toEqual([total, total]);
    }
    for (const v of llegadas.values()) {
      expect(v.marcas).not.toContain('total_distinto');
      if (!dichas.has(v.id)) expect(dudosas.map(viaja)).toContainEqual(v.datos.lineas);
    }
    for (const p of servidor.de('vender')) {
      const venta = dichas.get(p.ruta.split('/').pop()!);
      if (venta) expect(p.autorizacion).toBe(`Bearer ${venta.de}`);
    }
  });
});
