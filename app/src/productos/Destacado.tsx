import { LinearGradient } from 'expo-linear-gradient';
import type { ReactNode } from 'react';
import { type StyleProp, StyleSheet, Text, type ViewStyle } from 'react-native';

import { Icono } from '../acceso/Iconos';
import { color, degradado, letra, lineal, radio } from '../diseno';

// Los dos extremos del degradado destacado, como en el diseño de la nota.
const NOTA = {
  angulo: degradado.destacado.angulo,
  colores: [degradado.destacado.colores[0]!, degradado.destacado.colores[2]!],
  posiciones: [0, 1],
};

/** La nota de colores para algo que hay que saber. `fija`: siempre está, y no se anuncia al abrir. */
export function Destacado({
  style,
  fija = false,
  children,
}: {
  style: StyleProp<ViewStyle>;
  fija?: boolean;
  children: ReactNode;
}) {
  return (
    <LinearGradient
      {...lineal(NOTA, 350, 68)}
      style={[estilos.nota, style]}
      accessibilityRole={fija ? undefined : 'alert'}
      accessibilityLiveRegion={fija ? undefined : 'polite'}
    >
      {children}
    </LinearGradient>
  );
}

/** Lo que hay que saber porque no hay internet, con su dibujo. */
export function NotaSinInternet({
  texto,
  compacta = false,
}: {
  texto: string;
  /** En un celular bajo, con menos aire. */
  compacta?: boolean;
}) {
  return (
    <Destacado style={[estilos.sinInternet, compacta && estilos.compacta]}>
      <Icono nombre="sinInternet" tamano={24} color={color.verde} grosor={1.9} />
      <Text style={estilos.texto}>{texto}</Text>
    </Destacado>
  );
}

const estilos = StyleSheet.create({
  nota: { borderRadius: radio.imagen, borderWidth: 1, borderColor: color.blanco },
  sinInternet: {
    paddingVertical: 12,
    paddingHorizontal: 16,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  compacta: { paddingVertical: 8, paddingHorizontal: 14 },
  texto: { flex: 1, fontFamily: letra.normal, fontSize: 15, lineHeight: 21, color: color.tinta },
});
