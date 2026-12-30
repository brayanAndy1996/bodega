// 30 «Pago», la hoja sobre «Cuenta», y la pregunta antes de anularlo. «No» queda donde estaba «Anular
// pago»: dos toques en el mismo punto no anulan.
import type { MovimientoDeCuenta } from '@mi-bodega/cliente';
import { LinearGradient } from 'expo-linear-gradient';
import { useFocusEffect } from 'expo-router';
import { useCallback, useRef, useState } from 'react';
import {
  BackHandler,
  Pressable,
  ScrollView,
  StyleSheet,
  Text,
  useWindowDimensions,
  View,
} from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { Aviso } from '../acceso/Aviso';
import { Boton } from '../acceso/Boton';
import { BotonRedondo } from '../acceso/Encabezado';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { centimos, escribirSoles, loQueVuelve, montoDe } from '../calculo';
import { color, conAlfa, degradado, espacio, letra, lineal, radio, tactil, tamanos } from '../diseno';
import { NoSeAnota, useSoloVer } from '../plan/NoSeAnota';
import { escribirCuando } from '../ventas/textos';
import { useSinApuro } from '../ventas/useSinApuro';
import { anularUnPago } from './pagos';
import * as T from './textos';

const FONDO = {
  angulo: 160,
  colores: [degradado.fondo.colores[1]!, degradado.fondo.colores[2]!],
  posiciones: [0, 1],
};

export function HojaPago({
  pago,
  puedeAnular,
  sinInternet,
  alCerrar,
  alAnular,
}: {
  pago: MovimientoDeCuenta;
  /** Solo el dueño. */
  puedeAnular: boolean;
  sinInternet: boolean;
  alCerrar: () => void;
  /** Ya quedó anulado. */
  alAnular: () => void;
}) {
  const { width, height } = useWindowDimensions();
  const { top, bottom } = useSafeAreaInsets();
  const compacta = height < 750;
  const [quiere, setQuiere] = useState(false);
  const [anulando, setAnulando] = useState(false);
  /** Por qué no se pudo al último intento. */
  const [fallo, setFallo] = useState<string | null>(null);
  const enCurso = useRef(false);
  const anulado = pago.anulado ?? null;
  const apagado = useSoloVer() || sinInternet;
  const preguntando = quiere && (anulado === null || anulando);

  const noAnular = useCallback(() => {
    setQuiere(false);
    setFallo(null);
  }, []);

  // El botón de atrás quita la pregunta o cierra la hoja, no la pantalla. Mientras se envía, nada.
  useFocusEffect(
    useCallback(() => {
      const oyente = BackHandler.addEventListener('hardwareBackPress', () => {
        if (anulando) return true;
        if (preguntando) noAnular();
        else alCerrar();
        return true;
      });
      return () => oyente.remove();
    }, [anulando, preguntando, noAnular, alCerrar]),
  );

  async function anular() {
    if (enCurso.current) return;
    enCurso.current = true;
    setAnulando(true);
    setFallo(null);
    const resultado = await anularUnPago(pago.id);
    enCurso.current = false;
    setAnulando(false);
    if (resultado.estado === 'anulado') alAnular();
    else if (resultado.estado === 'sin_conexion') setFallo(T.AVISO_AL_ANULAR_PAGO.sinRespuesta);
    // Con la sesión cerrada, `useCatalogo` lleva al ingreso.
    else if (resultado.estado === 'fallo') setFallo(resultado.mensaje);
  }

  const monto = escribirSoles(montoDe(pago));
  return (
    <View style={[estilos.ventana, { paddingTop: top + espacio.entre }]} accessibilityViewIsModal>
      {/* El lector de pantalla cierra con «Cerrar»; tocar fuera es lo mismo. */}
      <Pressable
        style={estilos.velo}
        onPress={alCerrar}
        disabled={anulando}
        accessible={false}
      />
      <LinearGradient
        {...lineal(FONDO, width, preguntando ? 560 : 260)}
        style={[
          estilos.hoja,
          compacta && estilos.hojaCompacta,
          { paddingBottom: Math.max(espacio.margen, bottom + espacio.entre) },
        ]}
      >
        <View style={estilos.cabeza}>
          <Text style={estilos.titulo} accessibilityRole="header">
            {T.PAGO}
          </Text>
          <BotonRedondo icono="cerrar" etiqueta="Cerrar" alTocar={alCerrar} apagado={anulando} />
        </View>
        {/* Si no cabe se desplaza, y los botones se quedan abajo. */}
        <ScrollView
          style={estilos.desplazable}
          contentContainerStyle={[estilos.contenido, compacta && estilos.compacta]}
        >
          <View>
            <Text
              style={[
                estilos.monto,
                compacta && estilos.largo,
                monto.length > 11 && estilos.largo,
                anulado !== null && estilos.tachado,
              ]}
            >
              {monto}
            </Text>
            <Text style={estilos.detalle}>
              {[pago.medio ? T.enMedio(pago.medio) : null, escribirCuando(pago.hora)]
                .filter(Boolean)
                .join(' · ')}
            </Text>
            {pago.redondeo > 0 ? (
              <Text style={estilos.detalle}>{T.masRedondeo(centimos(pago.redondeo))}</Text>
            ) : null}
          </View>
          {preguntando ? <QuePasa pago={pago} compacta={compacta} /> : null}
          {anulado !== null && !preguntando ? (
            <View style={estilos.anulado}>
              <Text style={estilos.cuando}>{T.anuladoCuando(anulado)}</Text>
            </View>
          ) : null}
        </ScrollView>
        {preguntando ? (
          <Respuestas
            anulando={anulando}
            fallo={fallo}
            alAnular={() => void anular()}
            alNo={noAnular}
          />
        ) : anulado === null && puedeAnular ? (
          <View style={estilos.pie}>
            {/* Encima del botón: así no se corre al volver la señal. */}
            <NoSeAnota>
              {sinInternet ? (
                <Text style={estilos.porque}>{T.AVISO_AL_ANULAR_PAGO.sinInternet}</Text>
              ) : null}
            </NoSeAnota>
            <Pressable
              onPress={() => setQuiere(true)}
              disabled={apagado}
              accessibilityRole="button"
              accessibilityLabel={T.ANULAR_PAGO}
              accessibilityState={{ disabled: apagado }}
              style={({ pressed }) => [
                estilos.anular,
                (pressed || apagado) && estilos.apagado,
              ]}
            >
              <Text style={estilos.textoAnular}>{T.ANULAR_PAGO}</Text>
            </Pressable>
          </View>
        ) : null}
      </LinearGradient>
    </View>
  );
}

function QuePasa({ pago, compacta }: { pago: MovimientoDeCuenta; compacta: boolean }) {
  const cuanto = escribirSoles(loQueVuelve(pago));
  const [antes = '', despues = ''] = T.vuelven(pago)
    .split(cuanto)
    .map((parte) => parte.trim());
  return (
    <>
      <Text style={estilos.pregunta} accessibilityRole="header">
        {T.ANULAR_ESTE_PAGO}
      </Text>
      <View style={[estilos.vuelven, compacta && estilos.vuelvenCompacta]} accessible>
        <Text style={estilos.frase}>{antes}</Text>
        <Text style={estilos.cuanto}>{cuanto}</Text>
        <Text style={estilos.frase}>{despues}</Text>
      </View>
      <Text style={estilos.aviso}>{T.SOLO_SI_SE_ANOTO_MAL}</Text>
    </>
  );
}

/** Nace con la pregunta: «Sí, anular» cuenta desde ahí sus primeros instantes. */
function Respuestas({
  anulando,
  fallo,
  alAnular,
  alNo,
}: {
  anulando: boolean;
  fallo: string | null;
  alAnular: () => void;
  alNo: () => void;
}) {
  const siAnular = useSinApuro(alAnular);
  const apagado = useSoloVer() || anulando;
  const texto = anulando ? 'Anulando…' : 'Sí, anular';
  return (
    <>
      {fallo ? <Aviso texto={fallo} /> : null}
      <NoSeAnota />
      <Pressable
        onPress={siAnular}
        disabled={apagado}
        accessibilityRole="button"
        accessibilityLabel={texto}
        accessibilityState={{ disabled: apagado, busy: anulando }}
        style={({ pressed }) => [estilos.si, (pressed || apagado) && estilos.enviando]}
      >
        <Text style={estilos.textoSi}>{texto}</Text>
      </Pressable>
      <Boton texto="No" sinFlecha apagado={anulando} alTocar={alNo} />
    </>
  );
}

const estilos = StyleSheet.create({
  ventana: { ...StyleSheet.absoluteFill, zIndex: 10, justifyContent: 'flex-end' },
  velo: { ...StyleSheet.absoluteFill, backgroundColor: conAlfa(color.tinta, 0.45) },
  hoja: {
    flexShrink: 1,
    paddingTop: 20,
    paddingHorizontal: espacio.margen,
    borderTopLeftRadius: radio.ventana,
    borderTopRightRadius: radio.ventana,
    gap: espacio.entre,
  },
  // Con un aviso, en un celular bajo entra justo.
  hojaCompacta: { paddingTop: 14, gap: 8 },
  compacta: { gap: 8 },
  cabeza: { flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', gap: 12 },
  titulo: { flexShrink: 1, fontFamily: letra.semi, fontSize: 21, color: color.tinta },
  // Hasta los bordes: si no, corta la sombra de la tarjeta.
  desplazable: { flexGrow: 0, flexShrink: 1, marginHorizontal: -espacio.margen },
  contenido: { paddingHorizontal: espacio.margen, gap: espacio.entre },
  monto: {
    textAlign: 'center',
    fontFamily: letra.negrita,
    fontSize: 44,
    lineHeight: 53,
    color: color.tinta,
  },
  largo: { fontSize: tamanos.total, lineHeight: 43 },
  tachado: { color: color.tintaSuave, textDecorationLine: 'line-through' },
  detalle: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    lineHeight: 24,
    color: color.tintaSuave,
  },
  anulado: {
    marginBottom: 8,
    paddingVertical: 14,
    paddingHorizontal: 18,
    borderRadius: 20,
    backgroundColor: conAlfa(color.tinta, 0.08),
  },
  cuando: {
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: tamanos.cuerpo,
    lineHeight: 24,
    color: color.tinta,
  },
  pie: { marginTop: 14, marginBottom: 4 },
  porque: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  anular: { minHeight: tactil.minimo, alignItems: 'center', justifyContent: 'center' },
  textoAnular: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.rojo },
  apagado: { opacity: 0.5 },
  pregunta: {
    textAlign: 'center',
    fontFamily: letra.negrita,
    fontSize: 22,
    lineHeight: 29,
    color: color.tinta,
  },
  vuelven: {
    ...estiloTarjeta,
    backgroundColor: color.blanco,
    paddingVertical: 14,
    paddingHorizontal: 18,
  },
  vuelvenCompacta: { paddingVertical: 8 },
  frase: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.subtitulo,
    lineHeight: 25,
    color: color.tinta,
  },
  cuanto: {
    textAlign: 'center',
    fontFamily: letra.negrita,
    fontSize: tamanos.total,
    lineHeight: 43,
    color: color.tinta,
  },
  aviso: {
    paddingHorizontal: 4,
    fontFamily: letra.normal,
    fontSize: 15,
    lineHeight: 22,
    color: color.tinta,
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
  enviando: { opacity: 0.7 },
  textoSi: { fontFamily: letra.semi, fontSize: tamanos.subtitulo, color: color.rojo },
});
