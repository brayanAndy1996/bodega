// 38 Foto del producto: la cámara con su cuadro, o la galería. Se la pide el formulario, que recibe la
// foto ya preparada (spec 019).
import { CameraView } from 'expo-camera';
import { LinearGradient } from 'expo-linear-gradient';
import { Redirect, useIsFocused, useRouter } from 'expo-router';
import { useEffect, useRef, useState } from 'react';
import {
  ActivityIndicator,
  Image,
  Linking,
  StyleSheet,
  Text,
  useWindowDimensions,
  View,
} from 'react-native';

import { Aviso } from '../acceso/Aviso';
import { Boton, BotonClaro } from '../acceso/Boton';
import { BotonRedondo, Encabezado } from '../acceso/Encabezado';
import { Fondo } from '../acceso/Fondo';
import { color, conAlfa, espacio, letra, lineal, tamanos } from '../diseno';
import { EnLaCamara, Esquinas, FONDO_CAMARA, useCamara } from '../fotos/Camara';
import { borrarElegida, reducir } from '../fotos/reducir';
import {
  ABRIR_AJUSTES,
  CAMARA_FALLA,
  DE_LA_GALERIA,
  DENTRO_DEL_CUADRO,
  FALTA_PERMISO,
  FOTO,
  NEGADO_SIEMPRE,
  NO_SALIO,
  PERMITIR,
  PREPARANDO,
  PROBAR,
  SOLO_TU_BODEGA,
  TOMAR,
} from '../fotos/textos';
import { useRecado } from '../productos/recados';
import { Pie } from '../ventas/Pie';

const LISO = { angulo: 145, colores: [color.tinta, color.tinta], posiciones: [0, 1] };

/** El alto de la frase sobre la cámara, en un renglón y con la letra de siempre. */
const RENGLON = 22;

export default function Foto() {
  const router = useRouter();
  const alElegir = useRecado('alElegirFoto');
  const enfocada = useIsFocused();
  const { width, height } = useWindowDimensions();
  const { permiso, pedirPermiso, appAbierta } = useCamara();
  const camara = useRef<CameraView>(null);
  const lista = useRef(false);
  // Un segundo toque no hace nada mientras se toma, se elige o se prepara.
  const ocupada = useRef(false);
  const sigue = useRef(true);
  const [ocupado, setOcupado] = useState(false);
  /** `muestra`: la elegida de la galería, mientras se prepara. */
  const [preparando, setPreparando] = useState<{ muestra?: string } | null>(null);
  const [luz, setLuz] = useState(false);
  const [falla, setFalla] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [medida, setMedida] = useState<{ ancho: number; alto: number } | null>(null);
  const [altoDeAyuda, setAltoDeAyuda] = useState(RENGLON);

  const conPermiso = Boolean(permiso?.granted);
  const hayCamara = conPermiso && !falla && !preparando;
  const encendida = hayCamara && enfocada && appAbierta;

  useEffect(() => {
    sigue.current = true;
    return () => {
      sigue.current = false;
    };
  }, []);

  useEffect(() => {
    if (!encendida) return;
    return () => {
      lista.current = false;
      setLuz(false);
    };
  }, [encendida]);

  // Abierta por un enlace, sin formulario detrás.
  if (!alElegir) return <Redirect href="/inicio" />;

  function soltar(texto: string | null) {
    ocupada.current = false;
    if (!sigue.current) return;
    setOcupado(false);
    setPreparando(null);
    setError(texto);
  }

  async function preparar(origen: Parameters<typeof reducir>[0]) {
    setOcupado(true);
    setPreparando({ muestra: typeof origen === 'string' ? origen : undefined });
    const hecha = await reducir(origen);
    if (hecha.estado !== 'lista') return soltar(NO_SALIO[hecha.estado]);
    // Quien ya se fue no deja ninguna foto suelta.
    if (!sigue.current) return void borrarElegida(hecha.uri);
    alElegir?.({ id: hecha.id, uri: hecha.uri });
    router.back();
  }

  async function tomar() {
    if (ocupada.current || !lista.current || !camara.current) return;
    ocupada.current = true;
    setError(null);
    setOcupado(true);
    // Sin guardar la original en el celular.
    const tomada = await camara.current.takePictureAsync({ pictureRef: true }).catch(() => null);
    if (!tomada) {
      soltar(null);
      return setFalla(true);
    }
    await preparar(tomada);
    tomada.release();
  }

  async function elegir() {
    if (ocupada.current) return;
    ocupada.current = true;
    setError(null);
    // Se carga al usarlo: una app instalada antes de la 019 no lo trae.
    const selector = await import('expo-image-picker').catch(() => null);
    if (!selector) return soltar(NO_SALIO.sin_modulo);
    let uri: string;
    try {
      // El selector de Android no pide permiso.
      const elegida = await selector.launchImageLibraryAsync({ mediaTypes: ['images'] });
      if (elegida.canceled) return soltar(null);
      uri = elegida.assets[0]!.uri;
    } catch {
      return soltar(NO_SALIO.no_se_abre);
    }
    await preparar(uri);
  }

  // Un celular bajo, como en el dibujo de 360 × 640: todo más junto.
  const bajo = height < 750;
  const ancho = medida?.ancho ?? width - 2 * espacio.margen;
  const alto = medida?.alto ?? Math.max(188, height - 314);
  // Con la letra grande la frase ocupa más: el cuadro se acomoda en lo que ella deja.
  const demas = Math.max(0, altoDeAyuda - RENGLON);
  const lado = Math.max(0, Math.min(ancho - (bajo ? 56 : 60), alto - demas - 88));
  const x = (ancho - lado) / 2;
  const y = Math.floor((alto - demas - lado - 44) / 2) + 6;

  function enElRecuadro() {
    if (preparando) {
      const mide = Math.max(0, Math.min(240, alto - 112));
      return (
        <View style={estilos.preparando} accessibilityLiveRegion="polite">
          {preparando.muestra ? (
            <Image
              source={{ uri: preparando.muestra }}
              resizeMethod="resize"
              style={[estilos.muestra, { width: mide, height: mide }]}
            />
          ) : null}
          <View style={estilos.esperando}>
            <ActivityIndicator color={color.blanco} />
            <Text style={estilos.textoPreparando}>{PREPARANDO}</Text>
          </View>
        </View>
      );
    }
    if (!permiso) {
      return <ActivityIndicator size="large" color={color.blanco} accessibilityLabel="Cargando" />;
    }
    if (!permiso.granted) {
      return (
        <EnLaCamara
          texto={permiso.canAskAgain ? FALTA_PERMISO : NEGADO_SIEMPRE}
          boton={permiso.canAskAgain ? PERMITIR : ABRIR_AJUSTES}
          alTocar={() => void (permiso.canAskAgain ? pedirPermiso() : Linking.openSettings())}
        />
      );
    }
    if (falla) {
      return <EnLaCamara texto={CAMARA_FALLA} boton={PROBAR} alTocar={() => setFalla(false)} />;
    }
    return (
      <>
        {encendida ? (
          <CameraView
            ref={camara}
            // Sube lo que sube el cuadro: su centro es el de la foto, que se corta cuadrada.
            style={[estilos.camara, { top: 2 * y + lado - alto }]}
            facing="back"
            enableTorch={luz}
            onCameraReady={() => {
              lista.current = true;
            }}
            onMountError={() => setFalla(true)}
          />
        ) : null}
        {/* Lo de afuera del cuadro, más oscuro: un borde que sobra por todos lados. */}
        <View
          pointerEvents="none"
          style={[estilos.sombra, { left: x - 600, top: y - 600, width: lado + 1200, height: lado + 1200 }]}
        />
        <View pointerEvents="none" style={[estilos.cuadro, { left: x, top: y, width: lado, height: lado }]}>
          <Esquinas />
        </View>
        <Text
          style={estilos.ayuda}
          onLayout={({ nativeEvent }) => setAltoDeAyuda(nativeEvent.layout.height)}
        >
          {DENTRO_DEL_CUADRO}
        </Text>
      </>
    );
  }

  return (
    <Fondo
      barra={
        <Pie>
          {error ? <Aviso texto={error} /> : null}
          {conPermiso && !falla ? (
            <Boton texto={TOMAR} icono="camara" apagado={ocupado} alTocar={() => void tomar()} />
          ) : null}
          <BotonClaro
            texto={DE_LA_GALERIA}
            icono="galeria"
            apagado={ocupado}
            alTocar={() => void elegir()}
          />
        </Pie>
      }
    >
      <View style={[estilos.contenido, bajo ? estilos.junto : estilos.suelto]}>
        <Encabezado
          titulo={FOTO}
          derecha={
            hayCamara ? (
              <BotonRedondo
                icono="luz"
                etiqueta={luz ? 'Apagar la luz' : 'Prender la luz'}
                alTocar={() => setLuz(!luz)}
              />
            ) : undefined
          }
        />
        <LinearGradient
          // Preparando va liso y más oscuro.
          {...lineal(preparando ? LISO : FONDO_CAMARA, ancho, alto)}
          // El cuadro no baja de 100: si no queda lugar, se desplaza.
          style={[estilos.recuadro, { minHeight: 188 + demas }]}
          onLayout={({ nativeEvent }) =>
            setMedida({ ancho: nativeEvent.layout.width, alto: nativeEvent.layout.height })
          }
        >
          {enElRecuadro()}
        </LinearGradient>
        <Text style={estilos.nota}>{SOLO_TU_BODEGA}</Text>
      </View>
    </Fondo>
  );
}

const estilos = StyleSheet.create({
  contenido: { flexGrow: 1 },
  // Con el espacio del pie quedan los 50 y los 32 puntos libres del dibujo.
  suelto: { gap: 16, paddingBottom: 42 },
  junto: { gap: 12, paddingBottom: 24 },
  recuadro: {
    flex: 1,
    borderRadius: 28,
    overflow: 'hidden',
    alignItems: 'center',
    justifyContent: 'center',
    boxShadow: `0px 12px 28px ${conAlfa(color.tinta, 0.25)}`,
  },
  camara: { position: 'absolute', left: 0, right: 0, bottom: 0 },
  sombra: {
    position: 'absolute',
    borderWidth: 600,
    borderRadius: 614,
    borderColor: conAlfa(color.tinta, 0.66),
  },
  cuadro: { position: 'absolute' },
  ayuda: {
    position: 'absolute',
    left: 12,
    right: 12,
    bottom: 14,
    textAlign: 'center',
    fontFamily: letra.media,
    fontSize: 15,
    lineHeight: RENGLON,
    color: color.blanco,
  },
  preparando: { alignItems: 'center', gap: 24 },
  muestra: { borderRadius: 20, opacity: 0.55 },
  esperando: { flexDirection: 'row', alignItems: 'center', gap: 12 },
  textoPreparando: { fontFamily: letra.media, fontSize: 18, color: color.blanco },
  nota: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
});
