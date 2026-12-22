// 20 Ingreso.
import { ingresar, SIN_CONEXION } from '@mi-bodega/cliente';
import { useLocalSearchParams, useRouter } from 'expo-router';
import { type ComponentRef, useRef, useState } from 'react';
import { Image, Pressable, StyleSheet, Text, type TextInput, View } from 'react-native';

import tienda from '../../../docs/diseno/iconos/tienda.webp';
import { Aviso } from '../acceso/Aviso';
import { Boton, Enlace } from '../acceso/Boton';
import { Campo } from '../acceso/Campo';
import { CampoPin, LARGO_PIN } from '../acceso/CampoPin';
import { Encabezado } from '../acceso/Encabezado';
import { Fondo } from '../acceso/Fondo';
import { irSinVuelta } from '../acceso/navegacion';
import { guardarSesion, leerDispositivo } from '../acceso/sesion';
import { direccionDelServidor } from '../conexion/direccion';
import { color, conAlfa, letra, radio, tactil, tamanos } from '../diseno';

/** El mismo texto que da el servidor con `sesion_cerrada`. */
const SESION_CERRADA = 'Vuelve a entrar con tu celular y tu PIN.';

export default function Ingreso() {
  const router = useRouter();
  // Solo una marca: el texto no viaja en la dirección, porque un enlace ajeno puede traer otro.
  const { cerrada } = useLocalSearchParams<{ cerrada?: string }>();
  const [celular, setCelular] = useState('');
  const [pin, setPin] = useState('');
  const [aviso, setAviso] = useState<string | null>(cerrada === 'si' ? SESION_CERRADA : null);
  const [ayuda, setAyuda] = useState(true);
  const [enviando, setEnviando] = useState(false);
  const ocupado = useRef(false);
  const campoCelular = useRef<ComponentRef<typeof TextInput>>(null);
  const campoPin = useRef<ComponentRef<typeof TextInput>>(null);

  async function entrar() {
    if (ocupado.current) return;
    const falta = !celular.trim() ? campoCelular : pin.length < LARGO_PIN ? campoPin : null;
    if (falta) return falta.current?.focus();

    ocupado.current = true;
    setEnviando(true);
    setAviso(null);
    const fallar = (mensaje: string) => {
      ocupado.current = false;
      setEnviando(false);
      setAviso(mensaje);
    };
    try {
      const dispositivo = await leerDispositivo();
      const resultado = await ingresar(direccionDelServidor(), { celular, pin, dispositivo });
      if (resultado.estado === 'sin_conexion') return fallar(SIN_CONEXION);
      if (resultado.estado === 'rechazado') return fallar(resultado.mensaje);
      await guardarSesion(resultado.datos);
      irSinVuelta(router, '/productos');
    } catch {
      fallar('Tu celular no pudo guardar los datos. Prueba de nuevo.');
    }
  }

  return (
    <Fondo>
      <View style={estilos.formulario}>
        <Encabezado titulo="Ingresar" />
        <View style={estilos.saludo}>
          <View style={estilos.sombra}>
            <Image source={tienda} resizeMode="contain" style={estilos.tienda} />
          </View>
          <Text style={estilos.hola} accessibilityRole="header">
            Hola de nuevo
          </Text>
        </View>
        <Campo
          ref={campoCelular}
          rotulo="Tu celular"
          prefijo="+51"
          value={celular}
          onChangeText={setCelular}
          keyboardType="phone-pad"
        />
        <CampoPin ref={campoPin} rotulo="Tu PIN" valor={pin} alCambiar={setPin} />
        {aviso ? <Aviso texto={aviso} /> : null}
        <View style={estilos.olvido}>
          <Pressable
            onPress={() => setAyuda(!ayuda)}
            accessibilityRole="button"
            accessibilityLabel="¿Olvidaste tu PIN?"
            accessibilityState={{ expanded: ayuda }}
            style={estilos.pregunta}
          >
            <Text style={estilos.textoPregunta}>¿Olvidaste tu PIN?</Text>
          </Pressable>
          {ayuda ? (
            <Text style={estilos.respuesta}>
              Escríbenos por WhatsApp desde tu número registrado y te enviaremos un PIN nuevo.
            </Text>
          ) : null}
        </View>
      </View>

      <View style={estilos.abajo}>
        <Boton texto="Ingresar" alTocar={() => void entrar()} ocupado={enviando} />
        <View style={estilos.enlace}>
          <Enlace texto="Crear mi bodega" alTocar={() => router.replace('/registro')} />
        </View>
      </View>
    </Fondo>
  );
}

const estilos = StyleSheet.create({
  formulario: { gap: 15 },
  saludo: { alignItems: 'center', gap: 8, paddingTop: 12, paddingBottom: 4 },
  tienda: { width: 112, height: 112 },
  sombra: {
    filter: `drop-shadow(0px 12px 12px ${conAlfa(color.tinta, 0.18)})`,
  },
  hola: { fontFamily: letra.negrita, fontSize: 25, color: color.tinta },
  olvido: {
    paddingVertical: 4,
    paddingHorizontal: 16,
    borderRadius: radio.tarjeta,
    borderWidth: 1,
    borderColor: color.tarjetaBorde,
    backgroundColor: color.tarjeta,
    boxShadow: `0px 8px 22px ${conAlfa(color.tinta, 0.08)}`,
  },
  pregunta: { minHeight: tactil.minimo, justifyContent: 'center' },
  textoPregunta: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.verde },
  respuesta: {
    paddingBottom: 14,
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 21,
    color: color.tintaSuave,
  },
  abajo: { marginTop: 'auto', paddingTop: 16, paddingBottom: 10, gap: 12 },
  enlace: { marginTop: -4 },
});
