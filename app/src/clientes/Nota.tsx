// La nota de colores de «Cuenta» y «Registrar pago»: algo que hay que saber, con su dibujo.
import { Pressable, StyleSheet, Text } from 'react-native';

import { Icono, type NombreDeIcono } from '../acceso/Iconos';
import { color, letra, tactil } from '../diseno';
import { Destacado } from '../productos/Destacado';

export function Nota({
  icono,
  texto,
  compacta = false,
  alTocar,
}: {
  icono: NombreDeIcono;
  texto: string;
  /** En un celular bajo, con menos aire. */
  compacta?: boolean;
  /** Lleva a otra pantalla. */
  alTocar?: () => void;
}) {
  const nota = (
    <Destacado style={[estilos.nota, compacta && estilos.compacta]}>
      <Icono nombre={icono} tamano={24} color={color.verde} grosor={1.9} />
      <Text style={estilos.texto}>{texto}</Text>
      {alTocar ? (
        <Icono nombre="adelante" tamano={20} color={color.tinta} grosor={1.9} />
      ) : null}
    </Destacado>
  );
  if (!alTocar) return nota;
  return (
    <Pressable
      onPress={alTocar}
      accessibilityRole="button"
      accessibilityLabel={texto}
      accessibilityLiveRegion="polite"
      style={({ pressed }) => [estilos.enlace, pressed && estilos.tocado]}
    >
      {nota}
    </Pressable>
  );
}

const estilos = StyleSheet.create({
  nota: {
    paddingVertical: 12,
    paddingHorizontal: 16,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  compacta: { paddingVertical: 8, paddingHorizontal: 14 },
  texto: { flex: 1, fontFamily: letra.normal, fontSize: 15, lineHeight: 22, color: color.tinta },
  enlace: { minHeight: tactil.minimo },
  tocado: { opacity: 0.7 },
});
