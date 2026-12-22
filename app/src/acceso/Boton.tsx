import { LinearGradient } from 'expo-linear-gradient';
import { ActivityIndicator, Pressable, StyleSheet, Text, View } from 'react-native';

import { color, conAlfa, degradado, letra, lineal, radio, tactil, tamanos } from '../diseno';
import { Icono, type NombreDeIcono } from './Iconos';

/** El botón principal del diseño: texto y flecha en un círculo o, con `icono`, centrado. */
export function Boton({
  texto,
  alTocar,
  ocupado = false,
  apagado = false,
  anchoMinimo,
  icono,
}: {
  texto: string;
  alTocar: () => void;
  ocupado?: boolean;
  /** No se puede tocar todavía: falta internet. */
  apagado?: boolean;
  anchoMinimo?: number;
  icono?: NombreDeIcono;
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
      <LinearGradient
        {...lineal(degradado.boton, 350, tactil.boton)}
        style={[estilos.relleno, icono && estilos.centrado]}
      >
        {icono ? <Icono nombre={icono} tamano={21} color={color.blanco} grosor={1.9} /> : null}
        <Text style={[estilos.texto, icono && estilos.textoCentrado]}>{texto}</Text>
        {icono ? null : (
          <View style={estilos.circulo}>
            {ocupado ? (
              <ActivityIndicator color={color.verde} />
            ) : (
              <Icono nombre="flecha" tamano={20} color={color.verde} grosor={2.2} />
            )}
          </View>
        )}
      </LinearGradient>
    </Pressable>
  );
}

/** El botón blanco: «Escribir el número». `suave`: verde claro, para ir dentro de una tarjeta. */
export function BotonClaro({
  texto,
  icono,
  alTocar,
  alto = false,
  suave = false,
}: {
  texto: string;
  icono?: NombreDeIcono;
  alTocar: () => void;
  /** Del alto del principal, para ir a su lado. */
  alto?: boolean;
  suave?: boolean;
}) {
  return (
    <Pressable
      onPress={alTocar}
      accessibilityRole="button"
      accessibilityLabel={texto}
      style={({ pressed }) => [
        estilos.claro,
        alto && estilos.alto,
        suave && estilos.suave,
        pressed && estilos.apagado,
      ]}
    >
      {icono ? <Icono nombre={icono} tamano={20} color={color.verde} grosor={1.9} /> : null}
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
  alto: { minHeight: tactil.boton },
  suave: { backgroundColor: color.verdeSuave, borderColor: color.verdeSuave },
  centrado: { paddingLeft: 16, paddingRight: 16, justifyContent: 'center', gap: 9 },
  textoCentrado: { fontSize: tamanos.cuerpo },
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
