import type { Producto } from '@mi-bodega/cliente';
import { LinearGradient } from 'expo-linear-gradient';
import { memo, type ReactNode } from 'react';
import { Pressable, StyleSheet, Text, useWindowDimensions, View } from 'react-native';

import { Icono } from '../acceso/Iconos';
import { estiloTarjeta, Marco } from '../acceso/Tarjeta';
import { diasParaVencer } from '../avisos/avisos';
import { centimos, escribirSoles } from '../calculo';
import { color, degradado, letra, lineal, tamanos } from '../diseno';
import { anchoDePalabra } from '../etiquetas/ancho';
import { FotoDeProducto } from '../fotos/FotoDeProducto';
import { stockDeTarjeta, venceEnFila } from './filtros';
import { Ilustracion } from './Ilustracion';

export const precioDe = (producto: Producto) => escribirSoles(centimos(producto.precio));

/**
 * El nombre, con lo que lleve debajo, y el precio a su lado; si la palabra más larga del nombre no
 * entra junto al precio, el precio baja de renglón.
 */
export function NombreYPrecio({
  nombre,
  precio,
  children,
}: {
  nombre: string;
  precio: string;
  children: ReactNode;
}) {
  const { fontScale } = useWindowDimensions();
  return (
    <View style={estilos.renglon}>
      <View style={[estilos.datos, { flexBasis: anchoDePalabra(nombre, 15) * fontScale }]}>
        {children}
      </View>
      <Text style={estilos.precio}>{precio}</Text>
    </View>
  );
}

/** Con miles de productos, cada tarjeta se vuelve a pintar solo si cambió su producto. */
export const TarjetaProducto = memo(function TarjetaProducto({
  producto,
  alTocar,
  van,
  hoy,
}: {
  producto: Producto;
  alTocar: (id: string) => void;
  /** Vendiendo: tocarla suma 1. Dice cuántos van en la venta; 0, ninguno. */
  van?: number;
  /** En «Por vencer»: en lugar del stock se dice cuándo vence. */
  hoy?: string;
}) {
  const stock =
    hoy && producto.vence
      ? {
          texto: venceEnFila(producto.vence, hoy),
          tono: diasParaVencer(producto.vence, hoy) < 0 ? 'alerta' : 'pronto',
        }
      : stockDeTarjeta(producto);
  const precio = precioDe(producto);
  const vende = van !== undefined;
  const nombre = `${producto.nombre}, ${stock.texto}, ${precio}`;
  return (
    <Pressable
      onPress={() => alTocar(producto.id)}
      accessibilityRole="button"
      accessibilityLabel={vende ? `Agregar ${nombre}${van ? `, van ${van}` : ''}` : nombre}
      style={({ pressed }) => [estilos.tarjeta, pressed && estilos.apagado]}
    >
      <FotoDeProducto id={producto.foto} lado={56}>
        <Marco lado={56}>
          <Ilustracion nombre={producto.nombre} lado={42} />
        </Marco>
      </FotoDeProducto>
      <NombreYPrecio nombre={producto.nombre} precio={precio}>
        <Text style={estilos.nombre}>{producto.nombre}</Text>
        <Text
          style={[
            estilos.stock,
            stock.tono === 'alerta' && estilos.alerta,
            stock.tono === 'pronto' && estilos.pronto,
          ]}
        >
          {stock.texto}
        </Text>
        {van ? <Text style={estilos.van}>{`Van ${van}`}</Text> : null}
      </NombreYPrecio>
      {vende ? (
        <LinearGradient {...lineal(degradado.boton, 40, 40)} style={estilos.mas}>
          <Icono nombre="mas" tamano={20} color={color.blanco} grosor={2.6} />
        </LinearGradient>
      ) : null}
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
  renglon: {
    flex: 1,
    minWidth: 0,
    flexDirection: 'row',
    flexWrap: 'wrap',
    alignItems: 'center',
    columnGap: 12,
  },
  datos: { flexGrow: 1, flexShrink: 1, minWidth: 0 },
  nombre: { fontFamily: letra.semi, fontSize: 15, lineHeight: 19.5, color: color.tinta },
  stock: { fontFamily: letra.normal, fontSize: tamanos.detalle, color: color.tintaSuave },
  alerta: { color: color.rojo },
  pronto: { color: color.ambar },
  van: { fontFamily: letra.semi, fontSize: tamanos.detalle, color: color.verde },
  mas: { width: 40, height: 40, borderRadius: 20, alignItems: 'center', justifyContent: 'center' },
  precio: {
    marginLeft: 'auto',
    fontFamily: letra.semi,
    fontSize: tamanos.cuerpo,
    color: color.tinta,
  },
});
