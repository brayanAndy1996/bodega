// 51, la pantalla de cada vendedor (spec 023). De la dirección solo se lee su `id`. El código y el PIN viven
// solo en el estado de esta pantalla, y se olvidan cuando deja de verse.
import {
  darCodigoAVendedor,
  quitarVendedor,
  type Vendedor,
  type VendedorConCodigo,
} from '@mi-bodega/cliente';
import { Stack, useFocusEffect, useLocalSearchParams, useNavigation, useRouter } from 'expo-router';
import { type ComponentRef, useCallback, useEffect, useRef, useState } from 'react';
import { AppState, Pressable, StyleSheet, Text, type TextInput, View } from 'react-native';

import { Aviso } from '../../acceso/Aviso';
import { Boton } from '../../acceso/Boton';
import { CampoPin, LARGO_PIN } from '../../acceso/CampoPin';
import { Encabezado } from '../../acceso/Encabezado';
import { avisoDe } from '../../acceso/espera';
import { Fondo } from '../../acceso/Fondo';
import { cerradaPorElServidor, NO_PUDO_CERRAR, useSesion } from '../../acceso/navegacion';
import { esDueno } from '../../acceso/rol';
import { SoloDueno } from '../../acceso/SoloDueno';
import { estiloTarjeta } from '../../acceso/Tarjeta';
import { Inicial } from '../../clientes/Inicial';
import { direccionDelServidor } from '../../conexion/direccion';
import { color, letra, radio, tactil, tamanos } from '../../diseno';
import { NoSeAnota, useSoloVer } from '../../plan/NoSeAnota';
import { NotaSinInternet } from '../../productos/Destacado';
import { dejar } from '../../productos/recados';
import { useSinVolver } from '../../productos/useEnvio';
import { Codigo } from '../../vendedores/Codigo';
import { PreguntaQuitar } from '../../vendedores/PreguntaQuitar';
import { SinLista } from '../../vendedores/SinLista';
import * as T from '../../vendedores/textos';
import { useVendedores } from '../../vendedores/useVendedores';

export default function DeUnVendedor() {
  const sesion = useSesion();
  const { id } = useLocalSearchParams<{ id: string }>();
  return sesion && !esDueno(sesion) ? (
    <SoloDueno titulo={T.TITULO} />
  ) : (
    <Persona key={id} id={id} sesion={sesion} />
  );
}

function Persona({ id, sesion }: { id: string; sesion: ReturnType<typeof useSesion> }) {
  const router = useRouter();
  const vendedores = useVendedores(sesion);
  const { lista } = vendedores;
  const vendedor = lista?.vendedores.find((v) => v.id === id.toLowerCase());
  const volver = () =>
    router.canGoBack() ? router.back() : router.replace('/vendedores');

  if (vendedor) {
    return (
      <Ficha
        vendedor={vendedor}
        token={sesion!.token}
        // En Básico nadie entra: no hay acceso que devolver.
        basico={lista!.tope === 0}
        sinInternet={vendedores.sinInternet}
        alVolver={volver}
      />
    );
  }
  return (
    <Fondo>
      <View style={estilos.contenido}>
        <Encabezado titulo={T.TITULO} alVolver={volver} />
        {lista ? <Aviso texto={T.NO_ESTA} /> : <SinLista vendedores={vendedores} />}
      </View>
    </Fondo>
  );
}

function Ficha({
  vendedor,
  token,
  basico,
  sinInternet,
  alVolver,
}: {
  vendedor: Vendedor;
  token: string;
  basico: boolean;
  sinInternet: boolean;
  alVolver: () => void;
}) {
  const router = useRouter();
  const navegacion = useNavigation();
  const soloVer = useSoloVer();
  const [pin, setPin] = useState('');
  const [aviso, setAviso] = useState<string | null>(null);
  const [creando, setCreando] = useState(false);
  const [creado, setCreado] = useState<VendedorConCodigo | null>(null);
  const [preguntando, setPreguntando] = useState(false);
  const [quitando, setQuitando] = useState(false);
  const [falloAlQuitar, setFalloAlQuitar] = useState<string | null>(null);
  const ocupado = useRef(false);
  const campoPin = useRef<ComponentRef<typeof TextInput>>(null);
  const salidas = useRef(0);

  useSinVolver(creando || quitando);

  useFocusEffect(
    useCallback(
      () => () => {
        salidas.current += 1;
        setCreado(null);
        setPin('');
        setAviso(null);
        setPreguntando(false);
      },
      [],
    ),
  );
  useEffect(() => {
    const oyente = AppState.addEventListener('change', (estado) => {
      if (estado === 'background') setPin('');
    });
    return () => oyente.remove();
  }, []);

  const tiene = T.tieneAcceso(vendedor);

  async function cerrada(mensaje: string) {
    const cierre = await cerradaPorElServidor(router, token, mensaje);
    return cierre === 'fallo';
  }

  async function crear() {
    if (ocupado.current) return;
    if (pin.length < LARGO_PIN) return campoPin.current?.focus();
    ocupado.current = true;
    setCreando(true);
    setAviso(null);
    const salida = salidas.current;
    const resultado = await darCodigoAVendedor(direccionDelServidor(), token, vendedor.id, {
      pin,
    });
    ocupado.current = false;
    setCreando(false);
    if (resultado.estado === 'rechazado' && resultado.codigo === 'sesion_cerrada') {
      if (await cerrada(resultado.mensaje)) setAviso(NO_PUDO_CERRAR);
      return;
    }
    // Llegó tarde: el código no se muestra encima de otra pantalla.
    if (salidas.current !== salida || !navegacion.isFocused()) return;
    if (resultado.estado === 'listo') {
      setPin('');
      return setCreado(resultado.datos);
    }
    if (resultado.estado === 'sin_conexion' || resultado.codigo === 'no_disponible') {
      return setAviso(T.NO_SABEMOS_DEL_CODIGO);
    }
    if (resultado.codigo === 'pin_actual_errado') setPin('');
    setAviso(avisoDe(resultado));
  }

  async function quitar() {
    if (ocupado.current) return;
    ocupado.current = true;
    setQuitando(true);
    setFalloAlQuitar(null);
    const salida = salidas.current;
    const resultado = await quitarVendedor(direccionDelServidor(), token, vendedor.id);
    ocupado.current = false;
    setQuitando(false);
    if (resultado.estado === 'rechazado' && resultado.codigo === 'sesion_cerrada') {
      if (await cerrada(resultado.mensaje)) setFalloAlQuitar(NO_PUDO_CERRAR);
      return;
    }
    if (salidas.current !== salida || !navegacion.isFocused()) return;
    if (resultado.estado === 'listo') {
      // Lo dice «Vendedores», a donde se vuelve.
      dejar('quitado', resultado.datos);
      return router.dismissTo('/vendedores');
    }
    setFalloAlQuitar(
      resultado.estado === 'sin_conexion' || resultado.codigo === 'no_disponible'
        ? T.QUITAR_SIN_RESPUESTA
        : resultado.mensaje,
    );
  }

  const noPreguntar = useCallback(() => setPreguntando(false), []);

  if (creado) {
    return <Codigo creado={creado} alListo={() => router.dismissTo('/vendedores')} />;
  }

  // Devolver el acceso es anotar; darle un código a quien ya lo tiene, no.
  const apagado = sinInternet || (!tiene && soloVer);
  return (
    <Fondo
      barra={
        preguntando ? (
          <PreguntaQuitar
            nombre={vendedor.nombre}
            quitando={quitando}
            fallo={falloAlQuitar}
            alQuitar={() => void quitar()}
            alNo={noPreguntar}
          />
        ) : undefined
      }
    >
      <Stack.Screen options={{ gestureEnabled: !creando && !preguntando }} />
      <View
        style={estilos.contenido}
        // Con la pregunta puesta, lo de atrás no se lee.
        accessibilityElementsHidden={preguntando}
        importantForAccessibility={preguntando ? 'no-hide-descendants' : 'auto'}
      >
        <Encabezado titulo={vendedor.nombre} alVolver={alVolver} sinVolver={creando} />
        {sinInternet ? <NotaSinInternet texto={T.PARA_GUARDAR} /> : null}
        <View style={estilos.ficha}>
          <Inicial nombre={vendedor.nombre} />
          <View style={estilos.datos}>
            <Text style={estilos.celular}>{T.celularDe(vendedor)}</Text>
            <Text style={estilos.estado}>{T.estadoDe(vendedor)}</Text>
          </View>
        </View>
        {tiene || !basico ? (
          <View style={estilos.pide}>
            <CampoPin
              ref={campoPin}
              rotulo={T.ESCRIBE_TU_PIN}
              valor={pin}
              alCambiar={setPin}
              enTarjeta
            />
            {aviso ? <Aviso texto={aviso} /> : null}
            {tiene ? null : <NoSeAnota />}
            <Boton
              texto={tiene ? T.CREAR_OTRO : T.VOLVER_A_DAR}
              sinFlecha
              menor
              alTocar={() => void crear()}
              ocupado={creando}
              apagado={apagado}
            />
          </View>
        ) : aviso ? (
          <Aviso texto={aviso} />
        ) : null}
        {tiene ? (
          <Pressable
            onPress={() => {
              setFalloAlQuitar(null);
              setPreguntando(true);
            }}
            disabled={sinInternet || creando}
            accessibilityRole="button"
            accessibilityLabel={T.QUITAR}
            accessibilityState={{ disabled: sinInternet || creando }}
            style={({ pressed }) => [
              estilos.quitar,
              (pressed || sinInternet || creando) && estilos.apagado,
            ]}
          >
            <Text style={estilos.textoQuitar}>{T.QUITAR}</Text>
          </Pressable>
        ) : null}
      </View>
    </Fondo>
  );
}

const estilos = StyleSheet.create({
  contenido: { gap: 16, paddingBottom: 20 },
  ficha: {
    ...estiloTarjeta,
    paddingVertical: 14,
    paddingHorizontal: 16,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 14,
  },
  datos: { flex: 1, minWidth: 0 },
  celular: { fontFamily: letra.semi, fontSize: tamanos.subtitulo, lineHeight: 24, color: color.tinta },
  estado: { fontFamily: letra.normal, fontSize: 15, lineHeight: 22, color: color.tintaSuave },
  pide: { ...estiloTarjeta, padding: 16, gap: 16 },
  quitar: {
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
  apagado: { opacity: 0.5 },
  textoQuitar: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.rojo },
});
