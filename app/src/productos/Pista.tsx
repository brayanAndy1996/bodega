import type { ReactNode } from 'react';
import { StyleSheet, Text } from 'react-native';

import { color, letra, tamanos } from '../diseno';

/** El texto chico que acompaña a una casilla o a un cuadro. */
export function Pista({
  children,
  tono = color.tintaSuave,
}: {
  children: ReactNode;
  tono?: string;
}) {
  return <Text style={[estilos.pista, { color: tono }]}>{children}</Text>;
}

const estilos = StyleSheet.create({
  pista: { fontFamily: letra.normal, fontSize: tamanos.detalle, lineHeight: 20 },
});
