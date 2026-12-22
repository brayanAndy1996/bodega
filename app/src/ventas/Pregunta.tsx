// La venta a medias de hace rato: se pregunta antes de seguir.
import { Image, StyleSheet, Text, useWindowDimensions, View } from 'react-native';

import canasta from '../../../docs/diseno/iconos/canasta.webp';
import { BotonClaro } from '../acceso/Boton';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { color, conAlfa, letra } from '../diseno';
import { preguntaPor } from './textos';
import { seguirConLaVenta, vaciar, type Ventas } from './ventas';

export function Pregunta({ olvidada }: { olvidada: NonNullable<Ventas['olvidada']> }) {
  const lado = useWindowDimensions().height < 750 ? 72 : 120;
  return (
    <View style={estilos.tarjeta}>
      <View style={estilos.sombra}>
        <Image source={canasta} resizeMode="contain" style={{ width: lado, height: lado }} />
      </View>
      <Text style={estilos.texto} accessibilityRole="alert">
        {preguntaPor(olvidada)}
      </Text>
      {/* Con el mismo peso: ninguno se toca por costumbre. */}
      <View style={estilos.botones}>
        <BotonClaro texto="Seguir con esta venta" suave alto alTocar={seguirConLaVenta} />
        <BotonClaro texto="Empezar otra" suave alto alTocar={vaciar} />
      </View>
    </View>
  );
}

const estilos = StyleSheet.create({
  tarjeta: {
    ...estiloTarjeta,
    borderRadius: 26,
    paddingTop: 24,
    paddingHorizontal: 20,
    paddingBottom: 20,
    gap: 14,
  },
  sombra: {
    alignSelf: 'center',
    filter: `drop-shadow(0px 12px 12px ${conAlfa(color.tinta, 0.2)})`,
  },
  texto: {
    textAlign: 'center',
    fontFamily: letra.media,
    fontSize: 18,
    lineHeight: 26,
    color: color.tinta,
  },
  botones: { gap: 14, marginTop: 6 },
});
