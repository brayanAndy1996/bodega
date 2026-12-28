// La foto de un producto donde iba su dibujo (spec 019; contrato/valores.md, «Dónde se ve»). Mientras
// no está en el celular, o si no se puede abrir, va lo de siempre.
import type { ReactNode } from 'react';
import { Image, type ImageStyle, type StyleProp } from 'react-native';

import { radio } from '../diseno';
import { fotoDanada, useFoto } from './guardadas';

export function FotoDeProducto({
  id,
  lado,
  esquina = radio.imagen,
  estilo,
  etiqueta,
  children,
}: {
  /** El `foto` del producto. */
  id?: string | null;
  lado: number;
  esquina?: number;
  estilo?: StyleProp<ImageStyle>;
  /** Solo donde la foto va sola: en una fila, el lector ya dice el producto. */
  etiqueta?: string;
  /** El dibujo. */
  children: ReactNode;
}) {
  const uri = useFoto(id ?? undefined);
  if (!id || !uri) return children;
  return (
    <Image
      source={{ uri }}
      onError={() => fotoDanada(id)}
      // Se abre del tamaño en que se ve, y entra sin desvanecerse.
      resizeMethod="resize"
      fadeDuration={0}
      accessible={etiqueta !== undefined}
      accessibilityRole={etiqueta === undefined ? undefined : 'image'}
      accessibilityLabel={etiqueta}
      style={[estilo, { width: lado, height: lado, borderRadius: esquina }]}
    />
  );
}
