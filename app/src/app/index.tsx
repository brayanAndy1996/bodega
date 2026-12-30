// 01b Bienvenida. Con la sesión guardada se entra directo a «Inicio». Si hay algo que decir de las ventas
// de este celular, va en lugar del dibujo (01c, spec 014).
import { Redirect, useRouter } from 'expo-router';
import { ActivityIndicator, Image, StyleSheet, Text, useWindowDimensions, View } from 'react-native';

import baguette from '../../../docs/diseno/iconos/baguette.webp';
import canasta from '../../../docs/diseno/iconos/canasta.webp';
import hoja from '../../../docs/diseno/iconos/hoja.webp';
import jugo from '../../../docs/diseno/iconos/jugo.webp';
import lata from '../../../docs/diseno/iconos/lata.webp';
import leche from '../../../docs/diseno/iconos/leche.webp';
import lechuga from '../../../docs/diseno/iconos/lechuga.webp';
import platano from '../../../docs/diseno/iconos/platano.webp';
import tomate from '../../../docs/diseno/iconos/tomate.webp';
import { Boton, Enlace } from '../acceso/Boton';
import { Fondo } from '../acceso/Fondo';
import { Icono } from '../acceso/Iconos';
import { useHaySesion } from '../acceso/useHaySesion';
import { color, conAlfa, espacio, letra, tamanos } from '../diseno';
import { useVentasDelCelular, VentasDelCelular } from '../ventas/VentasDelCelular';

const sombra = (y: number, alfa: number) =>
  ({ filter: `drop-shadow(0px ${y}px ${y}px ${conAlfa(color.tinta, alfa)})` }) as const;

// Posiciones del diseño a 390 de ancho: [imagen, lado, izquierda, arriba, giro].
const DIBUJO = [
  { imagen: hoja, lado: 74, x: 6, y: 4, giro: -24, opacidad: 0.9 },
  { imagen: hoja, lado: 54, x: 390 - 14 - 54, y: 26, giro: 38, opacidad: 0.85 },
  { imagen: baguette, lado: 150, x: 196, y: 6, giro: -32 },
  { imagen: lechuga, lado: 132, x: 50, y: 38, giro: -14 },
  { imagen: jugo, lado: 112, x: 172, y: 30, giro: 6 },
  { imagen: leche, lado: 112, x: 112, y: 52, giro: -5 },
  { imagen: lata, lado: 104, x: 222, y: 72, giro: 10 },
  { imagen: canasta, lado: 236, x: 77, y: 74, giro: 0, sombra: sombra(18, 0.22) },
  { imagen: tomate, lado: 84, x: 34, y: 232, giro: 0, sombra: sombra(8, 0.2) },
  { imagen: platano, lado: 92, x: 268, y: 222, giro: 0, sombra: sombra(8, 0.2) },
];

function Dibujo() {
  const { width, height } = useWindowDimensions();
  // En un celular chico el dibujo se achica entero.
  const escala = Math.min(1, width / 390, height / 844);
  return (
    <View
      style={{ width: 390 * escala, height: 340 * escala, alignSelf: 'center' }}
      accessibilityElementsHidden
      importantForAccessibility="no-hide-descendants"
    >
      {DIBUJO.map((d, i) => (
        // La sombra va en el marco: en la propia imagen se recorta en cuadrado.
        <View
          key={i}
          style={[
            {
              position: 'absolute',
              width: d.lado * escala,
              height: d.lado * escala,
              left: d.x * escala,
              top: d.y * escala,
              opacity: d.opacidad ?? 1,
              transform: [{ rotate: `${d.giro}deg` }],
            },
            d.sombra,
          ]}
        >
          <Image source={d.imagen} resizeMode="contain" style={estilos.llena} />
        </View>
      ))}
    </View>
  );
}

export default function Bienvenida() {
  const router = useRouter();
  const { width } = useWindowDimensions();
  const hay = useHaySesion();
  const ventas = useVentasDelCelular(hay !== null && hay !== 'si');

  if (hay === 'si') return <Redirect href="/inicio" />;

  return (
    <Fondo>
      {hay === null ? (
        <ActivityIndicator
          size="large"
          color={color.verde}
          style={estilos.cargando}
          accessibilityLabel="Cargando"
        />
      ) : (
        <>
          <View style={estilos.arriba}>
            <View style={estilos.sello}>
              <Icono nombre="escaner" tamano={27} color={color.verde} grosor={2} />
            </View>
            <Text style={estilos.titulo} accessibilityRole="header">
              <Text style={estilos.tituloVerde}>Tu bodega,</Text>
              {'\n'}en tu celular
            </Text>
            <Text style={estilos.bajada}>
              Escanea, vende y lleva la cuenta de tu stock y tus fiados.
            </Text>
            <View style={estilos.acciones}>
              <Boton texto="Empezar" alTocar={() => router.push('/registro')} anchoMinimo={width < 390 ? 160 : 178} />
              <Enlace texto="Ya tengo cuenta" alTocar={() => router.push('/ingreso')} />
            </View>
            <View style={estilos.conCodigo}>
              <Enlace texto="Tengo un código" alTocar={() => router.push('/crear-pin')} />
            </View>
          </View>

          {ventas ? (
            <View style={estilos.ventas}>
              <VentasDelCelular {...ventas} />
            </View>
          ) : (
            <>
              <View style={estilos.huecoArriba} />
              <Dibujo />
              <View style={estilos.huecoAbajo} />
            </>
          )}

          <View style={estilos.promesa}>
            <Icono nombre="bien" tamano={21} color={color.verde} grosor={2.4} />
            <Text style={estilos.textoPromesa}>Vende aunque se vaya el internet</Text>
          </View>
        </>
      )}
    </Fondo>
  );
}

const estilos = StyleSheet.create({
  cargando: { flex: 1 },
  llena: { width: '100%', height: '100%' },
  arriba: { gap: espacio.entre },
  sello: {
    width: 56,
    height: 56,
    borderRadius: 28,
    backgroundColor: color.tarjeta,
    alignItems: 'center',
    justifyContent: 'center',
  },
  titulo: {
    marginTop: 14,
    fontFamily: letra.negrita,
    fontSize: 39,
    lineHeight: 44,
    letterSpacing: -0.5,
    color: color.tinta,
  },
  tituloVerde: { color: color.verde },
  bajada: {
    maxWidth: 300,
    fontFamily: letra.normal,
    fontSize: tamanos.subtitulo,
    lineHeight: 25.5,
    color: color.tintaSuave,
  },
  acciones: {
    flexDirection: 'row',
    flexWrap: 'wrap',
    alignItems: 'center',
    columnGap: 14,
    rowGap: 4,
    marginTop: 4,
  },
  conCodigo: { alignSelf: 'flex-start', paddingHorizontal: 24 },
  // Lo que sobra queda debajo: la promesa sigue al final.
  ventas: { flexGrow: 1, marginTop: espacio.interno, paddingBottom: espacio.entre, gap: espacio.entre },
  // Reparten el alto que sobra como en el diseño: 66 sobre el dibujo y 30 debajo.
  huecoArriba: { flexGrow: 66, minHeight: 8 },
  huecoAbajo: { flexGrow: 30, minHeight: 8 },
  promesa: {
    minHeight: 56,
    marginBottom: espacio.margen,
    paddingVertical: 10,
    paddingHorizontal: espacio.entre,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'center',
    gap: 10,
    borderRadius: 26,
    borderWidth: 1,
    borderColor: color.tarjetaBorde,
    backgroundColor: color.tarjeta,
    boxShadow: `0px 8px 22px ${conAlfa(color.tinta, 0.08)}`,
  },
  textoPromesa: { flexShrink: 1, fontFamily: letra.media, fontSize: 15, color: color.tinta },
});
