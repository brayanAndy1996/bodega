// Ataques a la venta a medias y a `ventas.db` (spec 006, tarea A1). Una venta no se pierde, no se
// repite y no se cobra distinto aunque se toque algo mientras la app abre, guarda o cambia de
// cuenta, y aunque el disco o el almacén seguro fallen un rato. Sin pantallas.
import { readFileSync, writeFileSync } from 'node:fs';
import { DatabaseSync } from 'node:sqlite';

import { almacen, fallas, prepararCelular } from '../acceso/tests/apoyo';
import { AJENA, correr, ensuciarArchivo, SESION } from '../productos/tests/catalogo';
import { falla } from '../tests/expo-sqlite';
import {
  encender,
  encenderSola,
  entrar,
  type Proceso,
  reencender,
  sesionCerrada,
} from './tests/proceso';
import {
  confirmada,
  efectivo,
  GASEOSA,
  irA,
  LECHE,
  linea,
  llenar,
  PAN,
  rutaDeVentas,
  sueltas,
  terminar,
  TIENDA,
  VELA,
  type Ventas,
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
  irA(Date.parse('2026-12-22T15:42:00Z'));
  servidor = prepararCelular();
  servidor.productos = TIENDA;
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const LINEAS = [linea(LECHE, 2), linea(GASEOSA, 1)];
const stock = (id: string) => servidor.producto(id).stock;
/** Lo que cobró cada venta que llegó, con sus cantidades. */
const llegaron = () =>
  servidor.ventas().map((v) => ({
    total: v.total,
    marcas: v.marcas,
    lineas: sueltas(v.datos.lineas).map((l) => [l.producto_id, l.cantidad]),
  }));
const DE_LINEAS = {
  total: 1200,
  marcas: [],
  lineas: [
    [LECHE.id, 2],
    [GASEOSA.id, 1],
  ],
};

/** Deja pasar `n` microtareas: un punto cualquiera entre dos operaciones del disco. */
async function pasos(n: number) {
  for (let i = 0; i < n; i += 1) await Promise.resolve();
}
/** Falla solo esa operación del disco, contando desde 0. Devuelve cómo componerlo. */
function fallaUna(cual: number): () => void {
  let van = 0;
  // `expo-sqlite` simulado mira `error` una vez por operación, y otra para lanzarlo.
  let lanzar = false;
  Object.defineProperty(falla, 'error', {
    configurable: true,
    get() {
      if (lanzar) {
        lanzar = false;
        return new Error('disk I/O error');
      }
      lanzar = van === cual;
      van += 1;
      return lanzar ? new Error('disk I/O error') : null;
    },
  });
  return () =>
    Object.defineProperty(falla, 'error', { configurable: true, writable: true, value: null });
}
const PUNTOS = [0, 1, 2, 3, 4, 5, 6, 8, 10, 12, 15, 18, 22, 27, 33, 40, 50, 65, 80];

/** Una venta de 1 en la cola y `LINEAS` a medias, con la app cerrada. */
async function dejarTodo(): Promise<string> {
  servidor.cortado = true;
  const app = await encender();
  await llenar(app.ventas, [PAN, 1]);
  const id = await confirmada(app.ventas, YAPE);
  await llenar(app.ventas, [LECHE, 2], [GASEOSA, 1]);
  await correr();
  app.matar();
  servidor.cortado = false;
  return id;
}

describe('tocar mientras la app abre', () => {
  it.each(PUNTOS)('agregar tras %i pasos no pierde la venta a medias ni lo agregado', async (n) => {
    const enCola = await dejarTodo();
    almacen.set('sesion', JSON.stringify(SESION));
    let app = encenderSola();
    void app.ventas.abrirVentas(SESION);
    await pasos(n);
    const resultado = app.ventas.agregar(PAN);
    await correr();
    expect(resultado).toBe('listo');
    const esperadas = [linea(LECHE, 2), linea(GASEOSA, 1), linea(PAN, 1)];
    const { lineas } = app.ventas.verVentas();
    expect(lineas).toHaveLength(3);
    expect(lineas).toEqual(expect.arrayContaining(esperadas));
    app = await reencender(app);
    expect(app.ventas.verVentas().lineas).toEqual(lineas);
    await confirmada(app.ventas, efectivo(2000));
    expect(servidor.ventas().map((v) => v.total)).toEqual([30, 1230 - (1230 % 10)]);
    expect(servidor.ventas()[0]!.id).toBe(enCola);
  });

  it.each(PUNTOS)('agregar y confirmar tras %i pasos: lo que se cobra es lo que se vio', async (n) => {
    await dejarTodo();
    almacen.set('sesion', JSON.stringify(SESION));
    let app = encenderSola();
    void app.ventas.abrirVentas(SESION);
    await pasos(n);
    expect(app.ventas.agregar(VELA)).toBe('listo');
    const vistas = app.ventas.verVentas().lineas;
    const resultado = await terminar(app.ventas.confirmar(YAPE));
    await correr();
    app = await reencender(app);
    const suya = servidor
      .ventas()
      .find((v) => sueltas(v.datos.lineas).some((l) => l.producto_id === VELA.id));
    if (typeof resultado === 'object') {
      expect(suya?.id).toBe(resultado.id);
      expect(sueltas(suya!.datos.lineas).map((l) => [l.producto_id, l.cantidad])).toEqual(
        sueltas(vistas).map((l) => [l.producto_id, l.cantidad]),
      );
    } else {
      expect(suya).toBeUndefined();
    }
    // Lo que estaba a medias se cobró o sigue a medias: nunca las dos ni ninguna.
    const deLeche = (lineas: readonly object[]) =>
      sueltas(lineas).filter((l) => l.producto_id === LECHE.id);
    const leches = deLeche(servidor.ventas().flatMap((v) => v.datos.lineas));
    const aMedias = deLeche(app.ventas.verVentas().lineas);
    expect([...leches, ...aMedias].map((l) => l.cantidad)).toEqual([2]);
    expect(stock(PAN.id)).toBe(45);
  });

  it.each(PUNTOS)('entrar con otra cuenta tras %i pasos: no se mezcla ni se pierde nada', async (n) => {
    const enCola = await dejarTodo();
    almacen.set('sesion', JSON.stringify(SESION));
    const app = encenderSola();
    void app.ventas.abrirVentas(SESION);
    await pasos(n);
    app.ventas.cerrarVentas();
    almacen.set('sesion', JSON.stringify(AJENA));
    void app.ventas.abrirVentas(AJENA);
    await correr();
    expect(app.ventas.verVentas()).toMatchObject({ lineas: [], porEnviar: [], ultima: null });
    await llenar(app.ventas, [VELA, 1]);
    await confirmada(app.ventas, YAPE);
    await sesionCerrada(app);
    await entrar(app, SESION);
    // Cada venta salió solo con el token de su bodega.
    for (const p of servidor.de('vender')) {
      const deLaPrimera = p.ruta.endsWith(enCola);
      expect(p.autorizacion).toBe(`Bearer ${deLaPrimera ? SESION.token : AJENA.token}`);
    }
    expect(servidor.ventas()).toHaveLength(2);
    expect(app.ventas.verVentas().porEnviar).toEqual([]);
  });
});

describe('tocar mientras se confirma', () => {
  type Caso = [string, (v: Ventas) => void, { lineas: unknown[] } | 'cualquiera'];
  const casos: Caso[] = [
    ['agregar otro', (v) => void v.agregar(PAN), { lineas: [linea(PAN, 1)] }],
    ['agregar el mismo', (v) => void v.agregar(LECHE), { lineas: [linea(LECHE, 1)] }],
    ['cambiar la cantidad', (v) => void v.cambiarCantidad(LECHE.id, 9), 'cualquiera'],
    ['usar otro precio', (v) => v.usarPrecio({ ...LECHE, precio: 500 }), 'cualquiera'],
    ['vaciar', (v) => v.vaciar(), { lineas: [] }],
    ['«Salir»', (v) => void v.olvidarVentaActual(), { lineas: [] }],
    ['cerrar la sesión', (v) => v.cerrarVentas(), { lineas: [] }],
  ];

  it.each(casos)('%s: lo confirmado llega una vez y como se confirmó', async (_, tocar, queda) => {
    for (const n of PUNTOS) {
      servidor = prepararCelular();
      servidor.productos = TIENDA;
      let app = await encender();
      await llenar(app.ventas, [LECHE, 2], [GASEOSA, 1]);
      const confirmando = app.ventas.confirmar(efectivo(2000));
      await pasos(n);
      tocar(app.ventas);
      const resultado = await terminar(confirmando);
      app = await reencender(app);
      app = await reencender(app);
      const donde = `tras ${n} pasos`;
      if (typeof resultado === 'object') {
        expect([donde, llegaron()]).toEqual([donde, [DE_LINEAS]]);
        expect(servidor.ventas()[0]!.id).toBe(resultado.id);
      } else {
        // Dijo que no pudo: no se cobró.
        expect([donde, llegaron()]).toEqual([donde, []]);
      }
      if (queda !== 'cualquiera' && typeof resultado === 'object') {
        expect([donde, app.ventas.verVentas().lineas]).toEqual([donde, queda.lineas]);
      }
    }
  });

  it('entra otra bodega: la venta queda con la suya y no se envía con el otro token', async () => {
    for (const n of PUNTOS) {
      servidor = prepararCelular();
      servidor.productos = TIENDA;
      const app = await encender();
      await llenar(app.ventas, [LECHE, 2], [GASEOSA, 1]);
      const confirmando = app.ventas.confirmar(efectivo(2000));
      await pasos(n);
      app.ventas.cerrarVentas();
      await entrar(app, AJENA);
      const resultado = await terminar(confirmando);
      const donde = `tras ${n} pasos: ${JSON.stringify(resultado)}`;
      expect([donde, app.ventas.verVentas()]).toMatchObject([
        donde,
        { lineas: [], porEnviar: [], ultima: null },
      ]);
      await sesionCerrada(app);
      await entrar(app, SESION);
      const conAjeno = servidor.de('vender').filter((p) => p.autorizacion?.includes(AJENA.token));
      expect([donde, conAjeno]).toEqual([donde, []]);
      if (typeof resultado === 'object') expect([donde, llegaron()]).toEqual([donde, [DE_LINEAS]]);
      else expect([donde, llegaron()]).toEqual([donde, []]);
    }
  });
});

describe('el disco falla un rato y la app sigue abierta', () => {
  /** Confirma mientras el disco falla; al volver, la persona suma algo y toca otra vez. */
  async function confirmarConFalla(fallar: () => () => void) {
    let app = await encender();
    await llenar(app.ventas, [LECHE, 2], [GASEOSA, 1]);
    const componer = fallar();
    const primero = await terminar(app.ventas.confirmar(efectivo(2000)));
    await correr();
    componer();
    const conPan = typeof primero === 'object' ? [] : [[PAN.id, 1]];
    if (typeof primero !== 'object') {
      expect(primero).toBe('fallo');
      expect(app.ventas.verVentas().lineas).toEqual(LINEAS);
      await llenar(app.ventas, [PAN, 1]);
      await confirmada(app.ventas, efectivo(2000));
    }
    await terminar(app.ventas.enviarPendientes());
    // Lo que viene después también se guarda.
    await llenar(app.ventas, [VELA, 3]);
    app = await reencender(app);
    expect(app.ventas.verVentas()).toMatchObject({
      lineas: [linea(VELA, 3)],
      porEnviar: [],
      ilegible: false,
    });
    expect(llegaron()).toEqual([
      { total: 1200 + conPan.length * 30, marcas: [], lineas: [...DE_LINEAS.lineas, ...conPan] },
    ]);
  }

  it.each(Array.from({ length: 10 }, (_, i) => i))(
    'falla solo la operación %i: la venta se cobra una vez y completa',
    (cual) => confirmarConFalla(() => fallaUna(cual)),
  );

  it('disco lleno en un celular nuevo: al hacer lugar se guarda, sin decir que perdió ventas', async () => {
    falla.sinEspacio = true;
    let app = await encender();
    await llenar(app.ventas, [LECHE, 2], [GASEOSA, 1]);
    expect(await terminar(app.ventas.confirmar(efectivo(2000)))).toBe('fallo');
    expect(app.ventas.verVentas().lineas).toEqual(LINEAS);
    falla.sinEspacio = false;
    // «Toca «Confirmar venta» otra vez.»
    await confirmada(app.ventas, efectivo(2000));
    app = await reencender(app);
    expect(llegaron()).toEqual([DE_LINEAS]);
    expect(app.ventas.verVentas()).toMatchObject({ porEnviar: [], ilegible: false });
  });

  it('disco lleno al abrir con ventas guardadas: se ven, se envían y no se cree dañado', async () => {
    const id = await dejarTodo();
    falla.sinEspacio = true;
    let app = await encender();
    expect(app.ventas.verVentas()).toMatchObject({ lineas: LINEAS, ilegible: false });
    expect(servidor.enviadas()).toContain(id);
    falla.sinEspacio = false;
    app = await reencender(app);
    expect(app.ventas.verVentas()).toMatchObject({ lineas: LINEAS, porEnviar: [], ilegible: false });
    expect(stock(PAN.id)).toBe(45);
  });
});

describe('el archivo de repuesto', () => {
  /** El primero falla una vez y vuelve; en el segundo queda una venta de `GASEOSA`. */
  async function conDosArchivos(alUsarElSegundo: () => void): Promise<string[]> {
    servidor.cortado = true;
    let app = await encender();
    await llenar(app.ventas, [LECHE, 1]);
    const ids = [await confirmada(app.ventas, YAPE)];
    await correr();
    app.matar();
    const bueno = readFileSync(rutaDeVentas());
    ensuciarArchivo(rutaDeVentas());
    alUsarElSegundo();
    app = await encender();
    await llenar(app.ventas, [GASEOSA, 1]);
    ids.push(await confirmada(app.ventas, YAPE));
    await correr();
    app.matar();
    writeFileSync(rutaDeVentas(), bueno);
    servidor.cortado = false;
    return ids;
  }
  /** Las claves del almacén que no son de la sesión: ahí se recuerda el número. */
  const claves = () => [...almacen.keys()].filter((c) => !['sesion', 'dispositivo', 'pases'].includes(c));
  async function numero(): Promise<string> {
    await conDosArchivos(() => {});
    const [clave] = claves();
    expect(clave).toBeDefined();
    servidor = prepararCelular();
    servidor.productos = TIENDA;
    return clave!;
  }

  async function llegaTodo(ids: string[]) {
    let app = await encender();
    app = await reencender(app);
    app = await reencender(app);
    expect(servidor.ventas().map((v) => v.id).sort()).toEqual([...ids].sort());
    expect([stock(LECHE.id), stock(GASEOSA.id)]).toEqual([23, 23]);
    expect(app.ventas.verVentas()).toMatchObject({ porEnviar: [], noAceptadas: [], ilegible: false });
  }

  /** Con el almacén fallando se puede no guardar, si se dice; después, nada falta. */
  async function venderVela(): Promise<string[]> {
    const app = await encender();
    await llenar(app.ventas, [VELA, 1]);
    const resultado = await terminar(app.ventas.confirmar(YAPE));
    if (typeof resultado !== 'object') {
      expect(resultado).toBe('fallo');
      expect(app.ventas.verVentas().lineas).toEqual([linea(VELA, 1)]);
    }
    await correr();
    app.matar();
    return typeof resultado === 'object' ? [resultado.id] : [];
  }

  it.each(['leer', 'guardar'] as const)(
    'el almacén no puede %s el número un rato: ninguna confirmada se queda sin llegar',
    async (que) => {
      const clave = await numero();
      const ids = await conDosArchivos(() => {});
      const bueno = readFileSync(rutaDeVentas());
      ensuciarArchivo(rutaDeVentas());
      ensuciarArchivo(rutaDeVentas(3));
      fallas[que].add(clave);
      ids.push(...(await venderVela()));
      fallas[que].clear();
      writeFileSync(rutaDeVentas(), bueno);
      await llegaTodo(ids);
    },
  );

  it('una venta a medias que se cobró con el repuesto no reaparece como si faltara cobrarla', async () => {
    let app = await encender();
    await llenar(app.ventas, [LECHE, 2]);
    app.matar();
    const bueno = readFileSync(rutaDeVentas());
    ensuciarArchivo(rutaDeVentas());
    // La persona no la ve, la arma otra vez y la cobra.
    app = await encender();
    await llenar(app.ventas, [LECHE, 2]);
    await confirmada(app.ventas, YAPE);
    await correr();
    app.matar();
    writeFileSync(rutaDeVentas(), bueno);
    app = await encender();
    // O no está, o se pregunta antes de seguir: si no, se le cobra al siguiente cliente.
    const { lineas, olvidada, ultima } = app.ventas.verVentas();
    expect({ seSuma: lineas.length > 0 && !olvidada, ultima: ultima?.total }).toEqual({
      seSuma: false,
      ultima: 900,
    });
  });
});

describe('una fila que no se entiende', () => {
  /** Cambia el JSON de una fila de esa tabla, sea cual sea su columna. */
  function romperFila(tabla: string, cual: number, valor: string) {
    const base = new DatabaseSync(rutaDeVentas());
    const filas = base.prepare(`SELECT rowid AS fila, * FROM "${tabla}" ORDER BY rowid`).all();
    const fila = filas[cual]!;
    let rotas = 0;
    for (const [columna, v] of Object.entries(fila)) {
      if (typeof v !== 'string' || !/^[[{]/.test(v)) continue;
      base.prepare(`UPDATE "${tabla}" SET "${columna}" = ? WHERE rowid = ?`).run(valor, fila.fila as number);
      rotas += 1;
    }
    base.close();
    expect(rotas).toBeGreaterThan(0);
  }

  it.each(['{roto', '{}', 'null', '{"lineas":"x","pago":null}'])(
    'en la cola queda %s: las demás llegan, y se dice que hay una que no',
    async (valor) => {
      servidor.cortado = true;
      let app: Proceso = await encender();
      const ids: string[] = [];
      for (const p of [LECHE, GASEOSA, PAN]) {
        await llenar(app.ventas, [p, 1]);
        ids.push(await confirmada(app.ventas, YAPE));
      }
      await llenar(app.ventas, [VELA, 2]);
      app.matar();
      romperFila('cola', 0, valor);
      servidor.cortado = false;
      app = await encender();
      expect(app.ventas.verVentas().lineas).toEqual([linea(VELA, 2)]);
      expect(servidor.ventas().map((v) => v.id)).toEqual(ids.slice(1));
      const { ilegible, noAceptadas, porEnviar } = app.ventas.verVentas();
      expect(ilegible || noAceptadas.length > 0 || porEnviar.length > 0).toBe(true);
      // Y se sigue vendiendo.
      const nueva = await confirmada(app.ventas, YAPE);
      expect(servidor.ventas().map((v) => v.id)).toContain(nueva);
    },
  );

  it.each(['{roto', '{}', 'null', '[{"producto_id":"x"}]'])(
    'en la venta a medias queda %s: se vende y se envía igual',
    async (valor) => {
      const id = await dejarTodo();
      romperFila('actual', 0, valor);
      let app = await encender();
      expect(servidor.ventas().map((v) => v.id)).toEqual([id]);
      app.ventas.vaciar();
      await llenar(app.ventas, [LECHE, 2], [GASEOSA, 1]);
      app = await reencender(app);
      expect(app.ventas.verVentas().lineas).toEqual(LINEAS);
      await confirmada(app.ventas, efectivo(2000));
      expect(llegaron().slice(1)).toEqual([DE_LINEAS]);
    },
  );
});
