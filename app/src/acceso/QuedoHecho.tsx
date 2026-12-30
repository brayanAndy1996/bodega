// La tarjeta de «listo» tras cerrar un celular (32) o quitar a un vendedor (48): se ofrece cambiar el PIN.
import { LinearGradient } from 'expo-linear-gradient';
import { StyleSheet, Text, View } from 'react-native';

import { color, degradado, letra, lineal, tamanos } from '../diseno';
import { BotonClaro } from './Boton';
import { CAMBIAR_MI_PIN } from './celulares';
import { Icono } from './Iconos';
import { estiloTarjeta } from './Tarjeta';

export function QuedoHecho({
  titulo,
  detalle,
  alCambiar,
}: {
  titulo: string;
  detalle: string;
  alCambiar: () => void;
}) {
  return (
    <View style={estilos.listo} accessibilityLiveRegion="polite">
      <View style={estilos.cabeza}>
        <LinearGradient {...lineal(degradado.boton, 38, 38)} style={estilos.visto}>
          <Icono nombre="bien" tamano={21} color={color.blanco} grosor={2.8} />
        </LinearGradient>
        <View style={estilos.textos}>
          <Text style={estilos.titulo}>{titulo}</Text>
          <Text style={estilos.detalle}>{detalle}</Text>
        </View>
      </View>
      <BotonClaro texto={CAMBIAR_MI_PIN} icono="candado" alto suave alTocar={alCambiar} />
    </View>
  );
}

const estilos = StyleSheet.create({
  listo: { ...estiloTarjeta, backgroundColor: color.blanco, padding: 16, gap: 14 },
  cabeza: { flexDirection: 'row', alignItems: 'center', gap: 12 },
  visto: { width: 38, height: 38, borderRadius: 19, alignItems: 'center', justifyContent: 'center' },
  textos: { flex: 1 },
  titulo: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, lineHeight: 22, color: color.tinta },
  detalle: { fontFamily: letra.normal, fontSize: 15, lineHeight: 22, color: color.tinta },
});
