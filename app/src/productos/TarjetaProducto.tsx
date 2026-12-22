import type { Producto } from '@mi-bodega/cliente';
import { memo } from 'react';
import { Pressable, StyleSheet, Text, View } from 'react-native';

import { estiloTarjeta, Marco } from '../acceso/Tarjeta';
import { centimos, escribirSoles, textoDeStock } from '../calculo';
import { color, letra, tamanos } from '../diseno';
import { Ilustracion } from './Ilustracion';

export const precioDe = (producto: Producto) => escribirSoles(centimos(producto.precio));

/** Con miles de productos, cada tarjeta se vuelve a pintar solo si cambió su producto. */
export const TarjetaProducto = memo(function TarjetaProducto({
  producto,
  alTocar,
}: {
  producto: Producto;
  alTocar: (id: string) => void;
}) {
  const stock = textoDeStock(producto);
  const precio = precioDe(producto);
  return (
    <Pressable
      onPress={() => alTocar(producto.id)}
      accessibilityRole="button"
      accessibilityLabel={`${producto.nombre}, ${stock.texto}, ${precio}`}
      style={({ pressed }) => [estilos.tarjeta, pressed && estilos.apagado]}
    >
      <Marco lado={56}>
        <Ilustracion nombre={producto.nombre} lado={42} />
      </Marco>
      <View style={estilos.datos}>
        <Text style={estilos.nombre}>{producto.nombre}</Text>
        <Text style={[estilos.stock, stock.tono === 'alerta' && estilos.alerta]}>
          {stock.texto}
        </Text>
      </View>
      <Text style={estilos.precio}>{precio}</Text>
    </Pressable>
  );
});

const estilos = StyleSheet.create({
  tarjeta: {
    minHeight: 76,
    paddingVertical: 9,
    paddingLeft: 9,
    paddingRight: 14,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
    ...estiloTarjeta,
  },
  apagado: { opacity: 0.7 },
  datos: { flex: 1, minWidth: 0 },
  nombre: { fontFamily: letra.semi, fontSize: 15, lineHeight: 19.5, color: color.tinta },
  stock: { fontFamily: letra.normal, fontSize: tamanos.detalle, color: color.tintaSuave },
  alerta: { color: color.rojo },
  precio: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.tinta },
});
