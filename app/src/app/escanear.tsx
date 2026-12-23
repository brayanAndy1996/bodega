// 03b y 03d Escanear: cada lectura vende; abierta desde el formulario, le entrega el código. La
// cámara está encendida solo con la pantalla a la vista y la app abierta.
import type { Producto } from '@mi-bodega/cliente';
import { CameraView, useCameraPermissions } from 'expo-camera';
import { PermissionStatus } from 'expo';
import { LinearGradient } from 'expo-linear-gradient';
import { useFocusEffect, useIsFocused, useRouter } from 'expo-router';
import {
  memo,
  type ReactNode,
  useCallback,
  useEffect,
  useEffectEvent,
  useRef,
  useState,
} from 'react';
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
import { escribirSoles, textoDeStock } from '../calculo';
import {
  color,
  conAlfa,
  degradado,
  letra,
  lineal,
  radio,
  tactil,
  tamanos,
} from '../diseno';
import { actualizarCatalogo, verCatalogo } from '../productos/catalogo';
import { leerCodigo } from '../productos/codigo';
import { Destacado } from '../productos/Destacado';
import { Ilustracion } from '../productos/Ilustracion';
import { dejar, useRecado } from '../productos/recados';
import { precioDe } from '../productos/TarjetaProducto';
import { sinCortar } from '../productos/textos';
import { useCatalogo } from '../productos/useCatalogo';
import { type Abierta, ConHoja, paraAgregar } from '../ventas/ConHoja';
import { crearLector } from '../ventas/lector';
import {
  detalleDe as detalleDeLinea,
  importeDe,
  type Linea,
  loQueSeLleva,
  nombreDe,
} from '../ventas/lineas';
import { Pie } from '../ventas/Pie';
import { Pregunta } from '../ventas/Pregunta';
import { TarjetaBloqueo } from '../ventas/SinSenal';
import {
  AVISO_DE_TOPE,
  avisoDeStock,
  cuantosProductos,
} from '../ventas/textos';
import { agregarYVibrar, montoExactoDe, useVentas, vibrar } from '../ventas/useVentas';
import { cambiarCantidad, quitarLinea } from '../ventas/ventas';

const OTRA_TIENDA =
  'Ese código lo puso otra tienda y puede repetirse. Déjalo vacío y la app crea uno.';
const NUMERO_MAL = 'Ese número está incompleto o tiene una cifra mal. Revísalo.';
/** Cuánto se espera al servidor y cuánto a que la cámara lea. */
const ESPERA_AL_SERVIDOR_MS = 3000;
const ESPERA_A_LEER_MS = 8000;

/** En qué quedó la pregunta al servidor por un código que no está guardado. */
type Consulta = 'buscando' | 'contestado' | 'sin_respuesta';

const FONDO_CAMARA = { angulo: 145, colores: [color.verdeOscuro, color.tinta], posiciones: [0, 1] };

const detalleDe = (p: Producto) => `${precioDe(p)} · ${textoDeStock(p).texto.toLowerCase()}`;

const TIPOS = { barcodeTypes: ['ean13' as const, 'ean8' as const, 'upc_a' as const] };

/** Aparte y en `memo`: al vender se repinta lo demás y la cámara no se traba. */
const Camara = memo(function Camara({
  luz,
  alLeer,
  alFallar,
}: {
  luz: boolean;
  alLeer: (leido: { data: string }) => void;
  alFallar: () => void;
}) {
  return (
    <CameraView
      style={StyleSheet.absoluteFill}
      facing="back"
      enableTorch={luz}
      barcodeScannerSettings={TIPOS}
      onBarcodeScanned={alLeer}
      onMountError={alFallar}
    />
  );
});

/**
 * Lo último que se leyó. `entro`: sumó a la venta. `aviso`: el tope que lo impidió. `clave`: la línea
 * por kilo que entró desde la hoja.
 */
type Ultimo = { codigo: string; entro: boolean; aviso: string | null; clave?: string };

export default function Escanear() {
  const router = useRouter();
  const { catalogo, noPudoCerrar } = useCatalogo();
  const ventas = useVentas();
  const enfocada = useIsFocused();
  const { height } = useWindowDimensions();
  // Si la abrió el formulario, el primer código vuelve a él.
  const alFormulario = useRecado('alLeer');
  const [permiso, pedirPermiso, releerPermiso] = useCameraPermissions();
  const [appAbierta, setAppAbierta] = useState(AppState.currentState !== 'background');
  const [luz, setLuz] = useState(false);
  const [falla, setFalla] = useState(false);
  const [noLee, setNoLee] = useState(false);
  const [ultimo, setUltimo] = useState<Ultimo | null>(null);
  const [consultas, setConsultas] = useState<Record<string, Consulta>>({});
  // `null`: la casilla para escribir el número está cerrada.
  const [numero, setNumero] = useState<string | null>(null);
  const [numeroMal, setNumeroMal] = useState(false);
  // La cámara repite cada lectura muchas veces por segundo: se compara sin volver a pintar.
  const [lector] = useState(() => crearLector(() => Date.now()));
  // Los que no estaban guardados: si aparecen, entran mientras no se salga de la pantalla.
  const porEntrar = useRef(new Set<string>());
  const enPantalla = useRef<string | null>(null);
  const preguntados = useRef(new Set<string>());
  const volvio = useRef(false);
  const preguntoPermiso = useRef(false);
  const reloj = useRef<ReturnType<typeof setTimeout>>(undefined);
  const [abierta, setAbierta] = useState<Abierta | null>(null);
  // La cámara puede leer antes de que se vuelva a pintar.
  const hayHoja = useRef(false);
  const cerrarHoja = useCallback(() => {
    hayHoja.current = false;
    setAbierta(null);
  }, []);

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

  const olvidada = alFormulario ? null : ventas.olvidada;
  // Sin venta a medias y sin poder empezar otra: la tarjeta va donde la cámara, que no se enciende.
  const bloqueo =
    !alFormulario && !olvidada && ventas.lineas.length === 0 && ventas.permiso.estado !== 'puede'
      ? ventas.permiso
      : null;
  const hayCamara = Boolean(permiso?.granted) && !falla && !olvidada && !bloqueo;
  const encendida = hayCamara && enfocada && appAbierta;

  useFocusEffect(
    useCallback(() => {
      const esperando = porEntrar.current;
      return () => esperando.clear();
    }, []),
  );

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

  function entrar(producto: Producto) {
    const resultado = agregarYVibrar(producto);
    // Por kilo no entra nada solo: la pantalla queda como estaba, con la hoja encima.
    if (resultado === 'por_kilo') {
      vibrar(true);
      porEntrar.current.clear();
      hayHoja.current = true;
      return setAbierta(paraAgregar(producto.id));
    }
    setUltimo({
      codigo: producto.codigo,
      entro: resultado === 'listo',
      aviso:
        resultado === 'listo' ||
        resultado === 'olvidada' ||
        resultado === 'sin_permiso'
          ? null
          : AVISO_DE_TOPE[resultado],
    });
  }

  async function preguntar(cual: string) {
    preguntados.current.add(cual);
    porEntrar.current.add(cual);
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
    if (!porEntrar.current.has(cual)) return;
    const hallado = verCatalogo().productos.find((p) => p.codigo === cual);
    if (hallado) {
      porEntrar.current.delete(cual);
      if (!alFormulario) entrar(hallado);
    } else if (enPantalla.current === cual && !alFormulario) {
      vibrar(false);
    }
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
    enPantalla.current = nuevo;
    const guardado = verCatalogo().productos.find((p) => p.codigo === nuevo);
    if (guardado) {
      porEntrar.current.delete(nuevo);
      return entrar(guardado);
    }
    setUltimo({ codigo: nuevo, entro: false, aviso: null });
    porEntrar.current.add(nuevo);
    if (!preguntados.current.has(nuevo)) void preguntar(nuevo);
    else if (consultas[nuevo] !== 'buscando') vibrar(false);
  }

  function porKiloAgregado({ clave, productoId }: Abierta) {
    cerrarHoja();
    const agregado = verCatalogo().productos.find((p) => p.id === productoId);
    if (agregado) setUltimo({ codigo: agregado.codigo, entro: true, aviso: null, clave });
  }

  function escaneado({ data }: { data: string }) {
    const leido = leerCodigo(data);
    // Una lectura dañada no cuenta.
    if (!leido) return;
    esperarLectura();
    if (noLee) setNoLee(false);
    // Con la hoja abierta cuenta como visto y nada más.
    if (lector(leido) && !hayHoja.current) recibir(leido);
  }

  // A la cámara le llega siempre la misma función, que llama a la de ahora.
  const alLeer = useRef(escaneado);
  useEffect(() => {
    alLeer.current = escaneado;
  });
  const deLaCamara = useCallback((leido: { data: string }) => alLeer.current(leido), []);
  const fallar = useCallback(() => setFalla(true), []);

  function buscarEscrito() {
    const escrito = leerCodigo(numero ?? '');
    if (escrito) recibir(escrito);
    else setNumeroMal(true);
  }

  const codigo = ultimo?.codigo ?? null;
  const producto = codigo ? catalogo.productos.find((p) => p.codigo === codigo) : undefined;
  // La de unidades: su `clave` es el producto.
  const linea = ventas.lineas.find((l) => l.clave === producto?.id);
  const vendiendo = !alFormulario && !olvidada && ventas.lineas.length > 0;
  // El alto del diseño; en un celular más bajo, la cámara cede parte de lo que falta.
  const altoDelDiseno = vendiendo
    ? 250
    : numero !== null
      ? 296
      : codigo !== null && !producto
        ? 376
        : 430;
  const altoCamara = Math.max(160, Math.round(altoDelDiseno - Math.max(0, 844 - height) * 0.7));

  // Si la bajada tarda más que la pregunta, entra al aparecer si sigue en la pantalla (CA-25).
  const llegado = useEffectEvent((nuevo: Producto) => {
    if (porEntrar.current.delete(nuevo.codigo) && !alFormulario) entrar(nuevo);
  });
  useEffect(() => {
    if (producto) llegado(producto);
  }, [producto]);

  const botonEscribir = () => {
    // Quien ya toca otra cosa no espera que lo anterior entre solo.
    porEntrar.current.clear();
    setNumero('');
    setNumeroMal(false);
  };

  function quitarUno(id: string, cantidad: number) {
    cambiarCantidad(id, cantidad - 1);
    setUltimo((u) => u && { ...u, aviso: null });
  }

  /** La tarjeta verde de lo que entró, con lo que haya que avisar. */
  function entrada(p: Producto) {
    const unidad =
      p.se_vende_por === 'unidad' && linea?.modo === 'unidad' && (ultimo?.entro || ultimo?.aviso)
        ? linea
        : undefined;
    const pesada = ventas.lineas.find((l) => l.clave === ultimo?.clave);
    const entrado = unidad ?? pesada;
    const dice = pesada ? detalleDeLinea(pesada) : detalleDe(p);
    const sinStock = entrado ? avisoDeStock(p, loQueSeLleva(ventas.lineas)(p)) : null;
    return (
      <>
        {entrado ? (
          <LinearGradient {...lineal(degradado.boton, 350, 126)} style={estilos.encontrado}>
            <Pressable
              onPress={() => router.navigate(`/producto/${p.id}`)}
              accessibilityRole="button"
              accessibilityLabel={`${p.nombre}, ${dice}`}
              accessibilityLiveRegion="polite"
              style={({ pressed }) => [estilos.verde, pressed && estilos.apagado]}
            >
              <Marco lado={56}>
                <Ilustracion nombre={p.nombre} lado={43} />
              </Marco>
              <View style={estilos.datos}>
                <Text style={estilos.nombre}>{p.nombre}</Text>
                <Text style={estilos.detalle}>{sinCortar(dice)}</Text>
              </View>
              <View style={estilos.bien}>
                <Icono nombre="bien" tamano={19} color={color.verde} grosor={3} />
              </View>
            </Pressable>
            <View style={estilos.cuantos}>
              <Text style={estilos.van} accessibilityLiveRegion="polite">
                {unidad ? `Van ${unidad.cantidad}` : `Va ${escribirSoles(importeDe(entrado))}`}
              </Text>
              <Pressable
                onPress={() => {
                  if (unidad) return quitarUno(p.id, unidad.cantidad);
                  quitarLinea(entrado.clave);
                  setUltimo(null);
                }}
                accessibilityRole="button"
                accessibilityLabel={unidad ? 'Quitar uno' : 'Quitar'}
                style={({ pressed }) => [estilos.quitar, pressed && estilos.apagado]}
              >
                <Icono nombre="menos" tamano={17} color={color.blanco} grosor={2.4} />
                <Text style={estilos.textoQuitar}>{unidad ? 'Quitar uno' : 'Quitar'}</Text>
              </Pressable>
            </View>
          </LinearGradient>
        ) : null}
        {ultimo?.aviso ? <Aviso texto={ultimo.aviso} /> : null}
        {sinStock ? (
          <Destacado style={estilos.sinStock}>
            <Text style={estilos.textoSinStock}>{sinStock}</Text>
          </Destacado>
        ) : null}
      </>
    );
  }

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
        {vendiendo ? (
          // Abajo está «Ver venta»: este no compite con él.
          <BotonClaro texto="Crear producto" icono="mas" suave alto alTocar={crear} />
        ) : (
          <Boton texto="Crear producto" alTocar={crear} />
        )}
      </Recuadro>
    );
  }

  const escribirAbajo = numero === null && !olvidada && !bloqueo && !(vendiendo && hayCamara);
  const pie =
    escribirAbajo || vendiendo ? (
      <Pie>
        {escribirAbajo ? (
          <BotonClaro texto="Escribir el número" icono="lapiz" alTocar={botonEscribir} />
        ) : null}
        {vendiendo ? (
          <Boton
            texto={`Ver venta · ${escribirSoles(montoExactoDe(ventas.lineas))}`}
            alTocar={() => router.navigate('/venta')}
          />
        ) : null}
      </Pie>
    ) : undefined;

  return (
    <ConHoja
      abierta={abierta}
      productos={catalogo.productos}
      alCerrar={cerrarHoja}
      alAgregar={porKiloAgregado}
    >
    <Fondo alFinal={numero !== null} barra={pie}>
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

        {olvidada ? (
          <Pregunta olvidada={olvidada} />
        ) : bloqueo ? (
          <TarjetaBloqueo permiso={bloqueo} porEnviar={ventas.porEnviar.length} />
        ) : (
          <>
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
                  {encendida ? <Camara luz={luz} alLeer={deLaCamara} alFallar={fallar} /> : null}
                  <Marca baja={vendiendo} />
                  {!vendiendo ? (
                    <Text style={estilos.ayuda}>
                      {noLee
                        ? '¿No lee? Acércalo, prende la luz o escribe el número.'
                        : 'Apunta al código de barras'}
                    </Text>
                  ) : numero === null ? (
                    <Pressable
                      onPress={botonEscribir}
                      accessibilityRole="button"
                      accessibilityLabel="Escribir el número"
                      style={({ pressed }) => [estilos.escribir, pressed && estilos.apagado]}
                    >
                      <Icono nombre="lapiz" tamano={18} color={color.verde} grosor={1.9} />
                      <Text style={estilos.textoBlanco}>Escribir el número</Text>
                    </Pressable>
                  ) : null}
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
              entrada(producto)
            ) : (
              recuadro()
            )}
            {vendiendo && numero === null ? (
              <EnEstaVenta lineas={ventas.lineas} alTocar={() => router.navigate('/venta')} />
            ) : null}
          </>
        )}
      </View>
    </Fondo>
    </ConHoja>
  );
}

/** Las líneas de la venta, la última arriba. */
function EnEstaVenta({ lineas, alTocar }: { lineas: Linea[]; alTocar: () => void }) {
  return (
    <View style={estilos.venta}>
      <View style={estilos.cabezaVenta}>
        <Text style={estilos.tituloVenta} accessibilityRole="header">
          En esta venta
        </Text>
        <Text style={estilos.explicacion}>{cuantosProductos(lineas.length)}</Text>
      </View>
      {[...lineas].reverse().map((linea) => {
        const nombre = nombreDe(linea);
        const cuenta = detalleDeLinea(linea);
        const importe = escribirSoles(importeDe(linea));
        return (
          <Pressable
            key={linea.clave}
            onPress={alTocar}
            accessibilityRole="button"
            accessibilityLabel={`${nombre}, ${cuenta}, ${importe}`}
            style={({ pressed }) => [estilos.vendida, pressed && estilos.apagado]}
          >
            <Marco lado={48}>
              <Ilustracion nombre={linea.modo === 'otro' ? null : nombre} lado={36} />
            </Marco>
            <View style={estilos.datos}>
              <Text style={estilos.nombreVendida}>{nombre}</Text>
              <Text style={estilos.cuenta}>{sinCortar(cuenta)}</Text>
            </View>
            <Text style={estilos.importe}>{importe}</Text>
          </Pressable>
        );
      })}
    </View>
  );
}

/** Las cuatro esquinas y la línea de P3. */
function Marca({ baja }: { baja: boolean }) {
  return (
    <View style={[estilos.marca, baja && estilos.marcaBaja]} pointerEvents="none">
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
  contenido: { gap: 12, paddingBottom: 12 },
  camara: {
    borderRadius: 28,
    overflow: 'hidden',
    alignItems: 'center',
    justifyContent: 'center',
    boxShadow: `0px 12px 28px ${conAlfa(color.tinta, 0.25)}`,
  },
  marca: { position: 'absolute', left: 42, right: 42, top: 38, bottom: 62 },
  marcaBaja: { top: 24, bottom: 70 },
  escribir: {
    position: 'absolute',
    bottom: 12,
    minHeight: tactil.minimo,
    paddingHorizontal: 18,
    borderRadius: 24,
    backgroundColor: conAlfa(color.blanco, 0.92),
    flexDirection: 'row',
    alignItems: 'center',
    gap: 8,
  },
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
    borderRadius: radio.tarjeta,
    boxShadow: `0px 10px 22px ${conAlfa(degradado.boton.colores[1]!, 0.25)}`,
  },
  verde: {
    minHeight: 72,
    paddingTop: 10,
    paddingBottom: 6,
    paddingLeft: 10,
    paddingRight: 14,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  datos: { flex: 1, minWidth: 0 },
  nombre: {
    fontFamily: letra.semi,
    fontSize: tamanos.subtitulo,
    lineHeight: 22,
    color: color.blanco,
  },
  detalle: { fontFamily: letra.normal, fontSize: 15, color: color.blanco },
  bien: {
    width: 34,
    height: 34,
    borderRadius: 17,
    backgroundColor: color.blanco,
    alignItems: 'center',
    justifyContent: 'center',
  },
  cuantos: {
    paddingLeft: 14,
    paddingRight: 10,
    paddingBottom: 10,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: 10,
  },
  van: { fontFamily: letra.semi, fontSize: tamanos.subtitulo, color: color.blanco },
  quitar: {
    minHeight: tactil.minimo,
    paddingHorizontal: 16,
    borderRadius: 24,
    borderWidth: 1,
    borderColor: conAlfa(color.blanco, 0.55),
    flexDirection: 'row',
    alignItems: 'center',
    gap: 7,
  },
  textoQuitar: { fontFamily: letra.semi, fontSize: 15, color: color.blanco },
  sinStock: { paddingVertical: 12, paddingHorizontal: 16 },
  textoSinStock: {
    fontFamily: letra.normal,
    fontSize: 15,
    lineHeight: 21,
    color: color.tinta,
  },
  venta: { gap: 8 },
  cabezaVenta: {
    flexDirection: 'row',
    alignItems: 'baseline',
    justifyContent: 'space-between',
    gap: 10,
  },
  tituloVenta: { fontFamily: letra.semi, fontSize: tamanos.subtitulo, color: color.tinta },
  vendida: {
    ...estiloTarjeta,
    minHeight: 66,
    paddingVertical: 8,
    paddingLeft: 8,
    paddingRight: 14,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  nombreVendida: { fontFamily: letra.semi, fontSize: 15, lineHeight: 19.5, color: color.tinta },
  cuenta: { fontFamily: letra.normal, fontSize: tamanos.detalle, color: color.tintaSuave },
  importe: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.tinta },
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
});
