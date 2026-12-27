// El botón de WhatsApp, con el globo y no con su logo, que es una marca; y el recuadro de cuando no
// se abre (dibujos 08h, 26e y 15d).
import { StyleSheet, Text, View } from 'react-native';

import { BotonClaro } from '../acceso/Boton';
import type { NombreDeIcono } from '../acceso/Iconos';
import { color, letra, radio } from '../diseno';
import { NO_SE_ABRIO, QUE_REVISAR } from './textos';

export function BotonWhatsapp({
  texto,
  etiqueta,
  apagado,
  encima = false,
  icono = 'chat',
  alTocar,
}: {
  texto: string;
  /** Lo que dice el lector de pantalla, si el texto va recortado. */
  etiqueta?: string;
  apagado: boolean;
  /** Chico, con el dibujo encima. */
  encima?: boolean;
  /** La lista de compras lleva el de compartir: WhatsApp pregunta a quién. */
  icono?: NombreDeIcono;
  alTocar: () => void;
}) {
  return (
    <BotonClaro
      texto={texto}
      etiqueta={etiqueta}
      icono={icono}
      apagado={apagado}
      encima={encima}
      alTocar={alTocar}
    />
  );
}

export function NoSeAbrio() {
  return (
    <View style={estilos.caja} accessibilityRole="alert" accessibilityLiveRegion="polite">
      <Text style={estilos.fuerte}>{NO_SE_ABRIO}</Text>
      <Text style={estilos.que}>{QUE_REVISAR}</Text>
    </View>
  );
}

const estilos = StyleSheet.create({
  caja: {
    paddingVertical: 12,
    paddingHorizontal: 16,
    borderRadius: radio.imagen,
    backgroundColor: color.rojoSuave,
  },
  fuerte: { fontFamily: letra.semi, fontSize: 15, lineHeight: 22, color: color.rojo },
  que: { fontFamily: letra.normal, fontSize: 15, lineHeight: 22, color: color.rojo },
});
