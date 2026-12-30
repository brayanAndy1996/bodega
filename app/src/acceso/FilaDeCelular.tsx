// Una fila de «Celulares con tu cuenta» (32). Este va sin botón.
import type { CelularAbierto } from '@mi-bodega/cliente';
import { Pressable, StyleSheet, Text, View } from 'react-native';

import { color, conAlfa, letra, tactil } from '../diseno';
import {
  CERRAR,
  cerrarLeido,
  cuandoEntro,
  cuandoSeUso,
  ESTE_CELULAR,
  filaLeida,
  nombreDe,
} from './celulares';
import { IconoDeCelular, TextosDeCelular, useBajo } from './DatosCelular';

export function FilaDeCelular({
  celular,
  primera,
  apagado,
  alCerrar,
}: {
  celular: CelularAbierto;
  primera: boolean;
  /** Sin internet no se puede cerrar. */
  apagado: boolean;
  alCerrar: () => void;
}) {
  const bajo = useBajo();
  const { este } = celular;
  return (
    <View style={[estilos.fila, bajo && estilos.filaBaja, !primera && estilos.separada]}>
      <IconoDeCelular />
      <View
        style={estilos.textos}
        accessible
        accessibilityLabel={
          este ? `${nombreDe(celular)}, ${ESTE_CELULAR.toLowerCase()}` : filaLeida(celular)
        }
        accessibilityHint={este ? undefined : cuandoEntro(celular)}
      >
        <TextosDeCelular
          nombre={nombreDe(celular)}
          este={este ? ESTE_CELULAR : undefined}
          persona={celular.persona}
          lineas={este ? [] : [cuandoSeUso(celular), cuandoEntro(celular)]}
        />
      </View>
      {este ? null : (
        <Pressable
          onPress={alCerrar}
          disabled={apagado}
          accessibilityRole="button"
          accessibilityLabel={cerrarLeido(celular)}
          accessibilityState={{ disabled: apagado }}
          style={({ pressed }) => [
            estilos.cerrar,
            pressed && estilos.pulsado,
            apagado && estilos.sinUso,
          ]}
        >
          <Text style={estilos.textoCerrar}>{CERRAR}</Text>
        </Pressable>
      )}
    </View>
  );
}

const estilos = StyleSheet.create({
  fila: {
    minHeight: 62,
    paddingVertical: 10,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 10,
  },
  filaBaja: { paddingVertical: 7 },
  separada: { borderTopWidth: 1, borderTopColor: conAlfa(color.tinta, 0.1) },
  textos: { flex: 1 },
  cerrar: {
    minHeight: tactil.minimo,
    minWidth: tactil.minimo,
    paddingHorizontal: 13,
    borderRadius: 24,
    borderWidth: 1.5,
    borderColor: color.rojo,
    backgroundColor: color.blanco,
    alignItems: 'center',
    justifyContent: 'center',
  },
  pulsado: { opacity: 0.7 },
  sinUso: { opacity: 0.5 },
  textoCerrar: { fontFamily: letra.semi, fontSize: 15, color: color.rojo },
});
