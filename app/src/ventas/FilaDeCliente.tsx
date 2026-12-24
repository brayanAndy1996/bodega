// Una persona a quien fiarle, en «Cobrar» (07b) y en su hoja (07c).
import { Pressable, StyleSheet, Text, View } from 'react-native';

import { Icono } from '../acceso/Iconos';
import { aFavor, type Centimos } from '../calculo';
import { Inicial } from '../clientes/Inicial';
import { conEstaDebera, paraDistinguir, yaDebe } from '../clientes/textos';
import type { ClienteQueSeVe } from '../clientes/useClientes';
import { color, conAlfa, letra, tamanos } from '../diseno';

export function FilaDeCliente({
  cliente,
  repetido,
  elegible,
  apagada = false,
  alTocar,
}: {
  cliente: ClienteQueSeVe;
  /** Otro se llama igual: se dice en qué termina su celular. */
  repetido: boolean;
  /** Con redondel, y lo que deberá si es el elegido. Sin esto, tocarla cierra la hoja. */
  elegible?: { elegido: boolean; total: Centimos };
  apagada?: boolean;
  alTocar: (id: string) => void;
}) {
  const { id, nombre, celular, deuda } = cliente;
  const elegido = elegible?.elegido ?? false;
  const debe = `${yaDebe(deuda)}${repetido ? paraDistinguir(celular) : ''}`;
  const debera = elegible?.elegido ? conEstaDebera(deuda, elegible.total) : null;
  return (
    <Pressable
      onPress={() => alTocar(id)}
      disabled={apagada}
      accessibilityRole={elegible ? 'radio' : 'button'}
      accessibilityLabel={[nombre, debe, debera].filter(Boolean).join(', ')}
      accessibilityState={
        elegible ? { checked: elegido, disabled: apagada } : { disabled: apagada }
      }
      style={({ pressed }) => [
        estilos.fila,
        !elegible && estilos.enHoja,
        elegido && estilos.elegida,
        pressed && estilos.tocada,
      ]}
    >
      <Inicial nombre={nombre} />
      <View style={estilos.textos}>
        <Text style={estilos.nombre} numberOfLines={2}>
          {nombre}
        </Text>
        <Text style={[estilos.debe, aFavor(deuda) > 0 && estilos.aFavor]}>{debe}</Text>
        {debera ? <Text style={[estilos.debe, estilos.debera]}>{debera}</Text> : null}
      </View>
      {elegible ? <Redondel elegido={elegido} /> : null}
    </Pressable>
  );
}

function Redondel({ elegido }: { elegido: boolean }) {
  return (
    <View style={[estilos.redondel, elegido && estilos.lleno]}>
      {elegido ? <Icono nombre="bien" tamano={15} color={color.blanco} grosor={3.4} /> : null}
    </View>
  );
}

const estilos = StyleSheet.create({
  fila: {
    minHeight: 58,
    paddingVertical: 6,
    paddingLeft: 8,
    paddingRight: 14,
    borderRadius: 16,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  enHoja: { minHeight: 60, paddingRight: 8 },
  elegida: { backgroundColor: color.blanco },
  tocada: { opacity: 0.7 },
  textos: { flex: 1, minWidth: 0 },
  nombre: {
    fontFamily: letra.semi,
    fontSize: tamanos.cuerpo,
    lineHeight: 21.6,
    color: color.tinta,
  },
  debe: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 18.9,
    color: color.tintaSuave,
  },
  aFavor: { color: color.verde },
  debera: { fontFamily: letra.semi, color: color.verde },
  redondel: {
    width: 26,
    height: 26,
    borderRadius: 13,
    borderWidth: 2,
    borderColor: conAlfa(color.tinta, 0.45),
    alignItems: 'center',
    justifyContent: 'center',
  },
  lleno: { borderWidth: 0, backgroundColor: color.verde },
});
