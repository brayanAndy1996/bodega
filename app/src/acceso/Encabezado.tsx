import { useRouter } from 'expo-router';
import type { ReactNode } from 'react';
import { Pressable, StyleSheet, Text, View } from 'react-native';

import { color, letra, tamanos } from '../diseno';
import { Icono, type NombreDeIcono } from './Iconos';

/** El botón redondo con un icono: «Volver», «Editar producto», el rayo. */
export function BotonRedondo({
  icono,
  etiqueta,
  alTocar,
  apagado = false,
  lado = 46,
}: {
  icono: NombreDeIcono;
  etiqueta: string;
  alTocar: () => void;
  apagado?: boolean;
  /** En «Inicio» son de 48, como la campana. */
  lado?: number;
}) {
  return (
    <Pressable
      onPress={alTocar}
      disabled={apagado}
      accessibilityState={{ disabled: apagado }}
      hitSlop={1}
      accessibilityRole="button"
      accessibilityLabel={etiqueta}
      style={[
        estilos.redondo,
        { width: lado, height: lado, borderRadius: lado / 2 },
        apagado && estilos.apagado,
      ]}
    >
      <Icono nombre={icono} tamano={21} color={color.tinta} grosor={1.9} />
    </Pressable>
  );
}

export function Volver({ apagado, alVolver }: { apagado?: boolean; alVolver?: () => void }) {
  const router = useRouter();
  const volver = alVolver ?? (() => (router.canGoBack() ? router.back() : router.replace('/')));
  return <BotonRedondo icono="atras" etiqueta="Volver" alTocar={volver} apagado={apagado} />;
}

/** Botón «Volver», título centrado y, si acaso, un botón a la derecha. */
export function Encabezado({
  titulo,
  derecha,
  sinVolver,
  alVolver,
  largo = false,
}: {
  titulo: string;
  /** Un título que con la letra de siempre no entra en un renglón. */
  largo?: boolean;
  derecha?: ReactNode;
  /** Todavía no se puede volver. */
  sinVolver?: boolean;
  /** Cuando «Volver» no va a la pantalla de antes. */
  alVolver?: () => void;
}) {
  return (
    <View style={estilos.encabezado}>
      <Volver apagado={sinVolver} alVolver={alVolver} />
      <Text style={[estilos.titulo, largo && estilos.tituloLargo]} accessibilityRole="header">
        {titulo}
      </Text>
      {derecha ?? <View style={estilos.hueco} />}
    </View>
  );
}

const estilos = StyleSheet.create({
  encabezado: {
    minHeight: 46,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: 8,
  },
  redondo: {
    backgroundColor: color.tarjeta,
    alignItems: 'center',
    justifyContent: 'center',
  },
  apagado: { opacity: 0.5 },
  titulo: {
    flexShrink: 1,
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: tamanos.encabezado,
    color: color.tinta,
  },
  tituloLargo: { fontSize: 19 },
  hueco: { width: 46 },
});
