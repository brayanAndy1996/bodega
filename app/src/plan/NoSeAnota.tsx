// Lo que se apaga en «Solo ver» (spec 022; contrato/valores.md, «Lo que se apaga»): el botón queda a la
// vista y apagado, con esta línea una vez por pantalla.
import { type ReactNode, useSyncExternalStore } from 'react';
import { type StyleProp, StyleSheet, Text, type TextStyle } from 'react-native';

import { color, letra, tamanos } from '../diseno';
import { suscribirCatalogo, verCatalogo } from '../productos/catalogo';
import { NO_SE_ANOTA } from './textos';

const estaEnSoloVer = () => verCatalogo().soloVer;

/** Si hay que apagar lo que anota algo. */
export const useSoloVer = (): boolean => useSyncExternalStore(suscribirCatalogo, estaEnSoloVer);

/** Por qué está apagado. Fuera de «Solo ver» va lo de `children`: lo que se dice sin internet. */
export function NoSeAnota({
  style,
  children = null,
}: {
  style?: StyleProp<TextStyle>;
  children?: ReactNode;
}) {
  if (!useSoloVer()) return children;
  return (
    <Text style={[estilos.linea, style]} accessibilityLiveRegion="polite">
      {NO_SE_ANOTA}
    </Text>
  );
}

const estilos = StyleSheet.create({
  linea: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
});
