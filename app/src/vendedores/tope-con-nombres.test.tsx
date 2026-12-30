// CA-15 (spec 023) · la lista que sale al ingresar con los 5 celulares ocupados (013, docs/diseno 33): el de un
// vendedor dice de quién es, como en «Celulares con tu cuenta» (contrato/valores.md, «Textos»).
import { fireEvent } from 'expo-router/testing-library';
import type { TestInstance } from 'test-renderer';

import { avanzar, conEspacioComun, prepararCelular } from '../acceso/tests/apoyo';
import { CINCO_AJENOS, EL_23, MOTO, REDMI, SAMSUNG } from '../acceso/tests/celulares';
import {
  alTope,
  avisosTapados,
  dejarDeMedir,
  marcados,
  medir,
  opcionDe,
  TEXTO_013,
} from '../acceso/tests/pantallas-celulares';
import { cumpleLosLimites, tapados } from '../clientes/tests/pantallas-pagos';
import { cerrarApp } from '../productos/tests/catalogo';
import { nombreLeido } from '../productos/tests/stock';
import { seEscondeBajoLaBarra, vaEnLoQueSeDesplaza } from '../ventas/tests/alturas';
import { boton, pulsar } from '../ventas/tests/pantallas';
import { irA } from '../ventas/tests/ventas';
import type { Servidor } from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: Servidor;
beforeEach(() => {
  jest.useFakeTimers();
  irA(EL_23);
  servidor = prepararCelular();
});
afterEach(async () => {
  dejarDeMedir();
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

/** Los textos de una fila, uno por renglón. */
function renglones(fila: TestInstance): TestInstance[] {
  if (fila.type === 'Text') return [fila];
  return fila.children.flatMap((h) => (typeof h === 'string' ? [] : renglones(h)));
}
const loQueDice = (fila: TestInstance) =>
  renglones(fila).map((t) => conEspacioComun(nombreLeido(t)));

it('la fila de un vendedor dice su nombre bajo el modelo; las del dueño quedan como estaban', async () => {
  await alTope(
    servidor,
    CINCO_AJENOS.map((c) => ({ ...c, persona: c === REDMI ? 'María' : null })),
  );
  const redmi = await opcionDe(REDMI.modelo!);
  expect(loQueDice(redmi)).toEqual([
    'Redmi 23053RN02A', 'María', 'Se usó ayer, 6:15 p. m.', 'Entró el 2 de diciembre',
  ]);
  // Quien no ve la pantalla lo oye en el mismo orden, y lo demás sigue.
  expect(nombreLeido(redmi)).toBe(
    'Redmi 23053RN02A, María, se usó ayer, 6:15 p. m., entró el 2 de diciembre',
  );

  const moto = await opcionDe(MOTO.modelo!);
  expect(loQueDice(moto)).toEqual([
    'Motorola moto g54', 'Se usó ayer, 1:30 p. m.', 'Entró ayer',
  ]);
  expect(nombreLeido(moto)).toBe('Motorola moto g54, se usó ayer, 1:30 p. m., entró ayer');
});

it('se elige y se cierra como siempre', async () => {
  await alTope(servidor, CINCO_AJENOS.map((c) => (c === REDMI ? { ...c, persona: 'María' } : c)));
  await fireEvent.press(await opcionDe(REDMI.modelo!));
  expect(marcados()).toEqual([REDMI.modelo]);
  await pulsar(TEXTO_013.cerrarYEntrar);
  await avanzar(1000);
  expect(servidor.de('ingresar').at(-1)?.cuerpo?.cerrar).toBe(REDMI.id);
});

/** 40 letras, lo más que se guarda. */
const LARGO = 'Maximiliano Alejandro Fernández del Cast';

describe.each([
  [360, 640, 1],
  [360, 640, 1.3],
  [360, 800, 1],
  [390, 844, 1],
] as const)('con nombres de 40 letras, en %i × %i, letra × %d', (ancho, alto, letra) => {
  it('caben enteros, y ni la lista ni el botón quedan tapados', async () => {
    medir(ancho, alto, letra);
    // El del dueño y cuatro de vendedores: lo más alto que puede ser la lista.
    await alTope(
      servidor,
      CINCO_AJENOS.map((c) => ({ ...c, persona: c === SAMSUNG ? null : LARGO })),
    );
    const fila = await opcionDe(REDMI.modelo!);
    const suyo = renglones(fila).find((t) => nombreLeido(t) === LARGO);
    expect(suyo).toBeDefined();
    // No va cortado con «…» en un renglón.
    expect(suyo!.props.numberOfLines).not.toBe(1);

    for (const elegido of [false, true]) {
      if (elegido) await fireEvent.press(fila);
      const abajo = await boton(elegido ? TEXTO_013.cerrarYEntrar : TEXTO_013.eligeUno);
      // El botón no se desplaza: se ve siempre. A lo demás se llega.
      expect([vaEnLoQueSeDesplaza(abajo), seEscondeBajoLaBarra(abajo)]).toEqual([false, 0]);
      expect(tapados(abajo, ...(await Promise.all(CINCO_AJENOS.map((c) => opcionDe(c.modelo ?? 'Celular sin nombre')))))).toEqual([]);
      expect(avisosTapados()).toEqual([]);
      cumpleLosLimites();
    }
  });
});
