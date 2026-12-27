// «‹ Hoy ›»: el día de «Ventas», y el mes y el día de los gastos. Una sola pieza al centro: suelta,
// «‹» se confunde con «Volver».
import { Pressable, type StyleProp, StyleSheet, Text, View, type ViewStyle } from 'react-native';

import { Icono, type NombreDeIcono } from '../acceso/Iconos';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { color, letra, tactil, tamanos } from '../diseno';

export function Flechas({
  texto,
  anterior,
  siguiente,
  etiquetas: [antes, despues],
  cargando = false,
  irA,
  style,
}: {
  texto: string;
  /** Vacío: no hay más por ese lado. */
  anterior: string | null | undefined;
  siguiente: string | null | undefined;
  /** Cómo llama el lector a «‹» y a «›». */
  etiquetas: readonly [string, string];
  cargando?: boolean;
  irA: (a: string) => void;
  style?: StyleProp<ViewStyle>;
}) {
  return (
    <View style={[estilos.flechas, style]}>
      <Flecha icono="atras" etiqueta={antes} a={anterior} cargando={cargando} irA={irA} />
      <Text style={estilos.texto}>{texto}</Text>
      <Flecha icono="adelante" etiqueta={despues} a={siguiente} cargando={cargando} irA={irA} />
    </View>
  );
}

function Flecha({
  icono,
  etiqueta,
  a,
  cargando,
  irA,
}: {
  icono: NombreDeIcono;
  etiqueta: string;
  a: string | null | undefined;
  cargando: boolean;
  irA: (a: string) => void;
}) {
  const apagada = cargando || !a;
  return (
    <Pressable
      onPress={() => {
        if (a) irA(a);
      }}
      disabled={apagada}
      accessibilityRole="button"
      accessibilityLabel={etiqueta}
      accessibilityState={{ disabled: apagada }}
      style={({ pressed }) => [estilos.flecha, pressed && estilos.tocado, !a && estilos.sinUso]}
    >
      <Icono nombre={icono} tamano={20} color={color.verde} grosor={2.4} />
    </Pressable>
  );
}

const estilos = StyleSheet.create({
  flechas: {
    ...estiloTarjeta,
    borderRadius: 26,
    alignSelf: 'center',
    minWidth: 240,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
  },
  flecha: { width: 52, height: tactil.minimo, alignItems: 'center', justifyContent: 'center' },
  tocado: { opacity: 0.7 },
  sinUso: { opacity: 0.3 },
  texto: { fontFamily: letra.semi, fontSize: tamanos.subtitulo, color: color.tinta },
});
