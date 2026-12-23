// El `expo` de la app dibujada, con el módulo `Tiquetera` falso de `tiquetera.ts` (spec 028). No es
// una prueba. No importa nada, para poder usarlo desde `jest.mock('expo', …)` sin dar vueltas.
import type { Bluetooth } from './tiquetera';

/** El Bluetooth de la prueba en curso: la app carga el módulo una sola vez y cada prueba pone el suyo. */
export const puesto: { bluetooth: Bluetooth | null } = { bluetooth: null };

/** `conModulo: false` es Expo Go: el módulo no está. */
export function expoConTiquetera(conModulo = true) {
  const real = jest.requireActual<typeof import('expo')>('expo');
  type Modulo = Bluetooth['modulo'];
  const puente: Modulo = {
    bluetooth: () => puesto.bluetooth!.modulo.bluetooth(),
    unidas: () => puesto.bluetooth!.modulo.unidas(),
    enviar: (...que) => puesto.bluetooth!.modulo.enviar(...que),
  };
  return {
    ...real,
    requireOptionalNativeModule: (nombre: string) =>
      nombre === 'Tiquetera'
        ? conModulo
          ? puente
          : null
        : real.requireOptionalNativeModule<unknown>(nombre),
  };
}
