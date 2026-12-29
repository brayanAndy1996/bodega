// 32 «Celulares con tu cuenta». No lee nada de la dirección: un enlace ajeno no elige ni cierra.
import type { CelularAbierto, CelularesAbiertos } from '@mi-bodega/cliente';
import { LinearGradient } from 'expo-linear-gradient';
import { useRouter } from 'expo-router';
import { useCallback, useRef, useState } from 'react';
import { ActivityIndicator, StyleSheet, Text, View } from 'react-native';

import { Aviso } from '../acceso/Aviso';
import { BotonClaro } from '../acceso/Boton';
import {
  CAMBIAR_MI_PIN,
  cuantosAbiertos,
  LO_PERDISTE,
  nombreDe,
  PARA_ENTRAR_EN_OTRO,
  PROBAR_DE_NUEVO,
  quedoCerrado,
  SIN_INTERNET_CON_LISTA,
  SIN_INTERNET_SIN_LISTA,
  TITULO,
  UNO_A_LA_VEZ,
} from '../acceso/celulares';
import { useBajo } from '../acceso/DatosCelular';
import { Encabezado } from '../acceso/Encabezado';
import { FilaDeCelular } from '../acceso/FilaDeCelular';
import { Fondo } from '../acceso/Fondo';
import { Icono } from '../acceso/Iconos';
import { NO_PUDO_CERRAR, useAvisoDelPin, useSesion } from '../acceso/navegacion';
import { PreguntaCerrar } from '../acceso/PreguntaCerrar';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { useCelulares } from '../acceso/useCelulares';
import { color, degradado, letra, lineal, tamanos } from '../diseno';
import { NotaSinInternet } from '../productos/Destacado';
import { useCatalogo } from '../productos/useCatalogo';
import { useSinInternet } from '../productos/useSinInternet';
import { Pie } from '../ventas/Pie';

export default function Celulares() {
  const router = useRouter();
  const bajo = useBajo();
  const sesion = useSesion();
  const sinInternet = useSinInternet();
  const { lista, fallo, reintentar, cerrar } = useCelulares(sesion);
  // Como «Inicio»: si lo cerraron y no se pudo borrar la sesión, se dice y se prueba de nuevo.
  const { noPudoCerrar, reintentar: cerrarOtraVez } = useCatalogo();
  const delPin = useAvisoDelPin();
  const [preguntando, setPreguntando] = useState<CelularAbierto | null>(null);
  const [cerrando, setCerrando] = useState(false);
  const [falloAlCerrar, setFalloAlCerrar] = useState<string | null>(null);
  const [cerrado, setCerrado] = useState<string | null>(null);
  const [noExiste, setNoExiste] = useState<string | null>(null);
  // Cambia cada vez que sale algo arriba que hay que ver.
  const [subir, setSubir] = useState(0);
  const ocupado = useRef(false);

  const preguntar = (celular: CelularAbierto) => {
    // Mientras cierra uno, la pregunta no cambia.
    if (ocupado.current) return;
    setFalloAlCerrar(null);
    setPreguntando(celular);
  };
  const decirQueNo = useCallback(() => setPreguntando(null), []);

  async function cerrarEse(celular: CelularAbierto) {
    if (ocupado.current) return;
    ocupado.current = true;
    setCerrando(true);
    setFalloAlCerrar(null);
    const resultado = await cerrar(celular.id);
    ocupado.current = false;
    setCerrando(false);
    // La sesión ya no sirve: la app va sola al ingreso, o dice que no pudo cerrarla.
    if (resultado.estado === 'cerrada') return setPreguntando(null);
    if (resultado.estado === 'fallo') return setFalloAlCerrar(resultado.mensaje);
    setPreguntando(null);
    setCerrado(resultado.estado === 'cerrado' ? nombreDe(celular) : null);
    setNoExiste(resultado.estado === 'no_existe' ? resultado.mensaje : null);
    setSubir((veces) => veces + 1);
  }

  return (
    <Fondo
      subirSi={subir}
      barra={
        preguntando ? (
          <PreguntaCerrar
            celular={preguntando}
            cerrando={cerrando}
            fallo={falloAlCerrar}
            alCerrar={() => void cerrarEse(preguntando)}
            alNo={decirQueNo}
          />
        ) : delPin ? (
          // Como en «Ajustes».
          <Pie>
            <Aviso {...delPin} />
          </Pie>
        ) : undefined
      }
    >
      <View style={[estilos.contenido, bajo && estilos.contenidoBajo]}>
        <Encabezado titulo={TITULO} largo derecha={<View style={estilos.hueco} />} />
        {/* Con la pregunta puesta, lo de atrás no se lee. «Volver» queda. */}
        <View
          style={[estilos.cuerpo, bajo && estilos.contenidoBajo]}
          accessibilityElementsHidden={preguntando !== null}
          importantForAccessibility={preguntando ? 'no-hide-descendants' : 'auto'}
        >
          {cerrado ? <Listo nombre={cerrado} alCambiar={() => router.push('/cambiar-pin')} /> : null}
          {noExiste ? <Aviso texto={noExiste} /> : null}
          {noPudoCerrar ? (
            <>
              <Aviso texto={NO_PUDO_CERRAR} />
              <BotonClaro texto={PROBAR_DE_NUEVO} alTocar={cerrarOtraVez} />
            </>
          ) : sinInternet ? (
            <NotaSinInternet texto={lista ? SIN_INTERNET_CON_LISTA : SIN_INTERNET_SIN_LISTA} />
          ) : fallo ? (
            <>
              <Aviso texto={fallo} />
              <BotonClaro texto={PROBAR_DE_NUEVO} alTocar={reintentar} />
            </>
          ) : null}
          {lista ? (
            <Lista lista={lista} apagado={sinInternet} alCerrar={preguntar} />
          ) : !fallo && !sinInternet && !noPudoCerrar ? (
            <ActivityIndicator size="large" color={color.verde} accessibilityLabel="Cargando" />
          ) : null}
        </View>
      </View>
    </Fondo>
  );
}

function Lista({
  lista: { celulares, tope },
  apagado,
  alCerrar,
}: {
  lista: CelularesAbiertos;
  apagado: boolean;
  alCerrar: (celular: CelularAbierto) => void;
}) {
  return (
    <>
      {tope === 1 ? (
        <Text style={estilos.cuantos}>{UNO_A_LA_VEZ}</Text>
      ) : (
        <Text style={estilos.cuantos}>
          <Text style={estilos.cuenta}>{cuantosAbiertos(celulares.length, tope)}</Text>
          {celulares.length >= tope ? `\n${PARA_ENTRAR_EN_OTRO}` : null}
        </Text>
      )}
      <View style={estilos.tarjeta}>
        {celulares.map((celular, i) => (
          <FilaDeCelular
            key={celular.id}
            celular={celular}
            primera={i === 0}
            apagado={apagado}
            alCerrar={() => alCerrar(celular)}
          />
        ))}
      </View>
    </>
  );
}

/** Quedó cerrado: se ofrece cambiar el PIN. */
function Listo({ nombre, alCambiar }: { nombre: string; alCambiar: () => void }) {
  return (
    <View style={estilos.listo} accessibilityLiveRegion="polite">
      <View style={estilos.cabeza}>
        <LinearGradient {...lineal(degradado.boton, 38, 38)} style={estilos.visto}>
          <Icono nombre="bien" tamano={21} color={color.blanco} grosor={2.8} />
        </LinearGradient>
        <View style={estilos.textos}>
          <Text style={estilos.quedo}>{quedoCerrado(nombre)}</Text>
          <Text style={estilos.perdiste}>{LO_PERDISTE}</Text>
        </View>
      </View>
      <BotonClaro texto={CAMBIAR_MI_PIN} icono="candado" alto suave alTocar={alCambiar} />
    </View>
  );
}

const estilos = StyleSheet.create({
  contenido: { gap: 14, paddingBottom: 20 },
  contenidoBajo: { gap: 10 },
  cuerpo: { gap: 14 },
  hueco: { width: 6 },
  cuantos: {
    paddingHorizontal: 6,
    fontFamily: letra.normal,
    fontSize: 15,
    lineHeight: 22,
    color: color.tinta,
  },
  cuenta: { fontFamily: letra.semi },
  tarjeta: { ...estiloTarjeta, paddingVertical: 2, paddingHorizontal: 12 },
  listo: { ...estiloTarjeta, backgroundColor: color.blanco, padding: 16, gap: 14 },
  cabeza: { flexDirection: 'row', alignItems: 'center', gap: 12 },
  visto: { width: 38, height: 38, borderRadius: 19, alignItems: 'center', justifyContent: 'center' },
  textos: { flex: 1 },
  quedo: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, lineHeight: 22, color: color.tinta },
  perdiste: { fontFamily: letra.normal, fontSize: 15, lineHeight: 22, color: color.tinta },
});
