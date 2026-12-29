// 20d: en «Ingreso», cerrar la cuenta en los demás celulares al entrar (spec 021).
import { Pressable, StyleSheet, Text, View } from 'react-native';

import { color, letra, tamanos } from '../diseno';
import { Icono } from './Iconos';
import { estiloTarjeta } from './Tarjeta';

const CERRAR = 'Cerrar mi cuenta en los otros celulares';
const CUANDO =
  'Márcalo si perdiste un celular o te sacan apenas entras. Los demás tendrán que entrar otra vez con su PIN.';

/** Toda la tarjeta se toca. */
export function OpcionCerrar({
  marcada,
  apagada,
  alCambiar,
}: {
  marcada: boolean;
  /** Mientras se envía. */
  apagada: boolean;
  alCambiar: (marcada: boolean) => void;
}) {
  return (
    <Pressable
      onPress={() => alCambiar(!marcada)}
      disabled={apagada}
      accessibilityRole="checkbox"
      accessibilityState={{ checked: marcada, disabled: apagada }}
      accessibilityLabel={`${CERRAR}. ${CUANDO}`}
      style={[estilos.tarjeta, marcada && estilos.marcada]}
    >
      <View style={[estilos.cuadro, marcada && estilos.cuadroLleno]}>
        {marcada ? <Icono nombre="bien" tamano={18} color={color.blanco} grosor={3.2} /> : null}
      </View>
      <View style={estilos.textos}>
        <Text style={estilos.que}>{CERRAR}</Text>
        <Text style={estilos.cuando}>{CUANDO}</Text>
      </View>
    </Pressable>
  );
}

const estilos = StyleSheet.create({
  tarjeta: {
    ...estiloTarjeta,
    minHeight: 52,
    paddingVertical: 11,
    paddingHorizontal: 14,
    flexDirection: 'row',
    alignItems: 'flex-start',
    gap: 12,
  },
  marcada: {
    borderWidth: 2,
    borderColor: color.verde,
    backgroundColor: color.blanco,
    paddingVertical: 10,
    paddingHorizontal: 13,
  },
  cuadro: {
    width: 28,
    height: 28,
    borderRadius: 9,
    borderWidth: 2,
    borderColor: color.tintaSuave,
    backgroundColor: color.blanco,
    alignItems: 'center',
    justifyContent: 'center',
  },
  cuadroLleno: { borderWidth: 0, backgroundColor: color.verde },
  textos: { flex: 1 },
  que: { paddingTop: 3, fontFamily: letra.semi, fontSize: 15, lineHeight: 21, color: color.tinta },
  cuando: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
});
