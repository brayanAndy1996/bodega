import { StyleSheet, Text, View } from 'react-native';

import { color, letra, radio } from '../diseno';

/** Lo que salió mal, dentro de la pantalla; con `bueno`, lo que salió bien. */
export function Aviso({ texto, bueno = false }: { texto: string; bueno?: boolean }) {
  return (
    <View
      style={[estilos.caja, bueno && estilos.cajaBuena]}
      accessibilityRole="alert" accessibilityLiveRegion="polite"
    >
      <Text style={[estilos.texto, bueno && estilos.textoBueno]}>{texto}</Text>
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
  cajaBuena: { backgroundColor: color.verdeSuave },
  textoBueno: { color: color.verde },
});
