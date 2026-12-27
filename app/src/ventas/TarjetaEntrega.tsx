// 20c: en qué va la entrega de las ventas de este celular, en «Ingreso» y en la bienvenida (01c)
// (spec 014).
import { LinearGradient } from 'expo-linear-gradient';
import { StyleSheet, Text, View } from 'react-native';

import { Icono } from '../acceso/Iconos';
import { color, degradado, letra, lineal, radio } from '../diseno';
import type { Entrega } from './entrega';
import { textoDeEntrega } from './textos';

export function TarjetaEntrega({ entrega }: { entrega: Entrega }) {
  const texto = textoDeEntrega(entrega);
  return (
    <LinearGradient
      {...lineal(degradado.destacado, 350, 100)}
      style={estilos.tarjeta}
      accessible
      accessibilityRole="alert"
      accessibilityLabel={texto}
      accessibilityLiveRegion="polite"
    >
      <View style={estilos.circulo}>
        <Icono nombre="nube" tamano={23} color={color.verde} grosor={1.9} />
      </View>
      <Text style={estilos.texto}>{texto}</Text>
    </LinearGradient>
  );
}

const estilos = StyleSheet.create({
  tarjeta: {
    borderRadius: radio.tarjeta,
    borderWidth: 1,
    borderColor: color.blanco,
    paddingVertical: 14,
    paddingHorizontal: 16,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 14,
  },
  circulo: {
    width: 44,
    height: 44,
    borderRadius: 22,
    backgroundColor: color.tarjeta,
    alignItems: 'center',
    justifyContent: 'center',
  },
  texto: { flex: 1, fontFamily: letra.normal, fontSize: 15, lineHeight: 22, color: color.tinta },
});
