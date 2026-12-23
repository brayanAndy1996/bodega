// Lo que comparten «Por kilo o monto» y «Otro monto» (spec 008, plan.md, «Pantallas»; diseño 04b y
// 04c). Son parte de la pantalla y no otra ruta: la cámara sigue viendo detrás.
import { LinearGradient } from 'expo-linear-gradient';
import { useFocusEffect } from 'expo-router';
import { type ReactNode, useCallback } from 'react';
import {
  BackHandler,
  Keyboard,
  Pressable,
  StyleSheet,
  Text,
  TextInput,
  useWindowDimensions,
  View,
} from 'react-native';

import { Aviso } from '../acceso/Aviso';
import { Boton } from '../acceso/Boton';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { centimos, escribirSoles, leerSoles, MONTO_DE_LINEA_MAXIMO } from '../calculo';
import { color, conAlfa, degradado, letra, lineal, tactil, tamanos } from '../diseno';
import { Cabeza, Ventana } from '../productos/Hoja';
import { escribirBillete } from './textos';

/** En un celular bajo todo se aprieta: con el teclado se ven la casilla, el resultado y el botón. */
export const useCompacta = () => useWindowDimensions().height < 750;

export function HojaDeVenta({
  dibujo,
  titulo,
  detalle,
  boton,
  aviso,
  alTocar,
  alCerrar,
  children,
}: {
  dibujo: string | null;
  titulo: string;
  detalle: string;
  boton: string;
  aviso: string | null;
  alTocar: () => void;
  alCerrar: () => void;
  children: ReactNode;
}) {
  const compacta = useCompacta();
  const cerrar = useCallback(() => {
    Keyboard.dismiss();
    alCerrar();
  }, [alCerrar]);
  // El botón de atrás cierra la hoja, no la pantalla.
  useFocusEffect(
    useCallback(() => {
      const oyente = BackHandler.addEventListener('hardwareBackPress', () => {
        cerrar();
        return true;
      });
      return () => oyente.remove();
    }, [cerrar]),
  );
  return (
    <Ventana
      encima
      compacta={compacta}
      alCerrar={cerrar}
      pie={
        <>
          {aviso ? <Aviso texto={aviso} /> : null}
          <Boton texto={boton} alTocar={alTocar} />
        </>
      }
    >
      <Cabeza
        dibujo={dibujo}
        compacta={compacta}
        titulo={titulo}
        detalle={detalle}
        alCerrar={cerrar}
      />
      {children}
    </Ventana>
  );
}

/** Lo que ocupa el texto en la casilla, que en el celular no se ajusta sola en todos lados. */
const anchoDe = (texto: string, letraDe: number) =>
  Math.ceil([...texto].reduce((n, c) => n + (c === '.' || c === ',' ? 0.3 : 0.63), 0) * letraDe) +
  4;

/** La pregunta, la cifra grande, que es la casilla, y lo que sale de ella. */
export function Cifra({
  pregunta,
  valor,
  alCambiar,
  vacia,
  prefijo,
  sufijo,
  children,
}: {
  pregunta: string;
  valor: string;
  alCambiar: (texto: string) => void;
  /** Lo que se lee en gris si no hay nada. */
  vacia: string;
  prefijo?: string;
  sufijo?: string;
  children?: ReactNode;
}) {
  const compacta = useCompacta();
  const grande = compacta ? 36 : 46;
  const cifra = [estilos.cifra, { fontSize: grande }];
  return (
    <View style={[estilos.tarjeta, compacta && estilos.tarjetaCompacta]}>
      <Text style={[estilos.pregunta, compacta && estilos.preguntaCompacta]}>{pregunta}</Text>
      <View style={estilos.fila}>
        <View style={estilos.subrayada}>
          {prefijo ? (
            <Text style={[cifra, !valor && estilos.gris]}>{`${prefijo}\u00a0`}</Text>
          ) : null}
          <TextInput
            value={valor}
            onChangeText={alCambiar}
            accessibilityLabel={pregunta}
            placeholder={vacia}
            placeholderTextColor={color.tintaSuave}
            keyboardType="decimal-pad"
            autoCorrect={false}
            style={[
              cifra,
              estilos.casilla,
              { height: compacta ? tactil.minimo : 56, width: anchoDe(valor || vacia, grande) },
            ]}
          />
        </View>
        {sufijo ? <Text style={estilos.sufijo}>{sufijo}</Text> : null}
      </View>
      {children}
    </View>
  );
}

/** Lo que sale de lo escrito, en verde. */
export function Resultado({ texto }: { texto: string }) {
  return (
    <Text style={estilos.resultado} accessibilityLiveRegion="polite">
      {texto}
    </Text>
  );
}

/** Un botón que pone un dato: se ilumina si es el puesto. */
export function Atajo({
  texto,
  etiqueta = texto,
  elegido,
  alTocar,
  suave = false,
  lado = false,
}: {
  texto: string;
  /** Cómo lo dice el lector de pantalla. */
  etiqueta?: string;
  elegido: boolean;
  alTocar: () => void;
  /** Los de «¿gramos o kilos?». */
  suave?: boolean;
  /** Dos a la par. */
  lado?: boolean;
}) {
  const palabras = (
    <Text
      style={[
        estilos.textoAtajo,
        suave && estilos.textoSuave,
        elegido && estilos.textoElegido,
      ]}
    >
      {texto}
    </Text>
  );
  return (
    <Pressable
      onPress={alTocar}
      accessibilityRole="button"
      accessibilityLabel={etiqueta}
      accessibilityState={{ selected: elegido }}
      style={({ pressed }) => [
        estilos.atajo,
        suave && estilos.suave,
        lado && estilos.aLaPar,
        pressed && estilos.apagado,
      ]}
    >
      {elegido ? (
        <LinearGradient {...lineal(degradado.boton, 80, tactil.minimo)} style={estilos.relleno}>
          {palabras}
        </LinearGradient>
      ) : (
        <View style={estilos.relleno}>{palabras}</View>
      )}
    </Pressable>
  );
}

export const estilosDeAtajos = StyleSheet.create({
  filas: { gap: 8 },
  fila: { flexDirection: 'row', gap: 8 },
});

const ATAJOS_DE_MONTO = [100, 200, 300, 500, 1000].map(centimos);

/** La cifra en soles y sus atajos. */
export function CampoMonto({
  pregunta,
  valor,
  alCambiar,
  resultado,
}: {
  pregunta: string;
  valor: string;
  alCambiar: (texto: string) => void;
  resultado?: string | null;
}) {
  const monto = leerSoles(valor);
  return (
    <>
      <Cifra
        pregunta={pregunta}
        prefijo="S/"
        vacia="0.00"
        valor={valor}
        alCambiar={alCambiar}
      >
        {resultado ? <Resultado texto={resultado} /> : null}
      </Cifra>
      <View style={estilosDeAtajos.fila}>
        {ATAJOS_DE_MONTO.map((atajo) => (
          <Atajo
            key={atajo}
            texto={escribirBillete(atajo)}
            elegido={monto === atajo}
            alTocar={() => alCambiar(escribirSoles(atajo).slice(3))}
          />
        ))}
      </View>
    </>
  );
}

/** Por qué no sirve el monto escrito; `nada`: lo que se dice si no hay ninguno. */
export function avisoDeMonto(falla: 'vacio' | 'forma' | 'cero' | 'alto', nada: string): string {
  if (falla === 'forma') return 'Escribe el monto así: 2.50';
  if (falla === 'alto') {
    return `Lo más que puedes anotar es ${escribirSoles(MONTO_DE_LINEA_MAXIMO)}.`;
  }
  return nada;
}

const estilos = StyleSheet.create({
  tarjeta: {
    ...estiloTarjeta,
    paddingVertical: 16,
    paddingHorizontal: 18,
    alignItems: 'center',
    gap: 4,
  },
  tarjetaCompacta: { paddingVertical: 8, paddingHorizontal: 12, gap: 2 },
  pregunta: { fontFamily: letra.normal, fontSize: 15, color: color.tintaSuave },
  preguntaCompacta: { fontSize: tamanos.detalle, lineHeight: 18 },
  fila: {
    maxWidth: '100%',
    flexDirection: 'row',
    alignItems: 'center',
    gap: 10,
  },
  subrayada: {
    flexShrink: 1,
    flexDirection: 'row',
    alignItems: 'center',
    borderBottomWidth: 1.5,
    borderStyle: 'dashed',
    borderBottomColor: conAlfa(color.tintaSuave, 0.6),
  },
  cifra: { fontFamily: letra.negrita, color: color.tinta },
  gris: { color: color.tintaSuave },
  casilla: { flexShrink: 1, minWidth: tactil.minimo, padding: 0, textAlign: 'center' },
  sufijo: { fontFamily: letra.normal, fontSize: tamanos.encabezado, color: color.tintaSuave },
  resultado: {
    paddingTop: 4,
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: tamanos.subtitulo,
    lineHeight: 24,
    color: color.verde,
  },
  atajo: {
    flex: 1,
    minHeight: tactil.minimo,
    borderRadius: 24,
    borderWidth: 1,
    borderColor: color.blanco,
    backgroundColor: conAlfa(color.blanco, 0.82),
    overflow: 'hidden',
  },
  suave: { flex: 0, alignSelf: 'stretch', borderWidth: 0, backgroundColor: color.verdeSuave },
  aLaPar: { flex: 1 },
  relleno: {
    flexGrow: 1,
    paddingHorizontal: 6,
    paddingVertical: 4,
    alignItems: 'center',
    justifyContent: 'center',
  },
  textoAtajo: {
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: 15,
    color: color.tinta,
  },
  textoSuave: { fontSize: tamanos.cuerpo, color: color.verde },
  textoElegido: { color: color.blanco },
  apagado: { opacity: 0.7 },
});
