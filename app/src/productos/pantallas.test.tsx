// Las cuatro pantallas y la barra (spec 004, CA-20; plan.md, «Pantallas»): textos y estados, y lo
// de CA-15 (002) y RNF-09: tocables de 48, letra de 14, nombres para el lector y contraste 4.5.
import { act, screen } from 'expo-router/testing-library';

import {
  abrirApp,
  avanzar,
  campo,
  choque,
  escribir,
  guardarSesion,
  letrasChicas,
  MENSAJE,
  nombresTocables,
  prepararCelular,
  tocable,
  tocablesChicos,
  tocar,
  irALaLista,
} from '../acceso/tests/apoyo';
import { camara, enfocar, permiso } from '../tests/expo-camera';
import { DE_LA_TABLA, FRANCES, GLORIA } from './tests/datos';
import {
  abrirDetalle,
  abrirEdicion,
  abrirEscaner,
  abrirLista,
  abrirNuevo,
  contrasteBajo,
  escapar,
  reabrirSinInternet,
  salirDeCasilla,
  TEXTO,
} from './tests/pantallas';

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

type Nombre = string | RegExp;
type Pantalla = {
  nombre: string;
  abrir: () => Promise<unknown>;
  textos: (string | RegExp)[];
  /** Lo que se puede tocar: esto, y nada más que esto y lo `opcional`. */
  tocables: Nombre[];
  opcionales?: Nombre[];
};

const BUSCAR = 'Buscar por nombre o código';
// 006: «Inicio» reemplaza a «Ajustes» en la barra. 010, CA-32: y «Fiados». 015, CA-13: y «Resumen».
const BARRA = ['Productos', 'Escanear', 'Inicio', 'Fiados', 'Resumen'];
const tarjetaDe = (nombre: string) => new RegExp(escapar(nombre));
// 018: la cabeza de «Productos» suma «Etiquetas» junto al «+».
const CABEZA = ['Producto nuevo', 'Etiquetas'];
const TARJETAS = [GLORIA, FRANCES].map((p) => tarjetaDe(p.nombre));
const DOS = [GLORIA, FRANCES];
// 017: los filtros de la lista. Ninguno de estos dos está contado ni tiene fecha: van sin número.
const FILTROS = ['Todos', 'Se acaban', 'Por vencer'];
const ESCANER = ['Volver', 'Escribir el número'];
const CON_LUZ = [...ESCANER, 'Prender la luz'];
const FORMULARIO = [
  'Volver',
  // 019: la caja de la foto.
  'Tomar foto (opcional)',
  'Código de barras',
  'Escanear código',
  'Nombre',
  'Por unidad',
  'Por kilo',
  'Precio de venta',
  'Te costó',
  'Guardar producto',
  // 017: con cuánto avisa y las tres casillas de la fecha.
  'Avísame cuando queden (opcional)',
  'Día',
  'Mes',
  'Año',
];
/** Solo al crear. */
const NUEVO = [...FORMULARIO, '¿Cuántos tienes ahora?'];
const textosFormulario = [
  'Código de barras',
  TEXTO.ayudaCodigo,
  'Nombre',
  'Por unidad',
  'Por kilo',
  'Precio de venta',
  'S/',
  'Te costó',
  'Guardar producto',
];
const textosNuevo = [
  ...textosFormulario,
  '¿Cuántos tienes ahora?',
  'unidades',
  'Si no lo sabes, déjalo vacío y cuéntalo después. Si no queda nada, escribe 0.',
];

async function escanear(codigo: string) {
  await abrirEscaner(servidor);
  await enfocar(codigo);
  await avanzar(300);
}

async function escanearSinInternet() {
  await abrirLista(servidor);
  await reabrirSinInternet(servidor);
  await tocar('Escanear');
  await tocable('Escribir el número');
  await enfocar('7750182002837');
  await avanzar(3500);
}

const PANTALLAS: Pantalla[] = [
  {
    nombre: '09b con productos',
    abrir: () => abrirLista(servidor, DOS),
    textos: ['Productos', 'Bodega inventada', 'Sin contar', 'S/ 4.50', 'Inicio'],
    tocables: [...CABEZA, BUSCAR, ...FILTROS, ...TARJETAS, ...BARRA],
  },
  {
    nombre: '09b vacía',
    abrir: () => abrirLista(servidor, []),
    textos: ['Productos', 'Bodega inventada', TEXTO.vacia, TEXTO.vaciaDetalle, 'Agregar producto'],
    tocables: [...CABEZA, BUSCAR, 'Agregar producto', ...BARRA],
  },
  {
    nombre: '09b sin resultados',
    abrir: async () => {
      await abrirLista(servidor, DOS);
      await escribir(BUSCAR, 'xyz');
      await screen.findByText(TEXTO.sinResultados);
    },
    textos: ['Productos', TEXTO.sinResultados, TEXTO.sinResultadosDetalle],
    tocables: [...CABEZA, BUSCAR, ...FILTROS, ...BARRA],
  },
  {
    nombre: '09b sin internet',
    abrir: async () => {
      await abrirLista(servidor, DOS);
      await reabrirSinInternet(servidor);
      await screen.findByText(TEXTO.notaSinInternet);
    },
    textos: ['Productos', 'Bodega inventada', TEXTO.notaSinInternet],
    tocables: [...CABEZA, BUSCAR, ...FILTROS, ...TARJETAS, ...BARRA],
  },
  {
    nombre: '09b sin catálogo ni internet',
    abrir: async () => {
      guardarSesion();
      // Dos fallos: la de «Inicio» y la de la lista.
      servidor.cortado = true;
      await abrirApp();
      await irALaLista();
      await screen.findByText(MENSAJE.sinConexion);
    },
    textos: ['Productos', MENSAJE.sinConexion, 'Probar de nuevo'],
    tocables: ['Probar de nuevo', ...BARRA],
    opcionales: [...CABEZA, BUSCAR],
  },
  {
    nombre: '09b bajando la primera vez',
    abrir: async () => {
      guardarSesion();
      servidor.responder('listar_productos', 'colgado', 'colgado');
      await abrirApp();
      await irALaLista();
      await screen.findByText(TEXTO.bajando);
    },
    textos: ['Productos', TEXTO.bajando],
    tocables: [...BARRA],
    opcionales: [...CABEZA, BUSCAR],
  },
  {
    nombre: '03b con la cámara',
    abrir: () => abrirEscaner(servidor),
    textos: ['Escanear', TEXTO.apunta, 'Escribir el número'],
    tocables: CON_LUZ,
  },
  {
    nombre: '03b encontrado',
    abrir: () => escanear(GLORIA.codigo),
    textos: ['Escanear', GLORIA.nombre, 'S/ 4.50 · sin contar'],
    // 006: al entrar en la venta se suman «Quitar uno», su línea y «Ver venta».
    tocables: [
      ...CON_LUZ,
      /^Leche Gloria 400 g, S\/\s/,
      'Quitar uno',
      /1 × S\/\s/,
      /^Ver venta/,
    ],
  },
  {
    nombre: '03b no existe',
    abrir: () => escanear('7750182002837'),
    textos: [TEXTO.noExiste, '7750182002837', 'Crear producto'],
    tocables: [...CON_LUZ, 'Crear producto'],
  },
  {
    nombre: '03b de otra tienda',
    abrir: () => escanear('2000000000015'),
    textos: [TEXTO.otraTienda, TEXTO.otraTiendaDetalle, 'Crear producto'],
    tocables: [...CON_LUZ, 'Crear producto'],
  },
  {
    nombre: '03b sin internet',
    abrir: escanearSinInternet,
    textos: [TEXTO.noGuardado, TEXTO.noGuardadoDetalle, 'Probar de nuevo'],
    tocables: [...CON_LUZ, 'Probar de nuevo'],
  },
  {
    nombre: '03b escribiendo, con un número mal',
    abrir: async () => {
      await abrirEscaner(servidor);
      await tocar('Escribir el número');
      await escribir('Número del código', '7751271021970');
      await tocar('Buscar');
      await screen.findByText(TEXTO.numeroMal);
    },
    textos: ['Escanear', 'Número del código', 'Buscar', TEXTO.numeroMal],
    tocables: ['Volver', 'Prender la luz', 'Número del código', 'Buscar'],
    opcionales: ['Escribir el número'],
  },
  {
    nombre: '03b sin permiso',
    abrir: async () => {
      permiso.actual = 'negado';
      await abrirEscaner(servidor);
    },
    textos: ['Escanear', TEXTO.permiso, 'Permitir cámara', 'Escribir el número'],
    tocables: [...ESCANER, 'Permitir cámara'],
  },
  {
    nombre: '03b sin permiso para siempre',
    abrir: async () => {
      permiso.actual = 'negado_siempre';
      await abrirEscaner(servidor);
    },
    textos: ['Escanear', TEXTO.permisoSiempre, 'Abrir ajustes'],
    tocables: [...ESCANER, 'Abrir ajustes'],
  },
  {
    nombre: '03b con la cámara que falla',
    abrir: async () => {
      await abrirEscaner(servidor);
      await act(() => camara.actual?.onMountError?.({ message: 'x' }));
      await screen.findByText(TEXTO.camaraFalla);
    },
    textos: ['Escanear', TEXTO.camaraFalla, 'Probar de nuevo'],
    tocables: [...ESCANER, 'Probar de nuevo'],
    opcionales: ['Prender la luz'],
  },
  {
    nombre: '10b detalle',
    abrir: () => abrirDetalle(servidor, FRANCES),
    textos: [
      FRANCES.nombre,
      'Se vende por unidad',
      FRANCES.codigo,
      'Código creado por la app',
      '—',
      'sin contar',
      'Falta lo que te costó',
      'Escríbelo y verás cuánto ganas.',
      'Llegó más',
      'Contar',
    ],
    tocables: [
      'Volver',
      'Editar producto',
      /Falta lo que te costó/,
      'Llegó más',
      'Contar',
      'Imprimir etiqueta',
      ...BARRA,
    ],
  },
  {
    nombre: '11b producto nuevo',
    abrir: () => abrirNuevo(servidor),
    textos: ['Producto nuevo', ...textosNuevo],
    tocables: NUEVO,
  },
  {
    nombre: '11b editar producto',
    abrir: () => abrirEdicion(servidor, GLORIA),
    textos: ['Editar producto', ...textosFormulario],
    tocables: FORMULARIO,
  },
  {
    nombre: '11b con un código repetido',
    abrir: async () => {
      await abrirNuevo(servidor);
      await escribir('Código de barras', GLORIA.codigo);
      await salirDeCasilla('Código de barras');
      await screen.findByText('Ese código ya es de «Leche Gloria 400 g».');
    },
    textos: ['Ese código ya es de «Leche Gloria 400 g».', 'Ver ese producto'],
    tocables: [...NUEVO, 'Ver ese producto'],
  },
  {
    nombre: '11b sin internet',
    abrir: async () => {
      await abrirLista(servidor);
      await reabrirSinInternet(servidor);
      await tocar('Producto nuevo');
      await campo('Código de barras');
      await avanzar(500);
    },
    textos: [TEXTO.necesitaInternet, 'Guardar producto'],
    tocables: NUEVO,
  },
  {
    nombre: '11b con el producto cambiado',
    abrir: async () => {
      await abrirEdicion(servidor, GLORIA);
      servidor.responder(
        'guardar_producto_dueno',
        choque('producto_cambiado', { ...GLORIA, precio: 480, edicion: 2 }),
      );
      await tocar('Guardar producto');
      await screen.findByText(MENSAJE.productoCambiado);
    },
    textos: [MENSAJE.productoCambiado, 'Ahora está así: Leche Gloria 400 g, por unidad, S/ 4.80.'],
    tocables: FORMULARIO,
  },
];

const cumple = (nombre: string, esperado: Nombre) =>
  typeof esperado === 'string' ? nombre === esperado : esperado.test(nombre);

describe.each(PANTALLAS)('CA-20 · $nombre', ({ abrir, textos, tocables, opcionales = [] }) => {
  it('tiene los textos del plan', async () => {
    await abrir();
    for (const texto of textos) {
      expect(screen.queryAllByText(texto).length ? texto : `falta: ${texto}`).toBe(texto);
    }
  });

  it('se toca lo que dice el plan, con su nombre, y nada más', async () => {
    await abrir();
    const nombres = nombresTocables();
    for (const esperado of tocables) {
      const hay = nombres.filter((n) => cumple(n, esperado)).length;
      expect(`${String(esperado)}: ${hay}`).toBe(`${String(esperado)}: 1`);
    }
    const sobran = nombres.filter((n) => ![...tocables, ...opcionales].some((e) => cumple(n, e)));
    expect(sobran).toEqual([]);
  });

  it('lo que se toca mide 48 o más, la letra 14 o más y el contraste 4.5 o más', async () => {
    await abrir();
    expect(tocablesChicos()).toEqual([]);
    expect(letrasChicas()).toEqual([]);
    expect(contrasteBajo()).toEqual([]);
  });
});

describe('CA-20 · textos dentro de las casillas', () => {
  it('la casilla de buscar dice «Buscar por nombre o código»', async () => {
    await abrirLista(servidor);
    expect(screen.getByPlaceholderText(BUSCAR)).toBeOnTheScreen();
  });

  it('la casilla del código dice «Escanea o escribe»', async () => {
    await abrirNuevo(servidor, DE_LA_TABLA);
    expect(screen.getByPlaceholderText('Escanea o escribe')).toBeOnTheScreen();
  });
});
