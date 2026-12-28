// CA-24 y los límites de siempre (spec 019; docs/diseno 02k, 03g, 09h, 10g, 11g y 38): en cada estado de
// «Pantallas», a 360 × 640 y a 390 × 844, se llega a todo, lo que se toca mide 48 y la letra, 14 o más.
import { act, fireEvent, screen } from 'expo-router/testing-library';
import { StyleSheet } from 'react-native';
import type { TestInstance } from 'test-renderer';

import { avanzar, avisos, escribir, prepararCelular, tocable, tocar } from '../acceso/tests/apoyo';
import { dejarDeMedir, medir } from '../acceso/tests/pantallas-celulares';
import { elMartes } from '../acceso/tests/resumen';
import { medidasDeSiempre, medirDe } from '../clientes/tests/pantallas';
import { cumpleLosLimites, tapados } from '../clientes/tests/pantallas-pagos';
import { cerrarApp } from '../productos/tests/catalogo';
import { GLORIA } from '../productos/tests/datos';
import { abrirDetalle, abrirLista, abrirNuevo } from '../productos/tests/pantallas';
import { camara, permiso } from '../tests/expo-camera';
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
  dejarDeMedir();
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

describe('019, C2 · «Foto» a 360 × 640 con la frase en dos renglones', () => {
  type Caja = Record<string, number | string | undefined>;
  const estilo = (deQue: unknown) => (StyleSheet.flatten(deQue as never) ?? {}) as Caja;
  const layout = (e: TestInstance, width: number, height: number) =>
    fireEvent(e, 'layout', { nativeEvent: { layout: { x: 0, y: 0, width, height } } });

  /**
   * Acomoda la pantalla como el celular: la frase mide `frase` y al recuadro de la cámara le quedan
   * `libres`, o lo menos que pida. Entrega los bordes de cada cosa, desde arriba del recuadro.
   */
  async function acomodar(frase: number, libres: number) {
    let alto = 0;
    const recuadro = () => screen.getByText(T.dentro).parent!;
    for (let vuelta = 0; vuelta < 3; vuelta += 1) {
      await layout(screen.getByText(T.dentro), 296, frase);
      alto = Math.max(libres, Number(estilo(recuadro().props.style).minHeight ?? 0));
      await layout(recuadro(), 320, alto);
    }
    const cuadros = recuadro()
      .children.filter((h): h is TestInstance => typeof h !== 'string')
      .map((h) => estilo(h.props.style))
      .filter((s) => typeof s.width === 'number' && s.width === s.height && !s.borderWidth);
    expect(cuadros).toHaveLength(1);
    const { top, left, width: lado } = cuadros[0] as Record<string, number>;
    const deLaCamara = estilo((camara.actual as unknown as { style: unknown }).style);
    const [arriba, abajo] = [Number(deLaCamara.top), alto - Number(deLaCamara.bottom)];
    return {
      lado: lado!,
      arriba: top!,
      abajo: top! + lado!,
      izquierda: left!,
      frase: alto - Number(estilo(screen.getByText(T.dentro).props.style).bottom) - frase,
      centro: top! + lado! / 2,
      centroDeLaCamara: (arriba + abajo) / 2,
      camaraTapaTodo: arriba <= 0 && abajo >= alto,
    };
  }

  // 22 de renglón por 1.3, dos veces. Con el aviso queda menos que lo mínimo.
  const DOS_RENGLONES = 57.2;
  it.each([
    ['sin aviso', null, 346],
    ['con un aviso', 'abrir', 238],
    ['con un aviso, y la pantalla sin lugar', 'guardar', 150],
  ] as const)('%s: el cuadro no la toca, no baja de 100 y la cámara sigue centrada en él', async (_, falla, libres) => {
    medir(360, 640, 1.3);
    await abrirNuevo(servidor, [GLORIA]);
    if (falla) {
      celular.achicador.falla = falla;
      await elegirUna();
      expect(avisos()).toHaveLength(1);
    } else await irAFoto();
    const medidas = await acomodar(DOS_RENGLONES, libres);
    expect(medidas.lado).toBeGreaterThanOrEqual(100);
    expect(medidas.arriba).toBeGreaterThanOrEqual(0);
    // Los 24 que deja el dibujo entre el cuadro y la frase, menos lo que se redondea.
    expect(medidas.frase - medidas.abajo).toBeGreaterThanOrEqual(23);
    expect(Math.abs(medidas.centro - medidas.centroDeLaCamara)).toBeLessThanOrEqual(0.5);
    expect(medidas.camaraTapaTodo).toBe(true);
    expect(tapados(await tocable(T.tomar), await tocable(T.galeria))).toEqual([]);
  });

  it('con la letra de siempre queda como el dibujo: 264, a 28 del borde', async () => {
    medir(360, 640);
    await abrirNuevo(servidor, [GLORIA]);
    await irAFoto();
    const { lado, arriba, izquierda, centro, centroDeLaCamara } = await acomodar(22, 352);
    expect([lado, arriba, izquierda]).toEqual([264, 28, 28]);
    expect(centro).toBe(centroDeLaCamara);
  });
});
