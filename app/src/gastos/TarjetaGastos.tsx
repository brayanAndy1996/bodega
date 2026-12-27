// La tarjeta «Gastos» de 16c «Resumen»: lo del periodo que se está viendo. Solo la ve el dueño.
import { Pressable, StyleSheet, Text, View } from 'react-native';

import { Icono } from '../acceso/Iconos';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { color, letra, tactil, tamanos } from '../diseno';
import { ANOTAR_UNO, NO_RESTADOS, SIN_GASTOS, soles, TARJETA, VER_GASTOS } from './textos';

export function TarjetaGastos({ gastos, alVer }: { gastos: number; alVer: () => void }) {
  const hay = gastos > 0;
  const enlace = hay ? VER_GASTOS : ANOTAR_UNO;
  return (
    <View style={estilos.tarjeta}>
      <View style={estilos.arriba}>
        <Text style={estilos.titulo} accessibilityRole="header">
          {TARJETA}
        </Text>
        {hay ? <Text style={estilos.monto}>{soles(gastos)}</Text> : null}
      </View>
      {hay ? (
        <Text style={estilos.nota}>{NO_RESTADOS}</Text>
      ) : (
        <Text style={estilos.nada}>{SIN_GASTOS}</Text>
      )}
      <Pressable
        onPress={alVer}
        accessibilityRole="link"
        accessibilityLabel={enlace}
        style={({ pressed }) => [estilos.enlace, pressed && estilos.tocado]}
      >
        <Text style={estilos.textoEnlace}>{enlace}</Text>
        <Icono nombre="flecha" tamano={18} color={color.verde} grosor={2.2} />
      </Pressable>
    </View>
  );
}

const estilos = StyleSheet.create({
  tarjeta: { ...estiloTarjeta, paddingTop: 14, paddingHorizontal: 16, paddingBottom: 2 },
  arriba: {
    flexDirection: 'row',
    flexWrap: 'wrap',
    alignItems: 'baseline',
    justifyContent: 'space-between',
    columnGap: 10,
    marginBottom: 4,
  },
  titulo: { fontFamily: letra.semi, fontSize: 15, color: color.tinta },
  monto: { fontFamily: letra.negrita, fontSize: 18, color: color.tinta },
  nota: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  nada: { fontFamily: letra.normal, fontSize: 15, lineHeight: 22, color: color.tinta },
  enlace: {
    alignSelf: 'flex-start',
    minHeight: tactil.minimo,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 5,
  },
  textoEnlace: { fontFamily: letra.semi, fontSize: 15, color: color.verde },
  tocado: { opacity: 0.7 },
});
