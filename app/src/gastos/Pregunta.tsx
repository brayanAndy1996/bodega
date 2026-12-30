// La pregunta antes de deshacer algo: la de un gasto (37) y la de una compra (52). «No» queda abajo
// del todo, y «Sí» no responde en sus primeros instantes.
import { LinearGradient } from 'expo-linear-gradient';
import { Pressable, ScrollView, StyleSheet, Text, useWindowDimensions, View } from 'react-native';

import { Aviso } from '../acceso/Aviso';
import { Boton } from '../acceso/Boton';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { color, conAlfa, degradado, espacio, letra, lineal, radio, tactil, tamanos } from '../diseno';
import { NoSeAnota, useSoloVer } from '../plan/NoSeAnota';
import { useSinApuro } from '../ventas/useSinApuro';
import { NECESITA_INTERNET, NO } from './textos';
import { useAtras } from './useAtras';

const FONDO = {
  angulo: 160,
  colores: [degradado.fondo.colores[1]!, degradado.fondo.colores[2]!],
  posiciones: [0, 1],
};

export function Pregunta({
  titulo,
  que,
  monto,
  cuando,
  explica,
  si,
  haciendo,
  enviando,
  fallo,
  sinInternet,
  abajo,
  alSi,
  alNo,
}: {
  titulo: string;
  que: string;
  /** `null`: no se sabe cuánto fue. */
  monto: string | null;
  cuando: string;
  explica: string;
  si: string;
  /** Lo que dice el botón mientras se envía. */
  haciendo: string;
  enviando: boolean;
  fallo: string | null;
  sinInternet: boolean;
  /** El aire de abajo del botón fijo de la pantalla: «No» cae en su lugar. */
  abajo: number;
  alSi: () => void;
  /** Mientras se envía no hace nada: lo mira quien la usa. */
  alNo: () => void;
}) {
  const { width } = useWindowDimensions();
  const soloVer = useSoloVer();
  const siSinApuro = useSinApuro(alSi);
  // «Atrás» es «No».
  useAtras(alNo);

  const apagado = enviando || sinInternet || soloVer;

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
            {titulo}
          </Text>
          <View style={estilos.cual} accessible>
            <Text style={estilos.concepto}>{que}</Text>
            {monto ? <Text style={estilos.monto}>{monto}</Text> : null}
            <Text style={estilos.fecha}>{cuando}</Text>
          </View>
          <Text style={estilos.aviso}>{explica}</Text>
        </ScrollView>
        {fallo ? <Aviso texto={fallo} /> : null}
        <NoSeAnota>
          {sinInternet ? <Text style={estilos.necesita}>{NECESITA_INTERNET}</Text> : null}
        </NoSeAnota>
        <Pressable
          onPress={siSinApuro}
          disabled={apagado}
          accessibilityRole="button"
          accessibilityLabel={enviando ? haciendo : si}
          accessibilityState={{ disabled: apagado, busy: enviando }}
          style={({ pressed }) => [estilos.si, (pressed || apagado) && estilos.apagado]}
        >
          <Text style={estilos.textoSi}>{enviando ? haciendo : si}</Text>
        </Pressable>
        <Boton texto={NO} sinFlecha apagado={enviando} alTocar={alNo} />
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
