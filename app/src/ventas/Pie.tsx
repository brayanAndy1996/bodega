// Lo que se usa vendiendo queda abajo, al alcance del pulgar.
import type { ReactNode } from 'react';
import { StyleSheet, View } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { espacio } from '../diseno';

/** Va en la `barra` de `Fondo`: se queda abajo aunque lo de arriba se desplace. */
export function Pie({ children }: { children: ReactNode }) {
  const { bottom } = useSafeAreaInsets();
  return (
    <View style={[estilos.pie, { paddingBottom: Math.max(espacio.margen, bottom + 12) }]}>
      {children}
    </View>
  );
}

const estilos = StyleSheet.create({
  pie: { paddingTop: 8, paddingHorizontal: espacio.margen, gap: espacio.entre },
});
