// 18 Ajustes. Abre sin internet: solo «Salir» llama al servidor.
import { salir, SIN_CONEXION } from '@mi-bodega/cliente';
import { LinearGradient } from 'expo-linear-gradient';
import { useFocusEffect, useRouter } from 'expo-router';
import { type ReactNode, useCallback, useRef, useState } from 'react';
import { ActivityIndicator, Image, Pressable, StyleSheet, Text, View } from 'react-native';

import tienda from '../../../docs/diseno/iconos/tienda.webp';
import { Aviso } from '../acceso/Aviso';
import { Encabezado } from '../acceso/Encabezado';
import { Fondo } from '../acceso/Fondo';
import { Icono } from '../acceso/Iconos';
import {
  cerradaPorElServidor,
  irSinVuelta,
  NO_PUDO_CERRAR,
  tomarPinCambiado,
  useSesion,
} from '../acceso/navegacion';
import { olvidarSesion } from '../acceso/sesion';
import { estiloTarjeta, Marco } from '../acceso/Tarjeta';
import { direccionDelServidor } from '../conexion/direccion';
import { color, degradado, letra, lineal, tamanos } from '../diseno';

export default function Ajustes() {
  const router = useRouter();
  const sesion = useSesion();
  const [aviso, setAviso] = useState<{ texto: string; bueno?: boolean } | null>(null);
  const [saliendo, setSaliendo] = useState(false);
  const ocupado = useRef(false);

  useFocusEffect(
    useCallback(() => {
      setAviso(tomarPinCambiado() ? { texto: 'Listo. Tu PIN cambió.', bueno: true } : null);
    }, []),
  );

  async function cerrar(token: string) {
    if (ocupado.current) return;
    ocupado.current = true;
    setSaliendo(true);
    setAviso(null);
    const fallar = (texto: string | null) => {
      ocupado.current = false;
      setSaliendo(false);
      setAviso(texto ? { texto } : null);
    };

    const resultado = await salir(direccionDelServidor(), token);
    if (resultado.estado === 'sin_conexion') return fallar(SIN_CONEXION);
    if (resultado.estado === 'rechazado' && resultado.codigo !== 'sesion_cerrada') {
      return fallar(resultado.mensaje);
    }
    const cierre =
      resultado.estado === 'listo'
        ? await olvidarSesion(token)
        : await cerradaPorElServidor(router, token);
    if (cierre === 'fallo') return fallar(NO_PUDO_CERRAR);
    if (cierre === 'otra') return fallar(null);
    if (resultado.estado === 'listo') irSinVuelta(router, '/');
  }

  return (
    <Fondo>
      <View style={estilos.contenido}>
        <Encabezado titulo="Ajustes" />
        {sesion ? (
          <>
            <LinearGradient {...lineal(degradado.destacado, 350, 140)} style={estilos.nube}>
              <View style={estilos.cabeza}>
                <View style={estilos.circulo}>
                  <Icono nombre="nube" tamano={26} color={color.verde} grosor={1.9} />
                </View>
                <Text style={estilos.guardados} accessibilityRole="header">
                  Tus datos están guardados en internet
                </Text>
              </View>
              <Text style={estilos.entra}>
                Si pierdes o cambias tu celular, entra con tu número y tu PIN.
              </Text>
            </LinearGradient>

            <View style={estilos.filas}>
              <View style={estilos.fila} accessible>
                <Marco lado={44}>
                  <Image source={tienda} resizeMode="contain" style={estilos.tienda} />
                </Marco>
                <Textos titulo={sesion.bodega.nombre} detalle="Nombre de tu bodega" />
              </View>
              <Fila
                icono="candado"
                titulo="Cambiar mi PIN"
                detalle="Te pedirá el PIN de ahora"
                alTocar={() => router.push('/cambiar-pin')}
              >
                <Icono nombre="adelante" tamano={20} color={color.tinta} grosor={1.9} />
              </Fila>
              <Fila
                icono="salida"
                titulo="Salir"
                detalle="Para volver necesitas tu celular y tu PIN"
                alTocar={() => void cerrar(sesion.token)}
                ocupado={saliendo}
              >
                {saliendo ? <ActivityIndicator color={color.verde} /> : null}
              </Fila>
            </View>

            <Text style={estilos.clave}>
              La app se abre sin pedir tu PIN. Ponle clave a la pantalla de tu celular.
            </Text>
          </>
        ) : (
          <ActivityIndicator size="large" color={color.verde} accessibilityLabel="Cargando" />
        )}
      </View>

      {aviso ? (
        <View style={estilos.abajo}>
          <Aviso {...aviso} />
        </View>
      ) : null}
    </Fondo>
  );
}

function Textos({ titulo, detalle }: { titulo: string; detalle: string }) {
  return (
    <View style={estilos.textos}>
      <Text style={estilos.titulo}>{titulo}</Text>
      <Text style={estilos.detalle} textBreakStrategy="balanced">
        {detalle}
      </Text>
    </View>
  );
}

function Fila({
  icono,
  titulo,
  detalle,
  alTocar,
  ocupado = false,
  children,
}: {
  icono: 'candado' | 'salida';
  titulo: string;
  detalle: string;
  alTocar: () => void;
  ocupado?: boolean;
  children: ReactNode;
}) {
  return (
    <Pressable
      onPress={alTocar}
      disabled={ocupado}
      accessibilityRole="button"
      accessibilityLabel={titulo}
      accessibilityHint={detalle}
      accessibilityState={{ disabled: ocupado, busy: ocupado }}
      style={({ pressed }) => [estilos.fila, (pressed || ocupado) && estilos.apagado]}
    >
      <Marco lado={44} esquina={14}>
        <Icono nombre={icono} tamano={23} color={color.verde} grosor={1.9} />
      </Marco>
      <Textos titulo={titulo} detalle={detalle} />
      {children}
    </Pressable>
  );
}

const estilos = StyleSheet.create({
  contenido: { gap: 14, paddingBottom: 20 },
  nube: {
    padding: 18,
    gap: 12,
    borderRadius: 24,
    borderWidth: 1,
    borderColor: color.blanco,
  },
  cabeza: { flexDirection: 'row', alignItems: 'center', gap: 12 },
  circulo: {
    width: 50,
    height: 50,
    borderRadius: 25,
    backgroundColor: color.tarjeta,
    alignItems: 'center',
    justifyContent: 'center',
  },
  guardados: {
    flex: 1,
    fontFamily: letra.semi,
    fontSize: 18,
    lineHeight: 24,
    color: color.tinta,
  },
  entra: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tinta,
  },
  filas: { ...estiloTarjeta, paddingVertical: 6, paddingHorizontal: 12 },
  fila: {
    minHeight: 62,
    paddingVertical: 8,
    paddingHorizontal: 6,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 14,
  },
  apagado: { opacity: 0.7 },
  tienda: { width: 30, height: 30 },
  textos: { flex: 1 },
  titulo: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.tinta },
  detalle: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 19,
    color: color.tintaSuave,
  },
  clave: {
    paddingHorizontal: 6,
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  abajo: { marginTop: 'auto', paddingBottom: 20 },
});
