// La pregunta antes de anular (26 «Venta»). Sube sobre las líneas y «No» queda donde estaba
// «Anular venta»: dos toques en el mismo punto no anulan.
import type { VentaDetalle } from '@mi-bodega/cliente';
import { LinearGradient } from 'expo-linear-gradient';
import { useEffect, useRef } from 'react';
import {
  Pressable,
  ScrollView,
  type StyleProp,
  StyleSheet,
  Text,
  type TextStyle,
  useWindowDimensions,
  View,
  type ViewStyle,
} from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { Aviso } from '../acceso/Aviso';
import { Boton } from '../acceso/Boton';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { centimos, escribirSoles } from '../calculo';
import { color, conAlfa, degradado, espacio, letra, lineal, radio, tactil, tamanos } from '../diseno';
import { avisosAlPreguntar, devuelve } from './textos';

/** En sus primeros instantes «Sí, anular» no responde: el dedo puede venir de «Anular venta». */
const ESPERA_MS = 600;

const FONDO = {
  angulo: 160,
  colores: [degradado.fondo.colores[1]!, degradado.fondo.colores[2]!],
  posiciones: [0, 1],
};

/** Una frase sobre el dinero, con el monto en grande y en su propio renglón. */
export function Dinero({
  frase,
  total,
  style,
  texto,
  monto,
}: {
  frase: string;
  total: number;
  style: StyleProp<ViewStyle>;
  texto: StyleProp<TextStyle>;
  monto: StyleProp<TextStyle>;
}) {
  const cuanto = escribirSoles(centimos(total));
  const [antes = '', despues = ''] = frase.split(cuanto).map((parte) => parte.trim());
  return (
    <View style={style} accessible>
      <Text style={texto}>{antes}</Text>
      <Text style={monto}>{cuanto}</Text>
      <Text style={texto}>{despues}</Text>
    </View>
  );
}

export function PreguntaAnular({
  venta,
  anulando,
  fallo,
  alAnular,
  alNo,
}: {
  venta: VentaDetalle;
  anulando: boolean;
  /** Por qué no se pudo al último intento. */
  fallo: string | null;
  alAnular: () => void;
  alNo: () => void;
}) {
  const { bottom } = useSafeAreaInsets();
  const { width } = useWindowDimensions();
  const lista = useRef(false);
  useEffect(() => {
    const reloj = setTimeout(() => {
      lista.current = true;
    }, ESPERA_MS);
    return () => clearTimeout(reloj);
  }, []);

  return (
    <View style={estilos.ventana}>
      <View style={estilos.velo} />
      <LinearGradient
        {...lineal(FONDO, width, 480)}
        style={[estilos.hoja, { paddingBottom: Math.max(espacio.margen, bottom + 12) }]}
        accessibilityViewIsModal
      >
        {/* Con muchos avisos se desplaza, y los botones se quedan abajo. */}
        <ScrollView style={estilos.desplazable} contentContainerStyle={estilos.contenido}>
          <Text style={estilos.titulo} accessibilityRole="header">
            ¿Anular esta venta?
          </Text>
          <Dinero
            frase={devuelve(venta)}
            total={venta.total}
            style={estilos.dinero}
            texto={estilos.frase}
            monto={estilos.monto}
          />
          <View style={estilos.avisos}>
            {avisosAlPreguntar(venta).map((aviso) => (
              <Text key={aviso} style={estilos.aviso}>
                {aviso}
              </Text>
            ))}
          </View>
        </ScrollView>
        {fallo ? <Aviso texto={fallo} /> : null}
        <Pressable
          onPress={() => {
            if (lista.current) alAnular();
          }}
          disabled={anulando}
          accessibilityRole="button"
          accessibilityLabel={anulando ? 'Anulando…' : 'Sí, anular'}
          accessibilityState={{ disabled: anulando, busy: anulando }}
          style={({ pressed }) => [estilos.si, (pressed || anulando) && estilos.apagado]}
        >
          <Text style={estilos.textoSi}>{anulando ? 'Anulando…' : 'Sí, anular'}</Text>
        </Pressable>
        <Boton texto="No" sinFlecha apagado={anulando} alTocar={alNo} />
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
  dinero: {
    ...estiloTarjeta,
    backgroundColor: color.blanco,
    paddingVertical: 14,
    paddingHorizontal: 18,
  },
  frase: {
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
    color: color.verde,
  },
  avisos: { paddingHorizontal: 4, gap: 8 },
  aviso: { fontFamily: letra.normal, fontSize: 15, lineHeight: 22, color: color.tinta },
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
