// 02m: «Hoy vendiste» cuando arriba hay un aviso del plan: más baja y sin la canasta, para que lo de
// vender casi no se mueva (spec 022).
import { LinearGradient } from 'expo-linear-gradient';
import { Pressable, StyleSheet, Text, View } from 'react-native';

import { Icono } from '../acceso/Iconos';
import { centimos, escribirSoles } from '../calculo';
import { color, conAlfa, degradado, letra, lineal, tactil, tamanos } from '../diseno';
import { HOY_VENDISTE, sinContar, VER_RESUMEN } from '../resumen/textos';

export function HoyVendisteBaja({
  vendido,
  porEnviar,
  alVerResumen,
  alVerVentas,
}: {
  /** `null` mientras llega: sale sin monto. */
  vendido: number | null;
  porEnviar: number;
  alVerResumen: () => void;
  alVerVentas: () => void;
}) {
  const monto = vendido === null ? null : escribirSoles(centimos(vendido));
  return (
    <LinearGradient {...lineal(degradado.destacado, 350, 90)} style={estilos.tarjeta}>
      <View
        accessible
        accessibilityRole="text"
        accessibilityLabel={monto ? `${HOY_VENDISTE} ${monto}` : HOY_VENDISTE}
        style={estilos.cuanto}
      >
        <Text style={estilos.titulo}>{HOY_VENDISTE}</Text>
        {/* Sin monto guarda su lugar. */}
        <Text style={estilos.monto}>{monto ?? ' '}</Text>
      </View>
      {porEnviar > 0 ? <Text style={estilos.sinContar}>{sinContar(porEnviar)}</Text> : null}
      <View style={estilos.enlaces}>
        <Enlace texto={VER_RESUMEN} alTocar={alVerResumen} />
        <Enlace texto="Ver ventas" alTocar={alVerVentas} />
      </View>
    </LinearGradient>
  );
}

function Enlace({ texto, alTocar }: { texto: string; alTocar: () => void }) {
  return (
    <Pressable
      onPress={alTocar}
      accessibilityRole="button"
      accessibilityLabel={texto}
      style={({ pressed }) => [estilos.enlace, pressed && estilos.tocado]}
    >
      <Text style={estilos.textoEnlace}>{texto}</Text>
      <Icono nombre="flecha" tamano={18} color={color.verde} grosor={2.2} />
    </Pressable>
  );
}

const estilos = StyleSheet.create({
  tarjeta: {
    paddingTop: 9,
    paddingHorizontal: 18,
    borderRadius: 22,
    borderWidth: 1,
    borderColor: color.blanco,
    boxShadow: `0px 8px 22px ${conAlfa(color.tinta, 0.08)}`,
  },
  // Un monto largo baja de renglón.
  cuanto: {
    flexDirection: 'row',
    flexWrap: 'wrap',
    alignItems: 'baseline',
    justifyContent: 'space-between',
    columnGap: 10,
  },
  titulo: { fontFamily: letra.normal, fontSize: 15, lineHeight: 22, color: color.tinta },
  monto: { fontFamily: letra.negrita, fontSize: 25, lineHeight: 31, color: color.tinta },
  sinContar: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  enlaces: { flexDirection: 'row', flexWrap: 'wrap', columnGap: 22 },
  enlace: { minHeight: tactil.minimo, flexDirection: 'row', alignItems: 'center', gap: 5 },
  textoEnlace: { fontFamily: letra.semi, fontSize: 15, color: color.verde },
  tocado: { opacity: 0.7 },
});
