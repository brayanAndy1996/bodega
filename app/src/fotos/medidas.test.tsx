// CA-24 y los límites de siempre (spec 019; docs/diseno 02k, 03g, 09h, 10g, 11g y 38): en cada estado de
// «Pantallas», a 360 × 640 y a 390 × 844, se llega a todo, lo que se toca mide 48 y la letra, 14 o más.
import { act, fireEvent, screen } from 'expo-router/testing-library';
import { StyleSheet } from 'react-native';
import type { TestInstance } from 'test-renderer';

import { avanzar, avisos, escribir, prepararCelular, tocable, tocar } from '../acceso/tests/apoyo';
import { elMartes } from '../acceso/tests/resumen';
import { medidasDeSiempre, medirDe } from '../clientes/tests/pantallas';
import { cumpleLosLimites, tapados } from '../clientes/tests/pantallas-pagos';
import { cerrarApp } from '../productos/tests/catalogo';
import { GLORIA } from '../productos/tests/datos';
import { abrirDetalle, abrirLista, abrirNuevo } from '../productos/tests/pantallas';
import { permiso } from '../tests/expo-camera';
import { seEscondePor, vaEnLoQueSeDesplaza } from '../ventas/tests/alturas';
import { abrirInicio, escanear, HUEVO, irAEscanear } from '../ventas/tests/pantallas';
import { GASEOSA, LECHE, QUESO } from '../ventas/tests/ventas';
import {
  asentar,
  conFoto,
  elegirUna,
  enLaCaja,
  fotosALaVista,
  guardar,
  irAFoto,
  laCaja,
  T,
} from './tests/apoyo';
import { celular, prepararModulos } from './tests/modulos';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);
jest.mock('expo-file-system', () =>
  jest.requireActual<typeof import('./tests/modulos')>('./tests/modulos').archivos,
);
jest.mock('expo-image-picker', () =>
  jest.requireActual<typeof import('./tests/modulos')>('./tests/modulos').selector,
);
jest.mock('expo-image-manipulator', () =>
  jest.requireActual<typeof import('./tests/modulos')>('./tests/modulos').achicador,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
  prepararModulos();
});
afterEach(async () => {
  medidasDeSiempre();
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

const altoDe = (e: TestInstance) => {
  const { height, minHeight } = (StyleSheet.flatten(e.props.style as never) ?? {}) as {
    height?: number;
    minHeight?: number;
  };
  return height ?? minHeight;
};

/** «Producto nuevo» lleno y con la foto elegida. */
async function conElegida() {
  await abrirNuevo(servidor, [GLORIA]);
  await escribir('Nombre', 'Leche evaporada Vaquita 400 g');
  await escribir('Precio de venta', '4.50');
  await elegirUna();
  expect(enLaCaja()).toBe(1);
}

/** Los estados de plan.md, «Pantallas», menos los que no son de esta spec. */
const ESTADOS: [string, () => Promise<void>][] = [
  [
    '11g, sin foto',
    async () => {
      await abrirNuevo(servidor, [GLORIA]);
      expect(altoDe(await tocable(T.tomarOpcional))).toBe(104);
    },
  ],
  [
    '11g, con foto',
    async () => {
      await conElegida();
      expect(laCaja()).toHaveLength(1);
      for (const boton of [T.cambiar, T.quitar]) {
        expect([boton, altoDe(await tocable(boton))]).toEqual([boton, 48]);
      }
    },
  ],
  [
    '11g, guardado pero falta la foto',
    async () => {
      await conElegida();
      servidor.responder('poner_foto', 'sin_conexion');
      await guardar();
      expect(avisos()).toEqual([T.faltaLaFoto]);
    },
  ],
  [
    '38, la cámara',
    async () => {
      await abrirNuevo(servidor, [GLORIA]);
      await irAFoto();
      expect(screen.getByText(T.dentro)).toBeOnTheScreen();
    },
  ],
  [
    '38, sin permiso',
    async () => {
      permiso.actual = 'negado';
      await abrirNuevo(servidor, [GLORIA]);
      await irAFoto();
      expect(screen.getByText(T.faltaPermiso)).toBeOnTheScreen();
    },
  ],
  [
    '38, el permiso negado para siempre',
    async () => {
      permiso.actual = 'negado_siempre';
      await abrirNuevo(servidor, [GLORIA]);
      await irAFoto();
      expect(screen.getByText(T.negadoSiempre)).toBeOnTheScreen();
    },
  ],
  [
    '38, preparando',
    async () => {
      celular.achicador.espera = new Promise(() => {});
      await abrirNuevo(servidor, [GLORIA]);
      await irAFoto();
      await tocar(T.tomar);
      await avanzar(300);
      expect(screen.getByText(T.preparando)).toBeOnTheScreen();
    },
  ],
  [
    '38, no se pudo abrir la elegida',
    async () => {
      celular.achicador.falla = 'abrir';
      await abrirNuevo(servidor, [GLORIA]);
      await elegirUna();
      expect(screen.getByText(T.noSeAbre)).toBeOnTheScreen();
    },
  ],
  [
    '38, sin espacio',
    async () => {
      celular.achicador.falla = 'guardar';
      await abrirNuevo(servidor, [GLORIA]);
      await elegirUna();
      expect(screen.getByText(T.sinEspacio)).toBeOnTheScreen();
    },
  ],
  [
    '10g, el detalle',
    async () => {
      await abrirDetalle(servidor, conFoto(servidor, GLORIA, 1));
      await asentar();
      expect(fotosALaVista()).toHaveLength(1);
    },
  ],
  [
    '09h, «Productos»',
    async () => {
      await abrirLista(servidor, [conFoto(servidor, LECHE, 1), GASEOSA]);
      await asentar();
      expect(fotosALaVista()).toHaveLength(1);
    },
  ],
  [
    '02k, «Inicio»',
    async () => {
      servidor.resumen = elMartes();
      const tienda = [conFoto(servidor, LECHE, 1), conFoto(servidor, HUEVO, 2), QUESO];
      await abrirInicio(servidor, tienda);
      await asentar();
      expect(fotosALaVista()).toHaveLength(2);
    },
  ],
  [
    '03g, «Escanear»',
    async () => {
      await abrirInicio(servidor, [conFoto(servidor, LECHE, 1), GASEOSA]);
      await irAEscanear();
      await escanear(LECHE);
      await asentar();
      expect(fotosALaVista()).toHaveLength(1);
    },
  ],
];

describe.each([
  [390, 844],
  [360, 640],
])('CA-24 · a %i × %i', (ancho, alto) => {
  beforeEach(() => medirDe(ancho, alto));

  it.each(ESTADOS)('%s', async (_, llegar) => {
    await llegar();
    cumpleLosLimites();
  });

  it('en «Foto», los botones y la nota se ven sin desplazar', async () => {
    await abrirNuevo(servidor, [GLORIA]);
    await irAFoto();
    const nota = screen.getByText(T.soloTuBodega);
    const botones = [await tocable(T.tomar), await tocable(T.galeria)];
    expect([nota, ...botones].map(seEscondePor)).toEqual([0, 0, 0]);
    expect(tapados(nota, ...botones)).toEqual([]);
  });

  it('con el aviso puesto, «Guardar producto» sigue a la vista y se llega a la caja', async () => {
    await conElegida();
    servidor.responder('poner_foto', 'sin_conexion');
    await guardar();
    const guardarOtraVez = await tocable('Guardar producto');
    expect(vaEnLoQueSeDesplaza(guardarOtraVez)).toBe(false);
    expect(tapados(guardarOtraVez, laCaja()[0]!, await tocable(T.quitar))).toEqual([]);
    await act(async () => {
      await fireEvent.press(guardarOtraVez);
    });
    await avanzar(500);
    expect(servidor.de('poner_foto')).toHaveLength(2);
  });
});
