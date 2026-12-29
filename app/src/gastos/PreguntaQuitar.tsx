// 37 «¿Quitar este gasto?» (spec 016). «No» queda donde estaba «Anotar gasto»: ahí nunca hay una fila,
// así que dos toques en el mismo punto no quitan.
import type { Gasto } from '@mi-bodega/cliente';
import { LinearGradient } from 'expo-linear-gradient';
import { useRef, useState } from 'react';
import { Pressable, ScrollView, StyleSheet, Text, useWindowDimensions, View } from 'react-native';

import { Aviso } from '../acceso/Aviso';
import { Boton } from '../acceso/Boton';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { color, conAlfa, degradado, espacio, letra, lineal, radio, tactil, tamanos } from '../diseno';
import { NoSeAnota, useSoloVer } from '../plan/NoSeAnota';
import { useSinApuro } from '../ventas/useSinApuro';
import { nombreDelDia } from '../ventas/textos';
import { quitar } from './gastos';
import {
  DEJA_DE_SUMAR,
  NECESITA_INTERNET,
  NO,
  PREGUNTA,
  QUITANDO,
  SI_QUITAR,
  SIN_RESPUESTA_AL_QUITAR,
  soles,
} from './textos';
import { useAtras } from './useAtras';

const FONDO = {
  angulo: 160,
  colores: [degradado.fondo.colores[1]!, degradado.fondo.colores[2]!],
  posiciones: [0, 1],
};

export function PreguntaQuitar({
  gasto,
  hoy,
  sinInternet,
  abajo,
  alNo,
  alQuitar,
  alNoExiste,
  alSoloDueno,
}: {
  gasto: Gasto;
  hoy: string;
  sinInternet: boolean;
  /** El aire de abajo del botón fijo de la pantalla: «No» cae en su lugar. */
  abajo: number;
  /** `duda`: se pidió quitarlo y no se sabe si se quitó. */
  alNo: (duda: boolean) => void;
  alQuitar: () => void;
  alNoExiste: (mensaje: string) => void;
  alSoloDueno: (mensaje: string) => void;
}) {
  const { width } = useWindowDimensions();
  const [quitando, setQuitando] = useState(false);
  const [fallo, setFallo] = useState<string | null>(null);
  const soloVer = useSoloVer();
  const ocupado = useRef(false);
  const duda = useRef(false);

  async function enviar() {
    if (ocupado.current || sinInternet || soloVer) return;
    ocupado.current = true;
    setQuitando(true);
    setFallo(null);
    const resultado = await quitar(gasto.id);
    ocupado.current = false;
    setQuitando(false);
    if (resultado.estado === 'cerrada') return;
    if (resultado.estado === 'listo') return alQuitar();
    if (resultado.estado === 'sin_conexion') {
      duda.current = true;
      return setFallo(SIN_RESPUESTA_AL_QUITAR);
    }
    const { codigo, mensaje } = resultado;
    if (codigo === 'solo_dueno') return alSoloDueno(mensaje);
    if (codigo === 'gasto_no_existe') return alNoExiste(mensaje);
    if (codigo === 'no_disponible') duda.current = true;
    setFallo(mensaje);
  }
  const siQuitar = useSinApuro(() => void enviar());

  const no = () => {
    if (!ocupado.current) alNo(duda.current);
  };
  // «Atrás» es «No»; mientras se quita, no hace nada.
  useAtras(no);

  const apagado = quitando || sinInternet || soloVer;

  return (
    <View style={estilos.ventana}>
      <View style={estilos.velo} />
      <LinearGradient
        {...lineal(FONDO, width, 480)}
        style={[estilos.hoja, { paddingBottom: abajo }]}
        accessibilityViewIsModal
      >
        {/* Con la letra grande se desplaza, y los botones se quedan abajo. */}
        <ScrollView style={estilos.desplazable} contentContainerStyle={estilos.contenido}>
          <Text style={estilos.titulo} accessibilityRole="header">
            {PREGUNTA}
          </Text>
          <View style={estilos.cual} accessible>
            <Text style={estilos.concepto}>{gasto.concepto}</Text>
            <Text style={estilos.monto}>{soles(gasto.monto)}</Text>
            <Text style={estilos.fecha}>{nombreDelDia(gasto.fecha, hoy)}</Text>
          </View>
          <Text style={estilos.aviso}>{DEJA_DE_SUMAR}</Text>
        </ScrollView>
        {fallo ? <Aviso texto={fallo} /> : null}
        <NoSeAnota>
          {sinInternet ? <Text style={estilos.necesita}>{NECESITA_INTERNET}</Text> : null}
        </NoSeAnota>
        <Pressable
          onPress={siQuitar}
          disabled={apagado}
          accessibilityRole="button"
          accessibilityLabel={quitando ? QUITANDO : SI_QUITAR}
          accessibilityState={{ disabled: apagado, busy: quitando }}
          style={({ pressed }) => [estilos.si, (pressed || apagado) && estilos.apagado]}
        >
          <Text style={estilos.textoSi}>{quitando ? QUITANDO : SI_QUITAR}</Text>
        </Pressable>
        <Boton texto={NO} sinFlecha apagado={quitando} alTocar={no} />
      </LinearGradient>
    </View>
  );
}

const estilos = StyleSheet.create({
  ventana: { ...StyleSheet.absoluteFill, justifyContent: 'flex-end' },
  velo: { ...StyleSheet.absoluteFill, backgroundColor: conAlfa(color.tinta, 0.35) },
  hoja: {
    maxHeight: '94%',
    paddingTop: 24,
    paddingHorizontal: espacio.margen,
    borderTopLeftRadius: radio.ventana,
    borderTopRightRadius: radio.ventana,
    gap: espacio.entre,
  },
  desplazable: { flexGrow: 0, flexShrink: 1 },
  contenido: { gap: espacio.entre },
  titulo: {
    textAlign: 'center',
    fontFamily: letra.negrita,
    fontSize: 22,
    lineHeight: 29,
    color: color.tinta,
  },
  cual: {
    ...estiloTarjeta,
    backgroundColor: color.blanco,
    paddingVertical: 14,
    paddingHorizontal: 18,
  },
  concepto: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.subtitulo,
    lineHeight: 25,
    color: color.tinta,
  },
  monto: {
    textAlign: 'center',
    fontFamily: letra.negrita,
    fontSize: tamanos.total,
    lineHeight: 43,
    color: color.tinta,
  },
  fecha: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: 15,
    lineHeight: 22,
    color: color.tintaSuave,
  },
  aviso: {
    paddingHorizontal: 4,
    paddingBottom: 4,
    fontFamily: letra.normal,
    fontSize: 15,
    lineHeight: 22,
    color: color.tinta,
  },
  necesita: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    color: color.tintaSuave,
  },
  si: {
    minHeight: tactil.boton,
    paddingVertical: 8,
    paddingHorizontal: 16,
    borderRadius: radio.boton,
    borderWidth: 1.5,
    borderColor: color.rojo,
    backgroundColor: color.blanco,
    alignItems: 'center',
    justifyContent: 'center',
  },
  apagado: { opacity: 0.7 },
  textoSi: { fontFamily: letra.semi, fontSize: tamanos.subtitulo, color: color.rojo },
});
