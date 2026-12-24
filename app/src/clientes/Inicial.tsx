import { StyleSheet, Text, View } from 'react-native';

import { circulos, letra } from '../diseno';

const TRATO = /^(don|doña|señor|señora|señorita|sr|sra|srta)\.?\s+(?=[\p{L}\p{N}])/iu;

/** La primera letra del nombre sin el trato: «Sra. Carmen» es la C. */
const inicialDe = (nombre: string) =>
  (nombre.replace(TRATO, '').normalize('NFD').match(/[\p{L}\p{N}]/u)?.[0] ?? '').toUpperCase();

/** El círculo con la inicial de un cliente. Solo adorna: el nombre va al lado. */
export function Inicial({ nombre, lado = 46 }: { nombre: string; lado?: number }) {
  const inicial = inicialDe(nombre);
  const [fondo, tinta] = circulos[(inicial.codePointAt(0) ?? 0) % circulos.length]!;
  return (
    <View
      style={[
        estilos.circulo,
        { width: lado, height: lado, borderRadius: lado / 2, backgroundColor: fondo },
      ]}
      accessibilityElementsHidden
      importantForAccessibility="no-hide-descendants"
    >
      {/* No crece con la letra del celular: se saldría del círculo. */}
      <Text
        style={[estilos.letra, { fontSize: Math.round(lado * 0.42), color: tinta }]}
        allowFontScaling={false}
      >
        {inicial}
      </Text>
    </View>
  );
}

const estilos = StyleSheet.create({
  circulo: { alignItems: 'center', justifyContent: 'center' },
  letra: { fontFamily: letra.semi },
});
