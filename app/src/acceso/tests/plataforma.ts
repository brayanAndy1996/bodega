// El celular dice otra marca y otro modelo (spec 013, CA-17). No es una prueba. Se deshace con
// `jest.restoreAllMocks()`.
import { Platform } from 'react-native';

/** Lo que trae `Platform.constants`; con `undefined`, como en la versión web. */
export function conPlataforma(suyas: Record<string, unknown> | undefined) {
  const habia = Platform.constants as object;
  jest
    .spyOn(Platform, 'constants', 'get')
    .mockReturnValue((suyas && { ...habia, ...suyas }) as typeof Platform.constants);
}
