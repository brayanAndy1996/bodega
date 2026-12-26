// CA-22, CA-23 y los límites de siempre (spec 014; plan.md, «Pantallas»; docs/diseno 02h, 25b y 34):
// «Ventas por revisar» en cada estado, dibujado o no, y sus dos entradas. A 360 × 640, 360 × 800 y
// 390 × 844, también con la letra grande: nada queda tapado, el botón se alcanza siempre y nada flota.
import type { TestInstance } from 'test-renderer';

import {
  avanzar,
  error,
  guardarSesion,
  MENSAJE,
  prepararCelular,
  tocable,
} from '../acceso/tests/apoyo';
import { EL_23 } from '../acceso/tests/celulares';
import {
  avisosTapados,
  dejarDeMedir,
  flotan,
  horasPartidas,
  medir,
} from '../acceso/tests/pantallas-celulares';
import { cumpleLosLimites, tapados } from '../clientes/tests/pantallas-pagos';
import { cerrarApp } from '../productos/tests/catalogo';
import { desdeAbajo, seEscondePor, vaEnLoQueSeDesplaza } from './tests/alturas';
import { escribirVentasDeLa006 } from './tests/archivos';
import { yaVendida } from './tests/hechas';
import {
  ANTES_DEL_CIERRE,
  HORA_CORREGIDA,
  lasDelDibujo,
  LLEGO_TRAS_CONTAR,
  muchasMarcadas,
  PRECIO_DISTINTO,
  rechazada,
  TEXTO_014 as T,
  TOTAL_DISTINTO,
  TRAS_UN_CIERRE,
  unaMarcada,
} from './tests/marcadas';
import { arrancar, boton, pulsar, seLee } from './tests/pantallas';
import { irA, LECHE, TIENDA_POR_KILO } from './tests/ventas';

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
  irA(EL_23);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
  guardarSesion();
});
afterEach(async () => {
  dejarDeMedir();
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const abrir = async (ruta = '/marcadas') => {
  await arrancar(EL_23, ruta);
  await avanzar(500);
};
const LARGO = 'Detergente en polvo con aroma a lavanda, bolsa grande 4.5 kg';

/** Deja la pantalla en ese estado y devuelve lo que queda pegado abajo, de abajo arriba. */
type Estado = [string, () => Promise<TestInstance[]>];
const ESTADOS: Estado[] = [
  [
    'tres nuevas y una revisada',
    async () => {
      lasDelDibujo(servidor);
      await abrir();
      return [await boton(T.yaRevise(3))];
    },
  ],
  [
    'una con todos los motivos, el nombre y el monto más largos',
    async () => {
      const productos = [1, 2, 3].map((n) => ({
        nombre: `${LARGO.slice(0, 58)} ${n}`,
        se_vende_por: 'kilo' as const,
      }));
      servidor.marcadas = [
        unaMarcada(1, { primero: LARGO, lineas: 200, total: 99_999_999, medio: 'yape_plin' }, [
          ANTES_DEL_CIERRE,
          HORA_CORREGIDA,
          TOTAL_DISTINTO,
          {
            motivo: 'precio_distinto',
            productos: productos.map((p) => ({ ...p, cobrado: 9_999_998, catalogo: 9_999_999 })),
            mas: 197,
          },
          {
            motivo: 'llego_tras_contar',
            productos: productos.map((p) => ({ ...p, cantidad: 999_999 })),
            mas: 197,
          },
        ]),
      ];
      await abrir();
      return [await boton(T.yaLaRevise)];
    },
  ],
  [
    'solo revisadas, una anulada',
    async () => {
      servidor.marcadas = [
        unaMarcada(1, { anulada: true }, [TRAS_UN_CIERRE]),
        unaMarcada(2, {}, [PRECIO_DISTINTO, LLEGO_TRAS_CONTAR]),
      ];
      servidor.revisadasHasta = 2;
      await abrir();
      await seLee(T.revisadas);
      return [];
    },
  ],
  [
    'veinte, y faltan más',
    async () => {
      servidor.marcadas = muchasMarcadas(45);
      await abrir();
      return [await boton(T.yaRevise(45))];
    },
  ],
  [
    'vacía',
    async () => {
      await abrir();
      await seLee(T.ninguna, T.siLlega);
      return [];
    },
  ],
  [
    'sin internet, con la lista',
    async () => {
      lasDelDibujo(servidor);
      await abrir();
      servidor.cortado = true;
      await avanzar(31_000);
      await seLee(T.puedeHaberMas);
      return [await boton(T.yaRevise(3))];
    },
  ],
  [
    'sin internet y sin lista',
    async () => {
      servidor.cortado = true;
      await abrir();
      await seLee(T.paraVer);
      await boton(T.probar);
      return [];
    },
  ],
  [
    'al revisar no contestó',
    async () => {
      lasDelDibujo(servidor);
      await abrir();
      servidor.responder('revisar_ventas_marcadas', 'sin_conexion');
      await pulsar(T.yaRevise(3));
      await seLee(T.sinRespuesta);
      return [await boton(T.yaRevise(3))];
    },
  ],
  [
    'al revisar, el servidor no pudo',
    async () => {
      lasDelDibujo(servidor);
      await abrir();
      servidor.responder(
        'revisar_ventas_marcadas',
        error(503, 'no_disponible', MENSAJE.noDisponible),
      );
      await pulsar(T.yaRevise(3));
      await seLee(MENSAJE.noDisponible);
      return [await boton(T.yaRevise(3))];
    },
  ],
  [
    'guardando',
    async () => {
      lasDelDibujo(servidor);
      await abrir();
      servidor.responder('revisar_ventas_marcadas', 'colgado');
      await pulsar(T.yaRevise(3));
      await seLee(T.guardando);
      return [];
    },
  ],
  [
    'un vendedor (403)',
    async () => {
      servidor.esVendedor = true;
      await abrir();
      await seLee(MENSAJE.soloDueno);
      return [];
    },
  ],
  [
    'cargando',
    async () => {
      servidor.responder('ver_ventas_marcadas', 'colgado', 'colgado');
      await abrir();
      await seLee(T.titulo);
      return [];
    },
  ],
];
const ENTRADAS: Estado[] = [
  [
    '«Inicio», con el aviso debajo del de no aceptadas',
    async () => {
      lasDelDibujo(servidor);
      escribirVentasDeLa006({ cola: [rechazada(8)] });
      await abrir('/inicio');
      return [await boton(/^3 ventas por revisar/)];
    },
  ],
  [
    '«Ventas», con nuevas',
    async () => {
      lasDelDibujo(servidor);
      yaVendida(servidor, 1, 450, [[LECHE, 1]]);
      await abrir('/ventas');
      return [await boton(/^Ventas por revisar/)];
    },
  ],
  [
    '«Ventas», ya revisadas',
    async () => {
      lasDelDibujo(servidor);
      servidor.revisadasHasta = 4;
      yaVendida(servidor, 1, 450, [[LECHE, 1]]);
      await abrir('/ventas');
      return [await boton(/^Ventas por revisar/)];
    },
  ],
];

const GRANDE = 1.3;
const TAMANOS = [
  [360, 640, 1],
  [360, 640, GRANDE],
  [360, 800, 1],
  [360, 800, GRANDE],
  [390, 844, 1],
  [390, 844, GRANDE],
] as const;

describe.each(TAMANOS)('en %i × %i, letra × %d', (width, height, letra) => {
  beforeEach(() => medir(width, height, letra));

  it.each(ESTADOS)('«Ventas por revisar», %s', async (_, poner) => {
    const pegados = await poner();
    await avanzar(300);
    cumpleLosLimites();
    expect(horasPartidas()).toEqual([]);
    expect(avisosTapados()).toEqual([]);
    expect(tapados(...(pegados.length ? pegados : [await tocable('Volver')]))).toEqual([]);
    // El botón no se desplaza con la lista: está siempre, y de 56 de alto como los demás.
    for (const pegado of pegados) {
      expect(vaEnLoQueSeDesplaza(pegado)).toBe(false);
      const { desde, hasta } = desdeAbajo(pegado);
      expect(hasta - desde).toBeGreaterThanOrEqual(48);
    }
    expect(flotan(...pegados)).toEqual([]);
  });

  it.each(ENTRADAS)('%s', async (_, poner) => {
    const [entrada] = await poner();
    cumpleLosLimites();
    expect(tapados(entrada!)).toEqual([]);
  });
});

it.each([
  [360, 640],
  [360, 800],
  [390, 844],
])('en %i × %i, la primera nueva se ve entera sin desplazar', async (width, height) => {
  medir(width, height);
  lasDelDibujo(servidor);
  await abrir();
  expect(seEscondePor(await boton(/^Venta por revisar, S\/\s17\.00/))).toBe(0);
});
