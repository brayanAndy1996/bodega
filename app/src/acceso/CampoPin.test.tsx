// CA-15 y CA-17 (spec 023) · las seis casillas del PIN: cuál se está escribiendo, cuántas van llenas, y qué se
// guarda de lo que se teclea.
import { fireEvent, render } from '@testing-library/react-native';
import { useState } from 'react';
import { StyleSheet } from 'react-native';
import type { TestInstance } from 'test-renderer';

import { color } from '../diseno';
import { CampoPin } from './CampoPin';

const alCambiar = jest.fn();
beforeEach(() => alCambiar.mockClear());

function Pantalla({ enTarjeta }: { enTarjeta: boolean }) {
  const [pin, setPin] = useState('');
  return (
    <CampoPin
      rotulo="Tu PIN"
      valor={pin}
      alCambiar={(nuevo) => {
        alCambiar(nuevo);
        setPin(nuevo);
      }}
      enTarjeta={enTarjeta}
    />
  );
}

async function abrir(enTarjeta = false) {
  const app = await render(<Pantalla enTarjeta={enTarjeta} />);
  const campo = () => app.getByLabelText('Tu PIN');
  /** Las dibujadas, de izquierda a derecha: el lector de pantalla no las lee. */
  const casillas = () =>
    (campo().parent!.children as TestInstance[]).find(
      (e) => e.props.importantForAccessibility === 'no-hide-descendants',
    )!.children as TestInstance[];
  return {
    campo,
    /** En qué puestos hay un borde verde y grueso: el que se está escribiendo. */
    marcadas: () =>
      casillas().flatMap((casilla, i) => {
        const estilo = StyleSheet.flatten(casilla.props.style as never) as Record<string, unknown>;
        return estilo.borderColor === color.verde && estilo.borderWidth === 2 ? [i + 1] : [];
      }),
    /** Una por casilla: 1 si tiene su punto. */
    puntos: () => casillas().map((casilla) => casilla.children.length),
  };
}

describe.each([
  ['suelto', false],
  ['dentro de una tarjeta', true],
])('la casilla que se está escribiendo, %s', (_, enTarjeta) => {
  it('sin tocarlo no hay ninguna marcada; al tocarlo, la primera, y al salir, ninguna', async () => {
    const { campo, marcadas, puntos } = await abrir(enTarjeta);
    expect([marcadas(), puntos()]).toEqual([[], [0, 0, 0, 0, 0, 0]]);
    await fireEvent(campo(), 'focus');
    expect(marcadas()).toEqual([1]);
    await fireEvent(campo(), 'blur');
    expect(marcadas()).toEqual([]);
  });

  it('avanza con cada número, vuelve al borrar y con los seis se queda en la última', async () => {
    const { campo, marcadas, puntos } = await abrir(enTarjeta);
    await fireEvent(campo(), 'focus');
    for (const [escrito, marcada, llenas] of [
      ['4', 2, [1, 0, 0, 0, 0, 0]],
      ['480', 4, [1, 1, 1, 0, 0, 0]],
      ['48', 3, [1, 1, 0, 0, 0, 0]],
      ['48021', 6, [1, 1, 1, 1, 1, 0]],
      ['480216', 6, [1, 1, 1, 1, 1, 1]],
    ] as const) {
      await fireEvent.changeText(campo(), escrito);
      expect([escrito, marcadas(), puntos()]).toEqual([escrito, [marcada], llenas]);
    }
    await fireEvent(campo(), 'blur');
    expect([marcadas(), puntos()]).toEqual([[], [1, 1, 1, 1, 1, 1]]);
  });
});

it('de lo que se pega quedan solo los números, seis como máximo', async () => {
  const { campo } = await abrir();
  await fireEvent.changeText(campo(), ' 48-02a1 69');
  expect(alCambiar.mock.calls).toEqual([['480216']]);
});

it('no se ve lo escrito, ni lo guarda el teclado', async () => {
  const { campo } = await abrir();
  expect(campo().props).toMatchObject({ secureTextEntry: true, autoComplete: 'off' });
});
