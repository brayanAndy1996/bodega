// Lo que reemplaza a toda la pantalla cuando aquí no se puede imprimir
// (dibujo 27-tiquetera-esta-app-no-imprime).
import { useRouter } from 'expo-router';
import { Image, StyleSheet, Text, View } from 'react-native';

import celular from '../../../docs/diseno/iconos/celular.webp';
import { Boton } from '../acceso/Boton';
import { Encabezado } from '../acceso/Encabezado';
import { Fondo } from '../acceso/Fondo';
import { color, conAlfa, letra, tamanos } from '../diseno';
import { Pie } from '../ventas/Pie';

export function NoSePuedeImprimir({ titulo, detalle }: { titulo: string; detalle?: string }) {
  const router = useRouter();
  return (
    <Fondo
      barra={
        <Pie>
          <Boton
            texto="Volver"
            sinFlecha
            alTocar={() => (router.canGoBack() ? router.back() : router.replace('/'))}
          />
        </Pie>
      }
    >
      <Encabezado titulo="Tiquetera" />
      <View style={estilos.contenido}>
        <View style={estilos.sombra}>
          <Image source={celular} resizeMode="contain" style={estilos.dibujo} />
        </View>
        <Text style={estilos.titulo} accessibilityRole="alert">
          {titulo}
        </Text>
        {detalle ? <Text style={estilos.detalle}>{detalle}</Text> : null}
      </View>
    </Fondo>
  );
}

const estilos = StyleSheet.create({
  contenido: { paddingTop: 60, paddingHorizontal: 10, alignItems: 'center', gap: 18 },
  sombra: { filter: `drop-shadow(0px 16px 16px ${conAlfa(color.tinta, 0.2)})` },
  dibujo: { width: 150, height: 150 },
  titulo: {
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: tamanos.encabezado,
    lineHeight: 28,
    color: color.tinta,
  },
  detalle: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    lineHeight: 24,
    color: color.tintaSuave,
  },
});
