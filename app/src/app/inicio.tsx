// 02b Inicio: la primera pantalla al entrar. Desde aquí se vende lo que no tiene código.
import type { Producto } from '@mi-bodega/cliente';
import { LinearGradient } from 'expo-linear-gradient';
import { useRouter } from 'expo-router';
import { useCallback, useDeferredValue, useEffect, useMemo, useRef, useState } from 'react';
import {
  FlatList,
  Image,
  Keyboard,
  Pressable,
  ScrollView,
  StyleSheet,
  Text,
  TextInput,
  useWindowDimensions,
  View,
} from 'react-native';

import baguette from '../../../docs/diseno/iconos/baguette.webp';
import canasta from '../../../docs/diseno/iconos/canasta.webp';
import lechuga from '../../../docs/diseno/iconos/lechuga.webp';
import tienda from '../../../docs/diseno/iconos/tienda.webp';
import { Aviso } from '../acceso/Aviso';
import { AvisoAlEntrar, useAlEntrar } from '../acceso/AvisoAlEntrar';
import { Boton } from '../acceso/Boton';
import { BotonRedondo } from '../acceso/Encabezado';
import { Fondo } from '../acceso/Fondo';
import { Icono } from '../acceso/Iconos';
import { useAvisoDelPin } from '../acceso/navegacion';
import { estiloTarjeta, Marco } from '../acceso/Tarjeta';
import { Campana } from '../avisos/Campana';
import { useAvisos } from '../avisos/useAvisos';
import { escribirSoles } from '../calculo';
import { color, conAlfa, degradado, espacio, letra, lineal, tamanos } from '../diseno';
import { anchoDePalabra } from '../etiquetas/ancho';
import { FotoDeProducto } from '../fotos/FotoDeProducto';
import { AvisoDelPlan } from '../plan/AvisoDelPlan';
import { HoyVendisteBaja } from '../plan/HoyVendisteBaja';
import { TarjetaSoloVer } from '../plan/TarjetaSoloVer';
import { avisoDelPlan } from '../plan/textos';
import { usePlan } from '../plan/usePlan';
import { Barra } from '../productos/Barra';
import { buscar } from '../productos/buscar';
import { Destacado } from '../productos/Destacado';
import { Ilustracion } from '../productos/Ilustracion';
import { SinTarjetas } from '../productos/SinTarjetas';
import { precioDe, TarjetaProducto } from '../productos/TarjetaProducto';
import { useCatalogo } from '../productos/useCatalogo';
import { LoMasVendido } from '../resumen/LoMasVendido';
import { TarjetaHoy } from '../resumen/TarjetaHoy';
import { useResumen } from '../resumen/useResumen';
import { NotaNoSalio } from '../tiquetera/AvisoImpresion';
import {
  type Abierta,
  ConHoja,
  paraAgregar,
  sePuedeAgregar,
} from '../ventas/ConHoja';
import { cuantosVan } from '../ventas/lineas';
import { NotaPorRevisar } from '../ventas/PorRevisar';
import { Pregunta } from '../ventas/Pregunta';
import {
  FaltanEnviar,
  NotaDeConexion,
  NotaDeNoAceptadas,
  TarjetaBloqueo,
} from '../ventas/SinSenal';
import {
  AVISO_DE_TOPE,
  diaDeLima,
  escribirHora,
  ILEGIBLE,
  NADA_EN_LA_VENTA,
  saludo,
} from '../ventas/textos';
import { useMarcadas } from '../ventas/useMarcadas';
import { agregarYVibrar, montoExactoDe, useVentas } from '../ventas/useVentas';
import type { Ventas } from '../ventas/ventas';

const BUSCAR = 'Buscar por nombre o código';
const COLUMNAS = 4;
const ENTRE_COLUMNAS = 8;

export default function Inicio() {
  const router = useRouter();
  const deCatalogo = useCatalogo();
  const { sesion, catalogo, sinInternet } = deCatalogo;
  const { cuantos } = useAvisos(catalogo.productos);
  const ventas = useVentas();
  const { cifras, estado } = useResumen();
  const tarde = useTardo(cifras === null);
  const { nuevas } = useMarcadas({ alEntrar: true });
  const { plan, estado: estadoDelPlan } = usePlan();
  const { width, height } = useWindowDimensions();
  const conTeclado = useTeclado();
  const [texto, setTexto] = useState('');
  // La casilla responde al instante; la lista se filtra después.
  const buscado = useDeferredValue(texto);
  const buscando = buscado.trim() !== '';
  /** Por qué no entró lo último que se tocó. */
  const [aviso, setAviso] = useState<{ id: string; texto: string } | null>(null);
  const [abierta, setAbierta] = useState<Abierta | null>(null);
  const cerrarHoja = useCallback(() => setAbierta(null), []);

  const sueltos = useMemo(
    () =>
      buscar(
        catalogo.productos.filter((p) => p.codigo.startsWith('2')),
        '',
      ),
    [catalogo.productos],
  );
  const hallados = useMemo(
    () => (buscando ? buscar(catalogo.productos, buscado) : []),
    [catalogo.productos, buscado, buscando],
  );
  const van = useMemo(() => cuantosVan(ventas.lineas), [ventas.lineas]);
  // La cuadrícula: los sueltos y, siempre al final, «Otro monto» (`null`).
  const sinTarjetas =
    catalogo.productos.length === 0 || (sueltos.length === 0 && deCatalogo.noPudoCerrar);
  const celdas = useMemo<(Producto | null)[]>(
    () => (sinTarjetas ? [] : [...sueltos, null]),
    [sueltos, sinTarjetas],
  );

  // Las tarjetas están en `memo`: tocar tiene que ser siempre la misma función.
  const productos = useRef(catalogo.productos);
  useEffect(() => {
    productos.current = catalogo.productos;
  }, [catalogo.productos]);
  const tocar = useCallback((id: string) => {
    const producto = productos.current.find((p) => p.id === id);
    if (!producto) return;
    const resultado = agregarYVibrar(producto);
    // Con «sin_permiso» sale la tarjeta de bloqueo en lugar de todo esto.
    if (resultado === 'listo' || resultado === 'olvidada' || resultado === 'sin_permiso') {
      return setAviso(null);
    }
    if (resultado === 'por_kilo') {
      setAviso(null);
      return setAbierta(paraAgregar(id));
    }
    setAviso({ id, texto: AVISO_DE_TOPE[resultado] });
  }, []);
  const otroMonto = useCallback(() => {
    setAviso(null);
    if (sePuedeAgregar()) setAbierta(paraAgregar(null));
  }, []);

  // Los de los últimos 7 días que el celular tiene: con su precio y su dibujo.
  const masVendidos = useMemo(
    () =>
      (cifras?.resumen.de_7_dias.mas_vendidos ?? []).flatMap(
        ({ producto_id }) => catalogo.productos.find((p) => p.id === producto_id) ?? [],
      ),
    [cifras, catalogo.productos],
  );

  const { olvidada, lineas, ultima } = ventas;
  // La cuadrícula no deja hueco entre columnas y se sale medio hueco a cada lado: así quedan donde
  // las pone el dibujo y con más ancho. Por debajo de 390 llega hasta 6 del borde, para que
  // «Mantequilla», que mide 84, no se parta ni toque el nombre de al lado.
  const alBorde = width < 390 ? espacio.margen - 6 : ENTRE_COLUMNAS / 2;
  const ancho = (width - 2 * (espacio.margen - alBorde)) / COLUMNAS;
  // Un nombre de varias palabras ocupa menos, para que dos vecinos no se lean como uno: desde 390, la
  // columna del dibujo; más angosto, 72.
  const anchoDeVarias =
    width < 390 ? 72 : (width - 2 * espacio.margen - (COLUMNAS - 1) * ENTRE_COLUMNAS) / COLUMNAS;

  const alEntrar = useAlEntrar();
  const delPin = useAvisoDelPin();
  const delAcceso = (
    <>
      {alEntrar ? <AvisoAlEntrar aviso={alEntrar} /> : null}
      {delPin ? <Aviso {...delPin} /> : null}
    </>
  );

  const { permiso, porEnviar } = ventas;
  /** No se puede empezar otra venta: la tarjeta va en lugar de todo lo demás. */
  const bloqueo = !olvidada && lineas.length === 0 && permiso.estado !== 'puede' ? permiso : null;
  // Con el teclado, buscando o en un celular bajo las notas se desplazan con la lista: fijas, la
  // taparían.
  const bajo = height < 750;
  const notasArriba = !conTeclado && !buscando && !bajo;
  // El plan que hubiera sin conexión ya no vale para avisar. Vendiendo, tampoco se avisa.
  const conAviso =
    estadoDelPlan === 'listo' && plan && lineas.length === 0 && avisoDelPlan(plan) ? plan : null;
  const avisoDePlan = conAviso ? <AvisoDelPlan plan={conAviso} junto={bajo} /> : null;
  // Este es corto y va arriba también en un celular bajo.
  const planArriba = !conTeclado && !buscando;
  // Con el aviso todo va más junto, para que lo de vender casi no se mueva.
  const entre = conAviso ? { gap: bajo ? 8 : 10 } : null;
  const notas = (
    <>
      {delAcceso}
      {planArriba ? null : avisoDePlan}
      <NotaDeConexion
        permiso={permiso}
        porEnviar={porEnviar}
        sinInternet={sinInternet}
        hayProductos={catalogo.productos.length > 0}
        aMedias={lineas.length > 0}
      />
      <NotaNoSalio />
      <NotaDeNoAceptadas porEnviar={porEnviar} noAceptadas={ventas.noAceptadas} />
      <NotaPorRevisar nuevas={nuevas} />
      {ventas.ilegible ? <Aviso texto={ILEGIBLE} /> : null}
    </>
  );

  // Un nombre que no cabe en un renglón va en dos, más chico y sin la tienda.
  const letras = sesion?.bodega.nombre.length ?? 0;
  const nombreLargo = letras > 16 || (letras > 13 && width < 390);

  // Sin internet o si tarda, queda lo de antes.
  const conCifras = cifras !== null || (estado === 'cargando' && !tarde);
  const deHoy = {
    vendido: cifras ? cifras.resumen.de_hoy.vendido : null,
    porEnviar: porEnviar.length,
    alVerResumen: () => router.navigate('/resumen'),
    alVerVentas: () => router.navigate('/ventas'),
  };
  const loDeHoy = !conCifras ? (
    <UltimaVenta ultima={ultima} alVer={deHoy.alVerVentas} />
  ) : conAviso ? (
    <HoyVendisteBaja {...deHoy} />
  ) : (
    <TarjetaHoy {...deHoy} />
  );

  const barra = (
    <View>
      {!olvidada && lineas.length > 0 ? (
        <View style={estilos.verVenta}>
          {aviso && !buscando ? <Aviso texto={aviso.texto} /> : null}
          <Boton
            texto={`Ver venta · ${escribirSoles(montoExactoDe(lineas))}`}
            alTocar={() => router.navigate('/venta')}
          />
        </View>
      ) : null}
      {/* Con el teclado abierto, la barra taparía lo que se busca. */}
      {conTeclado ? null : <Barra en="inicio" />}
    </View>
  );

  return (
    <ConHoja abierta={abierta} productos={catalogo.productos} alCerrar={cerrarHoja}>
    <Fondo fijo barra={barra}>
      <View style={[estilos.cabeza, entre]}>
        <View style={estilos.encabezado}>
          {nombreLargo ? null : (
            <Image source={tienda} resizeMode="contain" style={estilos.tienda} />
          )}
          <View style={estilos.titulos}>
            <Text style={estilos.saludo}>{saludo(Date.now())}</Text>
            <Text
              style={[estilos.bodega, nombreLargo && estilos.bodegaLarga]}
              numberOfLines={nombreLargo ? 2 : 1}
              accessibilityRole="header"
            >
              {sesion?.bodega.nombre}
            </Text>
          </View>
          <View style={estilos.botones}>
            <BotonRedondo
              icono="ajustes"
              etiqueta="Ajustes"
              lado={48}
              alTocar={() => router.navigate('/ajustes')}
            />
            <Campana cuantos={cuantos} alTocar={() => router.navigate('/avisos')} />
          </View>
        </View>
        {olvidada || bloqueo ? delAcceso : notasArriba ? notas : null}
        {olvidada || bloqueo || !planArriba ? null : avisoDePlan}
        {olvidada || bloqueo ? null : (
          <View style={estilos.casilla}>
            <Icono nombre="lupa" tamano={21} color={color.tintaSuave} grosor={1.9} />
            <TextInput
              value={texto}
              onChangeText={(nuevo) => {
                setTexto(nuevo);
                setAviso(null);
              }}
              placeholder={BUSCAR}
              placeholderTextColor={color.tintaSuave}
              accessibilityLabel={BUSCAR}
              autoCorrect={false}
              returnKeyType="search"
              style={estilos.entrada}
            />
          </View>
        )}
      </View>

      {olvidada ? (
        <FlatList
          key="pregunta"
          data={[olvidada]}
          renderItem={({ item }) => <Pregunta olvidada={item} />}
          contentContainerStyle={[estilos.lista, estilos.pregunta]}
        />
      ) : bloqueo?.estado === 'solo_ver' ? (
        <ScrollView contentContainerStyle={estilos.lista}>
          <TarjetaSoloVer sinInternet={sinInternet} />
          <FaltanEnviar cuantas={porEnviar.length} />
          <NotaDeNoAceptadas porEnviar={porEnviar} noAceptadas={ventas.noAceptadas} />
          <NotaPorRevisar nuevas={nuevas} />
          {loDeHoy}
        </ScrollView>
      ) : bloqueo ? (
        <ScrollView contentContainerStyle={estilos.lista}>
          <TarjetaBloqueo permiso={bloqueo} porEnviar={porEnviar.length} />
        </ScrollView>
      ) : buscando ? (
        <FlatList
          key="hallados"
          data={hallados}
          keyExtractor={(producto) => producto.id}
          extraData={[van, aviso]}
          renderItem={({ item }) => (
            <View style={estilos.hallado}>
              <TarjetaProducto producto={item} alTocar={tocar} van={van.get(item.id) ?? 0} />
              {aviso?.id === item.id ? (
                <Destacado style={estilos.nota}>
                  <Text style={estilos.textoNota}>{aviso.texto}</Text>
                </Destacado>
              ) : null}
            </View>
          )}
          keyboardShouldPersistTaps="handled"
          keyboardDismissMode="on-drag"
          contentContainerStyle={estilos.lista}
          ListHeaderComponent={<View style={estilos.sobreLaLista}>{notas}</View>}
          ListEmptyComponent={
            <SinTarjetas
              deCatalogo={deCatalogo}
              alAgregar={() => router.navigate('/producto/nuevo')}
            />
          }
        />
      ) : (
        <FlatList
          key="sueltos"
          data={celdas}
          keyExtractor={(producto) => producto?.id ?? 'otro'}
          numColumns={COLUMNAS}
          extraData={van}
          renderItem={({ item }) =>
            item ? (
              <Suelto
                producto={item}
                van={van.get(item.id) ?? 0}
                ancho={ancho}
                anchoDeVarias={anchoDeVarias}
                alTocar={tocar}
              />
            ) : (
              <OtroMonto ancho={ancho} anchoDeVarias={anchoDeVarias} alTocar={otroMonto} />
            )
          }
          columnWrapperStyle={{ marginHorizontal: -alBorde }}
          keyboardShouldPersistTaps="handled"
          contentContainerStyle={[estilos.lista, entre, entre && { paddingTop: entre.gap }]}
          ListHeaderComponent={
            <View style={[estilos.sobreLaLista, entre]}>
              {notasArriba ? null : notas}
              {loDeHoy}
              {celdas.length > 0 ? (
                <View style={[estilos.seccion, width < 390 && estilos.seccionJunta]}>
                  <Text style={estilos.tituloSeccion} accessibilityRole="header">
                    Sin código de barras
                  </Text>
                  <Text style={estilos.pista}>Toca para agregar</Text>
                </View>
              ) : null}
            </View>
          }
          ListFooterComponent={
            masVendidos.length > 0 ? (
              <LoMasVendido
                productos={masVendidos}
                alTocar={tocar}
                alVerTodos={() => router.navigate('/productos')}
              />
            ) : !sinTarjetas && sueltos.length === 0 && lineas.length === 0 ? (
              <Nada />
            ) : undefined
          }
          ListEmptyComponent={
            <SinTarjetas
              deCatalogo={deCatalogo}
              alAgregar={() => router.navigate('/producto/nuevo')}
            />
          }
        />
      )}
    </Fondo>
    </ConHoja>
  );
}

function useTeclado(): boolean {
  const [abierto, setAbierto] = useState(false);
  useEffect(() => {
    const oyentes = [
      Keyboard.addListener('keyboardDidShow', () => setAbierto(true)),
      Keyboard.addListener('keyboardDidHide', () => setAbierto(false)),
    ];
    return () => oyentes.forEach((oyente) => oyente.remove());
  }, []);
  return abierto;
}

/** Si las cifras llevan 3 segundos sin llegar. */
function useTardo(faltan: boolean): boolean {
  const [tardo, setTardo] = useState(false);
  useEffect(() => {
    if (!faltan) return;
    const reloj = setTimeout(() => setTardo(true), 3000);
    return () => {
      clearTimeout(reloj);
      setTardo(false);
    };
  }, [faltan]);
  return tardo;
}

/** La de hoy en Lima; si no hay, una fila. Las dos abren «Ventas». */
function UltimaVenta({ ultima, alVer }: { ultima: Ventas['ultima']; alVer: () => void }) {
  if (!ultima || diaDeLima(ultima.hora) !== diaDeLima(Date.now())) {
    return (
      <Pressable
        onPress={alVer}
        accessibilityRole="button"
        accessibilityLabel="Ver ventas"
        style={({ pressed }) => [estilos.verVentas, pressed && estilos.apagado]}
      >
        <Text style={estilos.enlace}>Ver ventas</Text>
        <Icono nombre="adelante" tamano={20} color={color.verde} grosor={2.4} />
      </Pressable>
    );
  }
  const total = escribirSoles(ultima.total);
  const { anulada, fiado } = ultima;
  return (
    <Pressable
      onPress={alVer}
      accessibilityRole="button"
      accessibilityLabel={`Última venta, ${total}${anulada ? ', anulada' : fiado ? ', fiada' : ''}. Ver ventas`}
      style={({ pressed }) => [estilos.tarjetaUltima, pressed && estilos.apagado]}
    >
      <LinearGradient {...lineal(degradado.destacado, 350, 148)} style={estilos.ultima}>
        {/* Con un monto largo, el dibujo lo taparía. */}
        {total.length > 9 ? null : (
          <View
            style={StyleSheet.absoluteFill}
            pointerEvents="none"
            accessibilityElementsHidden
            importantForAccessibility="no-hide-descendants"
          >
            <Image source={lechuga} resizeMode="contain" style={estilos.lechuga} />
            <Image source={baguette} resizeMode="contain" style={estilos.baguette} />
            <Image source={canasta} resizeMode="contain" style={estilos.canasta} />
          </View>
        )}
        <Text style={estilos.cuando}>{`Última venta · ${escribirHora(ultima.hora)}`}</Text>
        <Text style={[estilos.total, anulada && estilos.tachado]}>{total}</Text>
        {anulada ? (
          <Text style={estilos.vuelto}>Anulada</Text>
        ) : fiado ? (
          <Text style={estilos.fiado}>Fiado</Text>
        ) : ultima.vuelto > 0 ? (
          <Text style={estilos.vuelto}>
            Vuelto <Text style={estilos.cuanto}>{escribirSoles(ultima.vuelto)}</Text>
          </Text>
        ) : null}
        <View style={estilos.ver}>
          <Text style={estilos.enlace}>Ver ventas</Text>
          <Icono nombre="adelante" tamano={17} color={color.verde} grosor={2.4} />
        </View>
      </LinearGradient>
    </Pressable>
  );
}

function Suelto({
  producto,
  van,
  ancho,
  anchoDeVarias,
  alTocar,
}: {
  producto: Producto;
  van: number;
  ancho: number;
  anchoDeVarias: number;
  alTocar: (id: string) => void;
}) {
  const tope = useTopeDelNombre(producto.nombre, anchoDeVarias);
  return (
    <Pressable
      onPress={() => alTocar(producto.id)}
      accessibilityRole="button"
      accessibilityLabel={`Agregar ${producto.nombre}, ${precioDe(producto)}${
        producto.se_vende_por === 'kilo' ? ' el kilo' : ''
      }${van ? `, van ${van}` : ''}`}
      style={({ pressed }) => [estilos.suelto, { width: ancho }, pressed && estilos.apagado]}
    >
      <View style={[estilos.marco, van > 0 && estilos.elegido]}>
        <FotoDeProducto id={producto.foto} lado={64}>
          <Marco lado={64}>
            <Ilustracion nombre={producto.nombre} lado={46} />
          </Marco>
        </FotoDeProducto>
        {van ? (
          <LinearGradient {...lineal(degradado.boton, 26, 26)} style={estilos.cuantos}>
            <Text style={estilos.numero}>{van}</Text>
          </LinearGradient>
        ) : null}
      </View>
      <Text style={[estilos.nombre, tope]} numberOfLines={3}>
        {producto.nombre}
      </Text>
    </Pressable>
  );
}

/** El de una sola palabra usa toda la columna; el de varias, menos, sin partir ninguna. */
function useTopeDelNombre(nombre: string, anchoDeVarias: number) {
  const { fontScale } = useWindowDimensions();
  if (!/\s/.test(nombre.trim())) return undefined;
  return {
    maxWidth: Math.max(anchoDeVarias, anchoDePalabra(nombre, tamanos.detalle) * fontScale),
  };
}

/** Para cobrar algo que no está en la lista. */
function OtroMonto({
  ancho,
  anchoDeVarias,
  alTocar,
}: {
  ancho: number;
  anchoDeVarias: number;
  alTocar: () => void;
}) {
  const tope = useTopeDelNombre('Otro monto', anchoDeVarias);
  return (
    <Pressable
      onPress={alTocar}
      accessibilityRole="button"
      accessibilityLabel="Agregar otro monto"
      style={({ pressed }) => [estilos.suelto, { width: ancho }, pressed && estilos.apagado]}
    >
      <View style={estilos.punteado}>
        <Icono nombre="mas" tamano={24} color={color.verde} grosor={2.2} />
      </View>
      <Text style={[estilos.nombre, tope]}>Otro monto</Text>
    </Pressable>
  );
}

/** Sin venta y sin nada sin código. */
function Nada() {
  // En un celular bajo el dibujo se achica, para que la frase quepa.
  const lado = Math.max(96, Math.min(190, useWindowDimensions().height - 560));
  return (
    <View style={estilos.nada}>
      <View style={estilos.sombra}>
        <Image source={canasta} resizeMode="contain" style={{ width: lado, height: lado }} />
      </View>
      <Text style={estilos.queHacer}>{NADA_EN_LA_VENTA}</Text>
    </View>
  );
}

const estilos = StyleSheet.create({
  cabeza: { paddingTop: 26, paddingHorizontal: espacio.margen, gap: espacio.entre },
  encabezado: { flexDirection: 'row', alignItems: 'center', gap: 10 },
  tienda: { width: 44, height: 44 },
  titulos: { flex: 1, minWidth: 0 },
  saludo: { fontFamily: letra.normal, fontSize: tamanos.detalle, color: color.tintaSuave },
  bodega: {
    fontFamily: letra.semi,
    fontSize: tamanos.encabezado,
    lineHeight: 24,
    color: color.tinta,
  },
  bodegaLarga: { fontSize: tamanos.cuerpo, lineHeight: 20 },
  botones: { flexDirection: 'row', gap: 8 },
  casilla: {
    ...estiloTarjeta,
    height: 52,
    paddingHorizontal: 18,
    borderRadius: 26,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 10,
  },
  entrada: {
    flexGrow: 1,
    flexShrink: 1,
    width: '100%',
    height: 50,
    padding: 0,
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    color: color.tinta,
  },
  // Abajo sobra lo que tapa la barra.
  lista: {
    paddingTop: espacio.entre,
    paddingHorizontal: espacio.margen,
    paddingBottom: 40,
    gap: espacio.entre,
  },
  pregunta: { paddingTop: 70 },
  sobreLaLista: { gap: espacio.entre },
  hallado: { gap: 12 },
  nota: { paddingVertical: 12, paddingHorizontal: 16 },
  textoNota: { fontFamily: letra.normal, fontSize: 15, lineHeight: 21, color: color.tinta },
  tarjetaUltima: { minHeight: 148 },
  ultima: {
    minHeight: 148,
    paddingVertical: 16,
    paddingHorizontal: 18,
    borderRadius: 22,
    borderWidth: 1,
    borderColor: color.blanco,
    overflow: 'hidden',
    boxShadow: `0px 8px 22px ${conAlfa(color.tinta, 0.08)}`,
  },
  lechuga: {
    position: 'absolute',
    right: 74,
    top: 20,
    width: 62,
    height: 62,
    transform: [{ rotate: '-12deg' }],
  },
  baguette: {
    position: 'absolute',
    right: 4,
    top: 14,
    width: 70,
    height: 70,
    transform: [{ rotate: '-28deg' }],
  },
  canasta: { position: 'absolute', right: 16, top: 34, width: 112, height: 112 },
  cuando: { fontFamily: letra.normal, fontSize: tamanos.detalle, color: color.tinta },
  total: { fontFamily: letra.negrita, fontSize: 31, lineHeight: 39, color: color.tinta },
  vuelto: { marginTop: 4, fontFamily: letra.normal, fontSize: 15, color: color.tintaSuave },
  fiado: { marginTop: 2, fontFamily: letra.semi, fontSize: 15, color: color.verde },
  cuanto: { fontFamily: letra.semi, color: color.verde },
  tachado: { color: color.tintaSuave, textDecorationLine: 'line-through' },
  ver: { marginTop: 6, flexDirection: 'row', alignItems: 'center', gap: 4 },
  enlace: { fontFamily: letra.semi, fontSize: 15, color: color.verde },
  verVentas: {
    ...estiloTarjeta,
    minHeight: 52,
    paddingHorizontal: 18,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: 10,
  },
  seccion: {
    flexDirection: 'row',
    flexWrap: 'wrap',
    alignItems: 'baseline',
    justifyContent: 'space-between',
    columnGap: 10,
  },
  // A 360, el título y «Toca para agregar» van en un renglón.
  seccionJunta: { columnGap: 4 },
  tituloSeccion: { fontFamily: letra.semi, fontSize: tamanos.subtitulo, color: color.tinta },
  pista: { fontFamily: letra.normal, fontSize: tamanos.detalle, color: color.tintaSuave },
  suelto: { minHeight: 88, alignItems: 'center', gap: 5 },
  apagado: { opacity: 0.7 },
  marco: { borderRadius: 16 },
  punteado: {
    width: 64,
    height: 64,
    borderRadius: 16,
    borderWidth: 1.5,
    borderStyle: 'dashed',
    borderColor: color.verde,
    alignItems: 'center',
    justifyContent: 'center',
  },
  elegido: { boxShadow: `0px 0px 0px 2px ${color.verde}` },
  cuantos: {
    position: 'absolute',
    top: -7,
    right: -7,
    minWidth: 26,
    height: 26,
    paddingHorizontal: 5,
    borderRadius: 13,
    borderWidth: 2,
    borderColor: color.blanco,
    alignItems: 'center',
    justifyContent: 'center',
  },
  numero: { fontFamily: letra.semi, fontSize: tamanos.detalle, color: color.blanco },
  nombre: {
    textAlign: 'center',
    fontFamily: letra.media,
    fontSize: tamanos.detalle,
    lineHeight: 17.5,
    color: color.tinta,
  },
  verVenta: {
    paddingTop: 8,
    paddingHorizontal: espacio.margen,
    // La barra sube 28 sobre lo que tiene encima.
    paddingBottom: 40,
    gap: espacio.entre,
  },
  nada: { paddingTop: 40, paddingHorizontal: 10, alignItems: 'center', gap: 14 },
  sombra: { filter: `drop-shadow(0px 16px 16px ${conAlfa(color.tinta, 0.2)})` },
  queHacer: {
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: tamanos.encabezado,
    lineHeight: 28,
    color: color.tinta,
  },
});
