import { useRouter } from 'expo-router';
import { Pressable, StyleSheet, Text, View } from 'react-native';

import { color, letra, tamanos } from '../diseno';
import { Icono } from './Iconos';

/** Botón «Volver» y título centrado. */
export function Encabezado({ titulo }: { titulo: string }) {
  const router = useRouter();
  const volver = () => (router.canGoBack() ? router.back() : router.replace('/'));

  return (
    <View style={estilos.encabezado}>
      <Pressable
        onPress={volver}
        hitSlop={1}
        accessibilityRole="button"
        accessibilityLabel="Volver"
        style={estilos.volver}
      >
        <Icono nombre="atras" tamano={21} color={color.tinta} grosor={1.9} />
      </Pressable>
      <Text style={estilos.titulo} accessibilityRole="header">
        {titulo}
      </Text>
      <View style={estilos.hueco} />
    </View>
  );
}

const estilos = StyleSheet.create({
  encabezado: {
    minHeight: 46,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: 8,
  },
  volver: {
    width: 46,
    height: 46,
    borderRadius: 23,
    backgroundColor: color.tarjeta,
    alignItems: 'center',
    justifyContent: 'center',
  },
  titulo: {
    flexShrink: 1,
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: tamanos.encabezado,
    color: color.tinta,
  },
  hueco: { width: 46 },
});
