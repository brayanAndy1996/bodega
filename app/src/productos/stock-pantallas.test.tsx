// Las pantallas nuevas y las que cambian (spec 005, CA-20; se mantienen CA-15 de la 002 y
// RNF-09): tocables de 48, letra de 14, contraste 4.5 y todo lo que se toca con nombre.
import { fireEvent, screen } from 'expo-router/testing-library';

import {
  avanzar,
  elementosTocables,
  escribir,
  letrasChicas,
  MENSAJE,
  nombresTocables,
  prepararCelular,
  tocablesChicos,
  tocar,
} from '../acceso/tests/apoyo';
import {
  abrirDetalle,
  abrirEdicion,
  abrirLista,
  abrirNuevo,
  contrasteBajo,
  elegir,
  reabrirSinInternet,
  tarjeta,
} from './tests/pantallas';
import {
  abrirCorregir,
  abrirLlegada,
  conCosto,
  encima,
  enviar,
  escribirCuanto,
  GASEOSA,
  MOTIVOS,
  nombreLeido,
  PAN,
  PAPA,
  parte,
  perderRespuesta,
  tocablesDeEncima,
  TXT,
  VELA,
} from './tests/stock';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

// 006: «Inicio» reemplaza a «Ajustes» en la barra. 010, CA-32: y «Fiados». 015, CA-13: y «Resumen».
const BARRA = ['Productos', 'Escanear', 'Inicio', 'Fiados', 'Resumen'];
// 018: y «Imprimir etiqueta», en la tarjeta del código.
const DETALLE = ['Volver', 'Editar producto', 'Llegó más', 'Imprimir etiqueta', ...BARRA];
const PAGO = '¿Cuánto pagaste por todo? (opcional)';
// 017: las tres casillas de la fecha.
const FECHA = ['Día', 'Mes', 'Año'];
const LLEGADA = [
  'Cerrar',
  '¿Cuánto llegó?',
  PAGO,
  '¿A quién le compraste? (opcional)',
  'Precio de venta',
  ...FECHA,
];
const CORREGIR = ['Cerrar', '¿Cuánto hay de verdad?', ...MOTIVOS.map(([, texto]) => texto)];
const FORMULARIO = [
  'Volver',
  // 019: la caja de la foto.
  'Tomar foto (opcional)',
  'Código de barras',
  'Escanear código',
  'Nombre',
  'Por unidad',
  'Por kilo',
  'Guardar producto',
  'Avísame cuando queden (opcional)',
  ...FECHA,
];

type Nombre = string | RegExp;
type Pantalla = { nombre: string; abrir: () => Promise<unknown>; tocables: Nombre[] };

const PANTALLAS: Pantalla[] = [
  {
    nombre: '09c, con agotado, negativo y sin contar',
    abrir: () =>
      abrirLista(servidor, [PAN, { ...GASEOSA, stock: -2 }, VELA, { ...PAPA, stock: 0 }]),
    tocables: [
      'Producto nuevo',
      // 018: junto al «+».
      'Etiquetas',
      'Buscar por nombre o código',
      // 017: la gaseosa en −2 y la papa en 0 se acaban.
      'Todos',
      'Se acaban · 2',
      'Por vencer',
      /Pan francés/,
      /Gaseosa/,
      /Vela misionera/,
      /Papa amarilla/,
      ...BARRA,
    ],
  },
  {
    nombre: '10c con costo',
    abrir: async () => {
      conCosto(servidor, PAN, 1000, 50);
      await abrirDetalle(servidor, PAN);
      await screen.findByText('te cuesta');
    },
    tocables: [...DETALLE, 'Corregir'],
  },
  {
    nombre: '10c perdiendo y con stock negativo',
    abrir: async () => {
      const gaseosa = { ...GASEOSA, stock: -2 };
      conCosto(servidor, gaseosa, 320, 1);
      await abrirDetalle(servidor, gaseosa);
      await screen.findByText(TXT.pierdes);
    },
    tocables: [...DETALLE, 'Corregir'],
  },
  {
    nombre: '10c sin costo ni contar',
    abrir: async () => {
      await abrirDetalle(servidor, VELA);
      await screen.findByText(TXT.faltaCosto);
    },
    tocables: [...DETALLE, 'Contar', /Falta lo que te costó/],
  },
  {
    nombre: '10c sin poder ver el costo',
    abrir: async () => {
      servidor.responder('ver_producto_dueno', 'sin_conexion');
      await abrirDetalle(servidor, PAN);
      await screen.findByText(TXT.sinCostoPorRed);
    },
    tocables: [...DETALLE, 'Corregir'],
  },
  {
    nombre: '10c al volver de anotar',
    abrir: async () => {
      await abrirLlegada(servidor);
      await escribirCuanto('50');
      await enviar();
      await screen.findByText('Listo. Ahora hay 96.');
    },
    tocables: [...DETALLE, 'Corregir', /Falta lo que te costó/],
  },
  {
    nombre: '11c producto nuevo, perdiendo',
    abrir: async () => {
      await abrirNuevo(servidor);
      await escribir('Precio de venta', '0.70');
      await escribir('Te costó', '0.75');
      await escribir('¿Cuántos tienes ahora?', '60');
    },
    tocables: [...FORMULARIO, 'Precio de venta', 'Te costó', '¿Cuántos tienes ahora?'],
  },
  {
    nombre: '11c editar',
    abrir: async () => {
      conCosto(servidor, PAN, 1000, 50);
      await abrirEdicion(servidor, PAN);
      await avanzar(500);
    },
    tocables: [...FORMULARIO, 'Precio de venta', 'Te costó'],
  },
  {
    nombre: '11c al pasar a kilo',
    abrir: async () => {
      await abrirEdicion(servidor, GASEOSA);
      await avanzar(500);
      await elegir('Por kilo');
      await screen.findByText(/queda sin contar/);
    },
    tocables: [...FORMULARIO, 'Precio del kilo', 'Te costó el kilo'],
  },
  {
    nombre: '11c sin poder ver el costo',
    abrir: async () => {
      await abrirDetalle(servidor, PAN);
      await screen.findByText(TXT.faltaCosto);
      servidor.responder('ver_producto_dueno', 'sin_conexion');
      await tocar('Editar producto');
      await screen.findByText(TXT.noPudimosVerCosto);
    },
    tocables: [...FORMULARIO, 'Precio de venta', 'Te costó'],
  },
  {
    nombre: '11c con el costo cambiado por otro celular',
    abrir: async () => {
      conCosto(servidor, PAN, 1000, 50);
      await abrirEdicion(servidor, PAN);
      await avanzar(500);
      await escribir('Te costó', '0.25');
      servidor.otroCelularRecibe(PAN.id, { cantidad: 10, pagado: 220 });
      await tocar('Guardar producto');
      await screen.findByText(parte('Te cuesta S/ 0.22.'));
    },
    tocables: [...FORMULARIO, 'Precio de venta', 'Te costó'],
  },
  {
    nombre: '11c al reintentar uno ya creado',
    abrir: async () => {
      await abrirNuevo(servidor);
      await escribir('Nombre', 'Huevo suelto');
      await escribir('Precio de venta', '0.70');
      perderRespuesta('/v1/dueno/productos/');
      await tocar('Guardar producto');
      await avanzar(300);
      await escribir('Precio de venta', '0.80');
      await tocar('Guardar producto');
      await screen.findByText(TXT.paraCambiarStock);
    },
    tocables: [...FORMULARIO, 'Precio de venta', 'Te costó'],
  },
  {
    nombre: '12c',
    abrir: async () => {
      conCosto(servidor, PAN, 1000, 50);
      await abrirLlegada(servidor);
      await escribirCuanto('50');
      await escribir(PAGO, '17.50');
    },
    tocables: [...LLEGADA, 'Sumar 50 al stock'],
  },
  {
    nombre: '12c sin internet',
    abrir: async () => {
      await abrirLista(servidor, [PAN]);
      await reabrirSinInternet(servidor);
      await fireEvent.press(await tarjeta(PAN.nombre));
      await tocar('Llegó más');
      await avanzar(500);
      expect(encima().getByText(TXT.necesitaInternet)).toBeOnTheScreen();
    },
    tocables: [...LLEGADA, 'Sumar al stock'],
  },
  {
    nombre: '12c con `ya_guardado`',
    abrir: async () => {
      await abrirLlegada(servidor);
      await escribirCuanto('50');
      perderRespuesta('/v1/dueno/llegadas/');
      await enviar();
      await escribirCuanto('60');
      await enviar();
      expect(encima().getByRole('button', { name: 'Entendido' })).toBeOnTheScreen();
    },
    // La «X» puede seguir o no.
    tocables: ['Entendido'],
  },
  {
    nombre: '23 corregir',
    abrir: async () => {
      await abrirCorregir(servidor);
      await escribirCuanto('40');
      await elegir('Se malogró o se venció');
    },
    tocables: [...CORREGIR, 'Guardar: hay 40'],
  },
  {
    nombre: '23 con el stock cambiado',
    abrir: async () => {
      await abrirCorregir(servidor);
      await escribirCuanto('40');
      await elegir('Se malogró o se venció');
      servidor.otroCelularMueve(PAN.id, { stock: 44 });
      await enviar();
      expect(encima().getByText(new RegExp(MENSAJE.stockCambiado.slice(0, 20)))).toBeOnTheScreen();
    },
    tocables: [...CORREGIR, 'Guardar: hay 40'],
  },
  {
    nombre: '23 contar',
    abrir: async () => {
      await abrirCorregir(servidor, VELA);
      await escribirCuanto('40');
    },
    tocables: ['Cerrar', '¿Cuánto hay?', 'Guardar: hay 40'],
  },
];

const cumple = (nombre: string, esperado: Nombre) =>
  typeof esperado === 'string' ? nombre === esperado : esperado.test(nombre);

/** En las hojas solo cuenta la hoja; el detalle de atrás queda tapado. */
const nombresDeEncima = () => {
  const deEncima = new Set(tocablesDeEncima());
  const todos = nombresTocables();
  return elementosTocables().flatMap((e, i) => (deEncima.has(e) ? [todos[i]!] : []));
};

describe.each(PANTALLAS)('CA-20 · $nombre', ({ nombre, abrir, tocables }) => {
  it('se toca lo del plan, cada cosa con su nombre, y nada más', async () => {
    await abrir();
    const nombres = nombresDeEncima();
    for (const esperado of tocables) {
      const hay = nombres.filter((n) => cumple(n, esperado)).length;
      expect(`${String(esperado)}: ${hay}`).toBe(`${String(esperado)}: 1`);
    }
    const sobran = nombres.filter((n) => !tocables.some((e) => cumple(n, e)));
    expect(sobran.filter((n) => !(nombre.includes('ya_guardado') && n === 'Cerrar'))).toEqual([]);
    for (const elemento of tocablesDeEncima()) {
      if (elemento.type !== 'TextInput') expect(nombreLeido(elemento)).not.toBe('');
    }
  });

  it('lo que se toca mide 48 o más, la letra 14 o más y el contraste 4.5 o más', async () => {
    await abrir();
    expect(tocablesChicos()).toEqual([]);
    expect(letrasChicas()).toEqual([]);
    expect(contrasteBajo()).toEqual([]);
  });
});
