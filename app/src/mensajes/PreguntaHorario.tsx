// 31 «¿Recordarle ahora?», la hoja sobre «Cuenta» en un horario restringido. «Mejor después» queda
// abajo, lleno, y «Recordarle ahora» no responde en los primeros instantes.
import { LinearGradient } from 'expo-linear-gradient';
import { useFocusEffect } from 'expo-router';
import { useCallback } from 'react';
import {
  BackHandler,
  Pressable,
  ScrollView,
  StyleSheet,
  Text,
  useWindowDimensions,
  View,
} from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { Boton } from '../acceso/Boton';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { color, conAlfa, degradado, espacio, letra, lineal, radio, tactil, tamanos } from '../diseno';
import { useSinApuro } from '../ventas/useSinApuro';
import type { Restringido } from './horario';
import { AHORA, DESPUES, ES_RESTRINGIDO, MEJOR_CUANDO, MOTIVOS, RECORDARLE_AHORA } from './textos';

const FONDO = {
  angulo: 160,
  colores: [degradado.fondo.colores[1]!, degradado.fondo.colores[2]!],
  posiciones: [0, 1],
};

export function PreguntaHorario({
  motivo,
  alRecordar,
  alDespues,
}: {
  motivo: Restringido;
  alRecordar: () => void;
  alDespues: () => void;
}) {
  const { width } = useWindowDimensions();
  const { top, bottom } = useSafeAreaInsets();
  const ahora = useSinApuro(alRecordar);

  // El botón de atrás cierra la pregunta, no la pantalla.
  useFocusEffect(
    useCallback(() => {
      const oyente = BackHandler.addEventListener('hardwareBackPress', () => {
        alDespues();
        return true;
      });
      return () => oyente.remove();
    }, [alDespues]),
  );

  return (
    <View style={[estilos.ventana, { paddingTop: top + espacio.entre }]} accessibilityViewIsModal>
      <View style={estilos.velo} />
      <LinearGradient
        {...lineal(FONDO, width, 420)}
        style={[estilos.hoja, { paddingBottom: Math.max(espacio.margen, bottom + espacio.entre) }]}
      >
        {/* Con letra grande se desplaza, y los botones se quedan abajo. */}
        <ScrollView style={estilos.desplazable} contentContainerStyle={estilos.contenido}>
          <Text style={estilos.titulo} accessibilityRole="header">
            {RECORDARLE_AHORA}
          </Text>
          <View style={estilos.porque} accessible>
            <Text style={estilos.motivo}>{MOTIVOS[motivo]}</Text>
            <Text style={estilos.frase}>{ES_RESTRINGIDO}</Text>
          </View>
          <Text style={estilos.consejo}>{MEJOR_CUANDO}</Text>
        </ScrollView>
        <Pressable
          onPress={ahora}
          accessibilityRole="button"
          accessibilityLabel={AHORA}
          style={({ pressed }) => [estilos.ahora, pressed && estilos.apagado]}
        >
          <Text style={estilos.textoAhora}>{AHORA}</Text>
        </Pressable>
        <Boton texto={DESPUES} sinFlecha alTocar={alDespues} />
      </LinearGradient>
    </View>
  );
}

const estilos = StyleSheet.create({
  ventana: { ...StyleSheet.absoluteFill, zIndex: 10, justifyContent: 'flex-end' },
  velo: { ...StyleSheet.absoluteFill, backgroundColor: conAlfa(color.tinta, 0.45) },
  hoja: {
    flexShrink: 1,
    paddingTop: 24,
    paddingHorizontal: espacio.margen,
    borderTopLeftRadius: radio.ventana,
    borderTopRightRadius: radio.ventana,
    gap: espacio.entre,
  },
  // Hasta los bordes: si no, corta la sombra de la tarjeta.
  desplazable: { flexGrow: 0, flexShrink: 1, marginHorizontal: -espacio.margen },
  contenido: { paddingHorizontal: espacio.margen, gap: espacio.entre },
  titulo: {
    textAlign: 'center',
    fontFamily: letra.negrita,
    fontSize: 22,
    lineHeight: 29,
    color: color.tinta,
  },
  porque: {
    ...estiloTarjeta,
    backgroundColor: color.blanco,
    paddingVertical: 14,
    paddingHorizontal: 4,
  },
  motivo: {
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: 18,
    lineHeight: 26,
    color: color.tinta,
  },
  frase: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    lineHeight: 23,
    color: color.tinta,
  },
  consejo: {
    paddingHorizontal: 4,
    paddingBottom: 4,
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: 15,
    lineHeight: 22,
    color: color.tintaSuave,
  },
  ahora: {
    minHeight: tactil.boton,
    paddingVertical: 8,
    paddingHorizontal: 16,
    borderRadius: radio.boton,
    borderWidth: 1.5,
    borderColor: color.verde,
    backgroundColor: color.blanco,
    alignItems: 'center',
    justifyContent: 'center',
  },
  apagado: { opacity: 0.7 },
  textoAhora: { fontFamily: letra.semi, fontSize: tamanos.subtitulo, color: color.verde },
});
