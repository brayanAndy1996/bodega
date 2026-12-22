import type { Producto } from '@mi-bodega/cliente';
import type { ReactNode } from 'react';
import { StyleSheet, View } from 'react-native';

import { Campo } from '../acceso/Campo';
import { enPalabras, leerCantidad } from '../calculo';
import { color } from '../diseno';
import { Pista } from './Pista';

/** La casilla de unidades o kilos; por kilo, debajo se lee en palabras lo entendido. */
export function CampoCantidad({
  rotulo,
  forma,
  para,
  value,
  alCambiar,
  editable,
  grande,
  children,
}: {
  rotulo: string;
  forma: Producto['se_vende_por'];
  para: 'llega' | 'hay';
  value: string;
  alCambiar: (texto: string) => void;
  editable: boolean;
  grande?: boolean;
  /** Lo que se dice debajo. */
  children?: ReactNode;
}) {
  const kilo = forma === 'kilo';
  const cantidad = leerCantidad(value, forma, para);
  const palabras = kilo && typeof cantidad === 'number' ? enPalabras(cantidad) : '';
  return (
    <View style={estilos.cantidad}>
      <Campo
        rotulo={rotulo}
        sufijo={kilo ? 'kilos' : 'unidades'}
        grande={grande}
        value={value}
        onChangeText={alCambiar}
        editable={editable}
        keyboardType={kilo ? 'decimal-pad' : 'number-pad'}
      />
      {palabras ? <Pista tono={color.tinta}>{palabras}</Pista> : null}
      {children}
    </View>
  );
}

const estilos = StyleSheet.create({ cantidad: { gap: 6 } });
