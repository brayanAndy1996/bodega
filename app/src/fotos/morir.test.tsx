// La app muere a la mitad (spec 019, CA-21; contrato/valores.md, «Las guardadas»): se la mata en cada
// paso con el almacén, la base o los archivos, y se abre otra vez sin sesión. No queda ninguna foto.
import { act, render, screen } from '@testing-library/react-native';
import { Text } from 'react-native';

import {
  almacen,
  almacenSeguro,
  cripto,
  olvidarElProceso,
  prepararCelular,
  TOKEN,
} from '../acceso/tests/apoyo';
import { cerrarApp, SESION } from '../productos/tests/catalogo';
import { productos } from '../productos/tests/datos';
import { disco, otroProceso } from '../tests/expo-sqlite';
import {
  asentar,
  conFoto,
  type Guardadas,
  idDeFoto,
  laDelServidor,
  type Reducir,
  rutaDeFoto,
} from './tests/apoyo';
import {
  celular,
  copiaDelSelector,
  dejarArchivo,
  enDisco,
  paso,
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

/** Lo que no es de la app y no muere con ella, como en `ventas/tests/proceso.ts`. */
const plataforma: Record<string, unknown> = {
  react: jest.requireActual('react'),
  'react-native': jest.requireActual('react-native'),
  expo: jest.requireActual('expo'),
  'expo-constants': jest.requireActual('expo-constants'),
  'expo-router': jest.requireActual('expo-router'),
  'expo-secure-store': almacenSeguro,
  'expo-crypto': cripto,
};

/** La app recién encendida, con su propia memoria. */
function encender() {
  const sqlite = otroProceso();
  let app!: {
    sesion: typeof import('../acceso/sesion');
    catalogo: typeof import('../productos/catalogo');
    fotos: Guardadas;
    achicar: Reducir;
  };
  jest.isolateModules(() => {
    for (const [nombre, suyo] of Object.entries({ ...plataforma, 'expo-sqlite': sqlite.modulo })) {
      jest.doMock(nombre, () => suyo);
    }
    app = {
      sesion: jest.requireActual('../acceso/sesion'),
      catalogo: jest.requireActual('../productos/catalogo'),
      fotos: jest.requireActual<Guardadas>('./guardadas'),
      achicar: jest.requireActual<Reducir>('./reducir'),
    };
  });
  return {
    ...app,
    matar() {
      sqlite.morir();
      olvidarElProceso();
    },
  };
}

const NUNCA = new Promise<never>(() => {});
let montada = false;
async function desmontar() {
  if (montada) await screen.unmount();
  montada = false;
}
let servidor: ReturnType<typeof prepararCelular>;

/** Un celular con sesión, tres fotos guardadas y lo que quedó de elegir otra. */
function preparar() {
  servidor = prepararCelular();
  prepararModulos();
  servidor.productos = productos(3).map((p, i) => conFoto(servidor, p, i + 1));
  almacen.set('sesion', JSON.stringify(SESION));
}

beforeEach(() => {
  jest.useFakeTimers();
  // El almacén y la base también son pasos: muerta la app, tampoco contestan.
  for (const operacion of ['getItemAsync', 'setItemAsync', 'deleteItemAsync'] as const) {
    const deVerdad = almacenSeguro[operacion] as (...que: string[]) => Promise<unknown>;
    jest
      .spyOn(almacenSeguro, operacion as 'getItemAsync')
      .mockImplementation(((...que: string[]) =>
        paso() === 'sigue' ? deVerdad(...que) : NUNCA) as never);
  }
  Object.defineProperty(disco, 'espera', {
    configurable: true,
    get: () => (paso() === 'sigue' ? null : NUNCA),
  });
});
afterEach(async () => {
  Object.defineProperty(disco, 'espera', { configurable: true, writable: true, value: null });
  // La biblioteca ya la quitó.
  montada = false;
  await cerrarApp();
  jest.useRealTimers();
  jest.restoreAllMocks();
});

/** Muere, y la app se enciende otra vez como al tocar su icono: lo primero es leer la sesión. */
async function morirYAbrir(antes: ReturnType<typeof encender>) {
  await desmontar();
  antes.matar();
  celular.muerte = { quedan: null, muerta: false };
  const otra = encender();
  void otra.sesion.leerSesion();
  await asentar();
  return otra;
}

/** Repite lo mismo muriendo un paso más tarde cada vez, hasta que alcance a terminar. */
async function enCadaPaso(hacer: (app: ReturnType<typeof encender>, vez: number) => Promise<void>) {
  for (let quedan = 0; quedan < 400; quedan += 1) {
    preparar();
    const app = encender();
    void app.catalogo.abrirCatalogo(SESION);
    await asentar();
    celular.muerte = { quedan, muerta: false };
    await hacer(app, quedan);
    if (!celular.muerte.muerta) {
      app.matar();
      return quedan;
    }
    app.matar();
  }
  throw new Error('No terminó nunca');
}

it('CA-21 · muere en cualquier paso de «Salir»', async () => {
  let conFotosYSinSesion = 0;
  const pasos = await enCadaPaso(async (app) => {
    [1, 2, 3].forEach((n) => dejarArchivo(rutaDeFoto(n), laDelServidor(n)));
    copiaDelSelector(9, 4000, 3000);
    void app.sesion.olvidarSesion(TOKEN);
    await asentar();
    const murio = celular.muerte.muerta;
    if (murio && !almacen.has('sesion') && enDisco().length > 0) conFotosYSinSesion += 1;
    const otra = await morirYAbrir(app);
    // Si murió antes de borrar la sesión, la persona sigue dentro: sale otra vez.
    if (almacen.has('sesion')) {
      expect(enDisco()).toContain(rutaDeFoto(1));
      void otra.sesion.olvidarSesion(TOKEN);
      await asentar();
    }
    expect(almacen.has('sesion')).toBe(false);
    expect(enDisco()).toEqual([]);
    otra.matar();
    celular.muerte.muerta = murio;
  });
  expect(pasos).toBeGreaterThan(3);
  // De verdad hubo cortes con la sesión ya borrada y las fotos todavía ahí.
  expect(conFotosYSinSesion).toBeGreaterThan(0);
});

it('CA-21 · muere en cualquier paso de bajar una foto, y se abre sin sesión', async () => {
  let quedoAlgo = 0;
  await enCadaPaso(async (app) => {
    const Fila = () => <Text>{app.fotos.useFoto(idDeFoto(1)) ?? 'dibujo'}</Text>;
    await render(<Fila />);
    montada = true;
    await asentar();
    const murio = celular.muerte.muerta;
    if (murio && enDisco().length > 0) quedoAlgo += 1;
    almacen.delete('sesion');
    const otra = await morirYAbrir(app);
    expect(enDisco()).toEqual([]);
    otra.matar();
    celular.muerte.muerta = murio;
  });
  expect(quedoAlgo).toBeGreaterThan(0);
});

it('CA-21 · muere en cualquier paso de preparar una foto, y se abre sin sesión', async () => {
  let quedoAlgo = 0;
  await enCadaPaso(async (app) => {
    const origen = copiaDelSelector(9, 4000, 3000);
    celular.achicador.pesos = { 0.7: 200_000 };
    await act(() => void app.achicar.reducir(origen));
    await asentar();
    const murio = celular.muerte.muerta;
    if (murio && enDisco().length > 0) quedoAlgo += 1;
    almacen.delete('sesion');
    const otra = await morirYAbrir(app);
    expect(enDisco()).toEqual([]);
    otra.matar();
    celular.muerte.muerta = murio;
  });
  expect(quedoAlgo).toBeGreaterThan(0);
});
