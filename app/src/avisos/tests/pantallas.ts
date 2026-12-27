// Llegar a «Avisos» como una persona. No es una prueba. Quien lo use declara los `jest.mock` de
// `expo-secure-store` y `expo-crypto`.
import type { Producto } from '@mi-bodega/cliente';
import { screen, within } from 'expo-router/testing-library';

import { conEspacioComun, type instalarServidor } from '../../acceso/tests/apoyo';
import { textos } from '../../productos/tests/stock';
import { abrirInicio, HOY, pulsar } from '../../ventas/tests/pantallas';
import { TABLA } from './apoyo';

type Servidor = ReturnType<typeof instalarServidor>;

/** La campana, diga lo que diga: «Avisos» o «Avisos: 4 por revisar». */
export const CAMPANA = /^Avisos(: \d+ por revisar)?$/;

export async function abrirAvisos(servidor: Servidor, lista: Producto[] = TABLA, ahora = HOY) {
  const app = await abrirInicio(servidor, lista, ahora);
  await pulsar(CAMPANA);
  return app;
}

/** Lo que se lee en la pantalla de encima, con espacios comunes y sin la barra de abajo. */
export function renglones(): string[] {
  const todos = textos().map((t) => conEspacioComun(t));
  const barra = todos.lastIndexOf('Inicio');
  return barra < 0 ? todos : todos.slice(0, barra);
}

export const laCampana = () => screen.getByRole('button', { name: CAMPANA });
/** El número dibujado sobre la campana; el lector no lo repite. */
export const enLaCampana = (numero: string) =>
  within(laCampana().parent!).queryByText(numero, { includeHiddenElements: true });
