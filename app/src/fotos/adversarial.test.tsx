// Ataques a las fotos del celular (spec 019), sin pantallas: la sesión que cambia en cada paso de bajar,
// poner o preparar una, y una foto que nunca se va a poder guardar.
import { act, render, screen } from '@testing-library/react-native';
import { Text } from 'react-native';

import { error, MENSAJE, OTRO_TOKEN, prepararCelular, TOKEN } from '../acceso/tests/apoyo';
import { abrirCatalogo, borrarCatalogo } from '../productos/catalogo';
import { abrirComo, AJENA, cerrarApp, SESION } from '../productos/tests/catalogo';
import { productos } from '../productos/tests/datos';
import { borrarElegida } from './reducir';
import { asentar, conFoto, idDeFoto, lasGuardadas, loDeReducir, rutaDeFoto } from './tests/apoyo';
import {
  achicador,
  CACHE,
  celular,
  copiaDelSelector,
  dejarArchivo,
  enDisco,
  jpeg,
  prepararModulos,
} from './tests/modulos';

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
let montada = false;

function Fila({ n }: { n: number }) {
  return <Text testID={`fila ${n}`}>{lasGuardadas().useFoto(idDeFoto(n)) ?? 'dibujo'}</Text>;
}
async function verLa(n: number) {
  await render(<Fila n={n} />);
  montada = true;
}
const enLaFila = (n: number) => String(screen.getByTestId(`fila ${n}`).props.children);

/** El celular recién abierto, con dos productos con foto. */
async function empezar() {
  servidor = prepararCelular();
  prepararModulos();
  servidor.productos = productos(2).map((p, i) => conFoto(servidor, p, i + 1));
  await abrirComo();
  await asentar();
}
async function terminar() {
  if (montada) await screen.unmount();
  montada = false;
  await cerrarApp();
}

beforeEach(() => {
  jest.useFakeTimers();
});
afterEach(async () => {
  // La biblioteca ya la quitó.
  montada = false;
  await cerrarApp();
  jest.useRealTimers();
  jest.restoreAllMocks();
});

/** Lo que puede pasar con la sesión a la mitad, y las carpetas que pueden quedar. */
const CORTES = {
  'se toca «Salir»': async () => {
    await borrarCatalogo();
    return null;
  },
  'entra otra bodega': async () => {
    const borrado = borrarCatalogo();
    void abrirCatalogo(AJENA);
    await borrado;
    return AJENA.bodega.id;
  },
  'cambia de bodega sin salir': () => {
    void abrirCatalogo(AJENA);
    return Promise.resolve(AJENA.bodega.id);
  },
  'sale y entra a la misma': async () => {
    const borrado = borrarCatalogo();
    void abrirCatalogo({ ...SESION, token: OTRO_TOKEN });
    await borrado;
    return SESION.bodega.id;
  },
};

/** Lo que se estaba haciendo. Al terminar no debe quedar nada suelto. */
const TAREAS = {
  'bajar una': () => verLa(1),
  'cambiar una dañada': async () => {
    await verLa(1);
    await asentar();
    lasGuardadas().fotoDanada(idDeFoto(1));
  },
  'guardar la recién puesta': async () => {
    const elegida = await loDeReducir().reducir(copiaDelSelector(5, 4000, 3000));
    // Con la sesión cerrada mientras se preparaba, puede no salir.
    if (elegida.estado !== 'lista') return;
    void lasGuardadas().guardarPuesta(TOKEN, elegida.id, elegida.uri);
  },
  'preparar otra': async () => {
    // La primera calidad no entra: hay intermedias.
    celular.achicador.pesos = { 0.7: 200_000 };
    const elegida = await loDeReducir().reducir(copiaDelSelector(5, 4000, 3000));
    // Como «Foto», cuando ya no está a la vista.
    if (elegida.estado === 'lista') await borrarElegida(elegida.uri);
  },
};

/** Lo hace apenas el celular cambie por vez `cambio`, unas vueltas después. Dice si llegó a pasar. */
function alCambiarElCelular(cambio: number, vueltas: number, hacer: () => Promise<void>) {
  const { disco } = celular;
  const [poner, borrar] = [disco.set.bind(disco), disco.delete.bind(disco)];
  let van = 0;
  let hecho: Promise<void> | null = null;
  const contar = () => {
    van += 1;
    if (van !== cambio) return;
    hecho = (async () => {
      for (let i = 0; i < vueltas; i += 1) await Promise.resolve();
      await hacer();
    })();
  };
  disco.set = (uri, bytes) => {
    poner(uri, bytes);
    contar();
    return disco;
  };
  disco.delete = (uri) => {
    const estaba = borrar(uri);
    contar();
    return estaba;
  };
  return async () => {
    await hecho;
    return hecho !== null;
  };
}

describe.each(Object.entries(TAREAS))('CA-21 · al %s', (_, tarea) => {
  it.each(Object.entries(CORTES))('en cada paso %s, y no queda ninguna de antes', async (__, corte) => {
    let cortes = 0;
    for (let sigue = true, cambio = 1; sigue; cambio += 1) {
      for (const vueltas of [0, 1, 3]) {
        await empezar();
        let queda: string | null = SESION.bodega.id;
        const llego = alCambiarElCelular(cambio, vueltas, async () => {
          queda = await corte();
        });
        await act(async () => {
          await tarea();
        });
        await asentar();
        await asentar();
        sigue = await act(llego);
        if (!sigue) queda = SESION.bodega.id;
        cortes += Number(sigue);
        await asentar();
        const suyas = queda ? rutaDeFoto(1, queda).replace(/[^/]+$/, '') : 'ninguna';
        const sobran = enDisco().filter((uri) => !uri.startsWith(suyas) || uri.endsWith('.tmp'));
        expect({ cambio, vueltas, sobran }).toEqual({ cambio, vueltas, sobran: [] });
        await terminar();
      }
    }
    // De verdad se cortó a la mitad, y no solo antes de empezar.
    expect(cortes).toBeGreaterThan(3);
  });
});

it('una que pesa de más, y nunca se va a guardar, no se baja sin parar', async () => {
  await empezar();
  servidor.fotos.set(idDeFoto(1), jpeg('grande', 300_001));
  await verLa(1);
  await act(() => jest.advanceTimersByTimeAsync(60 * 60_000));
  expect(enLaFila(1)).toBe('dibujo');
  // «Una foto que llega dos veces y no se puede abrir no se pide más»: son megas de quien paga su internet.
  expect(servidor.fotosPedidas().length).toBeLessThanOrEqual(2);
});

it('CA-21 · si la sesión se cierra mientras se prepara una, no sale ninguna ni queda su archivo', async () => {
  for (const origen of [
    () => copiaDelSelector(5, 4000, 3000),
    () => ({ n: 101, width: 3000, height: 4000 }),
  ]) {
    await empezar();
    let seguir = () => {};
    celular.achicador.espera = new Promise((listo) => {
      seguir = listo;
    });
    const preparada = loDeReducir().reducir(origen());
    await asentar();
    await act(() => borrarCatalogo());
    seguir();
    await asentar();
    expect((await preparada).estado).not.toBe('lista');
    expect(enDisco()).toEqual([]);
    await terminar();
  }
});

describe('dos preparándose a la vez y una se queda sin espacio', () => {
  const EN_EL_ACHICADOR = `${CACHE}ImageManipulator/`;

  /** De cada una que se prepare, en orden, si al escribir falla. Ninguna termina hasta soltarla. */
  function escribiendo(...fallan: boolean[]) {
    const deVerdad = achicador.ImageManipulator.manipulate;
    const soltar: (() => void)[] = [];
    const llegaron = new Set<number>();
    let van = 0;
    jest.spyOn(achicador.ImageManipulator, 'manipulate').mockImplementation((...que) => {
      const n = van;
      van += 1;
      const contexto = deVerdad(...que);
      const abrir = contexto.renderAsync;
      const puerta = new Promise<void>((listo) => {
        soltar[n] = listo;
      });
      contexto.renderAsync = async () => {
        const imagen = await abrir();
        const guardarla = imagen.saveAsync;
        imagen.saveAsync = async (opciones) => {
          if (fallan[n]) {
            // Como el de verdad: crea el archivo, se acaba el espacio y no dice cuál era.
            dejarArchivo(`${EN_EL_ACHICADOR}resto-${n}.jpg`, new Uint8Array());
            llegaron.add(n);
            await puerta;
            throw new Error('No space left on device');
          }
          // Ya está en el celular, y la app todavía no lo sabe.
          const hecha = await guardarla(opciones);
          llegaron.add(n);
          await puerta;
          return hecha;
        };
        return imagen;
      };
      return contexto;
    });
    return { soltar, llegaron };
  }

  it.each([
    ['primero la que falla', [1, 2]],
    ['primero la que sirve', [2, 1]],
  ])('%s: no queda resto, y viven la otra y la que ya tenía el formulario', async (_, orden) => {
    await empezar();
    const { soltar, llegaron } = escribiendo(false, true, false);
    const preparar = (n: number) => loDeReducir().reducir(copiaDelSelector(n, 4000, 3000));
    const deAntes = preparar(1);
    await asentar();
    soltar[0]!();
    const tenia = await deAntes;
    const dos = [preparar(2), preparar(3)];
    await asentar();
    expect([...llegaron]).toEqual([0, 1, 2]);
    for (const n of orden) {
      soltar[n]!();
      await asentar();
    }
    const [falla, sirve] = await Promise.all(dos);
    expect(falla).toEqual({ estado: 'sin_espacio' });
    if (tenia.estado !== 'lista' || sirve?.estado !== 'lista') throw new Error('No salieron');
    expect(enDisco()).toEqual([tenia.uri, sirve.uri].sort());
  });

  it('si las dos fallan, vive la que ya tenía el formulario, y la siguiente sale', async () => {
    await empezar();
    const { soltar } = escribiendo(false, true, true, false);
    const preparar = async (n: number) => loDeReducir().reducir(copiaDelSelector(n, 4000, 3000));
    const deAntes = preparar(1);
    await asentar();
    soltar[0]!();
    const tenia = await deAntes;
    const dos = [preparar(2), preparar(3)];
    await asentar();
    soltar[2]!();
    await asentar();
    soltar[1]!();
    expect((await Promise.all(dos)).map((r) => r.estado)).toEqual(['sin_espacio', 'sin_espacio']);
    if (tenia.estado !== 'lista') throw new Error('No salió');
    expect(enDisco()).toEqual([tenia.uri]);
    const otra = preparar(4);
    await asentar();
    soltar[3]!();
    expect((await otra).estado).toBe('lista');
    expect(enDisco()).toHaveLength(2);
  });

  it('una de la sesión cerrada que falla tarde no borra la de quien entró después', async () => {
    await empezar();
    const { soltar } = escribiendo(true, false);
    const vieja = loDeReducir().reducir(copiaDelSelector(1, 4000, 3000));
    await asentar();
    await act(() => borrarCatalogo());
    void abrirCatalogo(AJENA);
    await asentar();
    const nueva = loDeReducir().reducir(copiaDelSelector(2, 4000, 3000));
    await asentar();
    soltar[1]!();
    const suya = await nueva;
    soltar[0]!();
    expect((await vieja).estado).not.toBe('lista');
    if (suya.estado !== 'lista') throw new Error('No salió');
    expect(enDisco()).toEqual([suya.uri]);
  });
});

describe('con el celular lleno', () => {
  /** La 1 llega dos veces y no entra. */
  async function sinLugar() {
    await empezar();
    celular.lleno = true;
    await verLa(1);
    await act(() => jest.advanceTimersByTimeAsync(60 * 60_000));
    expect(enLaFila(1)).toBe('dibujo');
    expect(servidor.fotosPedidas()).toEqual([idDeFoto(1), idDeFoto(1)]);
    celular.lleno = false;
  }

  it.each([
    [
      'al abrir otra vez la app',
      async () => {
        await terminar();
        await abrirComo();
        await verLa(1);
      },
    ],
    [
      'al entrar con otra cuenta de la bodega',
      async () => {
        await act(() => borrarCatalogo());
        void abrirCatalogo({ ...SESION, token: OTRO_TOKEN });
      },
    ],
  ])('tras dos intentos no se pide más; %s, sí', async (_, volverAEmpezar) => {
    await sinLugar();
    await volverAEmpezar();
    await asentar();
    expect(enLaFila(1)).toBe(rutaDeFoto(1));
    expect(servidor.fotosPedidas()).toHaveLength(3);
  });

  it('la foto que la reemplaza sí se baja', async () => {
    await sinLugar();
    await screen.rerender(<Fila n={2} />);
    await asentar();
    expect(enLaFila(2)).toBe(rutaDeFoto(2));
  });

  it('si fue un momento, entra a los 30 segundos', async () => {
    await empezar();
    celular.lleno = true;
    await verLa(1);
    await asentar();
    celular.lleno = false;
    await act(() => jest.advanceTimersByTimeAsync(31_000));
    expect(enLaFila(1)).toContain(rutaDeFoto(1));
    expect(enDisco()).toEqual([rutaDeFoto(1)]);
  });
});

it('los fallos del servidor no cuentan: después de muchos, una dañada se baja otra vez', async () => {
  await empezar();
  const falla = error(503, 'no_disponible', MENSAJE.noDisponible);
  servidor.responder('ver_foto', falla, falla, falla);
  await verLa(1);
  await act(() => jest.advanceTimersByTimeAsync(100_000));
  expect(enLaFila(1)).toBe(rutaDeFoto(1));
  await act(() => lasGuardadas().fotoDanada(idDeFoto(1)));
  await asentar();
  expect(enLaFila(1)).toContain(rutaDeFoto(1));
  expect(servidor.fotosPedidas()).toHaveLength(5);
});

it('con una que siempre falla, las demás se bajan igual', async () => {
  await empezar();
  const falla = error(503, 'no_disponible', MENSAJE.noDisponible);
  servidor.responder('ver_foto', falla, falla);
  await verLa(1);
  await asentar();
  await screen.rerender(<Fila n={2} />);
  await act(() => jest.advanceTimersByTimeAsync(31_000));
  expect(enLaFila(2)).toBe(rutaDeFoto(2));
});
