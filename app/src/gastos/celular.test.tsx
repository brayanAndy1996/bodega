// CA-16 (spec 016): nada de gastos ni compras queda en el celular, ni pasa a otra sesión o a otro mes.
import { router } from 'expo-router';
import { act, screen } from 'expo-router/testing-library';
import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';

import {
  almacen,
  avanzar,
  avisos,
  fallas,
  demora,
  escrito,
  expuestoEnAlgunLado,
  llenarIngreso,
  prepararCelular,
  tocable,
  tocar,
  volverDelFondo,
} from '../acceso/tests/apoyo';
import { elMartes } from '../acceso/tests/resumen';
import { cerrarApp, delDuenoEnElCelular } from '../productos/tests/catalogo';
import { abrirCon } from '../resumen/tests/apoyo';
import { carpeta } from '../tests/expo-sqlite';
import { alFondo, dice, noDice } from '../ventas/tests/anular';
import { botones, HOY, opciones, pulsar } from '../ventas/tests/pantallas';
import { irA, TIENDA_POR_KILO } from '../ventas/tests/ventas';
import {
  abrirGastos,
  abrirHoja,
  enviar,
  filasDeGasto,
  gasto,
  lado,
  lasCompras,
  llenar,
  losGastos,
  paginas,
  preguntar,
  T,
  tocarY,
} from './tests/apoyo';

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
  irA(HOY);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
  servidor.resumen = elMartes();
  servidor.gastos = losGastos();
  servidor.comprasDelDueno = lasCompras();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

/** Cosas que no pueden salir de otro lado. */
const SECRETOS = [
  'Zanahorias del primo',
  '918273',
  '9182.73',
  'Cuyes del tío',
  'Distribuidora Yacumama',
  'Arroz Yacumama',
  '737373',
  '7373.73',
];
beforeEach(() => {
  servidor.gastos = [gasto(1, '2026-12-10', 'Zanahorias del primo', 918273)];
  servidor.comprasDelDueno = [
    { ...lasCompras()[0]!, nombre: 'Arroz Yacumama', pagado: 737373, proveedor: 'Distribuidora Yacumama' },
  ];
});

const enLosArchivos = () =>
  readdirSync(carpeta, { recursive: true, withFileTypes: true })
    .filter((f) => f.isFile())
    .map((f) => readFileSync(path.join(f.parentPath, f.name), 'latin1'))
    .join('\n');

async function mirarYAnotar() {
  await abrirGastos(servidor);
  dice('9182.73');
  await lado('Compras');
  dice('7373.73');
  await lado('Gastos');
  await abrirHoja();
  await llenar('Cuyes del tío', '5');
  await enviar();
  await preguntar('Cuyes del tío');
  await tocarY(T.si);
}

it('ningún archivo, almacén ni registro lleva un gasto ni una compra', async () => {
  await mirarYAnotar();
  await avanzar(61_000);
  expect(delDuenoEnElCelular(SECRETOS)).toEqual([]);
  expect(SECRETOS.filter((v) => enLosArchivos().includes(v))).toEqual([]);
  await screen.unmount();
  for (const s of SECRETOS) expect(expuestoEnAlgunLado(s.replace(/\s/g, ''))).toEqual([]);
});

/** «Salir» desde «Ajustes», con «Gastos y compras» debajo, y entra otra cuenta. */
async function salirYEntrar() {
  await act(() => router.push('/ajustes'));
  await avanzar(300);
  await tocar('Salir');
  await avanzar(1000);
  expect(almacen.has('sesion')).toBe(false);
}
async function entrar() {
  await tocar('Ya tengo cuenta');
  await llenarIngreso();
  await tocar('Ingresar');
  await tocable('Ajustes');
  await avanzar(2000);
}
const nadaDeAntes = () =>
  noDice('Zanahorias', '9182.73', 'Yacumama', '7373.73', 'Cuyes', 'Listo. Anotaste', T.quitaste);

it('al salir y entrar otra cuenta no queda nada, aunque la nueva no llegue a traer lo suyo', async () => {
  await mirarYAnotar();
  await salirYEntrar();
  await entrar();
  servidor.responder('ver_gastos', 'sin_conexion');
  await act(() => router.push('/gastos'));
  await avanzar(500);
  nadaDeAntes();
  dice(T.paraVerGastos);
});

// Lo de siempre con `sesion_cerrada` (003 y 013): la app va al ingreso y dice lo que dijo el servidor.
it.each(['al volver a la app', 'al anotar', 'al quitar'])(
  'sesión cerrada desde otro celular, %s: al ingreso con el mensaje, y nada de antes',
  async (cuando) => {
    const app = await abrirCon(servidor);
    await pulsar(T.ver);
    dice('9182.73');
    if (cuando === 'al anotar') {
      await abrirHoja();
      await llenar('Cuyes del tío', '5');
    }
    if (cuando === 'al quitar') await preguntar('Zanahorias del primo');
    const { token } = JSON.parse(almacen.get('sesion')!) as { token: string };
    servidor.cerrarEste('Cerraron la sesión desde otro celular.', token);
    if (cuando === 'al volver a la app') await volverDelFondo(61);
    if (cuando === 'al anotar') await enviar();
    if (cuando === 'al quitar') await tocarY(T.si);
    await avanzar(1000);
    expect(almacen.has('sesion')).toBe(false);
    nadaDeAntes();
    expect(app.getPathname()).toBe('/ingreso');
    dice('Cerraron la sesión desde otro celular.');
  },
);

it('la lista pedida por la sesión de antes llega tarde: no aparece en la nueva', async () => {
  await abrirGastos(servidor);
  const soltar = servidor.retener('ver_gastos');
  const deAntes = {
    status: 200,
    cuerpo: {
      mes: '2026-12',
      hoy: '2026-12-22',
      anterior: null,
      siguiente: null,
      suma: { gastos: 1, gastado: 918273 },
      gastos: [{ id: gasto(1, '', '', 0).id, concepto: 'Zanahorias del primo', monto: 918273, fecha: '2026-12-10' }],
      hay_mas: false,
    },
  };
  await volverDelFondo(61);
  await salirYEntrar();
  await entrar();
  servidor.gastos = [gasto(2, '2026-12-11', 'Escoba nueva', 900)];
  await act(() => router.push('/gastos'));
  await avanzar(500);
  soltar(deAntes);
  await avanzar(500);
  dice('Escoba nueva', 'S/ 9.00');
  nadaDeAntes();
});

it.each(['anotar_gasto', 'quitar_gasto'] as const)(
  'la respuesta de %s de la sesión de antes no dice nada en la nueva ni pide el resumen',
  async (operacion) => {
    await abrirGastos(servidor);
    const soltar = servidor.retener(operacion);
    if (operacion === 'anotar_gasto') {
      await abrirHoja();
      await llenar('Cuyes del tío', '5');
      await enviar();
    } else {
      await preguntar('Zanahorias del primo');
      await tocarY(T.si);
    }
    await salirYEntrar();
    await entrar();
    servidor.gastos = [];
    await act(() => router.push('/gastos'));
    await avanzar(500);
    const antes = [servidor.de('ver_gastos').length, servidor.de('ver_resumen_dueno').length];
    soltar('normal');
    await avanzar(1000);
    nadaDeAntes();
    noDice(T.pregunta, T.cuanto);
    dice('Este mes no anotaste gastos.');
    expect([servidor.de('ver_gastos').length, servidor.de('ver_resumen_dueno').length]).toEqual(antes);
  },
);

it('la segunda página de diciembre llega cuando ya se ve noviembre: no se cuela', async () => {
  servidor.gastos = [
    gasto(500, '2026-11-05', 'Agua', 4130),
    ...Array.from({ length: 60 }, (_, i) => gasto(i, '2026-12-10', `Diciembre ${i}`, 100)),
  ];
  await abrirGastos(servidor);
  const soltar = servidor.retener('ver_gastos');
  await alFondo();
  await tocarY('Mes anterior');
  dice('Noviembre', 'Agua', 'S/ 41.30', '1 gasto');
  soltar('normal');
  await avanzar(500);
  expect(filasDeGasto()).toEqual(['Quitar Agua, S/ 41.30, 5 de noviembre']);
  noDice('Diciembre 9', 'S/ 60.00');
  expect(paginas(servidor, 'ver_gastos')).toHaveLength(3);
});

it('el otro mes llega cuando ya se miran las compras: no se cuela', async () => {
  servidor.gastos = [gasto(1, '2026-11-05', 'Agua', 4130), gasto(2, '2026-12-10', 'Escoba', 900)];
  await abrirGastos(servidor);
  const soltar = servidor.retener('ver_gastos');
  await tocarY('Mes anterior');
  await lado('Compras');
  soltar('normal');
  await avanzar(500);
  // Se sigue en el mes que se veía: las compras de noviembre, que no hay.
  dice('Noviembre', 'En noviembre no anotaste compras.');
  noDice('Agua', 'Gastaste', 'S/ 41.30', 'Escoba');
});

it('pedida antes de anotar, la lista vieja llega después: no borra el gasto nuevo', async () => {
  servidor.gastos = losGastos();
  await abrirGastos(servidor);
  const vieja = {
    status: 200,
    cuerpo: {
      mes: '2026-12',
      hoy: '2026-12-22',
      anterior: null,
      siguiente: null,
      suma: { gastos: 0, gastado: 0 },
      gastos: [],
      hay_mas: false,
    },
  };
  const soltar = servidor.retener('ver_gastos');
  await volverDelFondo(61);
  await abrirHoja();
  await llenar('Cuyes del tío', '5');
  await enviar();
  soltar(vieja);
  await avanzar(500);
  dice('Cuyes del tío', 'S/ 467.90', '5 gastos');
  noDice('Este mes no anotaste gastos.');
});

// Del cierre al ingreso, con un celular lento en guardar y borrar. Se mira cada 10 ms: la app nunca pasa
// por la bienvenida y, en cuanto la sesión deja de estar abierta, ya no se ve nada de ella.
const AVISOS = [T.sinRespuesta, T.sinRespuestaAlQuitar, 'Listo. Anotaste'];
const nadaDeLaSesion = () => {
  nadaDeAntes();
  noDice('Gastaste', T.enQue, T.pregunta, ...AVISOS);
  for (const escrito_ of ['Cuyes del tío', '5']) {
    expect(screen.queryAllByDisplayValue(escrito_)).toEqual([]);
  }
};

it.each(['con la hoja y su aviso', 'con la pregunta y su aviso', 'con «Listo» a la vista'])(
  'del cierre al ingreso, %s: nada queda a la vista, y al entrar otra vez todo empieza vacío',
  async (caso) => {
    const app = await abrirCon(servidor);
    await pulsar(T.ver);
    if (caso === 'con la pregunta y su aviso') {
      await preguntar('Zanahorias del primo');
      servidor.responder('quitar_gasto', 'sin_conexion');
      await tocarY(T.si);
      dice(T.sinRespuestaAlQuitar);
    } else {
      await abrirHoja();
      await llenar('Cuyes del tío', '5');
      if (caso === 'con la hoja y su aviso') servidor.responder('anotar_gasto', 'sin_conexion');
      await enviar();
      dice(caso === 'con la hoja y su aviso' ? T.sinRespuesta : 'Listo. Anotaste');
    }
    const { token } = JSON.parse(almacen.get('sesion')!) as { token: string };
    servidor.cerrarEste('Cerraron la sesión desde otro celular.', token);
    demora.ms = 200;
    // La app se entera al volver a la vista.
    await volverDelFondo(61);
    const { sesionDeVentas } =
      jest.requireActual<typeof import('../ventas/ventas')>('../ventas/ventas');
    for (let i = 0; i < 400; i += 1) {
      expect(app.getPathname()).not.toBe('/');
      if (sesionDeVentas() === null) nadaDeLaSesion();
      await avanzar(10);
    }
    demora.ms = 0;
    expect(app.getPathname()).toBe('/ingreso');
    dice('Cerraron la sesión desde otro celular.');
    nadaDeLaSesion();

    // La misma persona, o cualquier otra que entre después: la pantalla de gastos no trae nada.
    await llenarIngreso();
    await tocar('Ingresar');
    await tocable('Ajustes');
    await avanzar(2000);
    servidor.responder('ver_gastos', 'sin_conexion');
    await act(() => router.push('/gastos'));
    await avanzar(500);
    dice(T.paraVerGastos);
    nadaDeLaSesion();
    await volverDelFondo(61);
    await avanzar(1000);
    await abrirHoja();
    expect([await escrito(T.enQue), await escrito(T.cuanto)]).toEqual(['', '']);
    noDice(...AVISOS, T.pregunta);
  },
);

it('«Salir», con la hoja escrita debajo, lleva a la bienvenida; la misma persona vuelve a todo vacío', async () => {
  const app = await abrirCon(servidor);
  await pulsar(T.ver);
  await abrirHoja();
  await llenar('Cuyes del tío', '5');
  servidor.responder('anotar_gasto', 'sin_conexion');
  await enviar();
  await salirYEntrar();
  expect(app.getPathname()).toBe('/');
  nadaDeLaSesion();
  await entrar();
  await act(() => router.push('/gastos'));
  await avanzar(500);
  noDice(T.enQue, ...AVISOS);
  await abrirHoja();
  expect([await escrito(T.enQue), await escrito(T.cuanto)]).toEqual(['', '']);
  noDice(...AVISOS);
});

// El almacén no deja borrar la sesión cerrada: se dice, y no queda a la vista nada del dueño.
const NO_PUDO = 'Tu celular no pudo cerrar la sesión. Prueba de nuevo.';

async function sinPoderBorrar(caso: 'gastos' | 'compras' | 'anotar' | 'quitar') {
  const app = await abrirCon(servidor);
  await pulsar(T.ver);
  if (caso === 'compras') await lado('Compras');
  if (caso === 'anotar') {
    await abrirHoja();
    await llenar('Cuyes del tío', '5');
  }
  if (caso === 'quitar') await preguntar('Zanahorias del primo');
  const { token } = JSON.parse(almacen.get('sesion')!) as { token: string };
  fallas.borrar.add('sesion');
  servidor.cerrarEste('Cerraron la sesión desde otro celular.', token);
  if (caso === 'anotar') await enviar();
  else if (caso === 'quitar') await tocarY(T.si);
  else await volverDelFondo(61);
  await avanzar(2000);
  return app;
}

function soloElAviso() {
  expect(avisos()).toEqual([NO_PUDO]);
  nadaDeAntes();
  noDice('Gastaste', 'Compraste', 'Este mes', T.enQue, T.pregunta, T.si, T.llegoMas, T.necesita);
  expect(botones(/^(Anotar gasto|Quitar )/)).toEqual([]);
  expect(opciones(/^(Gastos|Compras)$/)).toEqual([]);
  for (const v of ['Cuyes del tío', '5']) expect(screen.queryAllByDisplayValue(v)).toEqual([]);
}

it.each(['gastos', 'compras', 'anotar', 'quitar'] as const)(
  'no se puede borrar la sesión, en %s: el aviso y nada más',
  async (caso) => {
    await sinPoderBorrar(caso);
    soloElAviso();
  },
);

// El aviso tiene que oírse, y hay que poder salir: la hoja o la pregunta ya no están.
it.each(['anotar', 'quitar'] as const)(
  'no se puede borrar la sesión, con %s abierto: el lector de pantalla llega a «Volver»',
  async (caso) => {
    await sinPoderBorrar(caso);
    expect(botones('Volver')).toHaveLength(1);
  },
);

it.each(['gastos', 'compras'] as const)(
  'cuando el almacén vuelve a dejar, desde %s se llega al ingreso y al entrar todo funciona',
  async (caso) => {
    const app = await sinPoderBorrar(caso);
    fallas.borrar.clear();
    await pulsar('Volver');
    await pulsar('Inicio');
    await avanzar(2000);
    expect(app.getPathname()).toBe('/ingreso');
    expect(almacen.has('sesion')).toBe(false);
    await llenarIngreso();
    await tocar('Ingresar');
    await tocable('Ajustes');
    await avanzar(2000);
    await act(() => router.push('/gastos'));
    await avanzar(500);
    dice('Gastaste', 'S/ 9182.73', 'Zanahorias del primo');
    noDice(NO_PUDO);
    await abrirHoja();
    await llenar('Escoba', '9');
    await enviar();
    dice('Listo. Anotaste S/ 9.00 de Escoba.', 'S/ 9191.73');
  },
);

// El 403 llega por la lista, al volver a la app, con algo abierto encima.
it.each(['la hoja', 'la pregunta'])(
  '403 por la lista con %s abierta: el lector llega al mensaje y a «Volver»',
  async (encima) => {
    const app = await abrirCon(servidor);
    await pulsar(T.ver);
    if (encima === 'la hoja') await abrirHoja();
    else await preguntar('Zanahorias del primo');
    servidor.esVendedor = true;
    await volverDelFondo(61);
    await avanzar(1000);
    expect(avisos()).toEqual(['Eso solo lo puede ver el dueño.']);
    // Con lo que el lector de pantalla alcanza, no con lo dibujado.
    expect(screen.queryByText('Eso solo lo puede ver el dueño.')).not.toBeNull();
    noDice(T.enQue, T.pregunta, 'Zanahorias', 'Gastaste');
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/resumen');
  },
);
