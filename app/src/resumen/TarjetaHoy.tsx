// 02i: «Hoy vendiste», en el lugar de «Última venta» de «Inicio» (spec 015).
import { LinearGradient } from 'expo-linear-gradient';
import { Image, Pressable, StyleSheet, Text, View } from 'react-native';

import baguette from '../../../docs/diseno/iconos/baguette.webp';
import canasta from '../../../docs/diseno/iconos/canasta.webp';
import lechuga from '../../../docs/diseno/iconos/lechuga.webp';
import { Icono } from '../acceso/Iconos';
import { centimos, escribirSoles } from '../calculo';
import { color, conAlfa, degradado, letra, lineal, tactil, tamanos } from '../diseno';
import { HOY_VENDISTE, sinContar, VER_RESUMEN } from './textos';

export function TarjetaHoy({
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
    <LinearGradient {...lineal(degradado.destacado, 350, 148)} style={estilos.tarjeta}>
      {/* Con un monto largo, el dibujo lo taparía. */}
      {monto && monto.length > 9 ? null : (
        <View
          style={StyleSheet.absoluteFill}
          pointerEvents="none"
          accessibilityElementsHidden
          importantForAccessibility="no-hide-descendants"
        >
          <Image source={lechuga} resizeMode="contain" style={estilos.lechuga} />
          <Image source={baguette} resizeMode="contain" style={estilos.baguette} />
          <Image source={canasta} resizeMode="contain" style={estilos.canasta} />
        </View>
      )}
      <View
        accessible
        accessibilityRole="text"
        accessibilityLabel={monto ? `${HOY_VENDISTE} ${monto}` : HOY_VENDISTE}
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
      style={({ pressed }) => [estilos.enlace, pressed && estilos.apagado]}
    >
      <Text style={estilos.textoEnlace}>{texto}</Text>
      <Icono nombre="flecha" tamano={18} color={color.verde} grosor={2.2} />
    </Pressable>
  );
}

const estilos = StyleSheet.create({
  tarjeta: {
    minHeight: 148,
    paddingTop: 12,
    paddingHorizontal: 18,
    paddingBottom: 3,
    borderRadius: 22,
    borderWidth: 1,
    borderColor: color.blanco,
    overflow: 'hidden',
    boxShadow: `0px 8px 22px ${conAlfa(color.tinta, 0.08)}`,
  },
  lechuga: {
    position: 'absolute',
    right: 66,
    top: 10,
    width: 48,
    height: 48,
    transform: [{ rotate: '-12deg' }],
  },
  baguette: {
    position: 'absolute',
    right: 12,
    top: 5,
    width: 54,
    height: 54,
    transform: [{ rotate: '-28deg' }],
  },
  canasta: { position: 'absolute', right: 22, top: 20, width: 82, height: 82 },
  titulo: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tinta,
  },
  monto: { fontFamily: letra.negrita, fontSize: 31, lineHeight: 39, color: color.tinta },
  sinContar: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  enlaces: { marginTop: 'auto', flexDirection: 'row', flexWrap: 'wrap', columnGap: 22 },
  enlace: { minHeight: tactil.minimo, flexDirection: 'row', alignItems: 'center', gap: 5 },
  textoEnlace: { fontFamily: letra.semi, fontSize: 15, color: color.verde },
  apagado: { opacity: 0.7 },
});
