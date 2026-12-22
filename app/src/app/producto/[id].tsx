// 10b Detalle del producto.
import { LinearGradient } from 'expo-linear-gradient';
import { useFocusEffect, useLocalSearchParams, useRouter } from 'expo-router';
import { useCallback, useState } from 'react';
import { Image, StyleSheet, Text, useWindowDimensions, View } from 'react-native';

import hoja from '../../../../docs/diseno/iconos/hoja.webp';
import { Aviso } from '../../acceso/Aviso';
import { BotonRedondo, Volver } from '../../acceso/Encabezado';
import { Fondo } from '../../acceso/Fondo';
import { estiloTarjeta } from '../../acceso/Tarjeta';
import { color, conAlfa, espacio, letra, lineal, tamanos } from '../../diseno';
import { Barra } from '../../productos/Barra';
import { Barras } from '../../productos/Barras';
import { Ilustracion } from '../../productos/Ilustracion';
import { tomar } from '../../productos/recados';
import { SinProducto } from '../../productos/SinProducto';
import { precioDe } from '../../productos/TarjetaProducto';
import { useCatalogo } from '../../productos/useCatalogo';

const VELO = {
  angulo: 170,
  colores: [conAlfa(color.blanco, 0), conAlfa(color.blanco, 0.55)],
  posiciones: [0, 1],
};

export default function Detalle() {
  const { id } = useLocalSearchParams<{ id: string }>();
  const router = useRouter();
  const deCatalogo = useCatalogo();
  const { width, height } = useWindowDimensions();
  const [recienGuardado, setRecienGuardado] = useState(false);
  useFocusEffect(useCallback(() => setRecienGuardado(tomar('guardado') === id), [id]));

  const producto = deCatalogo.catalogo.productos.find((p) => p.id === id);
  if (!producto) return <SinProducto titulo="Detalle del producto" deCatalogo={deCatalogo} />;

  // En un celular chico el dibujo se achica entero.
  const escala = Math.min(1, width / 390, height / 844);
  const lugar = (lado: number, desdeElCentro: number, arriba: number, giro: number) => ({
    position: 'absolute' as const,
    width: lado * escala,
    height: lado * escala,
    left: width / 2 + desdeElCentro * escala,
    top: arriba * escala,
    transform: [{ rotate: `${giro}deg` }],
  });

  return (
    <Fondo barra={<Barra />}>
      <LinearGradient
        {...lineal(VELO, width, 288 * escala)}
        style={[estilos.arriba, { height: 288 * escala }]}
      >
        <View
          style={StyleSheet.absoluteFill}
          pointerEvents="none"
          accessibilityElementsHidden
          importantForAccessibility="no-hide-descendants"
        >
          {[lugar(60, -125, 70, -30), lugar(60, 69, 172, 50)].map((donde, i) => (
            <Image key={i} source={hoja} resizeMode="contain" style={[donde, estilos.hoja]} />
          ))}
          <View style={[lugar(206, -103, 60, 0), estilos.sombra]}>
            <Ilustracion nombre={producto.nombre} lado={206 * escala} />
          </View>
        </View>
        <View style={estilos.botones}>
          <Volver />
          <BotonRedondo
            icono="lapiz"
            etiqueta="Editar producto"
            alTocar={() => router.navigate(`/editar/${producto.id}`)}
          />
        </View>
      </LinearGradient>

      <View style={estilos.contenido}>
        {recienGuardado ? <Aviso texto="Listo. Guardamos tu producto." bueno /> : null}
        <View style={estilos.titulos}>
          <View style={estilos.nombres}>
            <Text style={estilos.nombre} accessibilityRole="header">
              {/* La medida no se separa de su número: «400 g». */}
              {producto.nombre.replace(/(\d) (?=(g|kg|ml|L)\b)/g, '$1\u00a0')}
            </Text>
            <Text style={estilos.forma}>
              {producto.se_vende_por === 'kilo' ? 'Se vende por kilo' : 'Se vende por unidad'}
            </Text>
          </View>
          <View style={estilos.precios}>
            <Text style={estilos.precio}>{precioDe(producto)}</Text>
            {producto.se_vende_por === 'kilo' ? <Text style={estilos.forma}>el kilo</Text> : null}
          </View>
        </View>
        <View style={estilos.tarjeta}>
          <Barras codigo={producto.codigo} />
          <Text style={estilos.codigo}>{producto.codigo}</Text>
          <Text style={estilos.origen}>
            {producto.codigo.startsWith('2') ? 'Código creado por la app' : 'Código de fábrica'}
          </Text>
        </View>
      </View>
    </Fondo>
  );
}

const estilos = StyleSheet.create({
  arriba: {
    marginTop: -26,
    marginHorizontal: -espacio.margen,
    paddingTop: 26,
    paddingHorizontal: espacio.margen,
    borderBottomLeftRadius: 36,
    borderBottomRightRadius: 36,
  },
  botones: { flexDirection: 'row', justifyContent: 'space-between' },
  hoja: { opacity: 0.8 },
  sombra: { filter: `drop-shadow(0px 18px 16px ${conAlfa(color.tinta, 0.2)})` },
  contenido: { gap: 18, paddingTop: 18, paddingBottom: 20 },
  titulos: { flexDirection: 'row', alignItems: 'flex-end', gap: 10 },
  nombres: { flex: 1 },
  nombre: { fontFamily: letra.negrita, fontSize: 25, lineHeight: 31, color: color.tinta },
  forma: { fontFamily: letra.normal, fontSize: 15, color: color.tintaSuave },
  precios: { alignItems: 'flex-end' },
  precio: { fontFamily: letra.negrita, fontSize: 30, lineHeight: 36, color: color.tinta },
  tarjeta: {
    ...estiloTarjeta,
    paddingTop: 20,
    paddingHorizontal: 16,
    paddingBottom: 18,
    alignItems: 'center',
    gap: 8,
  },
  codigo: {
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    letterSpacing: 2.5,
    color: color.tinta,
  },
  origen: { fontFamily: letra.normal, fontSize: tamanos.detalle, color: color.tintaSuave },
});
