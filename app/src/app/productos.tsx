// 09b Productos.
import { LinearGradient } from 'expo-linear-gradient';
import { useRouter } from 'expo-router';
import { useCallback, useDeferredValue, useMemo, useState } from 'react';
import {
  FlatList,
  Pressable,
  StyleSheet,
  Text,
  TextInput,
  View,
} from 'react-native';

import { Fondo } from '../acceso/Fondo';
import { Icono } from '../acceso/Iconos';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { color, conAlfa, degradado, espacio, letra, lineal, tamanos } from '../diseno';
import { Barra } from '../productos/Barra';
import { buscar } from '../productos/buscar';
import { Destacado } from '../productos/Destacado';
import { SinTarjetas } from '../productos/SinTarjetas';
import { TarjetaProducto } from '../productos/TarjetaProducto';
import { useCatalogo } from '../productos/useCatalogo';

const BUSCAR = 'Buscar por nombre o código';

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
    <Destacado style={estilos.nota}>
      <Icono nombre="sinInternet" tamano={24} color={color.verde} grosor={1.9} />
      <Text style={estilos.textoNota}>
        Sin internet. Estos son los productos guardados en tu celular.
      </Text>
    </Destacado>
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
});
