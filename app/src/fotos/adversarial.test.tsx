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
import { celular, copiaDelSelector, enDisco, jpeg, prepararModulos } from './tests/modulos';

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
