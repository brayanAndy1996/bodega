// El icono y el texto de un celular, en la lista (32) y al ingresar con el tope lleno (33).
import { StyleSheet, Text, useWindowDimensions } from 'react-native';

import { color, letra, tamanos } from '../diseno';
import { Icono } from './Iconos';
import { Marco } from './Tarjeta';

/** En un celular bajo todo va más apretado: la lista llena tiene que verse. */
export const useBajo = () => useWindowDimensions().height < 750;

export function IconoDeCelular() {
  return useBajo() ? (
    <Icono nombre="celular" tamano={24} color={color.verde} grosor={1.9} />
  ) : (
    <Marco lado={38} esquina={12}>
      <Icono nombre="celular" tamano={21} color={color.verde} grosor={1.9} />
    </Marco>
  );
}

/** El nombre y, debajo, lo que ayuda a reconocerlo. */
export function TextosDeCelular({
  nombre,
  lineas,
  este,
  persona,
}: {
  nombre: string;
  lineas: string[];
  este?: string;
  /** El vendedor que lo usa. Vacío: es del dueño. */
  persona?: string | null;
}) {
  return (
    <>
      <Text style={estilos.nombre} numberOfLines={2}>
        {nombre}
      </Text>
      {este ? <Text style={estilos.este}>{este}</Text> : null}
      {persona ? <Text style={estilos.persona}>{persona}</Text> : null}
      {lineas.map((linea) => (
        <Text key={linea} style={estilos.linea}>
          {linea}
        </Text>
      ))}
    </>
  );
}

const estilos = StyleSheet.create({
  nombre: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, lineHeight: 21, color: color.tinta },
  este: { fontFamily: letra.semi, fontSize: tamanos.detalle, lineHeight: 19, color: color.verde },
  persona: { fontFamily: letra.semi, fontSize: tamanos.detalle, lineHeight: 19, color: color.tinta },
  linea: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 19,
    color: color.tintaSuave,
  },
});
