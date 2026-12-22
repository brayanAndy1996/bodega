import type { ReactNode } from 'react';
import { StyleSheet, Text, View } from 'react-native';

import { color, letra, radio } from '../diseno';

/** Lo que salió mal, dentro de la pantalla; con `bueno`, lo que salió bien. */
export function Aviso({
  texto,
  bueno = false,
  children,
}: {
  texto: string;
  bueno?: boolean;
  /** Algo que se puede hacer al respecto, debajo del texto. */
  children?: ReactNode;
}) {
  return (
    <View
      style={[estilos.caja, bueno && estilos.cajaBuena]}
      accessibilityRole="alert" accessibilityLiveRegion="polite"
    >
      <Text style={[estilos.texto, bueno && estilos.textoBueno]}>{texto}</Text>
      {children}
    </View>
  );
}

const estilos = StyleSheet.create({
  caja: {
    gap: 6,
    paddingVertical: 12,
    paddingHorizontal: 16,
    borderRadius: radio.imagen,
    backgroundColor: color.rojoSuave,
  },
  texto: { fontFamily: letra.media, fontSize: 15, color: color.rojo },
  cajaBuena: { backgroundColor: color.verdeSuave },
  textoBueno: { color: color.verde },
});
