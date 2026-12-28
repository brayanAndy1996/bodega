// `reducir` (spec 019, CA-16 y CA-23; contrato/valores.md, «Al elegirla»): de una foto cualquiera a
// un JPEG de 600 × 600 con el cuadrado del centro, sin dejar nada más en el celular. Lo que se espera
// de cada tamaño está sacado a mano.
import { prepararCelular, UUID } from '../acceso/tests/apoyo';
import { loDeReducir, type Reducida } from './tests/apoyo';
import {
  celular,
  copiaDelSelector,
  enDisco,
  laHecha,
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

beforeEach(() => {
  jest.useFakeTimers();
  prepararCelular();
  prepararModulos();
});
afterEach(() => {
  jest.useRealTimers();
  jest.restoreAllMocks();
});

type Origen = Parameters<ReturnType<typeof loDeReducir>['reducir']>[0];
const reducir = (origen: Origen) => loDeReducir().reducir(origen);
/** De la cámara: en la memoria, sin archivo. */
const tomada = (n: number, width: number, height: number) => ({ n, width, height });

/** Exige que haya salido, que sea lo único en el celular, y la entrega con lo que muestra. */
function lista(resultado: Reducida) {
  if (resultado.estado !== 'lista') throw new Error(`No salió: ${resultado.estado}`);
  expect(enDisco()).toEqual([resultado.uri]);
  const bytes = celular.disco.get(resultado.uri)!;
  return { ...resultado, bytes, hecha: laHecha(bytes)! };
}

/** `[ancho, alto, el cuadrado del centro: x, y, lado]`, en puntos de la original. */
const TAMANOS: [number, number, number, number, number][] = [
  [4000, 3000, 500, 0, 3000],
  [3000, 4000, 0, 500, 3000],
  [12_000, 9_000, 1500, 0, 9000],
  [200, 150, 25, 0, 150],
  [1600, 1600, 0, 0, 1600],
];

describe.each(TAMANOS)('CA-16 · de %i × %i', (ancho, alto, x, y, lado) => {
  it.each(['la galería', 'la cámara'])('de %s: 600 × 600, el centro, derecha y sin estirar', async (de) => {
    const origen =
      de === 'la cámara' ? tomada(7, ancho, alto) : copiaDelSelector(7, ancho, alto);
    const { id, bytes, hecha } = lista(await reducir(origen));
    expect(id).toMatch(UUID);
    expect(hecha.n).toBe(7);
    expect(hecha.mide).toEqual([600, 600]);
    expect(hecha.girada).toBe(0);
    expect([bytes[0], bytes[1], bytes[2]]).toEqual([0xff, 0xd8, 0xff]);
    // Hasta 1 punto de cada 100, por redondear al achicar.
    const cerca = lado / 100;
    const falta = [hecha.de.x - x, hecha.de.y - y, hecha.de.ancho - lado, hecha.de.alto - lado];
    expect(falta.map(Math.abs).filter((f) => f > cerca)).toEqual([]);
  });

  it('nunca se abre de más de 1600 puntos por lado', async () => {
    lista(await reducir(copiaDelSelector(7, ancho, alto)));
    const { abiertas } = celular.achicador;
    expect(abiertas.length).toBeGreaterThan(0);
    expect(abiertas.filter(([w, h]) => w > 1600 || h > 1600)).toEqual([]);
  });
});

describe('CA-16 · el peso', () => {
  it.each<[string, Record<string, number>, number[], number]>([
    ['normal: con 0.7 alcanza', { 0.7: 41_000 }, [0.7], 41_000],
    ['justo en el tope', { 0.7: 153_600 }, [0.7], 153_600],
    ['un byte de más: baja a 0.5', { 0.7: 153_601, 0.5: 90_000 }, [0.7, 0.5], 90_000],
    ['y a 0.3', { 0.7: 300_000, 0.5: 153_601, 0.3: 80_000 }, [0.7, 0.5, 0.3], 80_000],
  ])('%s', async (_, pesos, calidades, queda) => {
    celular.achicador.pesos = pesos;
    const { bytes } = lista(await reducir(copiaDelSelector(1, 4000, 3000)));
    expect(celular.achicador.calidades).toEqual(calidades);
    expect(bytes).toHaveLength(queda);
  });
});

it('CA-16 · cada foto elegida lleva su propio identificador', async () => {
  const una = await reducir(tomada(1, 3000, 4000));
  const otra = await reducir(tomada(1, 3000, 4000));
  if (una.estado !== 'lista' || otra.estado !== 'lista') throw new Error('No salieron');
  expect(una.id).not.toBe(otra.id);
  expect(una.uri).not.toBe(otra.uri);
});

describe('CA-16 · si algo falla no queda nada', () => {
  it.each(['la galería', 'la cámara'])('una de %s que no se puede abrir: «no_se_abre»', async (de) => {
    const origen = de === 'la cámara' ? tomada(1, 3000, 4000) : copiaDelSelector(1, 4000, 3000);
    celular.achicador.falla = 'abrir';
    await expect(reducir(origen)).resolves.toEqual({ estado: 'no_se_abre' });
    expect(enDisco()).toEqual([]);
  });

  it.each([
    ['falla', 'guardar'],
    ['sale cortada, sin avisar', 'a_medias'],
  ] as const)('sin espacio, y al guardar %s: «sin_espacio»', async (_, falla) => {
    const origen = copiaDelSelector(1, 4000, 3000);
    celular.achicador.falla = falla;
    await expect(reducir(origen)).resolves.toEqual({ estado: 'sin_espacio' });
    expect(enDisco()).toEqual([]);
  });

  it('se acaba el espacio después de la primera calidad', async () => {
    const origen = copiaDelSelector(1, 4000, 3000);
    celular.achicador.pesos = { 0.7: 200_000 };
    const { calidades } = celular.achicador;
    const poner = calidades.push.bind(calidades);
    calidades.push = (...que) => {
      if (calidades.length === 1) celular.achicador.falla = 'guardar';
      return poner(...que);
    };
    await expect(reducir(origen)).resolves.toEqual({ estado: 'sin_espacio' });
    expect(enDisco()).toEqual([]);
  });
});
