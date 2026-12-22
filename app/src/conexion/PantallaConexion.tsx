import { consultarSalud, mensajes, type Conexion } from '@mi-bodega/cliente';
import { LinearGradient } from 'expo-linear-gradient';
import { useCallback, useEffect, useState } from 'react';
import {
  ActivityIndicator,
  Pressable,
  ScrollView,
  StyleSheet,
  Text,
  useWindowDimensions,
  View,
} from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';

import { color, conAlfa, degradado, espacio, letra, lineal, radio, tactil, tamanos } from '../diseno';
import { direccionDelServidor } from './direccion';
import { Icono } from './Iconos';

const marcas = {
  conectado: { icono: 'bien', trazo: color.verde, fondo: color.verdeSuave },
  sin_base: { icono: 'aviso', trazo: color.ambar, fondo: color.ambarSuave },
  sin_conexion: { icono: 'mal', trazo: color.rojo, fondo: color.rojoSuave },
} as const;

export function PantallaConexion() {
  const direccion = direccionDelServidor();
  const { width, height } = useWindowDimensions();
  // `null` mientras se consulta.
  const [conexion, setConexion] = useState<Conexion | null>(null);

  const consultar = useCallback(() => {
    void consultarSalud(direccion).then(setConexion);
  }, [direccion]);

  useEffect(consultar, [consultar]);

  const probar = () => {
    setConexion(null);
    consultar();
  };

  const marca = conexion && marcas[conexion.estado];
  const version = conexion && 'version' in conexion ? conexion.version : '—';

  return (
    <LinearGradient {...lineal(degradado.fondo, width, height)} style={estilos.fondo}>
      <SafeAreaView style={estilos.fondo}>
        <ScrollView contentContainerStyle={estilos.contenido}>
          <View style={estilos.sello}>
            <Icono nombre="escaner" tamano={27} color={color.verde} grosor={2} />
          </View>
          <Text style={estilos.titulo} accessibilityRole="header">
            <Text style={estilos.tituloVerde}>Tu bodega,</Text>
            {'\n'}en tu celular
          </Text>

          <View style={estilos.tarjeta} accessibilityLiveRegion="polite">
            {marca ? (
              <View style={[estilos.marca, { backgroundColor: marca.fondo }]}>
                <Icono nombre={marca.icono} tamano={24} color={marca.trazo} grosor={2.4} />
              </View>
            ) : (
              <ActivityIndicator size="large" color={color.verde} style={estilos.marca} />
            )}
            <Text style={estilos.estado}>
              {conexion ? mensajes[conexion.estado] : 'Conectando con el servidor…'}
            </Text>
          </View>

          <Text style={estilos.detalle}>
            Versión {version}
            {'\n'}
            {direccion}
          </Text>

          <Pressable
            onPress={probar}
            disabled={!conexion}
            accessibilityRole="button"
            accessibilityLabel="Probar de nuevo"
            accessibilityState={{ disabled: !conexion }}
            style={({ pressed }) => [estilos.boton, (pressed || !conexion) && estilos.apagado]}
          >
            <LinearGradient {...lineal(degradado.boton, 220, tactil.boton)} style={estilos.relleno}>
              <Text style={estilos.textoBoton}>Probar de nuevo</Text>
              <View style={estilos.circulo}>
                <Icono nombre="flecha" tamano={20} color={color.verde} grosor={2.2} />
              </View>
            </LinearGradient>
          </Pressable>
        </ScrollView>
      </SafeAreaView>
    </LinearGradient>
  );
}

const estilos = StyleSheet.create({
  fondo: { flex: 1 },
  contenido: { paddingTop: 26, paddingHorizontal: espacio.margen, paddingBottom: espacio.margen, gap: espacio.entre },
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
    marginBottom: espacio.entre,
    fontFamily: letra.negrita,
    fontSize: 39,
    lineHeight: 44,
    letterSpacing: -0.5,
    color: color.tinta,
  },
  tituloVerde: { color: color.verde },
  tarjeta: {
    padding: espacio.interno,
    flexDirection: 'row',
    alignItems: 'center',
    gap: espacio.entre,
    minHeight: 80,
    borderRadius: radio.tarjeta,
    borderWidth: 1,
    borderColor: color.tarjetaBorde,
    backgroundColor: color.tarjeta,
    boxShadow: `0px 8px 22px ${conAlfa(color.tinta, 0.08)}`,
  },
  marca: { width: 44, height: 44, borderRadius: 22, alignItems: 'center', justifyContent: 'center' },
  estado: { flex: 1, fontFamily: letra.semi, fontSize: tamanos.subtitulo, color: color.tinta },
  detalle: { fontFamily: letra.normal, fontSize: tamanos.detalle, lineHeight: 21, color: color.tintaSuave },
  boton: {
    alignSelf: 'flex-start',
    marginTop: 4,
    borderRadius: radio.boton,
    boxShadow: `0px 10px 22px ${conAlfa(degradado.boton.colores[1]!, 0.28)}`,
  },
  apagado: { opacity: 0.7 },
  relleno: {
    minHeight: tactil.boton,
    minWidth: 220,
    paddingVertical: 8,
    paddingRight: 8,
    paddingLeft: 24,
    borderRadius: radio.boton,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: 16,
  },
  textoBoton: { fontFamily: letra.semi, fontSize: tamanos.subtitulo, color: color.blanco },
  circulo: {
    width: 40,
    height: 40,
    borderRadius: 20,
    backgroundColor: color.blanco,
    alignItems: 'center',
    justifyContent: 'center',
  },
});
