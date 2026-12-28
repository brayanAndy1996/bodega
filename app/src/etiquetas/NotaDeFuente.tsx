// La nota de «Ajustes»: de dónde vienen los nombres, con su licencia (spec 018, CA-20; dibujo 18f).
// Va por piezas, para que cada enlace mida 48.
import { Linking, Pressable, StyleSheet, Text, View } from 'react-native';

import { color, letra, tactil, tamanos } from '../diseno';
import {
  CON_LA_LICENCIA,
  ENLACE_DE_FUENTE,
  ENLACE_DE_LICENCIA,
  FUENTE,
  LICENCIA,
  VIENEN_DE,
} from './textos';

export function NotaDeFuente() {
  return (
    <View style={estilos.nota}>
      <Text style={estilos.texto}>{VIENEN_DE}</Text>
      <View style={estilos.grupo}>
        <Enlace texto={FUENTE} direccion={ENLACE_DE_FUENTE} />
        <Text style={estilos.texto}>{CON_LA_LICENCIA}</Text>
        <Enlace texto={LICENCIA} direccion={ENLACE_DE_LICENCIA} pegado />
        <Text style={estilos.texto}>.</Text>
      </View>
    </View>
  );
}

function Enlace({
  texto,
  direccion,
  pegado = false,
}: {
  texto: string;
  direccion: string;
  /** El corto: lo que le sobra de ancho queda del lado de lo que va antes. */
  pegado?: boolean;
}) {
  return (
    <Pressable
      onPress={() => void Linking.openURL(direccion).catch(() => {})}
      accessibilityRole="link"
      accessibilityLabel={texto}
      style={({ pressed }) => [
        estilos.enlace,
        pegado && estilos.pegado,
        pressed && estilos.apretado,
      ]}
    >
      <Text style={[estilos.texto, estilos.subrayado]}>{texto}</Text>
    </Pressable>
  );
}

const estilos = StyleSheet.create({
  nota: {
    paddingHorizontal: 6,
    flexDirection: 'row',
    flexWrap: 'wrap',
    alignItems: 'center',
    columnGap: 4,
  },
  // Sube: el enlace es más alto que el renglón.
  grupo: { marginTop: -10, flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center' },
  texto: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  enlace: {
    minHeight: tactil.minimo,
    minWidth: tactil.minimo,
    flexDirection: 'row',
    alignItems: 'center',
  },
  pegado: { marginLeft: -11, justifyContent: 'flex-end' },
  subrayado: { fontFamily: letra.semi, color: color.verde, textDecorationLine: 'underline' },
  apretado: { opacity: 0.7 },
});
