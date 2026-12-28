// `useFoto` y las fotos guardadas en el celular (spec 019: CA-20, CA-21 y CA-22; contrato/valores.md,
// «En el celular», «Las guardadas»). Sin las pantallas de la app: aquí una fila es solo su foto.
import { act, render, screen } from '@testing-library/react-native';
import { type JSX, memo, useSyncExternalStore } from 'react';
import { Text } from 'react-native';

import {
  BODEGA,
  error,
  expuestoEnAlgunLado,
  MENSAJE,
  OTRO_TOKEN,
  prepararCelular,
  TOKEN,
} from '../acceso/tests/apoyo';
import { abrirCatalogo, borrarCatalogo } from '../productos/catalogo';
import { abrirComo, AJENA, cerrarApp, SESION } from '../productos/tests/catalogo';
import { productos, unProducto } from '../productos/tests/datos';
import {
  asentar,
  conFoto,
  idDeFoto,
  laDelServidor,
  lasGuardadas,
  loDeReducir,
  rutaDeFoto,
} from './tests/apoyo';
import {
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

// ---------------------------------------------------------------- una lista cualquiera

let ids: string[] = [];
const oyentes = new Set<() => void>();
const suscribir = (avisar: () => void) => {
  oyentes.add(avisar);
  return () => void oyentes.delete(avisar);
};
/** Cuántas veces se pintó cada fila. */
let pintadas = new Map<string, number>();

const Fila = memo(function Fila({ id }: { id: string }) {
  pintadas.set(id, (pintadas.get(id) ?? 0) + 1);
  return <Text testID={id}>{lasGuardadas().useFoto(id) ?? 'dibujo'}</Text>;
});
function Lista() {
  return useSyncExternalStore(suscribir, () => ids).map((id) => <Fila key={id} id={id} />);
}

let montada = false;
async function mostrar(que: JSX.Element) {
  await render(que);
  montada = true;
}
async function desmontar() {
  if (montada) await screen.unmount();
  montada = false;
}

/** Las filas que están a la vista, por el número de su foto. Las que no estén, se van. */
async function seVen(...numeros: number[]) {
  ids = numeros.map(idDeFoto);
  if (!montada) await mostrar(<Lista />);
  else await act(() => oyentes.forEach((avisar) => avisar()));
}
/** Lo que entrega `useFoto` en la fila de esa foto. */
const enLaFila = (n: number) => String(screen.getByTestId(idDeFoto(n)).props.children);
const numeros = (pedidas: string[]) => pedidas.map((id) => Number(id.slice(-12)));

let servidor: ReturnType<typeof prepararCelular>;
/** Con esa cantidad de productos, cada uno con su foto: la 1, la 2… */
function conFotos(cuantas: number) {
  servidor.porPagina = 3000;
  servidor.productos = productos(cuantas).map((p, i) => conFoto(servidor, p, i + 1));
}
const pedidas = () => numeros(servidor.fotosPedidas());

/** La app se cierra y se abre otra vez, sin ninguna fila todavía. */
async function reabrir(sesion = SESION) {
  await desmontar();
  await cerrarApp();
  await abrirComo(sesion);
  await asentar();
}

beforeEach(() => {
  jest.useFakeTimers();
  servidor = prepararCelular();
  prepararModulos();
  pintadas = new Map();
  ids = [];
});
afterEach(async () => {
  // La biblioteca ya la quitó.
  montada = false;
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  expect(expuestoEnAlgunLado(TOKEN)).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

describe('CA-20 · cada foto se baja una vez', () => {
  it('mientras llega, nada; después, la dirección de su archivo, con los mismos bytes', async () => {
    conFotos(1);
    await abrirComo();
    await asentar();
    expect(pedidas()).toEqual([]);
    const soltar = servidor.retener('ver_foto');
    await seVen(1);
    await asentar();
    expect(enLaFila(1)).toBe('dibujo');
    soltar('normal');
    await asentar();
    expect(enLaFila(1)).toBe(rutaDeFoto(1));
    expect(enDisco()).toEqual([rutaDeFoto(1)]);
    expect(celular.disco.get(rutaDeFoto(1))).toEqual(laDelServidor(1));
  });

  it('sin foto no se pide nada', async () => {
    servidor.productos = [unProducto(1)];
    await abrirComo();
    const SinFoto = () => <Text testID="sin">{lasGuardadas().useFoto(undefined) ?? 'dibujo'}</Text>;
    await mostrar(<SinFoto />);
    await asentar();
    expect(String(screen.getByTestId('sin').props.children)).toBe('dibujo');
    expect(pedidas()).toEqual([]);
  });

  it('en dos filas a la vez, o al volver a verla, es un solo pedido', async () => {
    conFotos(1);
    await abrirComo();
    const Dos = () => ['a', 'b'].map((k) => <Fila key={k} id={idDeFoto(1)} />);
    await mostrar(<Dos />);
    await asentar();
    expect(screen.getAllByTestId(idDeFoto(1)).map((e) => String(e.props.children))).toEqual([
      rutaDeFoto(1),
      rutaDeFoto(1),
    ]);
    await desmontar();
    await seVen(1);
    await asentar();
    expect(enLaFila(1)).toBe(rutaDeFoto(1));
    expect(pedidas()).toEqual([1]);
  });

  it.each([
    ['con internet', false],
    ['sin internet', true],
  ])('al reabrir %s sale del celular, sin pedirla', async (_, cortado) => {
    conFotos(3);
    await abrirComo();
    await seVen(1, 2, 3);
    await asentar();
    expect(pedidas().sort()).toEqual([1, 2, 3]);
    servidor.cortado = cortado;
    await reabrir();
    await seVen(1, 2, 3);
    await asentar();
    expect([1, 2, 3].map(enLaFila)).toEqual([1, 2, 3].map((n) => rutaDeFoto(n)));
    expect(pedidas()).toHaveLength(3);
  });

  it('la que se acaba de poner queda en el celular y no se baja', async () => {
    servidor.productos = [unProducto(1)];
    await abrirComo();
    const elegida = await loDeReducir().reducir(copiaDelSelector(5, 4000, 3000));
    if (elegida.estado !== 'lista') throw new Error('No salió');
    const bytes = celular.disco.get(elegida.uri)!;
    const quedo = servidor.otroCelularPoneFoto(unProducto(1).id, elegida.id, bytes);
    await act(() => lasGuardadas().guardarPuesta(TOKEN, elegida.id, elegida.uri));
    expect(quedo.foto).toBe(elegida.id);
    const suya = rutaDeFoto(1).replace(idDeFoto(1), elegida.id);
    // Una sola copia: la elegida ya no está aparte.
    expect(enDisco()).toEqual([suya]);
    expect(celular.disco.get(suya)).toEqual(bytes);
    const Suya = () => <Text testID="suya">{lasGuardadas().useFoto(elegida.id) ?? 'dibujo'}</Text>;
    await mostrar(<Suya />);
    await asentar();
    expect(String(screen.getByTestId('suya').props.children)).toBe(suya);
    expect(pedidas()).toEqual([]);
  });
});

describe('CA-20 · solo las que se ven, de a 2', () => {
  it('nunca más de dos a la vez', async () => {
    conFotos(6);
    await abrirComo();
    await asentar();
    const soltar = Array.from({ length: 6 }, () => servidor.retener('ver_foto'));
    await seVen(1, 2, 3, 4, 5, 6);
    await asentar();
    for (let i = 0; i < 6; i += 1) {
      expect(pedidas()).toHaveLength(Math.min(6, i + 2));
      soltar[i]!('normal');
      await asentar();
    }
    expect(pedidas().sort()).toEqual([1, 2, 3, 4, 5, 6]);
    expect([1, 2, 3, 4, 5, 6].map(enLaFila)).toEqual([1, 2, 3, 4, 5, 6].map((n) => rutaDeFoto(n)));
  });

  it('primero la última que apareció, y la que se fue sin empezar se olvida', async () => {
    conFotos(6);
    await abrirComo();
    await asentar();
    const soltar = Array.from({ length: 3 }, () => servidor.retener('ver_foto'));
    await seVen(1, 2);
    await asentar();
    await seVen(1, 2, 3);
    await asentar();
    await seVen(1, 2, 3, 4);
    await asentar();
    await seVen(1, 2, 3, 4, 5);
    await asentar();
    // La 4 se fue: la 5 es la última que apareció, y después queda la 3.
    await seVen(1, 2, 3, 5);
    await asentar();
    expect(pedidas().sort()).toEqual([1, 2]);
    soltar[0]!('normal');
    await asentar();
    expect(pedidas().slice(2)).toEqual([5]);
    soltar[1]!('normal');
    await asentar();
    expect(pedidas().slice(2)).toEqual([5, 3]);
    soltar[2]!('normal');
    await asentar();
    expect(pedidas()).toHaveLength(4);
    expect([1, 2, 3, 5].map(enLaFila)).toEqual([1, 2, 3, 5].map((n) => rutaDeFoto(n)));
  });

  it('con 3 000, bajar hasta el final pide las dos que ya iban y las del final', async () => {
    conFotos(3000);
    await abrirComo();
    await asentar();
    const soltar = [servidor.retener('ver_foto'), servidor.retener('ver_foto')];
    const doce = (desde: number) => Array.from({ length: 12 }, (_, i) => desde + i);
    await seVen(...doce(1));
    await asentar();
    const primeras = pedidas();
    expect(primeras).toHaveLength(2);
    for (let desde = 13; desde <= 2989; desde += 12) await seVen(...doce(desde));
    expect(pedidas()).toEqual(primeras);
    soltar.forEach((hacer) => hacer('normal'));
    await asentar();
    await asentar();
    expect(pedidas().slice(2).sort((a, b) => a - b)).toEqual(doce(2989));
    expect(doce(2989).map(enLaFila)).toEqual(doce(2989).map((n) => rutaDeFoto(n)));
    // Cada fila se pinta al aparecer y cuando llega la suya; nunca por la de otra.
    expect(doce(2989).map((n) => pintadas.get(idDeFoto(n)))).toEqual(doce(2989).map(() => 2));
    expect(Math.max(...pintadas.values())).toBeLessThanOrEqual(2);
  });
});

describe('CA-20 · cuando no se puede', () => {
  it('sin internet no se pide nada, y al volver la señal sí', async () => {
    conFotos(2);
    await abrirComo();
    await asentar();
    servidor.cortado = true;
    await reabrir();
    await seVen(1, 2);
    await act(() => jest.advanceTimersByTimeAsync(65_000));
    expect(pedidas()).toEqual([]);
    expect(enLaFila(1)).toBe('dibujo');
    servidor.cortado = false;
    await act(() => jest.advanceTimersByTimeAsync(61_000));
    expect(pedidas().sort()).toEqual([1, 2]);
    expect(enLaFila(1)).toBe(rutaDeFoto(1));
  });

  it('un fallo se repite a los 30 segundos si sigue a la vista', async () => {
    conFotos(2);
    await abrirComo();
    await asentar();
    const falla = error(503, 'no_disponible', MENSAJE.noDisponible);
    servidor.responder('ver_foto', falla, falla);
    await seVen(1, 2);
    await asentar();
    expect(pedidas().sort()).toEqual([1, 2]);
    // La 2 ya no se ve: nadie la espera.
    await seVen(1);
    await act(() => jest.advanceTimersByTimeAsync(28_000));
    expect(pedidas()).toHaveLength(2);
    await act(() => jest.advanceTimersByTimeAsync(4_000));
    expect(pedidas().slice(2)).toEqual([1]);
    expect(enLaFila(1)).toBe(rutaDeFoto(1));
  });

  it.each([
    ['una página web', { status: 200, texto: '<html>Entra al wifi</html>' }],
    ['un PNG', { status: 200, bytes: new Uint8Array([0x89, 0x50, 0x4e, 0x47, 1, 2, 3, 4]) }],
    ['300 001 bytes', { status: 200, bytes: jpeg('grande', 300_001) }],
  ])('no se guarda %s', async (_, respuesta) => {
    conFotos(1);
    await abrirComo();
    servidor.responder('ver_foto', respuesta);
    await seVen(1);
    await asentar();
    expect(pedidas()).toEqual([1]);
    expect(enLaFila(1)).toBe('dibujo');
    expect(enDisco()).toEqual([]);
  });

  it('una de 300 000 sí', async () => {
    conFotos(1);
    servidor.fotos.set(idDeFoto(1), jpeg('justa', 300_000));
    await abrirComo();
    await seVen(1);
    await asentar();
    expect(enLaFila(1)).toBe(rutaDeFoto(1));
    expect(celular.disco.get(rutaDeFoto(1))).toHaveLength(300_000);
  });

  it('con el celular lleno, el dibujo, y nada se rompe', async () => {
    conFotos(1);
    await abrirComo();
    await asentar();
    celular.lleno = true;
    await seVen(1);
    await asentar();
    expect(enLaFila(1)).toBe('dibujo');
  });
});

describe('CA-20 · quedan solo las del catálogo', () => {
  it('las que sobran se borran al terminar la primera bajada', async () => {
    conFotos(2);
    [1, 2, 9].forEach((n) => dejarArchivo(rutaDeFoto(n), laDelServidor(n)));
    await abrirComo();
    await asentar();
    expect(enDisco()).toEqual([rutaDeFoto(1), rutaDeFoto(2)]);
  });

  it('sin internet no se borra ninguna: no se sabe cuáles sobran', async () => {
    conFotos(2);
    [1, 2, 9].forEach((n) => dejarArchivo(rutaDeFoto(n), laDelServidor(n)));
    servidor.cortado = true;
    await abrirComo();
    await asentar();
    expect(enDisco()).toHaveLength(3);
  });

  it('la que otro celular cambió se baja, y la de antes se va al reabrir', async () => {
    conFotos(1);
    await abrirComo();
    await seVen(1);
    await asentar();
    servidor.otroCelularPoneFoto(unProducto(1).id, idDeFoto(2), laDelServidor(2));
    await reabrir();
    await seVen(2);
    await asentar();
    expect(enLaFila(2)).toBe(rutaDeFoto(2));
    expect(enDisco()).toEqual([rutaDeFoto(2)]);
  });
});

describe('CA-22 · la que no sirve', () => {
  it('con el archivo borrado mientras estaba cerrada, se baja otra vez', async () => {
    conFotos(1);
    await abrirComo();
    await seVen(1);
    await asentar();
    celular.disco.clear();
    await reabrir();
    await seVen(1);
    await asentar();
    expect(enLaFila(1)).toBe(rutaDeFoto(1));
    expect(celular.disco.get(rutaDeFoto(1))).toEqual(laDelServidor(1));
    expect(pedidas()).toEqual([1, 1]);
  });

  it.each([
    ['dañado', () => void celular.disco.set(rutaDeFoto(1), jpeg('roto', 50))],
    ['borrado con la app abierta', () => celular.disco.clear()],
  ])('con el archivo %s, el dibujo, y se baja otra vez', async (_, romper) => {
    conFotos(1);
    await abrirComo();
    await seVen(1);
    await asentar();
    romper();
    const soltar = servidor.retener('ver_foto');
    await act(() => lasGuardadas().fotoDanada(idDeFoto(1)));
    await asentar();
    expect(enLaFila(1)).toBe('dibujo');
    expect(pedidas()).toEqual([1, 1]);
    soltar('normal');
    await asentar();
    expect(enLaFila(1)).toMatch(rutaDeFoto(1));
    expect(celular.disco.get(rutaDeFoto(1))).toEqual(laDelServidor(1));
  });

  it('si la que llega tampoco se abre, no se pide sin parar', async () => {
    conFotos(1);
    await abrirComo();
    await seVen(1);
    await asentar();
    for (let i = 0; i < 10; i += 1) {
      await act(() => lasGuardadas().fotoDanada(idDeFoto(1)));
      await asentar();
    }
    // Diez veces en 3 segundos: a lo más, la primera y una más.
    expect(pedidas().length).toBeLessThanOrEqual(2);
  });

  it('con 404, el dibujo, sin insistir ni al volver a verla', async () => {
    conFotos(1);
    servidor.fotos.clear();
    await abrirComo();
    await seVen(1);
    await asentar();
    expect(enLaFila(1)).toBe('dibujo');
    await act(() => jest.advanceTimersByTimeAsync(300_000));
    await seVen();
    await seVen(1);
    await act(() => jest.advanceTimersByTimeAsync(60_000));
    expect(pedidas()).toEqual([1]);
    expect(enLaFila(1)).toBe('dibujo');
  });
});

describe('CA-21 · lo que llega tarde o es de otra bodega', () => {
  it('la que llega después de «Salir» no se escribe', async () => {
    conFotos(1);
    await abrirComo();
    await asentar();
    const soltar = servidor.retener('ver_foto');
    await seVen(1);
    await asentar();
    expect(pedidas()).toEqual([1]);
    await act(() => borrarCatalogo());
    soltar('normal');
    await asentar();
    expect(enDisco()).toEqual([]);
    expect(enLaFila(1)).toBe('dibujo');
  });

  it('ni si ya entró otra sesión, sea de la misma bodega o de otra', async () => {
    for (const nueva of [{ ...SESION, token: OTRO_TOKEN }, AJENA]) {
      conFotos(1);
      await abrirComo();
      await asentar();
      const soltar = servidor.retener('ver_foto');
      await seVen(1);
      await asentar();
      const deLaNueva = servidor.retener('ver_foto');
      await act(() => borrarCatalogo());
      void abrirCatalogo(nueva);
      await asentar();
      soltar('normal');
      await asentar();
      expect(enDisco()).toEqual([]);
      deLaNueva('sin_conexion');
      await desmontar();
      await cerrarApp();
      servidor.sinRespuestasPuestas();
    }
  });

  it('la que se acaba de poner tampoco, si la sesión ya se cerró', async () => {
    servidor.productos = [unProducto(1)];
    await abrirComo();
    const elegida = await loDeReducir().reducir(copiaDelSelector(5, 4000, 3000));
    if (elegida.estado !== 'lista') throw new Error('No salió');
    await act(() => borrarCatalogo());
    await act(() => lasGuardadas().guardarPuesta(TOKEN, elegida.id, elegida.uri));
    await asentar();
    expect(enDisco()).toEqual([]);
  });

  it('al abrir una bodega se borran las de las demás, y no las suyas', async () => {
    conFotos(1);
    dejarArchivo(rutaDeFoto(1), laDelServidor(1));
    dejarArchivo(rutaDeFoto(8, AJENA.bodega.id), laDelServidor(8));
    await abrirComo();
    await asentar();
    expect(enDisco()).toEqual([rutaDeFoto(1, BODEGA.id)]);
  });

  it('con `sesion_cerrada` al bajar la lista no queda ninguna', async () => {
    conFotos(1);
    await abrirComo();
    await seVen(1);
    await asentar();
    expect(enDisco()).toHaveLength(1);
    servidor.cerrarEste(MENSAJE.sesionCerrada, TOKEN);
    await act(() => jest.advanceTimersByTimeAsync(31_000));
    expect(enDisco()).toEqual([]);
  });
});
