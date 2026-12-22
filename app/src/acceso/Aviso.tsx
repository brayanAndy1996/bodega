import { StyleSheet, Text, View } from 'react-native';

import { color, letra, radio } from '../diseno';

/** Lo que salió mal, dentro de la pantalla. */
export function Aviso({ texto }: { texto: string }) {
  return (
    <View style={estilos.caja} accessibilityRole="alert" accessibilityLiveRegion="polite">
      <Text style={estilos.texto}>{texto}</Text>
    </View>
  );
}

const estilos = StyleSheet.create({
  caja: {
    paddingVertical: 12,
    paddingHorizontal: 16,
    borderRadius: radio.imagen,
    backgroundColor: color.rojoSuave,
  },
  texto: { fontFamily: letra.media, fontSize: 15, color: color.rojo },
});
