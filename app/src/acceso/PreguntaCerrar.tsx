// La pregunta antes de cerrar un celular (32). Sube sobre la lista; «No» va abajo y «Sí, cerrar» no
// responde en sus primeros instantes: dos toques en el mismo punto no cierran.
import type { CelularAbierto } from '@mi-bodega/cliente';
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

import { color, conAlfa, degradado, espacio, letra, lineal, radio, tactil, tamanos } from '../diseno';
import { useSinApuro } from '../ventas/useSinApuro';
import { Aviso } from './Aviso';
import { Boton } from './Boton';
import { AL_CERRAR, CERRANDO, NO, preguntaCerrar, SI_CERRAR, VENTAS_AL_VOLVER } from './celulares';
import { estiloTarjeta } from './Tarjeta';

const FONDO = {
  angulo: 160,
  colores: [degradado.fondo.colores[1]!, degradado.fondo.colores[2]!],
  posiciones: [0, 1],
};

export function PreguntaCerrar({
  celular,
  cerrando,
  fallo,
  alCerrar,
  alNo,
}: {
  celular: CelularAbierto;
  cerrando: boolean;
  /** Por qué no se pudo al último intento. */
  fallo: string | null;
  alCerrar: () => void;
  alNo: () => void;
}) {
  const { bottom } = useSafeAreaInsets();
  const { width } = useWindowDimensions();
  const siCerrar = useSinApuro(alCerrar);

  // El botón de atrás cierra la pregunta, no la pantalla.
  useFocusEffect(
    useCallback(() => {
      const oyente = BackHandler.addEventListener('hardwareBackPress', () => {
        if (!cerrando) alNo();
        return true;
      });
      return () => oyente.remove();
    }, [cerrando, alNo]),
  );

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
            {preguntaCerrar(celular)}
          </Text>
          <View style={estilos.caja}>
            <Text style={estilos.frase}>{AL_CERRAR}</Text>
          </View>
          <Text style={estilos.ventas}>{VENTAS_AL_VOLVER}</Text>
        </ScrollView>
        {fallo ? <Aviso texto={fallo} /> : null}
        <Pressable
          onPress={siCerrar}
          disabled={cerrando}
          accessibilityRole="button"
          accessibilityLabel={cerrando ? CERRANDO : SI_CERRAR}
          accessibilityState={{ disabled: cerrando, busy: cerrando }}
          style={({ pressed }) => [estilos.si, (pressed || cerrando) && estilos.apagado]}
        >
          {cerrando ? <ActivityIndicator color={color.rojo} /> : null}
          <Text style={estilos.textoSi}>{cerrando ? CERRANDO : SI_CERRAR}</Text>
        </Pressable>
        <Boton texto={NO} sinFlecha apagado={cerrando} alTocar={alNo} />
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
  caja: {
    ...estiloTarjeta,
    backgroundColor: color.blanco,
    paddingVertical: 14,
    paddingHorizontal: 18,
  },
  frase: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    lineHeight: 23,
    color: color.tinta,
  },
  ventas: {
    paddingHorizontal: 4,
    paddingBottom: 4,
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: 15,
    lineHeight: 22,
    color: color.tintaSuave,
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
