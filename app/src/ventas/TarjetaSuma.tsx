// La suma de arriba de una lista: lo vendido en un día, o lo gastado y comprado en un mes. Solo
// muestra: las sumas vienen del servidor.
import { LinearGradient } from 'expo-linear-gradient';
import { StyleSheet, Text, View } from 'react-native';

import { color, conAlfa, degradado, letra, lineal, tamanos } from '../diseno';

export function TarjetaSuma({
  titulo,
  monto,
  cuantas,
  detalle,
  junta = false,
}: {
  titulo: string;
  monto: string;
  cuantas: string;
  detalle?: string | null;
  /** En un celular bajo, con menos aire. */
  junta?: boolean;
}) {
  return (
    <LinearGradient
      {...lineal(degradado.destacado, 350, 130)}
      style={[estilos.suma, junta && estilos.junta]}
      accessible
    >
      <Text style={estilos.titulo}>{titulo}</Text>
      <View style={estilos.cuanto}>
        <Text style={estilos.monto}>{monto}</Text>
        <Text style={estilos.cuantas}>{cuantas}</Text>
      </View>
      {detalle ? <Text style={estilos.detalle}>{detalle}</Text> : null}
    </LinearGradient>
  );
}

const estilos = StyleSheet.create({
  suma: {
    paddingVertical: 16,
    paddingHorizontal: 18,
    borderRadius: 22,
    borderWidth: 1,
    borderColor: color.blanco,
    boxShadow: `0px 8px 22px ${conAlfa(color.tinta, 0.08)}`,
  },
  junta: { paddingVertical: 9 },
  titulo: { fontFamily: letra.normal, fontSize: 15, color: color.tinta },
  cuanto: {
    flexDirection: 'row',
    flexWrap: 'wrap',
    alignItems: 'baseline',
    justifyContent: 'space-between',
    columnGap: 10,
  },
  monto: {
    fontFamily: letra.negrita,
    fontSize: tamanos.total,
    lineHeight: 43,
    color: color.tinta,
  },
  cuantas: { fontFamily: letra.media, fontSize: tamanos.cuerpo, color: color.tinta },
  detalle: { fontFamily: letra.normal, fontSize: tamanos.detalle, color: color.tintaSuave },
});
