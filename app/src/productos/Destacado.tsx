import { LinearGradient } from 'expo-linear-gradient';
import type { ReactNode } from 'react';
import { type StyleProp, StyleSheet, type ViewStyle } from 'react-native';

import { color, degradado, lineal, radio } from '../diseno';

// Los dos extremos del degradado destacado, como en el diseño de la nota.
const NOTA = {
  angulo: degradado.destacado.angulo,
  colores: [degradado.destacado.colores[0]!, degradado.destacado.colores[2]!],
  posiciones: [0, 1],
};

/** La nota de colores para algo que hay que saber. */
export function Destacado({
  style,
  children,
}: {
  style: StyleProp<ViewStyle>;
  children: ReactNode;
}) {
  return (
    <LinearGradient
      {...lineal(NOTA, 350, 68)}
      style={[estilos.nota, style]}
      accessibilityRole="alert"
      accessibilityLiveRegion="polite"
    >
      {children}
    </LinearGradient>
  );
}

const estilos = StyleSheet.create({
  nota: { borderRadius: radio.imagen, borderWidth: 1, borderColor: color.blanco },
});
