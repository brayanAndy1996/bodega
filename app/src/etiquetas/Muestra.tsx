// Cómo van a salir: hasta dos etiquetas dibujadas (spec 018; dibujos 13b).
import type { Producto } from '@mi-bodega/cliente';
import { StyleSheet, Text, useWindowDimensions, View } from 'react-native';
import Svg, { Rect } from 'react-native-svg';

import { color, conAlfa, espacio, letra, tamanos } from '../diseno';
import { barras } from '../productos/barras';
import { precioDe } from '../productos/TarjetaProducto';

const ALTO = 30;
/** Cuando va sola. */
const ANCHO_DE_UNA = 158;

export const precioDeEtiqueta = (producto: Producto) =>
  `${precioDe(producto)}${producto.se_vende_por === 'kilo' ? ' el kilo' : ''}`;

export function Muestra({ productos }: { productos: Producto[] }) {
  const { width } = useWindowDimensions();
  const sola = productos.length === 1;
  // Lo que queda dentro de cada una: márgenes, el marco, el espacio entre las dos y su relleno.
  const dentro = (sola ? ANCHO_DE_UNA : (width - 2 * espacio.margen - 24 - 10) / 2) - 8;
  return (
    <View style={estilos.marco}>
      {productos.map((producto) => (
        <View key={producto.id} style={[estilos.etiqueta, sola ? estilos.sola : estilos.mitad]}>
          <Text style={estilos.nombre} numberOfLines={1}>
            {producto.nombre}
          </Text>
          <Text style={estilos.precio} numberOfLines={1} adjustsFontSizeToFit>
            {precioDeEtiqueta(producto)}
          </Text>
          <Codigo codigo={producto.codigo} modulo={dentro >= 142.5 ? 1.5 : 1} />
          <Text style={estilos.cifras} numberOfLines={1} adjustsFontSizeToFit>
            {producto.codigo}
          </Text>
        </View>
      ))}
    </View>
  );
}

function Codigo({ codigo, modulo }: { codigo: string; modulo: number }) {
  const modulos = barras(codigo);
  return (
    <View style={estilos.barras}>
      <Svg
        width={modulos.length * modulo}
        height={ALTO}
        viewBox={`0 0 ${modulos.length} ${ALTO}`}
        preserveAspectRatio="none"
      >
        {[...modulos.matchAll(/1+/g)].map((tramo) => (
          <Rect
            key={tramo.index}
            x={tramo.index}
            y={0}
            width={tramo[0].length}
            height={ALTO}
            fill={color.tinta}
          />
        ))}
      </Svg>
    </View>
  );
}

const estilos = StyleSheet.create({
  marco: {
    padding: 12,
    borderRadius: 20,
    backgroundColor: conAlfa(color.verde, 0.14),
    flexDirection: 'row',
    justifyContent: 'center',
    gap: 10,
  },
  etiqueta: {
    paddingTop: 9,
    paddingHorizontal: 4,
    paddingBottom: 7,
    borderRadius: 10,
    backgroundColor: color.blanco,
    alignItems: 'center',
    gap: 2,
  },
  sola: { width: ANCHO_DE_UNA },
  mitad: { flex: 1, minWidth: 0 },
  nombre: { fontFamily: letra.semi, fontSize: tamanos.detalle, lineHeight: 18, color: color.tinta },
  precio: { fontFamily: letra.negrita, fontSize: 17, lineHeight: 20, color: color.tinta },
  barras: { marginTop: 3, height: ALTO },
  cifras: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 18,
    letterSpacing: 1,
    color: color.tinta,
  },
});
