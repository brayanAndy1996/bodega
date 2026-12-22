import { LinearGradient } from 'expo-linear-gradient';
import { ActivityIndicator, Pressable, StyleSheet, Text, View } from 'react-native';

import { color, conAlfa, degradado, letra, lineal, radio, tactil, tamanos } from '../diseno';
import { Icono } from './Iconos';

/** El botón principal del diseño: texto y flecha en un círculo. */
export function Boton({
  texto,
  alTocar,
  ocupado = false,
  anchoMinimo,
}: {
  texto: string;
  alTocar: () => void;
  ocupado?: boolean;
  anchoMinimo?: number;
}) {
  return (
    <Pressable
      onPress={alTocar}
      disabled={ocupado}
      accessibilityRole="button"
      accessibilityLabel={texto}
      accessibilityState={{ disabled: ocupado, busy: ocupado }}
      style={({ pressed }) => [
        estilos.boton,
        { minWidth: anchoMinimo },
        (pressed || ocupado) && estilos.apagado,
      ]}
    >
      <LinearGradient {...lineal(degradado.boton, 350, tactil.boton)} style={estilos.relleno}>
        <Text style={estilos.texto}>{texto}</Text>
        <View style={estilos.circulo}>
          {ocupado ? (
            <ActivityIndicator color={color.verde} />
          ) : (
            <Icono nombre="flecha" tamano={20} color={color.verde} grosor={2.2} />
          )}
        </View>
      </LinearGradient>
    </Pressable>
  );
}

/** «Ya tengo cuenta», «Crear mi bodega». */
export function Enlace({ texto, alTocar }: { texto: string; alTocar: () => void }) {
  return (
    <Pressable
      onPress={alTocar}
      accessibilityRole="link"
      accessibilityLabel={texto}
      style={({ pressed }) => [estilos.enlace, pressed && estilos.apagado]}
    >
      <Text style={estilos.textoEnlace}>{texto}</Text>
    </Pressable>
  );
}

const estilos = StyleSheet.create({
  boton: {
    minHeight: tactil.boton,
    borderRadius: radio.boton,
    boxShadow: `0px 10px 22px ${conAlfa(degradado.boton.colores[1]!, 0.28)}`,
  },
  apagado: { opacity: 0.7 },
  relleno: {
    minHeight: tactil.boton,
    paddingVertical: 8,
    paddingRight: 8,
    paddingLeft: 24,
    borderRadius: radio.boton,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: 10,
  },
  texto: { flexShrink: 1, fontFamily: letra.semi, fontSize: tamanos.subtitulo, color: color.blanco },
  circulo: {
    width: 40,
    height: 40,
    borderRadius: 20,
    backgroundColor: color.blanco,
    alignItems: 'center',
    justifyContent: 'center',
  },
  enlace: { minHeight: tactil.minimo, alignItems: 'center', justifyContent: 'center' },
  textoEnlace: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.verde },
});
