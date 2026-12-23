// «Anular venta», en texto rojo, solo y abajo del todo (08d y 26).
import { Pressable, StyleSheet, Text } from 'react-native';

import { color, letra, tactil, tamanos } from '../diseno';

export function BotonAnular({ apagado, alTocar }: { apagado: boolean; alTocar: () => void }) {
  return (
    <Pressable
      onPress={alTocar}
      disabled={apagado}
      accessibilityRole="button"
      accessibilityLabel="Anular venta"
      accessibilityState={{ disabled: apagado }}
      style={({ pressed }) => [estilos.boton, (pressed || apagado) && estilos.apagado]}
    >
      <Text style={estilos.texto}>Anular venta</Text>
    </Pressable>
  );
}

const estilos = StyleSheet.create({
  boton: { minHeight: tactil.minimo, alignItems: 'center', justifyContent: 'center' },
  apagado: { opacity: 0.5 },
  texto: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.rojo },
});
