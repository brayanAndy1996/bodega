// «Anular venta», en texto rojo, solo y abajo del todo (08d y 26), con por qué está apagado. Dice también
// lo de WhatsApp, que está en las mismas pantallas.
import { Pressable, StyleSheet, Text } from 'react-native';

import { color, letra, tactil, tamanos } from '../diseno';
import { SIN_INTERNET_EN_VENTA, SOLO_WHATSAPP } from '../mensajes/textos';
import { NoSeAnota, useSoloVer } from '../plan/NoSeAnota';

export function BotonAnular({
  sinInternet,
  alTocar,
}: {
  sinInternet: boolean;
  alTocar: () => void;
}) {
  const soloVer = useSoloVer();
  const apagado = sinInternet || soloVer;
  return (
    <>
      <Pressable
        onPress={alTocar}
        disabled={apagado}
        accessibilityRole="button"
        accessibilityLabel="Anular venta"
        accessibilityState={{ disabled: apagado }}
        style={({ pressed }) => [estilos.boton, (pressed || apagado) && estilos.apagado]}
      >
        <Text style={estilos.texto}>Anular venta</Text>
      </Pressable>
      <NoSeAnota style={estilos.pegado} />
      {sinInternet ? (
        <Text style={estilos.porque}>{soloVer ? SOLO_WHATSAPP : SIN_INTERNET_EN_VENTA}</Text>
      ) : null}
    </>
  );
}

const estilos = StyleSheet.create({
  boton: { minHeight: tactil.minimo, alignItems: 'center', justifyContent: 'center' },
  apagado: { opacity: 0.5 },
  texto: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.rojo },
  pegado: { marginTop: -8 },
  porque: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
});
