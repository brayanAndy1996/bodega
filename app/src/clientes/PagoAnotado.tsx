// 29 «Pago anotado»: cómo termina «Registrar pago».
import type { MovimientoDeCuenta } from '@mi-bodega/cliente';
import { LinearGradient } from 'expo-linear-gradient';
import { useFocusEffect } from 'expo-router';
import { useCallback } from 'react';
import { BackHandler, StyleSheet, Text, useWindowDimensions, View } from 'react-native';

import { Boton } from '../acceso/Boton';
import { Fondo } from '../acceso/Fondo';
import { Icono } from '../acceso/Iconos';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { centimos, escribirSoles, loQueDebe, montoDe, type Saldo } from '../calculo';
import { color, conAlfa, degradado, letra, lineal, tamanos } from '../diseno';
import { Pie } from '../ventas/Pie';
import { escribirRedondeo } from '../ventas/textos';
import * as T from './textos';

export function PagoAnotado({
  nombre,
  pago,
  deuda,
  alTerminar,
}: {
  nombre: string;
  pago: MovimientoDeCuenta;
  /** La que se ve, que cuenta lo que falta enviar. */
  deuda: Saldo;
  alTerminar: () => void;
}) {
  const bajo = useWindowDimensions().height < 750;
  // El botón de atrás hace lo mismo que «Listo».
  useFocusEffect(
    useCallback(() => {
      const atras = BackHandler.addEventListener('hardwareBackPress', () => {
        alTerminar();
        return true;
      });
      return () => atras.remove();
    }, [alTerminar]),
  );
  const monto = escribirSoles(montoDe(pago));
  const debe = loQueDebe(deuda);
  return (
    <Fondo
      barra={
        <Pie>
          <Boton texto="Listo" alTocar={alTerminar} />
        </Pie>
      }
    >
      <View style={[estilos.contenido, bajo && estilos.junto]}>
        <View style={[estilos.arriba, bajo && estilos.arribaBajo]}>
          <View style={[estilos.halo, bajo && estilos.haloBajo]}>
            <LinearGradient
              {...lineal(degradado.boton, 80, 80)}
              style={[estilos.sello, bajo && estilos.selloBajo]}
            >
              <Icono nombre="bien" tamano={bajo ? 30 : 42} color={color.blanco} grosor={2.8} />
            </LinearGradient>
          </View>
          <Text style={estilos.titulo} accessibilityRole="header" accessibilityLiveRegion="polite">
            {T.PAGO_ANOTADO}
          </Text>
        </View>

        <View style={estilos.destacado} accessible>
          <Text style={estilos.quien}>
            <Text style={estilos.nombre}>{nombre}</Text>
            {` ${T.TE_PAGO}`}
          </Text>
          {/* Uno largo no cabe con la letra grande. */}
          <Text style={[estilos.monto, monto.length > 10 && estilos.largo]}>{monto}</Text>
        </View>

        <View style={estilos.filas}>
          <Fila texto={pago.medio ? T.enMedio(pago.medio) : T.PAGO} valor={monto} />
          {pago.redondeo > 0 ? (
            <Fila texto={T.REDONDEO} valor={escribirRedondeo(centimos(pago.redondeo))} />
          ) : null}
          {debe > 0 ? (
            <Fila texto={T.AHORA_DEBE} valor={escribirSoles(debe)} fuerte />
          ) : (
            <Text style={[estilos.fuerte, estilos.enVerde]}>{T.comoQuedo(deuda)}</Text>
          )}
        </View>
      </View>
    </Fondo>
  );
}

function Fila({ texto, valor, fuerte }: { texto: string; valor: string; fuerte?: boolean }) {
  return (
    <View style={estilos.fila} accessible>
      <Text style={fuerte ? estilos.fuerte : estilos.concepto}>{texto}</Text>
      <Text style={fuerte ? estilos.fuerte : estilos.valor}>{valor}</Text>
    </View>
  );
}

const estilos = StyleSheet.create({
  contenido: { flexGrow: 1, gap: 16, paddingBottom: 12 },
  junto: { gap: 12 },
  arriba: { alignItems: 'center', gap: 12, paddingTop: 34 },
  arribaBajo: { gap: 6, paddingTop: 0 },
  halo: {
    width: 112,
    height: 112,
    borderRadius: 56,
    backgroundColor: conAlfa(color.blanco, 0.6),
    alignItems: 'center',
    justifyContent: 'center',
  },
  haloBajo: { width: 72, height: 72, borderRadius: 36 },
  sello: {
    width: 80,
    height: 80,
    borderRadius: 40,
    alignItems: 'center',
    justifyContent: 'center',
    boxShadow: `0px 12px 24px ${conAlfa(degradado.boton.colores[1]!, 0.3)}`,
  },
  selloBajo: { width: 52, height: 52, borderRadius: 26 },
  titulo: {
    paddingTop: 4,
    textAlign: 'center',
    fontFamily: letra.negrita,
    fontSize: 28,
    color: color.tinta,
  },
  destacado: {
    ...estiloTarjeta,
    borderRadius: 26,
    paddingVertical: 18,
    paddingHorizontal: 20,
    alignItems: 'center',
  },
  quien: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    lineHeight: 22,
    color: color.tintaSuave,
  },
  nombre: { fontFamily: letra.semi, color: color.tinta },
  monto: { fontFamily: letra.negrita, fontSize: 56, lineHeight: 67, color: color.verde },
  largo: { fontSize: 40, lineHeight: 50 },
  filas: { ...estiloTarjeta, paddingVertical: 16, paddingHorizontal: 18, gap: 9 },
  fila: { flexDirection: 'row', justifyContent: 'space-between', gap: 10 },
  concepto: { fontFamily: letra.normal, fontSize: 15, color: color.tintaSuave },
  valor: { fontFamily: letra.normal, fontSize: 15, color: color.tinta },
  fuerte: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.tinta },
  enVerde: { color: color.verde },
});
