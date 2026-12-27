// La campana de «Inicio», con cuántos productos hay por revisar (dibujo 02j).
import { StyleSheet, Text, View } from 'react-native';

import { BotonRedondo } from '../acceso/Encabezado';
import { color, letra, tamanos } from '../diseno';
import { campanaDicha, numeroDeCampana } from './textos';

export function Campana({ cuantos, alTocar }: { cuantos: number; alTocar: () => void }) {
  return (
    <View>
      <BotonRedondo icono="campana" etiqueta={campanaDicha(cuantos)} lado={48} alTocar={alTocar} />
      {cuantos ? (
        // El lector ya lo dice con el botón.
        <View
          style={estilos.cuantos}
          pointerEvents="none"
          accessibilityElementsHidden
          importantForAccessibility="no-hide-descendants"
        >
          <Text style={estilos.numero}>{numeroDeCampana(cuantos)}</Text>
        </View>
      ) : null}
    </View>
  );
}

const estilos = StyleSheet.create({
  cuantos: {
    position: 'absolute',
    top: -5,
    right: -5,
    minWidth: 24,
    height: 24,
    paddingHorizontal: 6,
    borderRadius: 12,
    backgroundColor: color.insignia,
    alignItems: 'center',
    justifyContent: 'center',
  },
  numero: { fontFamily: letra.semi, fontSize: tamanos.detalle, color: color.blanco },
});
