// Ataques a «Foto» y a la caja del formulario (spec 019): la sesión que se cierra con la foto a medio
// preparar, dos preparándose a la vez, toques de más y respuestas que se pierden.
import { act, fireEvent, screen } from 'expo-router/testing-library';

import {
  almacen,
  avanzar,
  avisos,
  escribir,
  escrito,
  llenarIngreso,
  MENSAJE,
  OTRO_TOKEN,
  prepararCelular,
  tocable,
  tocar,
} from '../acceso/tests/apoyo';
import { AJENA, cerrarApp } from '../productos/tests/catalogo';
import { GLORIA } from '../productos/tests/datos';
import { abrirEdicion, abrirNuevo, salirDeCasilla, TEXTO } from '../productos/tests/pantallas';
import {
  asentar,
  conFoto,
  delServidor,
  deSobra,
  elegirUna,
  enLaCaja,
  fotosALaVista,
  guardar,
  idDeFoto,
  irAFoto,
  laDelServidor,
  T,
  tomarUna,
  volver,
} from './tests/apoyo';
import { celular, enDisco, laHecha, prepararModulos } from './tests/modulos';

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

/** Letra por letra, como en `contrato/valores.md`. */
const SU_FOTO_ES_ESTA =
  'Tu producto ya está guardado, pero su foto es esta. Si no la quieres, toca «Quitar foto» y guarda otra vez.';

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
  prepararModulos();
});
afterEach(async () => {
  celular.achicador.espera = null;
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

/** La que se prepare desde ahora no termina hasta llamar a lo que devuelve. Las siguientes, sí. */
function detener() {
  let seguir = () => {};
  celular.achicador.espera = new Promise((listo) => {
    seguir = listo;
  });
  return {
    lasDemasSiguen: () => {
      celular.achicador.espera = null;
    },
    soltar: async () => {
      celular.achicador.espera = null;
      await act(() => seguir());
      await avanzar(500);
    },
  };
}
/** Los dos toques llegan antes de que la pantalla cambie. */
const tocarSeguido = (...botones: Awaited<ReturnType<typeof tocable>>[]) =>
  act(() => {
    for (const { props } of botones) (props.onClick as (e: object) => void)({ persist() {} });
  });
const fotoDe = (id: string) => {
  const { foto } = servidor.producto(id);
  return foto ? (laHecha(servidor.fotos.get(foto))?.n ?? null) : null;
};
const elNuevo = () => {
  const nuevos = (servidor.productos as (typeof GLORIA)[]).filter((p) => p.id !== GLORIA.id);
  expect(nuevos).toHaveLength(1);
  return nuevos[0]!;
};
async function llenar() {
  await escribir('Nombre', 'Huevo suelto');
  await escribir('Precio de venta', '0.70');
}

describe('CA-21 · se cierra la sesión con «Foto» abierta', () => {
  describe.each([
    ['la cámara', T.tomar],
    ['la galería', T.galeria],
  ])('con %s', (_, boton) => {
    it.each(['antes', 'después'])('y la foto termina %s del cierre', async (cuando) => {
      const app = await abrirNuevo(servidor, [GLORIA]);
      await irAFoto();
      const { soltar } = detener();
      await tocar(boton);
      await avanzar(300);
      expect(screen.getByText(T.preparando)).toBeOnTheScreen();
      servidor.cerrarEste(MENSAJE.sesionCerrada);
      if (cuando === 'antes') await soltar();
      await avanzar(31_000);
      if (cuando === 'después') await soltar();
      expect(app.getPathname()).toBe('/ingreso');
      expect(await screen.findByText(MENSAJE.sesionCerrada)).toBeOnTheScreen();
      expect(almacen.has('sesion')).toBe(false);
      expect(enDisco()).toEqual([]);
    });
  });
});

describe('CA-15 · dos preparándose a la vez', () => {
  it('la que se dejó atrás no borra la que sí quedó', async () => {
    const app = await abrirNuevo(servidor, [GLORIA]);
    await llenar();
    await irAFoto();
    // Una enorme de la galería demora; la persona vuelve y toma otra.
    const { lasDemasSiguen, soltar } = detener();
    await tocar(T.galeria);
    await avanzar(300);
    await volver();
    lasDemasSiguen();
    await tomarUna();
    expect(enLaCaja()).toBe(101);
    await soltar();
    expect(app.getPathname()).toBe('/producto/nuevo');
    expect(enLaCaja()).toBe(101);
    await guardar();
    // Ya en su detalle, y sin decir que la foto faltó.
    expect(app.getPathname()).toBe(`/producto/${elNuevo().id}`);
    expect(avisos()).toEqual([TEXTO.guardado]);
    expect(fotoDe(elNuevo().id)).toBe(101);
    expect(deSobra()).toEqual([]);
  });

  it('la de una sesión cerrada no borra la de quien entró después', async () => {
    await abrirNuevo(servidor, [GLORIA]);
    await irAFoto();
    const { lasDemasSiguen, soltar } = detener();
    await tocar(T.galeria);
    await avanzar(300);
    servidor.cerrarEste(MENSAJE.sesionCerrada);
    await avanzar(31_000);
    lasDemasSiguen();
    servidor.productos = [GLORIA];
    servidor.responder('ingresar', {
      status: 201,
      cuerpo: { token: OTRO_TOKEN, bodega: AJENA.bodega },
    });
    await llenarIngreso();
    await tocar('Ingresar');
    await tocar('Productos');
    await tocar('Producto nuevo');
    await llenar();
    await tomarUna();
    expect(enLaCaja()).toBe(101);
    await soltar();
    expect(enLaCaja()).toBe(101);
    await guardar();
    expect(fotoDe(elNuevo().id)).toBe(101);
  });
});

it('CA-15 · dos formularios abiertos: cada uno queda con la suya', async () => {
  const app = await abrirNuevo(servidor, [GLORIA]);
  await llenar();
  await elegirUna();
  await escribir('Código de barras', GLORIA.codigo);
  await salirDeCasilla('Código de barras');
  await tocar('Ver ese producto');
  await tocar('Editar producto');
  await avanzar(500);
  expect(enLaCaja()).toBeNull();
  await tomarUna();
  expect(enLaCaja()).toBe(101);
  await guardar();
  expect(app.getPathname()).toBe(`/producto/${GLORIA.id}`);
  expect(fotoDe(GLORIA.id)).toBe(101);
  await volver();
  expect(app.getPathname()).toBe('/producto/nuevo');
  expect(enLaCaja()).toBe(1);
  await escribir('Código de barras', '');
  await guardar();
  expect(await screen.findByText(TEXTO.guardado)).toBeOnTheScreen();
  expect([fotoDe(GLORIA.id), fotoDe(elNuevo().id)]).toEqual([101, 1]);
  expect(deSobra()).toEqual([]);
});

describe('CA-15 · toques de más', () => {
  it.each([T.tomarOpcional, T.cambiar])('dos en «%s» abren una sola «Foto»', async (boton) => {
    const app = await abrirNuevo(servidor, [GLORIA]);
    await llenar();
    if (boton === T.cambiar) await elegirUna();
    const caja = await tocable(boton);
    await tocarSeguido(caja, caja);
    await avanzar(500);
    expect(app.getPathname()).toBe('/foto');
    await tocar(T.tomar);
    await avanzar(500);
    expect(app.getPathname()).toBe('/producto/nuevo');
    expect(await escrito('Nombre')).toBe('Huevo suelto');
    expect(enLaCaja()).toBe(101);
    expect(enDisco()).toHaveLength(1);
  });

  it('uno en «Tomar foto» y otro en la galería: vale el primero', async () => {
    const app = await abrirNuevo(servidor, [GLORIA]);
    await irAFoto();
    await tocarSeguido(await tocable(T.tomar), await tocable(T.galeria));
    await avanzar(500);
    expect(app.getPathname()).toBe('/producto/nuevo');
    expect(enLaCaja()).toBe(101);
    expect(celular.galeria.opciones).toEqual([]);
    expect(enDisco()).toHaveLength(1);
  });
});

describe('CA-17 · la foto entró y la respuesta se perdió', () => {
  it('y ahora se quita: el producto queda sin foto', async () => {
    await abrirNuevo(servidor, [GLORIA]);
    await llenar();
    await elegirUna();
    servidor.responder('poner_foto', 'se_pierde');
    await guardar();
    expect(avisos()).toEqual([T.faltaLaFoto]);
    expect(fotoDe(elNuevo().id)).toBe(1);
    await tocar(T.quitar);
    await guardar();
    if (screen.queryByText(TEXTO.guardado) === null) await guardar();
    expect(await screen.findByText(TEXTO.guardado)).toBeOnTheScreen();
    // La app dijo «Listo» con la caja vacía.
    expect({ foto: elNuevo().foto, seVe: fotosALaVista() }).toEqual({ foto: undefined, seVe: [] });
  });

  it('y ahora se cambia: a lo más con otro toque queda la nueva', async () => {
    await abrirNuevo(servidor, [GLORIA]);
    await llenar();
    await elegirUna();
    servidor.responder('poner_foto', 'se_pierde');
    await guardar();
    await tomarUna(T.cambiar);
    await guardar();
    if (screen.queryByText(TEXTO.guardado) === null) await guardar();
    expect(await screen.findByText(TEXTO.guardado)).toBeOnTheScreen();
    expect(fotoDe(elNuevo().id)).toBe(101);
    expect(deSobra()).toEqual([]);
  });

  it('se va, vuelve a editar otro dato y la foto sigue', async () => {
    await abrirNuevo(servidor, [GLORIA]);
    await llenar();
    await elegirUna();
    servidor.responder('poner_foto', 'se_pierde');
    await guardar();
    await volver();
    await avanzar(31_000);
    await fireEvent.press(await screen.findByText('Huevo suelto'));
    await tocar('Editar producto');
    await avanzar(500);
    await escribir('Precio de venta', '0.90');
    await guardar();
    expect(await screen.findByText(TEXTO.guardado)).toBeOnTheScreen();
    expect(elNuevo()).toMatchObject({ precio: 90 });
    expect(fotoDe(elNuevo().id)).toBe(1);
    expect(deSobra()).toEqual([]);
  });
});

describe('CA-17 · la respuesta se perdió y además otro celular puso la suya', () => {
  /** La 1 se veía, la elegida entró sin que se supiera, y encima quedó la 2 del otro celular. */
  async function entroYLaTaparon() {
    await abrirEdicion(servidor, conFoto(servidor, GLORIA, 1));
    await elegirUna(T.cambiar);
    servidor.responder('poner_foto', 'se_pierde');
    await guardar();
    expect(fotoDe(GLORIA.id)).toBe(1);
    servidor.otroCelularPoneFoto(GLORIA.id, idDeFoto(2), laDelServidor(2));
  }

  it('al quitar, la del otro no se toma por propia: se muestra y sigue', async () => {
    await entroYLaTaparon();
    await tocar(T.quitar);
    await guardar();
    expect(avisos()).toEqual([MENSAJE.fotoCambiadaAlQuitar]);
    await asentar();
    expect(enLaCaja()).toBe(delServidor(2));
    expect(servidor.producto(GLORIA.id).foto).toBe(idDeFoto(2));
    // Ya vista, sí se quita.
    await tocar(T.quitar);
    await guardar();
    expect(await screen.findByText(TEXTO.guardado)).toBeOnTheScreen();
    expect(servidor.producto(GLORIA.id).foto).toBeUndefined();
  });

  it('al guardar otra vez, avisa antes de poner la suya encima', async () => {
    await entroYLaTaparon();
    await guardar();
    expect(avisos()).toEqual([T.faltaPorque(MENSAJE.fotoCambiada)]);
    expect(servidor.producto(GLORIA.id).foto).toBe(idDeFoto(2));
    await guardar();
    expect(await screen.findByText(TEXTO.guardado)).toBeOnTheScreen();
    expect(fotoDe(GLORIA.id)).toBe(1);
  });

  /** Hubo un choque, la suya entró sin que se supiera y la persona la descartó. */
  async function descartarLaQueEntro() {
    await abrirEdicion(servidor, conFoto(servidor, GLORIA, 1));
    await elegirUna(T.cambiar);
    servidor.otroCelularPoneFoto(GLORIA.id, idDeFoto(2), laDelServidor(2));
    await guardar();
    servidor.responder('poner_foto', 'se_pierde');
    await guardar();
    await tocar(T.quitar);
    await asentar();
    expect(enLaCaja()).toBe(delServidor(2));
    await guardar();
    await asentar();
    expect(avisos()).toEqual([SU_FOTO_ES_ESTA]);
    expect(enLaCaja()).toBe(1);
    expect(fotoDe(GLORIA.id)).toBe(1);
  }

  it('tras un choque se pierde la respuesta y se descarta la suya: la muestra, y guardar la deja', async () => {
    await descartarLaQueEntro();
    await guardar();
    expect(avisos()).toEqual([TEXTO.guardado]);
    expect(fotoDe(GLORIA.id)).toBe(1);
    expect(fotosALaVista()).toEqual([1]);
    expect(servidor.de('quitar_foto')).toEqual([]);
  });

  it('o «Quitar foto» y guardar la quita', async () => {
    await descartarLaQueEntro();
    await tocar(T.quitar);
    expect(enLaCaja()).toBeNull();
    await guardar();
    expect(avisos()).toEqual([TEXTO.guardado]);
    expect(servidor.producto(GLORIA.id).foto).toBeUndefined();
    expect(fotosALaVista()).toEqual([]);
  });

  it.each<[string, () => Promise<void>]>([
    ['sin tocar la foto', () => Promise.resolve()],
    ['al cambiarla', () => elegirUna(T.cambiar)],
    ['al quitarla', () => tocar(T.quitar)],
    [
      'al repetir la que entró sin saberlo',
      async () => {
        await elegirUna(T.cambiar);
        servidor.responder('poner_foto', 'se_pierde');
        await guardar();
        expect(avisos()).toEqual([T.faltaLaFoto]);
      },
    ],
    [
      'al quitar la que entró sin saberlo',
      async () => {
        await elegirUna(T.cambiar);
        servidor.responder('poner_foto', 'se_pierde');
        await guardar();
        await tocar(T.quitar);
      },
    ],
    [
      'al quedarse con la del otro celular',
      async () => {
        await elegirUna(T.cambiar);
        servidor.otroCelularPoneFoto(GLORIA.id, idDeFoto(2), laDelServidor(2));
        await guardar();
        expect(avisos()).toEqual([T.faltaPorque(MENSAJE.fotoCambiada)]);
        await tocar(T.quitar);
      },
    ],
  ])('%s, el aviso de «su foto es esta» no sale', async (_, hacer) => {
    await abrirEdicion(servidor, conFoto(servidor, GLORIA, 1));
    await hacer();
    await guardar();
    expect(avisos()).toEqual([TEXTO.guardado]);
  });
});

describe('CA-17 · otro celular la cambia más de una vez', () => {
  it('un 409 en cada toque: lo dice cada vez, y al final queda la elegida', async () => {
    await abrirEdicion(servidor, conFoto(servidor, GLORIA, 1));
    await elegirUna(T.cambiar);
    for (const n of [2, 3, 4]) {
      servidor.otroCelularPoneFoto(GLORIA.id, idDeFoto(n), laDelServidor(n));
      await guardar();
      expect(avisos()).toEqual([T.faltaPorque(MENSAJE.fotoCambiada)]);
      expect(enLaCaja()).toBe(1);
      expect(servidor.producto(GLORIA.id).foto).toBe(idDeFoto(n));
    }
    await guardar();
    expect(await screen.findByText(TEXTO.guardado)).toBeOnTheScreen();
    expect(fotoDe(GLORIA.id)).toBe(1);
  });

  it('en el segundo toque también cambió el nombre: no se pisa nada sin avisar', async () => {
    await abrirEdicion(servidor, conFoto(servidor, GLORIA, 1));
    await elegirUna(T.cambiar);
    servidor.otroCelularPoneFoto(GLORIA.id, idDeFoto(2), laDelServidor(2));
    await guardar();
    servidor.otroCelular({ id: GLORIA.id, precio: 999 });
    await guardar();
    expect(screen.queryByText(TEXTO.guardado)).toBeNull();
    expect(servidor.producto(GLORIA.id)).toMatchObject({ precio: 999, foto: idDeFoto(2) });
    expect(enLaCaja()).toBe(1);
    await guardar();
    expect(await screen.findByText(TEXTO.guardado)).toBeOnTheScreen();
    expect(fotoDe(GLORIA.id)).toBe(1);
  });

  it('se arrepiente de la suya tras el 409: no quita la del otro, que nunca vio', async () => {
    await abrirEdicion(servidor, conFoto(servidor, GLORIA, 1));
    await elegirUna(T.cambiar);
    servidor.otroCelularPoneFoto(GLORIA.id, idDeFoto(2), laDelServidor(2));
    await guardar();
    await tocar(T.quitar);
    await asentar();
    expect(enLaCaja()).toBe(delServidor(2));
    await guardar();
    await asentar();
    expect(servidor.producto(GLORIA.id).foto).toBe(idDeFoto(2));
  });
});

it('CA-15 · quitar y poner antes de guardar es un solo cambio', async () => {
  await abrirEdicion(servidor, conFoto(servidor, GLORIA, 1));
  await tocar(T.quitar);
  await elegirUna();
  await tocar(T.quitar);
  await tomarUna();
  await guardar();
  expect(await screen.findByText(TEXTO.guardado)).toBeOnTheScreen();
  expect(servidor.de('quitar_foto')).toEqual([]);
  expect(servidor.fotosPuestas()).toEqual([[servidor.producto(GLORIA.id).foto, idDeFoto(1)]]);
  expect(fotoDe(GLORIA.id)).toBe(101);
  expect(deSobra()).toEqual([]);
});
