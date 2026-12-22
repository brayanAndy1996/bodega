import { View } from 'react-native';
import Svg, { Rect } from 'react-native-svg';

import { color } from '../diseno';
import { barras } from './barras';

const ANCHO_DE_MODULO = 2.6;
const ALTO = 82;

/** El código dibujado: cada tramo negro es un rectángulo. */
export function Barras({ codigo }: { codigo: string }) {
  const modulos = barras(codigo);
  return (
    <View testID="barras">
      <Svg
        width={modulos.length * ANCHO_DE_MODULO}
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
