// Un producto y cuántas etiquetas suyas (spec 018; dibujos 13b).
import type { Producto } from '@mi-bodega/cliente';
import { memo, useState } from 'react';
import { Pressable, StyleSheet, Text, TextInput, useWindowDimensions, View } from 'react-native';

import { Icono } from '../acceso/Iconos';
import { estiloTarjeta, Marco } from '../acceso/Tarjeta';
import { color, conAlfa, letra, tactil, tamanos } from '../diseno';
import { Ilustracion } from '../productos/Ilustracion';
import { anchoDe, anchoDePalabra } from './ancho';
import { alEscribir, TOPE, valorDe } from './cuantas';
import { precioDeEtiqueta } from './Muestra';
import { AGREGAR, cuantasDe, QUITAR } from './textos';

/** Un nombre más ancho que esto quedaría en una columna de tres renglones o más. */
const NOMBRE_LARGO = 240;
/** Lo que pide un nombre largo al lado: con esto las cantidades bajan de renglón. */
const COLUMNA_DE_NOMBRE_LARGO = 200;

/** En un celular angosto, con menos dibujo y menos aire. */
export const esAngosto = (ancho: number) => ancho < 380;

export const FilaEtiqueta = memo(function FilaEtiqueta({
  producto,
  casilla,
  alCambiar,
  editable,
}: {
  producto: Producto;
  casilla: string;
  alCambiar: (id: string, casilla: string) => void;
  editable: boolean;
}) {
  const { width, fontScale } = useWindowDimensions();
  const [escribiendo, setEscribiendo] = useState(false);
  const angosta = esAngosto(width);
  const cuantas = valorDe(casilla);
  // Lo menos que pide el nombre: con menos al lado, las cantidades bajan de renglón.
  const anchoDelNombre =
    Math.max(
      anchoDePalabra(producto.nombre, 15),
      anchoDe(producto.nombre, 15) > NOMBRE_LARGO ? COLUMNA_DE_NOMBRE_LARGO : 0,
    ) * fontScale;
  const poner = (n: number) => alCambiar(producto.id, String(n));

  return (
    <View style={[estilos.fila, angosta && estilos.angosta]}>
      {angosta ? (
        <Ilustracion nombre={producto.nombre} lado={32} />
      ) : (
        <Marco lado={50}>
          <Ilustracion nombre={producto.nombre} lado={38} />
        </Marco>
      )}
      <View style={[estilos.textos, { flexBasis: anchoDelNombre }]}>
        <Text style={estilos.nombre}>{producto.nombre}</Text>
        <Text style={estilos.precio}>{precioDeEtiqueta(producto)}</Text>
      </View>
      <View style={estilos.cantidades}>
        <Boton
          icono="menos"
          etiqueta={QUITAR}
          nombre={producto.nombre}
          apagado={!editable || cuantas === 0}
          alTocar={() => poner(cuantas - 1)}
        />
        <TextInput
          value={casilla}
          onChangeText={(texto) => {
            const nueva = alEscribir(texto);
            if (nueva !== null) alCambiar(producto.id, nueva);
          }}
          onFocus={() => setEscribiendo(true)}
          onBlur={() => {
            setEscribiendo(false);
            if (casilla === '') poner(0);
          }}
          editable={editable}
          keyboardType="number-pad"
          selectTextOnFocus
          accessibilityLabel={cuantasDe(producto.nombre)}
          style={[estilos.casilla, escribiendo && estilos.enfocada]}
        />
        <Boton
          icono="mas"
          etiqueta={AGREGAR}
          nombre={producto.nombre}
          apagado={!editable || cuantas >= TOPE}
          alTocar={() => poner(cuantas + 1)}
        />
      </View>
    </View>
  );
});

function Boton({
  icono,
  etiqueta,
  nombre,
  apagado,
  alTocar,
}: {
  icono: 'menos' | 'mas';
  etiqueta: string;
  nombre: string;
  apagado: boolean;
  alTocar: () => void;
}) {
  return (
    <Pressable
      onPress={alTocar}
      disabled={apagado}
      accessibilityRole="button"
      accessibilityLabel={etiqueta}
      accessibilityHint={nombre}
      accessibilityState={{ disabled: apagado }}
      style={({ pressed }) => [
        estilos.boton,
        pressed && estilos.apretado,
        apagado && estilos.sinUso,
      ]}
    >
      <Icono nombre={icono} tamano={18} color={color.verde} grosor={2.4} />
    </Pressable>
  );
}

const estilos = StyleSheet.create({
  fila: {
    ...estiloTarjeta,
    minHeight: 66,
    paddingVertical: 7,
    paddingLeft: 8,
    paddingRight: 6,
    flexDirection: 'row',
    flexWrap: 'wrap',
    alignItems: 'center',
    gap: 10,
  },
  angosta: { paddingLeft: 10, paddingRight: 4, gap: 8 },
  textos: { flexGrow: 1, flexShrink: 1, minWidth: 0 },
  nombre: { fontFamily: letra.semi, fontSize: 15, lineHeight: 19.5, color: color.tinta },
  precio: { fontFamily: letra.normal, fontSize: tamanos.detalle, color: color.tintaSuave },
  cantidades: { marginLeft: 'auto', flexDirection: 'row', alignItems: 'center' },
  boton: {
    width: tactil.minimo,
    height: tactil.minimo,
    alignItems: 'center',
    justifyContent: 'center',
  },
  casilla: {
    width: 48,
    height: 48,
    padding: 0,
    borderRadius: 14,
    borderWidth: 1,
    borderColor: conAlfa(color.tinta, 0.3),
    backgroundColor: color.blanco,
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: 17,
    color: color.tinta,
  },
  enfocada: { borderWidth: 2, borderColor: color.verde },
  apretado: { opacity: 0.7 },
  sinUso: { opacity: 0.35 },
});
