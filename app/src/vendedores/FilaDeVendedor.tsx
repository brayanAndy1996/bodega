// Una fila de «Vendedores» (48). El número y el estado van debajo del nombre.
import type { Vendedor } from '@mi-bodega/cliente';
import { Pressable, StyleSheet, Text, View } from 'react-native';

import { Icono } from '../acceso/Iconos';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { Inicial } from '../clientes/Inicial';
import { color, letra, tamanos } from '../diseno';
import { celularDe, estadoDe, filaLeida, tieneAcceso } from './textos';

export function FilaDeVendedor({ vendedor, alTocar }: { vendedor: Vendedor; alTocar: () => void }) {
  const sin = !tieneAcceso(vendedor);
  return (
    <View>
      <Pressable
        onPress={alTocar}
        accessibilityRole="button"
        accessibilityLabel={filaLeida(vendedor)}
        style={({ pressed }) => [estilos.fila, pressed && estilos.pulsado]}
      >
        <View style={estilos.textos}>
          <Text style={[estilos.nombre, sin && estilos.gris]}>{vendedor.nombre}</Text>
          <Text style={[estilos.linea, estilos.gris]}>{celularDe(vendedor)}</Text>
          <Text style={[estilos.linea, sin && estilos.gris]}>{estadoDe(vendedor)}</Text>
        </View>
        <Icono nombre="adelante" tamano={20} color={color.tintaSuave} grosor={1.9} />
      </Pressable>
      {/* Encima y no dentro: la fila se lee como nombre, número y estado, y el toque pasa. */}
      <View style={estilos.inicial} pointerEvents="none">
        <Inicial nombre={vendedor.nombre} />
      </View>
    </View>
  );
}

const estilos = StyleSheet.create({
  fila: {
    ...estiloTarjeta,
    minHeight: 66,
    paddingVertical: 11,
    paddingRight: 12,
    // 12 del borde, 46 de la inicial y 12 más.
    paddingLeft: 70,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  pulsado: { opacity: 0.7 },
  inicial: { position: 'absolute', top: 0, bottom: 0, left: 13, justifyContent: 'center' },
  textos: { flex: 1, minWidth: 0 },
  nombre: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, lineHeight: 21.5, color: color.tinta },
  linea: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tinta,
  },
  gris: { color: color.tintaSuave },
});
