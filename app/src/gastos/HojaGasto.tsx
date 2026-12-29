// 36 «Anotar gasto» (spec 016): en qué, cuánto y qué día. Lo escrito vive solo mientras la hoja está
// abierta.
import type { Gasto } from '@mi-bodega/cliente';
import { randomUUID } from 'expo-crypto';
import { LinearGradient } from 'expo-linear-gradient';
import { type ComponentRef, useRef, useState } from 'react';
import {
  Keyboard,
  Pressable,
  ScrollView,
  StyleSheet,
  Text,
  type TextInput,
  useWindowDimensions,
  View,
} from 'react-native';

import { Aviso } from '../acceso/Aviso';
import { Boton } from '../acceso/Boton';
import { Campo, estilosDeCampo } from '../acceso/Campo';
import { BotonRedondo } from '../acceso/Encabezado';
import { leerSoles } from '../calculo';
import { color, conAlfa, degradado, espacio, letra, lineal, tactil, tamanos } from '../diseno';
import { NoSeAnota, useSoloVer } from '../plan/NoSeAnota';
import { Ventana } from '../productos/Hoja';
import { useSinVolver } from '../productos/useEnvio';
import { Flechas } from '../ventas/Flechas';
import { nombreDelDia } from '../ventas/textos';
import { anotar } from './gastos';
import {
  ANOTAR,
  AVISO_DE_MONTO,
  CUANDO,
  CUANTO,
  diasVecinos,
  EN_QUE,
  hoyDelCelular,
  NECESITA_INTERNET,
  PARA_TOCAR,
  SIN_CONCEPTO,
  SIN_RESPUESTA,
  soles,
} from './textos';
import { useAtras } from './useAtras';

const ETIQUETAS = ['Un día antes', 'Un día después'] as const;

export function HojaGasto({
  sinInternet,
  alCerrar,
  alAnotar,
  alCambiarLista,
  alSoloDueno,
}: {
  sinInternet: boolean;
  /** `duda`: algo se envió y no se sabe si entró. */
  alCerrar: (duda: boolean) => void;
  alAnotar: (gasto: Gasto, repetido: boolean) => void;
  alCambiarLista: () => void;
  alSoloDueno: (mensaje: string) => void;
}) {
  // Uno solo hasta que el servidor diga qué pasó con él.
  const [id, setId] = useState(randomUUID);
  const [concepto, setConcepto] = useState('');
  const [monto, setMonto] = useState('');
  const [fecha, setFecha] = useState(hoyDelCelular);
  const [aviso, setAviso] = useState<string | null>(null);
  const [enviando, setEnviando] = useState(false);
  const ocupado = useRef(false);
  const duda = useRef(false);
  const casillaDeMonto = useRef<ComponentRef<typeof TextInput>>(null);
  // En un celular bajo, con el teclado tiene que verse el monto y el botón.
  const bajo = useWindowDimensions().height < 750;

  const soloVer = useSoloVer();
  const hoy = hoyDelCelular();
  const leido = leerSoles(monto);
  const boton = typeof leido === 'number' ? `${ANOTAR} de ${soles(leido)}` : ANOTAR;
  const cerrar = () => {
    if (!ocupado.current) alCerrar(duda.current);
  };
  useAtras(cerrar);
  // Después de `useAtras`: mientras se envía, este manda.
  useSinVolver(enviando);

  function escribir(cambiar: () => void) {
    if (ocupado.current) return;
    cambiar();
    setAviso(null);
  }

  function tocar(cual: string) {
    escribir(() => setConcepto(cual));
    if (!monto) casillaDeMonto.current?.focus();
  }

  async function enviar() {
    if (ocupado.current) return;
    // Antes de avisar: con el teclado abierto, en un celular bajo el aviso tapa la casilla.
    Keyboard.dismiss();
    if (!concepto.trim()) return setAviso(SIN_CONCEPTO);
    if (typeof leido !== 'number') return setAviso(AVISO_DE_MONTO[leido]);
    ocupado.current = true;
    setEnviando(true);
    setAviso(null);
    const resultado = await anotar(id, { concepto, monto: leido, fecha });
    ocupado.current = false;
    setEnviando(false);
    if (resultado.estado === 'cerrada') return;
    if (resultado.estado === 'listo') {
      return alAnotar(resultado.datos, resultado.repetido === true);
    }
    if (resultado.estado === 'sin_conexion') {
      duda.current = true;
      return setAviso(SIN_RESPUESTA);
    }
    const { codigo, mensaje } = resultado;
    if (codigo === 'solo_dueno') return alSoloDueno(mensaje);
    // Un 503 no dice si entró.
    if (codigo === 'no_disponible') duda.current = true;
    if (codigo === 'gasto_ya_guardado') {
      // Ese ya es de otro: lo que se anote ahora es nuevo.
      setId(randomUUID());
      duda.current = false;
      alCambiarLista();
    }
    setAviso(mensaje);
  }

  const chips = PARA_TOCAR.map((cual) => (
    <Chip key={cual} texto={cual} elegido={concepto === cual} alTocar={() => tocar(cual)} />
  ));

  const pie = (
    <>
      {aviso ? <Aviso texto={aviso} /> : null}
      <Boton
        texto={boton}
        ocupado={enviando}
        apagado={sinInternet || soloVer}
        alTocar={() => void enviar()}
      />
      <NoSeAnota style={estilos.pegado}>
        {sinInternet ? (
          <Text style={[estilos.necesita, estilos.pegado]}>{NECESITA_INTERNET}</Text>
        ) : null}
      </NoSeAnota>
    </>
  );

  return (
    <Ventana encima compacta={bajo} alCerrar={cerrar} bloqueada={enviando} pie={pie}>
      <View style={estilos.cabeza}>
        <Text style={estilos.titulo} accessibilityRole="header">
          {ANOTAR}
        </Text>
        <BotonRedondo icono="cerrar" etiqueta="Cerrar" alTocar={cerrar} apagado={enviando} />
      </View>
      <View style={estilos.enQue}>
        <Campo
          rotulo={EN_QUE}
          value={concepto}
          editable={!enviando}
          onChangeText={(texto) => escribir(() => setConcepto(texto))}
        />
        {bajo ? (
          <ScrollView
            horizontal
            showsHorizontalScrollIndicator={false}
            keyboardShouldPersistTaps="handled"
            style={estilos.fila}
            contentContainerStyle={estilos.filaDentro}
          >
            {chips}
          </ScrollView>
        ) : (
          <View style={estilos.chips}>{chips}</View>
        )}
      </View>
      <Campo
        ref={casillaDeMonto}
        rotulo={CUANTO}
        prefijo="S/"
        grande
        keyboardType="decimal-pad"
        value={monto}
        editable={!enviando}
        onChangeText={(texto) => escribir(() => setMonto(texto))}
      />
      <View style={estilos.cuando}>
        <Text style={estilosDeCampo.rotulo}>{CUANDO}</Text>
        <Flechas
          texto={nombreDelDia(fecha, hoy)}
          {...diasVecinos(fecha, hoy)}
          etiquetas={ETIQUETAS}
          cargando={enviando}
          irA={(otra) => escribir(() => setFecha(otra))}
          style={estilos.dias}
        />
      </View>
    </Ventana>
  );
}

function Chip({
  texto,
  elegido,
  alTocar,
}: {
  texto: string;
  elegido: boolean;
  alTocar: () => void;
}) {
  return (
    <Pressable
      onPress={alTocar}
      accessibilityRole="button"
      accessibilityLabel={texto}
      accessibilityState={{ selected: elegido }}
      style={({ pressed }) => [estilos.chip, pressed && estilos.tocado]}
    >
      {elegido ? (
        <LinearGradient
          {...lineal(degradado.boton, 90, tactil.minimo)}
          style={StyleSheet.absoluteFill}
        />
      ) : null}
      <Text style={[estilos.textoChip, elegido && estilos.textoElegido]}>{texto}</Text>
    </Pressable>
  );
}

const estilos = StyleSheet.create({
  cabeza: { flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', gap: 10 },
  titulo: {
    flexShrink: 1,
    fontFamily: letra.semi,
    fontSize: tamanos.encabezado,
    color: color.tinta,
  },
  enQue: { gap: 10 },
  chips: { flexDirection: 'row', flexWrap: 'wrap', gap: 8 },
  // La fila llega a los bordes de la hoja: se ve que sigue.
  fila: { marginHorizontal: -espacio.margen },
  filaDentro: { gap: 8, paddingHorizontal: espacio.margen },
  chip: {
    minHeight: tactil.minimo,
    minWidth: tactil.minimo,
    paddingHorizontal: 16,
    borderRadius: 24,
    borderWidth: 1,
    borderColor: color.blanco,
    backgroundColor: conAlfa(color.blanco, 0.85),
    overflow: 'hidden',
    alignItems: 'center',
    justifyContent: 'center',
  },
  textoChip: { fontFamily: letra.semi, fontSize: 15, color: color.tinta },
  textoElegido: { color: color.blanco },
  tocado: { opacity: 0.7 },
  cuando: { gap: 6 },
  dias: { alignSelf: 'stretch', backgroundColor: conAlfa(color.blanco, 0.9) },
  pegado: { marginTop: -6 },
  necesita: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    color: color.tintaSuave,
  },
});
