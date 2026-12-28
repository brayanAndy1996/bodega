// Lo que se dice bajo «Nombre» en «Producto nuevo» cuando el nombre se busca afuera (spec 018;
// dibujos 11f).
import { ActivityIndicator, Linking, Pressable, StyleSheet, Text, View } from 'react-native';

import { color, letra, tactil, tamanos } from '../diseno';
import {
  ANTES_DE_LA_FUENTE,
  BUSCANDO,
  DESPUES_DE_LA_FUENTE,
  enlaceDelProducto,
  FUENTE,
  NO_ENCONTRADO,
} from './textos';

export function Buscando() {
  return (
    <View style={estilos.buscando} accessibilityLiveRegion="polite">
      <ActivityIndicator color={color.verde} />
      <Text style={estilos.texto}>{BUSCANDO}</Text>
    </View>
  );
}

export function NoEncontrado() {
  return (
    <Text style={estilos.texto} accessibilityLiveRegion="polite">
      {NO_ENCONTRADO}
    </Text>
  );
}

/** De dónde vino el nombre, con el enlace a ese producto. Se toca la frase entera. */
export function DeDonde({ codigo }: { codigo: string }) {
  return (
    <Pressable
      onPress={() => void Linking.openURL(enlaceDelProducto(codigo)).catch(() => {})}
      accessibilityRole="link"
      accessibilityLabel={`${ANTES_DE_LA_FUENTE}${FUENTE}${DESPUES_DE_LA_FUENTE}`}
      accessibilityLiveRegion="polite"
      style={({ pressed }) => [estilos.deDonde, pressed && estilos.apretado]}
    >
      <Text style={estilos.texto}>
        {ANTES_DE_LA_FUENTE}
        <Text style={estilos.fuente}>{FUENTE}</Text>
        {DESPUES_DE_LA_FUENTE}
      </Text>
    </Pressable>
  );
}

const estilos = StyleSheet.create({
  texto: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 22,
    color: color.tintaSuave,
  },
  buscando: { flexDirection: 'row', alignItems: 'center', gap: 10 },
  deDonde: { minHeight: tactil.minimo },
  fuente: { fontFamily: letra.semi, color: color.verde, textDecorationLine: 'underline' },
  apretado: { opacity: 0.7 },
});
