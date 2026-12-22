// Ver cada pintada (spec 007, CA-11). No es una prueba. `act` junta varias confirmaciones de React
// y lo que se lee al final esconde un destello: aquí se avisa después de cada una. Se usa así:
//
//   jest.mock('react-reconciler', () =>
//     jest.requireActual<typeof import('./tests/pintadas')>('./tests/pintadas').reconciliador());
type Config = Record<string, unknown> & { resetAfterCommit: (contenedor: unknown) => void };
/** Lo que el dibujante guarda de cada elemento o trozo de texto. */
type Nodo = { text?: string; children?: Nodo[] };
type Crear = (config: Config) => unknown;

const oyente = globalThis as { alPintar?: (escrito: string) => void };

/** Todo lo escrito en el árbol, seguido: también en la primera pintada, antes de `screen`. */
const escritoEn = ({ text, children }: Nodo): string =>
  text ?? (children ?? []).map(escritoEn).join('');

export function reconciliador() {
  const real = jest.requireActual<Crear>('react-reconciler');
  const envuelto = (config: Config) =>
    real({
      ...config,
      resetAfterCommit: (contenedor: unknown) => {
        config.resetAfterCommit(contenedor);
        oyente.alPintar?.(escritoEn(contenedor as Nodo));
      },
    });
  return Object.assign(envuelto, { default: envuelto });
}

/** Qué hacer después de cada pintada; sin nada, deja de mirar. */
export function alPintar(hacer?: (escrito: string) => void) {
  oyente.alPintar = hacer;
}
