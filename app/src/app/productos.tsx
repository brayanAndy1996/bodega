// 09b Productos.
import { LinearGradient } from 'expo-linear-gradient';
import { useRouter } from 'expo-router';
import { useCallback, useDeferredValue, useMemo, useState } from 'react';
import {
  FlatList,
  Image,
  Pressable,
  ScrollView,
  StyleSheet,
  Text,
  TextInput,
  View,
} from 'react-native';

import canasta from '../../../docs/diseno/iconos/canasta.webp';
import { BotonRedondo } from '../acceso/Encabezado';
import { Fondo } from '../acceso/Fondo';
import { Icono } from '../acceso/Iconos';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { useAvisos } from '../avisos/useAvisos';
import { color, conAlfa, degradado, espacio, letra, lineal, tamanos } from '../diseno';
import { NoSeAnota, useSoloVer } from '../plan/NoSeAnota';
import { Barra } from '../productos/Barra';
import { NotaSinInternet } from '../productos/Destacado';
import {
  type Filtro,
  filtrar,
  FILTROS,
  filtroVacio,
  textoDeFiltro,
} from '../productos/filtros';
import { SinTarjetas } from '../productos/SinTarjetas';
import { TarjetaProducto } from '../productos/TarjetaProducto';
import { useCatalogo } from '../productos/useCatalogo';
import { escribirCuando } from '../ventas/textos';

const BUSCAR = 'Buscar por nombre o código';

const deCuandoSon = (lista: number | null | undefined) =>
  lista
    ? `Sin internet. Precios y stock de ${escribirCuando(lista)}`
    : 'Sin internet. Estos son los productos guardados en tu celular.';

export default function Productos() {
  const router = useRouter();
  const deCatalogo = useCatalogo();
  const { sesion, catalogo, sinInternet } = deCatalogo;
  const soloVer = useSoloVer();
  const [texto, setTexto] = useState('');
  // La casilla responde al instante; la lista se filtra después.
  const buscado = useDeferredValue(texto);
  // Siempre se abre en «Todos».
  const [filtro, setFiltro] = useState<Filtro>('todos');
  const avisos = useAvisos(catalogo.productos);
  const lista = useMemo(
    () => filtrar(filtro, buscado, catalogo.productos, avisos),
    [filtro, buscado, catalogo.productos, avisos],
  );
  const vacio =
    catalogo.productos.length > 0 && !deCatalogo.noPudoCerrar
      ? filtroVacio(filtro, buscado)
      : null;
  const abrir = useCallback((id: string) => router.navigate(`/producto/${id}`), [router]);
  const nuevo = () => router.navigate('/producto/nuevo');

  return (
    <Fondo fijo barra={<Barra />}>
      <View style={estilos.cabeza}>
        <View style={estilos.encabezado}>
          <View style={estilos.titulos}>
            <Text style={estilos.titulo} accessibilityRole="header">
              Productos
            </Text>
            <Text style={estilos.bodega}>{sesion?.bodega.nombre}</Text>
          </View>
          <View style={estilos.botones}>
            <BotonRedondo
              icono="etiqueta"
              etiqueta="Etiquetas"
              lado={48}
              alTocar={() => router.navigate('/etiquetas')}
            />
            <Pressable
              onPress={nuevo}
              disabled={soloVer}
              accessibilityRole="button"
              accessibilityLabel="Producto nuevo"
              accessibilityState={{ disabled: soloVer }}
              style={({ pressed }) => [
                estilos.mas,
                pressed && estilos.apagado,
                soloVer && estilos.sinUso,
              ]}
            >
              <LinearGradient {...lineal(degradado.boton, 48, 48)} style={estilos.relleno}>
                <Icono nombre="mas" tamano={23} color={color.blanco} grosor={2.4} />
              </LinearGradient>
            </Pressable>
          </View>
        </View>
        <NoSeAnota style={estilos.noSeAnota} />
        <View style={estilos.casilla}>
          <Icono nombre="lupa" tamano={21} color={color.tintaSuave} grosor={1.9} />
          <TextInput
            value={texto}
            onChangeText={setTexto}
            placeholder={BUSCAR}
            placeholderTextColor={color.tintaSuave}
            accessibilityLabel={BUSCAR}
            autoCorrect={false}
            returnKeyType="search"
            style={estilos.entrada}
          />
        </View>
        {catalogo.productos.length > 0 ? (
          // A 360 de ancho se deslizan de lado.
          <ScrollView
            horizontal
            showsHorizontalScrollIndicator={false}
            keyboardShouldPersistTaps="handled"
            style={estilos.filtros}
            contentContainerStyle={estilos.filaDeFiltros}
          >
            {FILTROS.map((cual) => (
              <BotonDeFiltro
                key={cual}
                texto={textoDeFiltro(cual, avisos)}
                elegido={cual === filtro}
                alTocar={() => setFiltro(cual)}
              />
            ))}
          </ScrollView>
        ) : null}
      </View>

      <FlatList
        // Cada filtro empieza desde arriba.
        key={filtro}
        data={lista}
        keyExtractor={(producto) => producto.id}
        renderItem={({ item }) => (
          <TarjetaProducto
            producto={item}
            alTocar={abrir}
            hoy={filtro === 'por_vencer' ? avisos.hoy : undefined}
          />
        )}
        ItemSeparatorComponent={Separador}
        initialNumToRender={10}
        maxToRenderPerBatch={10}
        windowSize={7}
        keyboardShouldPersistTaps="handled"
        keyboardDismissMode="on-drag"
        contentContainerStyle={estilos.lista}
        ListHeaderComponent={
          sinInternet && catalogo.productos.length > 0 ? (
            <View style={estilos.sobreLaLista}>
              <NotaSinInternet texto={deCuandoSon(catalogo.conexion?.lista)} />
            </View>
          ) : undefined
        }
        ListEmptyComponent={
          vacio ? (
            <Nada texto={vacio} />
          ) : (
            <SinTarjetas deCatalogo={deCatalogo} alAgregar={nuevo} yaSeDijo />
          )
        }
      />
    </Fondo>
  );
}

function BotonDeFiltro({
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
      style={({ pressed }) => [estilos.filtro, pressed && estilos.apagado]}
    >
      {elegido ? (
        // El texto va dentro del degradado: es su fondo.
        <LinearGradient {...lineal(degradado.boton, 110, 48)} style={estilos.dentroDeFiltro}>
          <Text style={[estilos.textoFiltro, estilos.textoElegido]}>{texto}</Text>
        </LinearGradient>
      ) : (
        <View style={estilos.dentroDeFiltro}>
          <Text style={estilos.textoFiltro}>{texto}</Text>
        </View>
      )}
    </Pressable>
  );
}

const Separador = () => <View style={estilos.separador} />;

/** Un filtro sin nada que mostrar. */
function Nada({ texto }: { texto: string }) {
  return (
    <View style={estilos.nada}>
      <View style={estilos.sombra}>
        <Image source={canasta} resizeMode="contain" style={estilos.canasta} />
      </View>
      <Text style={estilos.fraseDeNada} accessibilityLiveRegion="polite">
        {texto}
      </Text>
    </View>
  );
}

const estilos = StyleSheet.create({
  cabeza: { paddingTop: 26, paddingHorizontal: espacio.margen, gap: 11 },
  encabezado: { flexDirection: 'row', alignItems: 'center', gap: 12 },
  titulos: { flex: 1 },
  botones: { flexDirection: 'row', gap: 10 },
  titulo: {
    fontFamily: letra.negrita,
    fontSize: tamanos.titulo,
    lineHeight: 32.5,
    color: color.tinta,
  },
  bodega: { fontFamily: letra.normal, fontSize: tamanos.detalle, color: color.tintaSuave },
  mas: {
    width: 48,
    height: 48,
    borderRadius: 24,
    boxShadow: `0px 8px 18px ${conAlfa(degradado.boton.colores[1]!, 0.28)}`,
  },
  relleno: { flex: 1, borderRadius: 24, alignItems: 'center', justifyContent: 'center' },
  apagado: { opacity: 0.7 },
  sinUso: { opacity: 0.5, boxShadow: 'none' },
  noSeAnota: { marginVertical: -2, textAlign: 'left' },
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
  lista: { paddingTop: 11, paddingHorizontal: espacio.margen, paddingBottom: 40 },
  separador: { height: 11 },
  sobreLaLista: { marginBottom: 11 },
  filtros: { flexGrow: 0, marginHorizontal: -espacio.margen },
  filaDeFiltros: { gap: 8, paddingHorizontal: espacio.margen },
  filtro: {
    minHeight: 48,
    minWidth: 48,
    borderRadius: 24,
    borderWidth: 1,
    borderColor: color.blanco,
    backgroundColor: color.tarjeta,
    overflow: 'hidden',
  },
  dentroDeFiltro: {
    flexGrow: 1,
    paddingHorizontal: 14,
    alignItems: 'center',
    justifyContent: 'center',
  },
  textoFiltro: { fontFamily: letra.semi, fontSize: tamanos.detalle, color: color.tinta },
  textoElegido: { color: color.blanco },
  nada: { paddingTop: 48, paddingHorizontal: 10, alignItems: 'center', gap: 18 },
  sombra: { filter: `drop-shadow(0px 16px 16px ${conAlfa(color.tinta, 0.2)})` },
  canasta: { width: 150, height: 150 },
  fraseDeNada: {
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: tamanos.encabezado,
    lineHeight: 28,
    color: color.tinta,
  },
});
