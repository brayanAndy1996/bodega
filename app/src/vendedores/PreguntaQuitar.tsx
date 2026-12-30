// La pregunta antes de quitarle el acceso (51). Como la de cerrar un celular: «No» va abajo y «Sí, quitar»
// no responde en sus primeros instantes.
import { LinearGradient } from 'expo-linear-gradient';
import { useFocusEffect } from 'expo-router';
import { useCallback } from 'react';
import {
  ActivityIndicator,
  BackHandler,
  Pressable,
  ScrollView,
  StyleSheet,
  Text,
  useWindowDimensions,
  View,
} from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { Aviso } from '../acceso/Aviso';
import { Boton } from '../acceso/Boton';
import { color, conAlfa, degradado, espacio, letra, lineal, radio, tactil, tamanos } from '../diseno';
import { useSinApuro } from '../ventas/useSinApuro';
import * as T from './textos';

const FONDO = {
  angulo: 160,
  colores: [degradado.fondo.colores[1]!, degradado.fondo.colores[2]!],
  posiciones: [0, 1],
};

export function PreguntaQuitar({
  nombre,
  quitando,
  fallo,
  alQuitar,
  alNo,
}: {
  nombre: string;
  quitando: boolean;
  /** Por qué no se pudo al último intento. */
  fallo: string | null;
  alQuitar: () => void;
  alNo: () => void;
}) {
  const { bottom } = useSafeAreaInsets();
  const { width } = useWindowDimensions();
  const siQuitar = useSinApuro(alQuitar);

  // El botón de atrás cierra la pregunta, no la pantalla.
  useFocusEffect(
    useCallback(() => {
      const oyente = BackHandler.addEventListener('hardwareBackPress', () => {
        if (!quitando) alNo();
        return true;
      });
      return () => oyente.remove();
    }, [quitando, alNo]),
  );

  const texto = quitando ? T.QUITANDO : T.SI_QUITAR;
  return (
    <View style={estilos.ventana}>
      <View style={estilos.velo} />
      <LinearGradient
        {...lineal(FONDO, width, 420)}
        style={[estilos.hoja, { paddingBottom: Math.max(espacio.margen, bottom + 12) }]}
        accessibilityViewIsModal
      >
        {/* Con la letra grande se desplaza, y los botones se quedan abajo. */}
        <ScrollView style={estilos.desplazable} contentContainerStyle={estilos.contenido}>
          <Text style={estilos.titulo} accessibilityRole="header">
            {T.preguntaQuitar(nombre)}
          </Text>
          <Text style={estilos.frase}>{T.QUE_PASA}</Text>
        </ScrollView>
        {fallo ? <Aviso texto={fallo} /> : null}
        <Pressable
          onPress={siQuitar}
          disabled={quitando}
          accessibilityRole="button"
          accessibilityLabel={texto}
          accessibilityState={{ disabled: quitando, busy: quitando }}
          style={({ pressed }) => [estilos.si, (pressed || quitando) && estilos.apagado]}
        >
          {quitando ? <ActivityIndicator color={color.rojo} /> : null}
          <Text style={estilos.textoSi}>{texto}</Text>
        </Pressable>
        <Boton texto={T.NO} sinFlecha apagado={quitando} alTocar={alNo} />
      </LinearGradient>
    </View>
  );
}

const estilos = StyleSheet.create({
  ventana: { ...StyleSheet.absoluteFill, justifyContent: 'flex-end' },
  velo: { ...StyleSheet.absoluteFill, backgroundColor: conAlfa(color.tinta, 0.35) },
  hoja: {
    maxHeight: '94%',
    paddingTop: 24,
    paddingHorizontal: espacio.margen,
    borderTopLeftRadius: radio.ventana,
    borderTopRightRadius: radio.ventana,
    gap: espacio.entre,
  },
  desplazable: { flexGrow: 0, flexShrink: 1 },
  contenido: { gap: espacio.entre },
  titulo: {
    textAlign: 'center',
    fontFamily: letra.negrita,
    fontSize: 22,
    lineHeight: 29,
    color: color.tinta,
  },
  frase: {
    paddingHorizontal: 4,
    paddingBottom: 4,
    fontFamily: letra.normal,
    fontSize: 15,
    lineHeight: 22.5,
    color: color.tinta,
  },
  si: {
    minHeight: tactil.boton,
    paddingVertical: 8,
    paddingHorizontal: 16,
    borderRadius: radio.boton,
    borderWidth: 1.5,
    borderColor: color.rojo,
    backgroundColor: color.blanco,
    flexDirection: 'row',
    gap: 9,
    alignItems: 'center',
    justifyContent: 'center',
  },
  apagado: { opacity: 0.7 },
  textoSi: { fontFamily: letra.semi, fontSize: tamanos.subtitulo, color: color.rojo },
});
