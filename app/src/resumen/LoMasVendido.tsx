// 02i: «Lo más vendido», debajo de la cuadrícula de «Inicio» (spec 015).
import type { Producto } from '@mi-bodega/cliente';
import { LinearGradient } from 'expo-linear-gradient';
import { Pressable, StyleSheet, Text, useWindowDimensions, View } from 'react-native';

import { Icono } from '../acceso/Iconos';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { color, degradado, espacio, letra, lineal, tactil, tamanos } from '../diseno';
import { FotoDeProducto } from '../fotos/FotoDeProducto';
import { Ilustracion } from '../productos/Ilustracion';
import { precioDe } from '../productos/TarjetaProducto';
import { agregarDicho, MAS_VENDIDO, VER_TODOS } from './textos';

const ENTRE = 10;

export function LoMasVendido({
  productos,
  alTocar,
  alVerTodos,
}: {
  /** Tres como máximo, los que están en el catálogo. */
  productos: Producto[];
  alTocar: (id: string) => void;
  alVerTodos: () => void;
}) {
  // El mismo ancho aunque sean menos de tres.
  const { width } = useWindowDimensions();
  const ancho = (width - 2 * espacio.margen - 2 * ENTRE) / 3;
  // Por debajo de 390, con el relleno de siempre «Mantequilla», que mide 84, se parte.
  const angosto = width < 390;
  return (
    <View style={estilos.seccion}>
      <View style={estilos.cabeza}>
        <Text style={estilos.titulo} accessibilityRole="header">
          {MAS_VENDIDO}
        </Text>
        <Pressable
          onPress={alVerTodos}
          accessibilityRole="button"
          accessibilityLabel={VER_TODOS}
          style={({ pressed }) => [estilos.todos, pressed && estilos.apagado]}
        >
          <Text style={estilos.textoTodos}>{VER_TODOS}</Text>
        </Pressable>
      </View>
      <View style={estilos.fila}>
        {productos.map((producto) => (
          <Pressable
            key={producto.id}
            onPress={() => alTocar(producto.id)}
            accessibilityRole="button"
            accessibilityLabel={agregarDicho(
              producto.nombre,
              producto.precio,
              producto.se_vende_por,
            )}
            style={({ pressed }) => [
              estilos.tarjeta,
              { width: ancho },
              angosto && estilos.angosta,
              pressed && estilos.apagado,
            ]}
          >
            <View style={estilos.arriba}>
              {/* De 44: a 360 de ancho, una foto de 50 toca el «+». */}
              <FotoDeProducto id={producto.foto} lado={44} esquina={12}>
                <Ilustracion nombre={producto.nombre} lado={44} />
              </FotoDeProducto>
              <LinearGradient {...lineal(degradado.boton, 30, 30)} style={estilos.mas}>
                <Icono nombre="mas" tamano={17} color={color.blanco} grosor={2.6} />
              </LinearGradient>
            </View>
            <Text style={estilos.nombre} numberOfLines={3}>
              {producto.nombre}
            </Text>
            <Text style={estilos.precio} numberOfLines={1} adjustsFontSizeToFit>
              {precioDe(producto)}
            </Text>
          </Pressable>
        ))}
      </View>
    </View>
  );
}

const estilos = StyleSheet.create({
  seccion: { gap: espacio.entre },
  cabeza: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: ENTRE,
  },
  titulo: {
    flexShrink: 1,
    fontFamily: letra.semi,
    fontSize: tamanos.subtitulo,
    color: color.tinta,
  },
  // Se toca en 48 sin separar más las piezas.
  todos: { minHeight: tactil.minimo, marginVertical: -14, justifyContent: 'center' },
  textoTodos: { fontFamily: letra.semi, fontSize: tamanos.detalle, color: color.verde },
  fila: { flexDirection: 'row', gap: ENTRE },
  tarjeta: {
    ...estiloTarjeta,
    minHeight: tactil.minimo,
    paddingVertical: 9,
    paddingHorizontal: 10,
    gap: 3,
  },
  angosta: { paddingHorizontal: 6 },
  arriba: { flexDirection: 'row', alignItems: 'flex-start', justifyContent: 'space-between' },
  mas: {
    width: 30,
    height: 30,
    borderRadius: 15,
    alignItems: 'center',
    justifyContent: 'center',
  },
  nombre: {
    flexGrow: 1,
    fontFamily: letra.media,
    fontSize: tamanos.detalle,
    lineHeight: 17.5,
    color: color.tinta,
  },
  precio: { fontFamily: letra.semi, fontSize: 15, lineHeight: 20, color: color.tinta },
  apagado: { opacity: 0.7 },
});
