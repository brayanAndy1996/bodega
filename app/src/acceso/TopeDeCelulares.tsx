// 33 «Ya no entran más celulares»: reemplaza al formulario del ingreso, como 21.
import type { CelularAbierto } from '@mi-bodega/cliente';
import { useFocusEffect } from 'expo-router';
import { useCallback } from 'react';
import { BackHandler, Image, Pressable, StyleSheet, Text, View } from 'react-native';

import celularDibujo from '../../../docs/diseno/iconos/celular.webp';
import { color, conAlfa, letra, tamanos } from '../diseno';
import { Pie } from '../ventas/Pie';
import { Aviso } from './Aviso';
import { Boton } from './Boton';
import {
  CERRAR_ESE_Y_ENTRAR,
  cuandoEntro,
  cuandoSeUso,
  ELIGE_UN_CELULAR,
  filaLeida,
  nombreDe,
  PIDE_AL_DUENO,
  TOPE_TITULO,
  topeElige,
} from './celulares';
import { IconoDeCelular, TextosDeCelular, useBajo } from './DatosCelular';
import { Encabezado } from './Encabezado';
import { Fondo } from './Fondo';
import { Icono } from './Iconos';
import { estiloTarjeta } from './Tarjeta';

export function TopeDeCelulares({
  celulares,
  elegido,
  aviso,
  enviando,
  alElegir,
  alEntrar,
  alVolver,
}: {
  celulares: CelularAbierto[];
  /** El `id` marcado. */
  elegido: string | null;
  aviso: string | null;
  enviando: boolean;
  alElegir: (id: string) => void;
  alEntrar: () => void;
  alVolver: () => void;
}) {
  const bajo = useBajo();
  const marcado = celulares.find((c) => c.id === elegido);

  // El botón de atrás vuelve al formulario; mientras se envía, espera.
  useFocusEffect(
    useCallback(() => {
      const oyente = BackHandler.addEventListener('hardwareBackPress', () => {
        if (!enviando) alVolver();
        return true;
      });
      return () => oyente.remove();
    }, [enviando, alVolver]),
  );

  if (celulares.length === 0) {
    return (
      <Fondo>
        <View style={estilos.contenido}>
          <Encabezado titulo="Ingresar" alVolver={alVolver} />
          <View style={[estilos.vacia, bajo && estilos.vaciaBaja]}>
            <View style={estilos.sombra}>
              <Image source={celularDibujo} resizeMode="contain" style={estilos.dibujo} />
            </View>
            <Text style={estilos.titulo} accessibilityRole="header">
              {TOPE_TITULO}
            </Text>
            <Text style={estilos.pide}>{PIDE_AL_DUENO}</Text>
          </View>
        </View>
      </Fondo>
    );
  }

  return (
    <Fondo
      barra={
        <Pie>
          {aviso ? <Aviso texto={aviso} /> : null}
          <Boton
            texto={marcado ? CERRAR_ESE_Y_ENTRAR : ELIGE_UN_CELULAR}
            sinFlecha
            alTocar={alEntrar}
            apagado={!marcado}
            ocupado={enviando}
          />
        </Pie>
      }
    >
      <View style={[estilos.contenido, bajo && estilos.contenidoBajo]}>
        <Encabezado titulo="Ingresar" alVolver={alVolver} sinVolver={enviando} />
        <View style={estilos.cabeza}>
          <Text
            style={[estilos.titulo, estilos.aLaIzquierda, bajo && estilos.tituloBajo]}
            accessibilityRole="header"
          >
            {TOPE_TITULO}
          </Text>
          <Text style={[estilos.frase, bajo && estilos.fraseBaja]}>
            {topeElige(celulares.length)}
          </Text>
        </View>
        <View
          style={estilos.tarjeta}
          accessibilityRole="radiogroup"
          accessibilityLabel="Elige cuál cerrar para entrar en este."
        >
          {celulares.map((celular, i) => {
            const marcada = celular.id === elegido;
            const raya = i > 0 && !marcada && celulares[i - 1]!.id !== elegido;
            return (
              <Pressable
                key={celular.id}
                onPress={() => alElegir(celular.id)}
                disabled={enviando}
                accessibilityRole="radio"
                accessibilityState={{ checked: marcada, disabled: enviando }}
                accessibilityLabel={`${filaLeida(celular)}, ${cuandoEntro(celular).toLowerCase()}`}
                style={[
                  estilos.fila,
                  bajo && estilos.filaBaja,
                  raya && estilos.separada,
                  marcada && estilos.marcada,
                ]}
              >
                <IconoDeCelular />
                <View style={estilos.textos}>
                  <TextosDeCelular
                    nombre={nombreDe(celular)}
                    lineas={[cuandoSeUso(celular), cuandoEntro(celular)]}
                    persona={celular.persona}
                  />
                </View>
                <View style={[estilos.circulo, marcada && estilos.circuloLleno]}>
                  {marcada ? (
                    <Icono nombre="bien" tamano={17} color={color.blanco} grosor={3} />
                  ) : null}
                </View>
              </Pressable>
            );
          })}
        </View>
      </View>
    </Fondo>
  );
}

const estilos = StyleSheet.create({
  contenido: { gap: 14, paddingBottom: 12 },
  contenidoBajo: { gap: 6 },
  cabeza: { paddingHorizontal: 6, gap: 4 },
  titulo: {
    textAlign: 'center',
    fontFamily: letra.negrita,
    fontSize: 23,
    lineHeight: 30,
    color: color.tinta,
  },
  aLaIzquierda: { textAlign: 'left' },
  tituloBajo: { fontSize: 20, lineHeight: 26 },
  frase: { fontFamily: letra.normal, fontSize: tamanos.cuerpo, lineHeight: 23, color: color.tinta },
  fraseBaja: { fontSize: tamanos.detalle, lineHeight: 20 },
  tarjeta: { ...estiloTarjeta, paddingVertical: 2, paddingHorizontal: 12 },
  fila: {
    minHeight: 62,
    paddingVertical: 9,
    paddingRight: 4,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 10,
  },
  filaBaja: { paddingVertical: 6 },
  separada: { borderTopWidth: 1, borderTopColor: conAlfa(color.tinta, 0.1) },
  marcada: {
    backgroundColor: color.verdeSuave,
    borderRadius: 16,
    marginVertical: 4,
    marginHorizontal: -8,
    paddingLeft: 8,
    paddingRight: 12,
  },
  textos: { flex: 1 },
  circulo: {
    width: 28,
    height: 28,
    borderRadius: 14,
    borderWidth: 2,
    borderColor: color.tintaSuave,
    backgroundColor: color.blanco,
    alignItems: 'center',
    justifyContent: 'center',
  },
  circuloLleno: { borderWidth: 0, backgroundColor: color.verde },
  vacia: { paddingTop: 60, paddingHorizontal: 10, alignItems: 'center', gap: 18 },
  vaciaBaja: { paddingTop: 24 },
  sombra: { filter: `drop-shadow(0px 16px 16px ${conAlfa(color.tinta, 0.2)})` },
  dibujo: { width: 150, height: 150 },
  pide: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    lineHeight: 24,
    color: color.tintaSuave,
  },
});
