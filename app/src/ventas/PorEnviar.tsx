// La fila de lo que este celular todavía no envió (25 «Ventas» y 16b «Resumen»).
import { LinearGradient } from 'expo-linear-gradient';
import { Pressable, StyleSheet, Text } from 'react-native';

import { Icono } from '../acceso/Iconos';
import { color, degradado, letra, lineal, tactil } from '../diseno';

const NOTA = {
  angulo: degradado.destacado.angulo,
  colores: [degradado.destacado.colores[0]!, degradado.destacado.colores[2]!],
  posiciones: [0, 1],
};

/** Lo de este celular que todavía no está en la suma. */
export function PorEnviar({ cuantas, alTocar }: { cuantas: number; alTocar: () => void }) {
  const [falta, noEsta] =
    cuantas === 1
      ? ['Falta enviar 1 venta.', 'No está en esta suma.']
      : [`Faltan enviar ${cuantas} ventas.`, 'No están en esta suma.'];
  return (
    <Pressable
      onPress={alTocar}
      accessibilityRole="button"
      accessibilityLabel={`${falta} ${noEsta}`}
      style={({ pressed }) => [estilos.porEnviar, pressed && estilos.tocado]}
    >
      <LinearGradient {...lineal(NOTA, 350, 68)} style={estilos.nota}>
        <Icono nombre="nube" tamano={24} color={color.verde} grosor={1.9} />
        <Text style={estilos.texto}>
          <Text style={estilos.fuerte}>{falta}</Text> {noEsta}
        </Text>
        <Icono nombre="adelante" tamano={20} color={color.tinta} grosor={1.9} />
      </LinearGradient>
    </Pressable>
  );
}

const estilos = StyleSheet.create({
  porEnviar: { minHeight: tactil.minimo },
  tocado: { opacity: 0.7 },
  nota: {
    paddingVertical: 12,
    paddingLeft: 16,
    paddingRight: 14,
    borderRadius: 16,
    borderWidth: 1,
    borderColor: color.blanco,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  texto: {
    flex: 1,
    fontFamily: letra.normal,
    fontSize: 15,
    lineHeight: 22,
    color: color.tinta,
  },
  fuerte: { fontFamily: letra.semi },
});
