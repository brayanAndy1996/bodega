// 09b Productos.
import { SIN_CONEXION } from '@mi-bodega/cliente';
import { LinearGradient } from 'expo-linear-gradient';
import { useRouter } from 'expo-router';
import { useCallback, useDeferredValue, useMemo, useState } from 'react';
import {
  ActivityIndicator,
  FlatList,
  Image,
  Pressable,
  StyleSheet,
  Text,
  TextInput,
  useWindowDimensions,
  View,
} from 'react-native';

import canasta from '../../../docs/diseno/iconos/canasta.webp';
import { Aviso } from '../acceso/Aviso';
import { Boton } from '../acceso/Boton';
import { Fondo } from '../acceso/Fondo';
import { Icono } from '../acceso/Iconos';
import { NO_PUDO_CERRAR } from '../acceso/navegacion';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { color, conAlfa, degradado, espacio, letra, lineal, radio, tamanos } from '../diseno';
import { Barra } from '../productos/Barra';
import { buscar } from '../productos/buscar';
import { TarjetaProducto } from '../productos/TarjetaProducto';
import { useCatalogo } from '../productos/useCatalogo';

const BUSCAR = 'Buscar por nombre o código';
const PERDIDO = 'Tu celular perdió la lista guardada. Conéctate a internet para bajarla otra vez.';
// Los dos extremos del degradado destacado, como en el diseño de la nota.
const NOTA_DEGRADADO = {
  angulo: degradado.destacado.angulo,
  colores: [degradado.destacado.colores[0]!, degradado.destacado.colores[2]!],
  posiciones: [0, 1],
};

export default function Productos() {
  const router = useRouter();
  const deCatalogo = useCatalogo();
  const { sesion, catalogo, sinInternet } = deCatalogo;
  const [texto, setTexto] = useState('');
  // La casilla responde al instante; la lista se filtra después.
  const buscado = useDeferredValue(texto);
  const lista = useMemo(() => buscar(catalogo.productos, buscado), [catalogo.productos, buscado]);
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
          <Pressable
            onPress={nuevo}
            accessibilityRole="button"
            accessibilityLabel="Producto nuevo"
            style={({ pressed }) => [estilos.mas, pressed && estilos.apagado]}
          >
            <LinearGradient {...lineal(degradado.boton, 48, 48)} style={estilos.relleno}>
              <Icono nombre="mas" tamano={23} color={color.blanco} grosor={2.4} />
            </LinearGradient>
          </Pressable>
        </View>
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
      </View>

      <FlatList
        data={lista}
        keyExtractor={(producto) => producto.id}
        renderItem={({ item }) => <TarjetaProducto producto={item} alTocar={abrir} />}
        initialNumToRender={10}
        maxToRenderPerBatch={10}
        windowSize={7}
        keyboardShouldPersistTaps="handled"
        keyboardDismissMode="on-drag"
        contentContainerStyle={estilos.lista}
        ListHeaderComponent={
          sinInternet && catalogo.productos.length > 0 ? <NotaSinInternet /> : undefined
        }
        ListEmptyComponent={<SinTarjetas deCatalogo={deCatalogo} alAgregar={nuevo} />}
      />
    </Fondo>
  );
}

function NotaSinInternet() {
  return (
    <LinearGradient
      {...lineal(NOTA_DEGRADADO, 350, 68)}
      style={estilos.nota}
      accessibilityRole="alert"
      accessibilityLiveRegion="polite"
    >
      <Icono nombre="sinInternet" tamano={24} color={color.verde} grosor={1.9} />
      <Text style={estilos.textoNota}>
        Sin internet. Estos son los productos guardados en tu celular.
      </Text>
    </LinearGradient>
  );
}

/** Lo que va donde irían las tarjetas. */
function SinTarjetas({
  deCatalogo: { catalogo, noPudoCerrar, reintentar },
  alAgregar,
}: {
  deCatalogo: ReturnType<typeof useCatalogo>;
  alAgregar: () => void;
}) {
  const { productos, completo, perdido, fallo, bajando } = catalogo;
  // En un celular bajo el dibujo se achica, para que el botón no quede tras la barra.
  const lado = Math.max(96, Math.min(168, useWindowDimensions().height - 510));
  const probar = (mensaje: string) => (
    <View style={estilos.fallo}>
      <Aviso texto={mensaje} />
      <Boton texto="Probar de nuevo" alTocar={reintentar} ocupado={bajando} />
    </View>
  );

  if (noPudoCerrar) return probar(NO_PUDO_CERRAR);
  if (productos.length > 0) {
    return (
      <View style={estilos.centro}>
        <Text style={estilos.destacado}>No encontramos ese producto.</Text>
        <Text style={estilos.detalle}>Prueba con otra palabra o con el número del código.</Text>
      </View>
    );
  }
  if (completo) {
    return (
      <View style={estilos.centro}>
        {/* La sombra va en el marco: en la propia imagen se recorta en cuadrado. */}
        <View style={estilos.canasta}>
          <Image source={canasta} resizeMode="contain" style={{ width: lado, height: lado }} />
        </View>
        <Text style={estilos.destacado}>Todavía no tienes productos.</Text>
        <Text style={estilos.detalle}>Escanea el primero o escríbelo.</Text>
        <View style={estilos.agregar}>
          <Boton texto="Agregar producto" alTocar={alAgregar} />
        </View>
      </View>
    );
  }
  if (fallo?.estado === 'sin_conexion') return probar(perdido ? PERDIDO : SIN_CONEXION);
  if (fallo && fallo.codigo !== 'sesion_cerrada') return probar(fallo.mensaje);
  return (
    <View style={estilos.centro}>
      <ActivityIndicator size="large" color={color.verde} />
      <Text style={estilos.detalle}>Bajando tus productos…</Text>
    </View>
  );
}

const estilos = StyleSheet.create({
  cabeza: { paddingTop: 26, paddingHorizontal: espacio.margen, gap: 11 },
  encabezado: { flexDirection: 'row', alignItems: 'center', gap: 12 },
  titulos: { flex: 1 },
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
  lista: { paddingTop: 11, paddingHorizontal: espacio.margen, paddingBottom: 40, gap: 11 },
  nota: {
    paddingVertical: 12,
    paddingHorizontal: 16,
    borderRadius: radio.imagen,
    borderWidth: 1,
    borderColor: color.blanco,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  textoNota: {
    flex: 1,
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tinta,
  },
  fallo: { paddingTop: 24, gap: 12 },
  centro: { paddingTop: 48, paddingHorizontal: 10, alignItems: 'center', gap: 10 },
  canasta: {
    marginBottom: 8,
    filter: `drop-shadow(0px 16px 16px ${conAlfa(color.tinta, 0.2)})`,
  },
  destacado: {
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: 21,
    color: color.tinta,
  },
  detalle: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    color: color.tintaSuave,
  },
  agregar: { alignSelf: 'stretch', marginTop: 10 },
});
