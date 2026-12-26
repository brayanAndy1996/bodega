// Las dos entradas a «Ventas por revisar»: la nota de «Inicio» (02h) y la fila de «Ventas» (25b)
// (spec 014).
import { useRouter } from 'expo-router';
import { Pressable, StyleSheet, Text, View } from 'react-native';

import { Icono } from '../acceso/Iconos';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { color, letra, radio, tactil, tamanos } from '../diseno';
import { avisoPorRevisar, cuantasNuevas, POR_REVISAR } from './textos';

/** Solo con alguna nueva. */
export function NotaPorRevisar({ nuevas }: { nuevas: number }) {
  const router = useRouter();
  if (nuevas === 0) return null;
  const texto = avisoPorRevisar(nuevas);
  return (
    <Pressable
      onPress={() => router.navigate('/marcadas')}
      accessibilityRole="button"
      accessibilityLabel={texto}
      accessibilityLiveRegion="polite"
      style={({ pressed }) => [estilos.nota, pressed && estilos.tocado]}
    >
      <Icono nombre="ojo" tamano={24} color={color.ambar} grosor={1.9} />
      <Text style={estilos.textoNota}>{texto}</Text>
      <Icono nombre="adelante" tamano={20} color={color.ambar} grosor={1.9} />
    </Pressable>
  );
}

/** En ámbar mientras haya nuevas; después, como cualquier fila. */
export function FilaPorRevisar({ nuevas, alTocar }: { nuevas: number; alTocar: () => void }) {
  const hay = nuevas > 0;
  const tinte = hay ? color.ambar : color.tinta;
  const detalle = cuantasNuevas(nuevas);
  return (
    <Pressable
      onPress={alTocar}
      accessibilityRole="button"
      accessibilityLabel={`${POR_REVISAR}, ${detalle}`}
      style={({ pressed }) => [estilos.fila, hay && estilos.ambar, pressed && estilos.tocado]}
    >
      <Icono nombre="ojo" tamano={24} color={tinte} grosor={1.9} />
      <View style={estilos.datos}>
        <Text style={[estilos.titulo, { color: tinte }]}>{POR_REVISAR}</Text>
        <Text style={[estilos.detalle, hay && { color: color.ambar }]}>{detalle}</Text>
      </View>
      <Icono nombre="adelante" tamano={18} color={tinte} grosor={1.9} />
    </Pressable>
  );
}

const estilos = StyleSheet.create({
  nota: {
    minHeight: tactil.minimo,
    paddingVertical: 12,
    paddingLeft: 16,
    paddingRight: 14,
    borderRadius: radio.imagen,
    backgroundColor: color.ambarSuave,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  textoNota: {
    flex: 1,
    fontFamily: letra.media,
    fontSize: 15,
    lineHeight: 22,
    color: color.ambar,
  },
  fila: {
    ...estiloTarjeta,
    minHeight: 66,
    paddingVertical: 12,
    paddingLeft: 16,
    paddingRight: 12,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  ambar: { backgroundColor: color.ambarSuave, borderColor: color.ambarSuave },
  tocado: { opacity: 0.7 },
  datos: { flex: 1, minWidth: 0 },
  titulo: { fontFamily: letra.semi, fontSize: 15, lineHeight: 21 },
  detalle: { fontFamily: letra.normal, fontSize: tamanos.detalle, color: color.tintaSuave },
});
