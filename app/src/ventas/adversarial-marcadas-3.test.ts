// Tercera ronda del ataque a «Ventas por revisar» (spec 014, R1): pedidos que se cruzan al azar. Cada
// respuesta llega cuando quiere, con lo que había al pedirla o con lo de ahora, o no llega.
import { act, renderRouter } from 'expo-router/testing-library';

import { error, guardarSesion, MENSAJE, prepararCelular, type Puesta } from '../acceso/tests/apoyo';
import { EL_23 } from '../acceso/tests/celulares';
import { cerrarApp, correr } from '../productos/tests/catalogo';
import { useCatalogo } from '../productos/useCatalogo';
import { idDeVenta } from './tests/archivos';
import { type LasMarcadas, muchasMarcadas, usarMarcadas } from './tests/marcadas';
import { irA } from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
let ultimo: LasMarcadas;
beforeEach(() => {
  jest.useFakeTimers();
  irA(EL_23);
  servidor = prepararCelular();
  guardarSesion();
});
afterEach(async () => {
  servidor.sinRespuestasPuestas();
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

function Pantalla() {
  useCatalogo();
  ultimo = usarMarcadas()();
  return null;
}

/** Al azar, pero siempre igual con la misma semilla. */
function azar(semilla: number) {
  let s = semilla * 7919 + 1;
  return (hasta: number) => {
    s = (Math.imul(s, 1103515245) + 12345) & 0x7fffffff;
    return (s >> 8) % hasta;
  };
}

const PASOS = 60;
const RESPUESTAS = 400;

it.each(Array.from({ length: 12 }, (_, i) => i + 1))(
  'semilla %i: ni huecos ni repetidas, y si quedan más está pidiéndolas o lo dice',
  async (semilla) => {
    const al = azar(semilla);
    let hay = 1 + al(60);
    servidor.marcadas = muchasMarcadas(hay);
    const soltar = Array.from({ length: RESPUESTAS }, () => servidor.retener('ver_ventas_marcadas'));
    /** Cada pedido: desde cuál y qué habría contestado al salir. */
    const pedidos: { desde: number | null; entonces: Puesta; suelto: boolean }[] = [];
    const pagina = (desde: number | null): Puesta => {
      const tope = desde === null ? hay : desde - 1;
      const cuantas = Math.min(20, tope);
      return {
        status: 200,
        cuerpo: {
          ventas: servidor.marcadas
            .slice(tope - cuantas, tope)
            .reverse()
            .map(({ venta, motivos, version }) => ({
              ...{ venta, motivos, nueva: version > servidor.revisadasHasta },
            })),
          nuevas: Math.max(0, hay - servidor.revisadasHasta),
          hasta: hay,
          hay_mas: tope > 20,
        },
      };
    };
    const anotar = () => {
      const cursores = servidor.paginasDeMarcadas();
      for (let i = pedidos.length; i < cursores.length; i += 1) {
        const n = servidor.marcadas.find(({ venta }) => venta.id === cursores[i])?.version ?? null;
        pedidos.push({ desde: n, entonces: pagina(n), suelto: false });
      }
    };
    const numeros = () => ultimo.ventas.map((v) => v.venta.total / 100);
    /** La última que se veía cuando la persona llegó al final y se pidió la siguiente. */
    let alFinal: number | null = null;
    const historia: string[] = [];

    const revisarTodo = () => {
      const vistas = numeros();
      const donde = historia.join(' · ');
      const seguidas = vistas.map((_, i) => vistas[0]! - i);
      expect({ donde, vistas }).toEqual({ donde, vistas: seguidas });
      const abajo = vistas.at(-1);
      if (abajo !== undefined && !ultimo.hayMas) {
        expect({ donde, abajo }).toEqual({ donde, abajo: 1 });
        expect({ donde, masFallo: ultimo.masFallo }).toEqual({ donde, masFallo: false });
      }
      const cual = ultimo.ventas.findIndex((v) => !v.nueva);
      if (cual >= 0) {
        expect({ donde, debajo: ultimo.ventas.slice(cual).some((v) => v.nueva) }).toEqual({
          donde,
          debajo: false,
        });
      }
      if (alFinal === null) return;
      if (abajo! < alFinal || !ultimo.hayMas) alFinal = null;
      else if (!ultimo.masFallo) {
        const viene = pedidos.some((p) => !p.suelto && p.desde === abajo);
        expect({ donde, abajo, viene }).toEqual({ donde, abajo, viene: true });
        alFinal = abajo!;
      }
    };
    const dar = async (como: () => void) => {
      await act(como);
      await correr();
      anotar();
      revisarTodo();
    };
    const contestar = (i: number, puesta: Puesta) => {
      pedidos[i]!.suelto = true;
      soltar[i]!(puesta);
    };

    await renderRouter({ index: Pantalla, ingreso: () => null });
    await correr();
    anotar();
    for (let paso = 0; paso < PASOS; paso += 1) {
      const que = al(10);
      const enCamino = pedidos.flatMap((p, i) => (p.suelto ? [] : [i]));
      if (que < 2 && ultimo.ventas.length > 0) {
        historia.push('más');
        if (ultimo.hayMas) alFinal = numeros().at(-1)!;
        await dar(() => ultimo.traerMas());
      } else if (que === 2) {
        historia.push('refrescar');
        await dar(() => ultimo.refrescar());
      } else if (que === 3) {
        const llegan = 1 + al(27);
        hay += llegan;
        servidor.marcadas = muchasMarcadas(hay);
        historia.push(`llegan ${llegan}`);
      } else if (que === 4) {
        historia.push('revisar');
        await dar(() => void ultimo.revisar());
      } else if (enCamino.length > 0) {
        const i = enCamino[al(enCamino.length)]!;
        const como = al(5);
        const puesta: Puesta =
          como === 0
            ? error(503, 'no_disponible', MENSAJE.noDisponible)
            : como < 3
              ? pedidos[i]!.entonces
              : pagina(pedidos[i]!.desde);
        historia.push(`${como === 0 ? 'falla' : 'llega'} ${pedidos[i]!.desde ?? 'la primera'}`);
        await dar(() => contestar(i, puesta));
      }
    }
    // Lo que quedó en camino llega, y la persona baja hasta el final.
    for (let vez = 0; vez < 60; vez += 1) {
      const i = pedidos.findIndex((p) => !p.suelto);
      if (i >= 0) await dar(() => contestar(i, pagina(pedidos[i]!.desde)));
      else if (vez === 0 || !(numeros()[0] === hay)) await dar(() => ultimo.refrescar());
      else if (ultimo.hayMas) await dar(() => ultimo.traerMas());
      else break;
    }
    expect(numeros()).toEqual(Array.from({ length: hay }, (_, i) => hay - i));
    expect(ultimo).toMatchObject({ estado: 'lista', hayMas: false, masFallo: false });
    // Ningún pedido en bucle.
    expect(pedidos.length).toBeLessThan(PASOS + 60);
    expect(idDeVenta(1)).toBe(ultimo.ventas.at(-1)!.venta.id);
  },
);
