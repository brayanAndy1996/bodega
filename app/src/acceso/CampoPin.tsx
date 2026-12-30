import { type ComponentRef, type Ref, useState } from 'react';
import { StyleSheet, Text, TextInput, View } from 'react-native';

import { color, conAlfa } from '../diseno';
import { estilosDeCampo } from './Campo';

export const LARGO_PIN = 6;
const POSICIONES = Array.from({ length: LARGO_PIN }, (_, i) => i);

/**
 * Una sola casilla de texto, transparente, sobre las seis casillas dibujadas.
 * No se usa `opacity: 0`: Android dejaría de tratarla como un campo.
 */
export function CampoPin({
  rotulo,
  valor,
  alCambiar,
  ref,
  enTarjeta = false,
}: {
  rotulo: string;
  valor: string;
  alCambiar: (pin: string) => void;
  ref?: Ref<ComponentRef<typeof TextInput>>;
  /** Dentro de una tarjeta, las casillas van blancas y con borde. */
  enTarjeta?: boolean;
}) {
  const [conFoco, setConFoco] = useState(false);
  const activa = conFoco ? Math.min(valor.length, LARGO_PIN - 1) : -1;

  return (
    <View style={estilosDeCampo.campo}>
      <Text style={estilosDeCampo.rotulo}>{rotulo}</Text>
      <View style={estilos.marco}>
        <View
          style={estilos.casillas}
          accessibilityElementsHidden
          importantForAccessibility="no-hide-descendants"
        >
          {POSICIONES.map((i) => (
            <View key={i} style={[
                estilos.casilla,
                enTarjeta && estilos.blanca,
                i === activa && estilos.activa,
              ]}>
              {i < valor.length ? <View style={estilos.punto} /> : null}
            </View>
          ))}
        </View>
        <TextInput
          ref={ref}
          value={valor}
          onChangeText={(texto) => alCambiar(texto.replace(/[^0-9]/g, '').slice(0, LARGO_PIN))}
          onFocus={() => setConFoco(true)}
          onBlur={() => setConFoco(false)}
          accessibilityLabel={rotulo}
          secureTextEntry
          keyboardType="number-pad"
          maxLength={LARGO_PIN}
          autoComplete="off"
          caretHidden
          contextMenuHidden
          selectionColor="transparent"
          underlineColorAndroid="transparent"
          style={estilos.entrada}
        />
      </View>
    </View>
  );
}

const estilos = StyleSheet.create({
  marco: { height: 54 },
  casillas: { flexDirection: 'row', gap: 8, height: 54 },
  casilla: {
    flex: 1,
    borderRadius: 14,
    backgroundColor: color.tarjeta,
    borderWidth: 1,
    borderColor: color.blanco,
    alignItems: 'center',
    justifyContent: 'center',
  },
  blanca: { backgroundColor: color.blanco, borderColor: conAlfa(color.tinta, 0.28) },
  activa: { borderWidth: 2, borderColor: color.verde },
  punto: { width: 13, height: 13, borderRadius: 7, backgroundColor: color.tinta },
  entrada: {
    position: 'absolute',
    top: 0,
    right: 0,
    bottom: 0,
    left: 0,
    padding: 0,
    color: 'transparent',
    backgroundColor: 'transparent',
  },
});
