// 03b Escanear. La cámara está encendida solo con la pantalla a la vista y la app abierta.
import type { Producto } from '@mi-bodega/cliente';
import { CameraView, useCameraPermissions } from 'expo-camera';
import { PermissionStatus } from 'expo';
import { LinearGradient } from 'expo-linear-gradient';
import { useIsFocused, useRouter } from 'expo-router';
import { type ReactNode, useCallback, useEffect, useRef, useState } from 'react';
import {
  ActivityIndicator,
  AppState,
  Linking,
  Pressable,
  StyleSheet,
  Text,
  useWindowDimensions,
  View,
} from 'react-native';

import { Aviso } from '../acceso/Aviso';
import { Boton, BotonClaro } from '../acceso/Boton';
import { Campo } from '../acceso/Campo';
import { BotonRedondo, Encabezado } from '../acceso/Encabezado';
import { Fondo } from '../acceso/Fondo';
import { Icono } from '../acceso/Iconos';
import { NO_PUDO_CERRAR } from '../acceso/navegacion';
import { estiloTarjeta, Marco } from '../acceso/Tarjeta';
import { textoDeStock } from '../calculo';
import { color, conAlfa, degradado, espacio, letra, lineal, radio, tamanos } from '../diseno';
import { actualizarCatalogo, verCatalogo } from '../productos/catalogo';
import { leerCodigo } from '../productos/codigo';
import { Ilustracion } from '../productos/Ilustracion';
import { dejar, useRecado } from '../productos/recados';
import { precioDe } from '../productos/TarjetaProducto';
import { useCatalogo } from '../productos/useCatalogo';

const OTRA_TIENDA =
  'Ese código lo puso otra tienda y puede repetirse. Déjalo vacío y la app crea uno.';
const NUMERO_MAL = 'Ese número está incompleto o tiene una cifra mal. Revísalo.';
/** Cuánto se espera al servidor y cuánto a que la cámara lea. */
const ESPERA_AL_SERVIDOR_MS = 3000;
const ESPERA_A_LEER_MS = 8000;

/** En qué quedó la pregunta al servidor por un código que no está guardado. */
type Consulta = 'buscando' | 'contestado' | 'sin_respuesta';

const FONDO_CAMARA = { angulo: 145, colores: [color.verdeOscuro, color.tinta], posiciones: [0, 1] };

const detalleDe = (p: Producto) =>
  `${precioDe(p)}${p.se_vende_por === 'kilo' ? ' el kilo' : ''} · ${textoDeStock(p).texto.toLowerCase()}`;

export default function Escanear() {
  const router = useRouter();
  const { catalogo, noPudoCerrar } = useCatalogo();
  const enfocada = useIsFocused();
  const { height } = useWindowDimensions();
  // Si la abrió el formulario, el primer código vuelve a él.
  const alFormulario = useRecado('alLeer');
  const [permiso, pedirPermiso, releerPermiso] = useCameraPermissions();
  const [appAbierta, setAppAbierta] = useState(AppState.currentState !== 'background');
  const [luz, setLuz] = useState(false);
  const [falla, setFalla] = useState(false);
  const [noLee, setNoLee] = useState(false);
  const [codigo, setCodigo] = useState<string | null>(null);
  const [consultas, setConsultas] = useState<Record<string, Consulta>>({});
  // `null`: la casilla para escribir el número está cerrada.
  const [numero, setNumero] = useState<string | null>(null);
  const [numeroMal, setNumeroMal] = useState(false);
  // La cámara repite cada lectura muchas veces por segundo: se compara sin volver a pintar.
  const ultimo = useRef<string | null>(null);
  const preguntados = useRef(new Set<string>());
  const volvio = useRef(false);
  const preguntoPermiso = useRef(false);
  const reloj = useRef<ReturnType<typeof setTimeout>>(undefined);

  const esperarLectura = useCallback(() => {
    clearTimeout(reloj.current);
    reloj.current = setTimeout(() => setNoLee(true), ESPERA_A_LEER_MS);
  }, []);

  useEffect(() => {
    const oyente = AppState.addEventListener('change', (estado) => {
      setAppAbierta(estado === 'active');
      // Al volver de los ajustes del celular el permiso pudo cambiar.
      if (estado === 'active') void releerPermiso();
    });
    return () => oyente.remove();
  }, [releerPermiso]);

  useEffect(() => {
    if (preguntoPermiso.current || permiso?.status !== PermissionStatus.UNDETERMINED) return;
    preguntoPermiso.current = true;
    void pedirPermiso();
  }, [permiso, pedirPermiso]);

  const hayCamara = Boolean(permiso?.granted) && !falla;
  const encendida = hayCamara && enfocada && appAbierta;

  // Los 8 segundos cuentan con la cámara encendida; al apagarse se apaga también la luz.
  useEffect(() => {
    if (!encendida) return;
    esperarLectura();
    return () => {
      clearTimeout(reloj.current);
      setNoLee(false);
      setLuz(false);
    };
  }, [encendida, esperarLectura]);

  async function preguntar(cual: string) {
    preguntados.current.add(cual);
    const marcar = (consulta: Consulta) => setConsultas((c) => ({ ...c, [cual]: consulta }));
    marcar('buscando');
    let corte: ReturnType<typeof setTimeout> | undefined;
    const contesto = await Promise.race([
      actualizarCatalogo().then(() => !verCatalogo().fallo),
      new Promise<false>((listo) => {
        corte = setTimeout(listo, ESPERA_AL_SERVIDOR_MS, false);
      }),
    ]);
    clearTimeout(corte);
    marcar(contesto ? 'contestado' : 'sin_respuesta');
  }

  /** Un código válido, leído o escrito. */
  function recibir(nuevo: string) {
    if (alFormulario) {
      if (volvio.current) return;
      volvio.current = true;
      alFormulario(nuevo);
      router.back();
      return;
    }
    setNumero(null);
    ultimo.current = nuevo;
    setCodigo(nuevo);
    const guardado = verCatalogo().productos.some((p) => p.codigo === nuevo);
    if (!guardado && !preguntados.current.has(nuevo)) void preguntar(nuevo);
  }

  function escaneado({ data }: { data: string }) {
    const leido = leerCodigo(data);
    // Una lectura dañada no cuenta.
    if (!leido) return;
    esperarLectura();
    if (noLee) setNoLee(false);
    if (leido !== ultimo.current) recibir(leido);
  }

  function buscarEscrito() {
    const escrito = leerCodigo(numero ?? '');
    if (escrito) recibir(escrito);
    else setNumeroMal(true);
  }

  const producto = codigo ? catalogo.productos.find((p) => p.codigo === codigo) : undefined;
  // El alto del diseño; en un celular más bajo, la cámara cede parte de lo que falta.
  const altoDelDiseno = numero !== null ? 296 : codigo !== null && !producto ? 376 : 430;
  const altoCamara = Math.max(160, Math.round(altoDelDiseno - Math.max(0, 844 - height) * 0.7));

  function recuadro() {
    if (!codigo) return null;
    const consulta = consultas[codigo];
    const crear = () => {
      // Uno de otra tienda no se copia: el formulario va vacío y dice por qué.
      dejar('nuevo', codigo.startsWith('2') ? { aviso: OTRA_TIENDA } : { codigo });
      router.navigate('/producto/nuevo');
    };
    if (consulta === 'buscando') return <Recuadro titulo="Buscando…" ocupado />;
    const sinRespuesta = (
      <Recuadro
        titulo="No está entre los productos guardados"
        detalle="Para buscarlo o crearlo necesitas internet."
      >
        <Boton texto="Probar de nuevo" alTocar={() => void preguntar(codigo)} />
      </Recuadro>
    );
    // Con la lista a medias no se puede decir que no existe.
    if (!catalogo.completo) {
      return catalogo.fallo ? (
        sinRespuesta
      ) : (
        <Recuadro titulo="Todavía estamos bajando tus productos. Espera un momento." ocupado />
      );
    }
    if (consulta === 'sin_respuesta') return sinRespuesta;
    const ajeno = codigo.startsWith('2');
    return (
      <Recuadro
        titulo={ajeno ? 'Ese código lo puso otra tienda' : 'No está en tus productos'}
        detalle={ajeno ? 'Puede repetirse. Crea el producto y la app le pone uno.' : codigo}
        cifras={!ajeno}
      >
        <Boton texto="Crear producto" alTocar={crear} />
      </Recuadro>
    );
  }

  return (
    <Fondo alFinal={numero !== null}>
      <View style={estilos.contenido}>
        <Encabezado
          titulo="Escanear"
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
        {noPudoCerrar ? <Aviso texto={NO_PUDO_CERRAR} /> : null}

        <LinearGradient
          {...lineal(FONDO_CAMARA, 350, altoCamara)}
          style={[estilos.camara, { height: altoCamara }]}
        >
          {!permiso ? (
            <ActivityIndicator size="large" color={color.blanco} accessibilityLabel="Cargando" />
          ) : !permiso.granted ? (
            <EnLaCamara
              texto={
                permiso.canAskAgain
                  ? 'Para escanear, permite usar la cámara.'
                  : 'Abre los ajustes de tu celular y permite la cámara a esta app.'
              }
              boton={permiso.canAskAgain ? 'Permitir cámara' : 'Abrir ajustes'}
              alTocar={() =>
                void (permiso.canAskAgain ? pedirPermiso() : Linking.openSettings())
              }
            />
          ) : falla ? (
            <EnLaCamara
              texto="No pudimos abrir la cámara."
              boton="Probar de nuevo"
              alTocar={() => setFalla(false)}
            />
          ) : (
            <>
              {encendida ? (
                <CameraView
                  style={StyleSheet.absoluteFill}
                  facing="back"
                  enableTorch={luz}
                  barcodeScannerSettings={{ barcodeTypes: ['ean13', 'ean8', 'upc_a'] }}
                  onBarcodeScanned={escaneado}
                  onMountError={() => setFalla(true)}
                />
              ) : null}
              <Marca />
              <Text style={estilos.ayuda}>
                {noLee
                  ? '¿No lee? Acércalo, prende la luz o escribe el número.'
                  : 'Apunta al código de barras'}
              </Text>
            </>
          )}
        </LinearGradient>

        {numero !== null ? (
          <View style={estilos.recuadro}>
            <Campo
              rotulo="Número del código"
              value={numero}
              onChangeText={(texto) => {
                setNumero(texto);
                setNumeroMal(false);
              }}
              onSubmitEditing={buscarEscrito}
              keyboardType="number-pad"
              autoFocus
            />
            {numeroMal ? <Aviso texto={NUMERO_MAL} /> : null}
            <Boton texto="Buscar" alTocar={buscarEscrito} />
          </View>
        ) : producto ? (
          <Pressable
            onPress={() => router.navigate(`/producto/${producto.id}`)}
            accessibilityRole="button"
            accessibilityLabel={`${producto.nombre}, ${detalleDe(producto)}`}
            accessibilityLiveRegion="polite"
            style={({ pressed }) => [estilos.encontrado, pressed && estilos.apagado]}
          >
            <LinearGradient {...lineal(degradado.boton, 350, 80)} style={estilos.verde}>
              <Marco lado={60}>
                <Ilustracion nombre={producto.nombre} lado={46} />
              </Marco>
              <View style={estilos.datos}>
                <Text style={estilos.nombre}>{producto.nombre}</Text>
                <Text style={estilos.detalle}>{detalleDe(producto)}</Text>
              </View>
              <Icono nombre="adelante" tamano={22} color={color.blanco} grosor={2.2} />
            </LinearGradient>
          </Pressable>
        ) : (
          recuadro()
        )}
      </View>

      {numero === null ? (
        <View style={estilos.abajo}>
          <BotonClaro
            texto="Escribir el número"
            icono="lapiz"
            alTocar={() => {
              setNumero('');
              setNumeroMal(false);
            }}
          />
        </View>
      ) : null}
    </Fondo>
  );
}

/** Las cuatro esquinas y la línea de P3. */
function Marca() {
  return (
    <View style={estilos.marca} pointerEvents="none">
      <View style={[estilos.esquina, estilos.arribaIzquierda]} />
      <View style={[estilos.esquina, estilos.arribaDerecha]} />
      <View style={[estilos.esquina, estilos.abajoIzquierda]} />
      <View style={[estilos.esquina, estilos.abajoDerecha]} />
      <View style={estilos.linea} />
    </View>
  );
}

/** Lo que se dice en el lugar de la cámara cuando no se puede usar. */
function EnLaCamara({
  texto,
  boton,
  alTocar,
}: {
  texto: string;
  boton: string;
  alTocar: () => void;
}) {
  return (
    <View style={estilos.sinCamara}>
      <View style={estilos.circulo}>
        <Icono nombre="camara" tamano={36} color={color.blanco} grosor={1.9} />
      </View>
      <Text style={estilos.explica}>{texto}</Text>
      <Pressable
        onPress={alTocar}
        accessibilityRole="button"
        accessibilityLabel={boton}
        style={({ pressed }) => [estilos.blanco, pressed && estilos.apagado]}
      >
        <Text style={estilos.textoBlanco}>{boton}</Text>
      </Pressable>
    </View>
  );
}

/** La tarjeta bajo la cámara para lo que no está guardado. */
function Recuadro({
  titulo,
  detalle,
  cifras = false,
  ocupado = false,
  children,
}: {
  titulo: string;
  detalle?: string;
  cifras?: boolean;
  ocupado?: boolean;
  children?: ReactNode;
}) {
  return (
    <View style={estilos.recuadro}>
      <View accessibilityLiveRegion="polite" style={ocupado ? estilos.esperando : null}>
        {ocupado ? <ActivityIndicator color={color.verde} /> : null}
        <Text style={[estilos.titulo, ocupado && estilos.tituloEsperando]}>{titulo}</Text>
        {detalle ? (
          <Text style={[estilos.explicacion, cifras && estilos.cifras]}>{detalle}</Text>
        ) : null}
      </View>
      {children}
    </View>
  );
}

const esquina = { position: 'absolute', width: 34, height: 34, borderColor: color.blanco } as const;

const estilos = StyleSheet.create({
  contenido: { gap: 16, paddingBottom: espacio.margen },
  camara: {
    borderRadius: 28,
    overflow: 'hidden',
    alignItems: 'center',
    justifyContent: 'center',
    boxShadow: `0px 12px 28px ${conAlfa(color.tinta, 0.25)}`,
  },
  marca: { position: 'absolute', left: 42, right: 42, top: 38, bottom: 62 },
  esquina,
  arribaIzquierda: {
    left: 0,
    top: 0,
    borderTopWidth: 4,
    borderLeftWidth: 4,
    borderTopLeftRadius: 14,
  },
  arribaDerecha: {
    right: 0,
    top: 0,
    borderTopWidth: 4,
    borderRightWidth: 4,
    borderTopRightRadius: 14,
  },
  abajoIzquierda: {
    left: 0,
    bottom: 0,
    borderBottomWidth: 4,
    borderLeftWidth: 4,
    borderBottomLeftRadius: 14,
  },
  abajoDerecha: {
    right: 0,
    bottom: 0,
    borderBottomWidth: 4,
    borderRightWidth: 4,
    borderBottomRightRadius: 14,
  },
  linea: {
    position: 'absolute',
    left: 12,
    right: 12,
    top: '50%',
    height: 3,
    borderRadius: 2,
    backgroundColor: color.verdeSuave,
    boxShadow: `0px 0px 8px 2px ${color.verde}`,
  },
  ayuda: {
    position: 'absolute',
    left: 20,
    right: 20,
    bottom: 18,
    textAlign: 'center',
    fontFamily: letra.media,
    fontSize: 15,
    color: color.blanco,
    // Sobre la imagen de la cámara puede haber cualquier cosa.
    textShadowColor: color.tinta,
    textShadowRadius: 6,
  },
  sinCamara: { paddingHorizontal: 34, alignItems: 'center', gap: 18 },
  circulo: {
    width: 74,
    height: 74,
    borderRadius: 37,
    backgroundColor: conAlfa(color.blanco, 0.16),
    alignItems: 'center',
    justifyContent: 'center',
  },
  explica: {
    textAlign: 'center',
    fontFamily: letra.media,
    fontSize: 18,
    lineHeight: 26,
    color: color.blanco,
  },
  blanco: {
    minHeight: 52,
    paddingHorizontal: 26,
    borderRadius: radio.boton,
    backgroundColor: color.blanco,
    justifyContent: 'center',
  },
  textoBlanco: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.verde },
  apagado: { opacity: 0.7 },
  encontrado: {
    minHeight: 80,
    borderRadius: radio.tarjeta,
    boxShadow: `0px 10px 22px ${conAlfa(degradado.boton.colores[1]!, 0.25)}`,
  },
  verde: {
    paddingVertical: 10,
    paddingLeft: 10,
    paddingRight: 14,
    borderRadius: radio.tarjeta,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  datos: { flex: 1, minWidth: 0 },
  nombre: { fontFamily: letra.semi, fontSize: tamanos.subtitulo, color: color.blanco },
  detalle: { fontFamily: letra.normal, fontSize: 15, color: color.blanco },
  recuadro: {
    ...estiloTarjeta,
    paddingTop: 16,
    paddingHorizontal: 18,
    paddingBottom: 18,
    gap: 14,
  },
  titulo: { fontFamily: letra.semi, fontSize: 18, color: color.tinta },
  esperando: { flexDirection: 'row', alignItems: 'center', gap: 12 },
  tituloEsperando: { flex: 1 },
  explicacion: { fontFamily: letra.normal, fontSize: 15, lineHeight: 22, color: color.tintaSuave },
  cifras: { letterSpacing: 1 },
  abajo: { marginTop: 'auto', paddingBottom: 20 },
});
