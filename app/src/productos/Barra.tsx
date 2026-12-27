import { LinearGradient } from 'expo-linear-gradient';
import { useRouter } from 'expo-router';
import { Pressable, StyleSheet, Text, View } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { Icono, type NombreDeIcono } from '../acceso/Iconos';
import { color, conAlfa, degradado, letra, lineal, tamanos } from '../diseno';

type Seccion = {
  ruta: '/inicio' | '/productos' | '/fiados' | '/resumen';
  icono: NombreDeIcono;
  texto: string;
};

const ANTES: Seccion[] = [
  { ruta: '/inicio', icono: 'inicio', texto: 'Inicio' },
  { ruta: '/productos', icono: 'productos', texto: 'Productos' },
];
const FIADOS: Seccion = { ruta: '/fiados', icono: 'cuaderno', texto: 'Fiados' };
const RESUMEN: Seccion = { ruta: '/resumen', icono: 'grafico', texto: 'Resumen' };

/** La barra de abajo de «Inicio», las listas y los detalles. «Escanear» va al medio. */
export function Barra({
  en = 'productos',
  regresa = en !== 'inicio',
}: {
  en?: 'inicio' | 'productos' | 'fiados' | 'resumen';
  /** Tocar vuelve o reemplaza, sin abrir encima. «Avisos» marca «Inicio» y regresa. */
  regresa?: boolean;
}) {
  const router = useRouter();
  const { bottom } = useSafeAreaInsets();
  const activa = `/${en}`;
  const punto = ({ ruta, icono, texto }: Seccion) => (
    <Punto
      key={ruta}
      icono={icono}
      texto={texto}
      activo={ruta === activa}
      // Desde «Inicio» se entra encima, para que «atrás» vuelva a él; lo demás regresa.
      alTocar={() => (regresa ? router.dismissTo(ruta) : router.navigate(ruta))}
    />
  );
  return (
    <View style={[estilos.barra, { height: 82 + bottom, paddingBottom: bottom }]}>
      {ANTES.map(punto)}
      <Pressable
        // `navigate`: tocar dos veces no abre dos pantallas.
        onPress={() => router.navigate('/escanear')}
        accessibilityRole="button"
        accessibilityLabel="Escanear"
        style={({ pressed }) => [estilos.escanear, pressed && estilos.apagado]}
      >
        <LinearGradient {...lineal(degradado.boton, 58, 58)} style={estilos.relleno}>
          <Icono nombre="escaner" tamano={29} color={color.blanco} grosor={2} />
        </LinearGradient>
      </Pressable>
      {punto(FIADOS)}
      {punto(RESUMEN)}
    </View>
  );
}

function Punto({
  icono,
  texto,
  activo = false,
  alTocar,
}: {
  icono: Seccion['icono'];
  texto: string;
  activo?: boolean;
  alTocar: () => void;
}) {
  const tinte = activo ? color.verde : color.tintaSuave;
  return (
    <Pressable
      onPress={alTocar}
      accessibilityRole="button"
      accessibilityLabel={texto}
      accessibilityState={{ selected: activo }}
      style={({ pressed }) => [estilos.punto, pressed && estilos.apagado]}
    >
      <Icono nombre={icono} tamano={24} color={tinte} grosor={activo ? 2.2 : 1.8} />
      <Text style={[estilos.texto, activo && estilos.textoActivo]}>{texto}</Text>
    </Pressable>
  );
}

const estilos = StyleSheet.create({
  barra: {
    // Lo de arriba sigue por detrás de las esquinas redondas.
    marginTop: -28,
    paddingHorizontal: 6,
    borderTopLeftRadius: 28,
    borderTopRightRadius: 28,
    backgroundColor: color.blanco,
    boxShadow: `0px -8px 24px ${conAlfa(color.tinta, 0.09)}`,
    flexDirection: 'row',
    alignItems: 'flex-start',
  },
  punto: {
    flex: 1,
    minHeight: 56,
    marginTop: 11,
    alignItems: 'center',
    justifyContent: 'center',
    gap: 4,
  },
  escanear: {
    width: 68,
    height: 68,
    marginTop: -10,
    padding: 5,
    borderRadius: 34,
    backgroundColor: color.blanco,
    boxShadow: `0px 10px 22px ${conAlfa(degradado.boton.colores[1]!, 0.35)}`,
  },
  relleno: { flex: 1, borderRadius: 29, alignItems: 'center', justifyContent: 'center' },
  apagado: { opacity: 0.7 },
  texto: { fontFamily: letra.media, fontSize: tamanos.detalle, color: color.tintaSuave },
  textoActivo: { fontFamily: letra.semi, color: color.verde },
});
