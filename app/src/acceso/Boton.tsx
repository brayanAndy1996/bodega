import { LinearGradient } from 'expo-linear-gradient';
import { ActivityIndicator, Pressable, StyleSheet, Text, View } from 'react-native';

import { color, conAlfa, degradado, letra, lineal, radio, tactil, tamanos } from '../diseno';
import { Icono, type NombreDeIcono } from './Iconos';

/** El botón principal del diseño: texto y flecha en un círculo. */
export function Boton({
  texto,
  alTocar,
  ocupado = false,
  apagado = false,
  anchoMinimo,
}: {
  texto: string;
  alTocar: () => void;
  ocupado?: boolean;
  /** No se puede tocar todavía: falta internet. */
  apagado?: boolean;
  anchoMinimo?: number;
}) {
  return (
    <Pressable
      onPress={alTocar}
      disabled={ocupado || apagado}
      accessibilityRole="button"
      accessibilityLabel={texto}
      accessibilityState={{ disabled: ocupado || apagado, busy: ocupado }}
      style={({ pressed }) => [
        estilos.boton,
        { minWidth: anchoMinimo },
        (pressed || ocupado) && estilos.apagado,
        apagado && estilos.sinUso,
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

/** El botón blanco: «Escribir el número». */
export function BotonClaro({
  texto,
  icono,
  alTocar,
}: {
  texto: string;
  icono: NombreDeIcono;
  alTocar: () => void;
}) {
  return (
    <Pressable
      onPress={alTocar}
      accessibilityRole="button"
      accessibilityLabel={texto}
      style={({ pressed }) => [estilos.claro, pressed && estilos.apagado]}
    >
      <Icono nombre={icono} tamano={20} color={color.verde} grosor={1.9} />
      <Text style={estilos.textoEnlace}>{texto}</Text>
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
  sinUso: { opacity: 0.5, boxShadow: 'none' },
  claro: {
    minHeight: 52,
    paddingVertical: 8,
    paddingHorizontal: 16,
    borderRadius: radio.boton,
    backgroundColor: color.tarjeta,
    borderWidth: 1,
    borderColor: color.blanco,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'center',
    gap: 9,
  },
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
