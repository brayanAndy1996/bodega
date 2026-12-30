// Lo que se usa vendiendo queda abajo, al alcance del pulgar.
import type { ReactNode } from 'react';
import { StyleSheet, View } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { color, conAlfa, espacio, radio } from '../diseno';

/** Cuánto sube sobre lo de arriba el pie con fondo, para que se vea por detrás de sus esquinas. */
export const MONTADO = radio.boton;

/**
 * Va en la `barra` de `Fondo`: se queda abajo aunque lo de arriba se desplace. `conFondo`: como en 11h; lo de
 * arriba deja `MONTADO` libre al final.
 */
export function Pie({ children, conFondo = false }: { children: ReactNode; conFondo?: boolean }) {
  const { bottom } = useSafeAreaInsets();
  return (
    <View
      style={[
        estilos.pie,
        conFondo && estilos.conFondo,
        { paddingBottom: Math.max(espacio.margen, bottom + 12) },
      ]}
    >
      {children}
    </View>
  );
}

const estilos = StyleSheet.create({
  pie: { paddingTop: 8, paddingHorizontal: espacio.margen, gap: espacio.entre },
  conFondo: {
    marginTop: -MONTADO,
    paddingTop: 14,
    borderTopLeftRadius: MONTADO,
    borderTopRightRadius: MONTADO,
    backgroundColor: color.blanco,
    boxShadow: `0px -8px 24px ${conAlfa(color.tinta, 0.09)}`,
  },
});
