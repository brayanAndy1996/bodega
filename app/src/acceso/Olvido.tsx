import { useState } from 'react';
import { Pressable, StyleSheet, Text, View } from 'react-native';

import { color, letra, tactil, tamanos } from '../diseno';
import { estiloTarjeta } from './Tarjeta';

/**
 * «¿Olvidaste tu PIN?», abierta desde el inicio; con `cerrada`, plegada hasta que se toque. No llama al
 * servidor.
 */
export function Olvido({ cerrada = false }: { cerrada?: boolean }) {
  /** Lo que eligió la persona; antes de tocarla manda `cerrada`. */
  const [elegida, setAyuda] = useState<boolean | null>(null);
  const ayuda = elegida ?? !cerrada;
  return (
    <View style={estilos.olvido}>
      <Pressable
        onPress={() => setAyuda(!ayuda)}
        accessibilityRole="button"
        accessibilityLabel="¿Olvidaste tu PIN?"
        accessibilityState={{ expanded: ayuda }}
        style={estilos.pregunta}
      >
        <Text style={estilos.textoPregunta}>¿Olvidaste tu PIN?</Text>
      </Pressable>
      {ayuda ? (
        <Text style={estilos.respuesta}>
          Escríbenos por WhatsApp desde tu número registrado y te enviaremos un PIN nuevo.
        </Text>
      ) : null}
    </View>
  );
}

const estilos = StyleSheet.create({
  olvido: { ...estiloTarjeta, paddingVertical: 4, paddingHorizontal: 16 },
  pregunta: { minHeight: tactil.minimo, justifyContent: 'center' },
  textoPregunta: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.verde },
  respuesta: {
    paddingBottom: 14,
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 21,
    color: color.tintaSuave,
  },
});
