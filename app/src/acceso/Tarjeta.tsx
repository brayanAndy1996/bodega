import { LinearGradient } from 'expo-linear-gradient';
import type { ReactNode } from 'react';
import { Image, StyleSheet, Text, View } from 'react-native';

import celular from '../../../docs/diseno/iconos/celular.webp';
import { color, conAlfa, degradado, letra, lineal, radio } from '../diseno';

export const estiloTarjeta = {
  borderRadius: radio.tarjeta,
  borderWidth: 1,
  borderColor: color.tarjetaBorde,
  backgroundColor: color.tarjeta,
  boxShadow: `0px 8px 22px ${conAlfa(color.tinta, 0.08)}`,
} as const;

const FONDO_IMAGEN = {
  angulo: 145,
  colores: [color.blanco, degradado.fondo.colores[2]!],
  posiciones: [0, 1],
};

/** El cuadro claro que lleva un dibujo o un icono. */
export function Marco({
  lado,
  esquina = radio.imagen,
  children,
}: {
  lado: number;
  esquina?: number;
  children: ReactNode;
}) {
  return (
    <LinearGradient
      {...lineal(FONDO_IMAGEN, lado, lado)}
      style={[estilos.marco, { width: lado, height: lado, borderRadius: esquina }]}
    >
      {children}
    </LinearGradient>
  );
}

/** Tarjeta con el dibujo del celular y una frase (21 y 22). */
export function NotaDelCelular({ texto }: { texto: string }) {
  return (
    <View style={estilos.nota}>
      <Marco lado={48}>
        <Image source={celular} resizeMode="contain" style={estilos.dibujo} />
      </Marco>
      <Text style={estilos.texto}>{texto}</Text>
    </View>
  );
}

const estilos = StyleSheet.create({
  marco: { alignItems: 'center', justifyContent: 'center' },
  nota: {
    ...estiloTarjeta,
    paddingVertical: 14,
    paddingHorizontal: 16,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 14,
  },
  dibujo: { width: 34, height: 34 },
  texto: { flex: 1, fontFamily: letra.normal, fontSize: 15, lineHeight: 22, color: color.tinta },
});
