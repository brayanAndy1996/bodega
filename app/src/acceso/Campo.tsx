import type { ComponentRef, Ref } from 'react';
import { StyleSheet, Text, TextInput, type TextInputProps, View } from 'react-native';

import { color, letra, radio, tamanos } from '../diseno';

/** Un rótulo y su casilla de texto. El lector de pantalla la llama como el rótulo. */
export function Campo({
  rotulo,
  prefijo,
  ref,
  ...propiedades
}: TextInputProps & { rotulo: string; prefijo?: string; ref?: Ref<ComponentRef<typeof TextInput>> }) {
  return (
    <View style={estilos.campo}>
      <Text style={estilos.rotulo}>{rotulo}</Text>
      <View style={estilos.caja}>
        {prefijo ? <Text style={estilos.prefijo}>{prefijo}</Text> : null}
        <TextInput
          {...propiedades}
          ref={ref}
          accessibilityLabel={rotulo}
          autoCorrect={false}
          style={estilos.texto}
        />
      </View>
    </View>
  );
}

/** «987654321» se ve «987 654 321». Lo que no son 9 cifras queda como está. */
function agrupar(celular: string): string {
  const cifras = celular.replace(/[ -]/g, '');
  return /^[0-9]{9}$/.test(cifras) ? cifras.replace(/(...)(?=.)/g, '$1 ') : celular;
}

/** El celular se agrupa al salir del campo, no mientras se escribe. */
export function CampoCelular({
  valor,
  alCambiar,
  ref,
}: {
  valor: string;
  alCambiar: (celular: string) => void;
  ref?: Ref<ComponentRef<typeof TextInput>>;
}) {
  return (
    <Campo
      ref={ref}
      rotulo="Tu celular"
      prefijo="+51"
      value={valor}
      onChangeText={alCambiar}
      onBlur={() => alCambiar(agrupar(valor))}
      keyboardType="phone-pad"
    />
  );
}

export const estilosDeCampo = StyleSheet.create({
  campo: { gap: 6 },
  rotulo: { fontFamily: letra.media, fontSize: tamanos.detalle, color: color.tinta },
});

const estilos = StyleSheet.create({
  ...estilosDeCampo,
  caja: {
    height: 52,
    paddingHorizontal: 16,
    borderRadius: radio.imagen,
    backgroundColor: color.tarjeta,
    borderWidth: 1,
    borderColor: color.blanco,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 8,
  },
  prefijo: { fontFamily: letra.normal, fontSize: 15, color: color.tintaSuave },
  texto: {
    // `width` en texto: en la web una casilla no se achica sola.
    flexShrink: 1,
    flexGrow: 1,
    width: '100%',
    height: 50,
    padding: 0,
    fontFamily: letra.semi,
    fontSize: tamanos.cuerpo,
    color: color.tinta,
  },
});
