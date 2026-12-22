// 20 Ingreso.
import { ingresar, SIN_CONEXION } from '@mi-bodega/cliente';
import { useLocalSearchParams, useRouter } from 'expo-router';
import { type ComponentRef, useRef, useState } from 'react';
import {
  Image,
  StyleSheet,
  Text,
  type TextInput,
  useWindowDimensions,
  View,
} from 'react-native';

import tienda from '../../../docs/diseno/iconos/tienda.webp';
import { Aviso } from '../acceso/Aviso';
import { Bloqueado } from '../acceso/Bloqueado';
import { Boton, Enlace } from '../acceso/Boton';
import { CampoCelular } from '../acceso/Campo';
import { CampoPin, LARGO_PIN } from '../acceso/CampoPin';
import { Encabezado } from '../acceso/Encabezado';
import { avisoDe } from '../acceso/espera';
import { Fondo } from '../acceso/Fondo';
import { irSinVuelta } from '../acceso/navegacion';
import { Olvido } from '../acceso/Olvido';
import { guardarSesion, leerDispositivo, leerPase } from '../acceso/sesion';
import { direccionDelServidor } from '../conexion/direccion';
import { color, conAlfa, letra, tamanos } from '../diseno';

/** El mismo texto que da el servidor con `sesion_cerrada`. */
const SESION_CERRADA = 'Vuelve a entrar con tu celular y tu PIN.';

export default function Ingreso() {
  const router = useRouter();
  // En un celular bajo el dibujo se achica: el botón tiene que verse.
  const bajo = useWindowDimensions().height < 750;
  // Solo una marca: el texto no viaja en la dirección, porque un enlace ajeno puede traer otro.
  const { cerrada } = useLocalSearchParams<{ cerrada?: string }>();
  const [celular, setCelular] = useState('');
  const [pin, setPin] = useState('');
  const [aviso, setAviso] = useState<string | null>(cerrada === 'si' ? SESION_CERRADA : null);
  const [bloqueo, setBloqueo] = useState<{ mensaje: string; hasta: number } | null>(null);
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
      const pase = await leerPase(celular);
      const resultado = await ingresar(direccionDelServidor(), {
        celular,
        pin,
        dispositivo,
        ...(pase ? { pase } : {}),
      });
      if (resultado.estado === 'sin_conexion') return fallar(SIN_CONEXION);
      if (resultado.estado === 'rechazado') {
        const { codigo, mensaje, esperaSegundos } = resultado;
        if (codigo !== 'demasiados_intentos' || !esperaSegundos) return fallar(avisoDe(resultado));
        ocupado.current = false;
        setEnviando(false);
        setPin('');
        return setBloqueo({ mensaje, hasta: Date.now() + esperaSegundos * 1000 });
      }
      await guardarSesion(resultado.datos, celular);
      irSinVuelta(router, '/inicio');
    } catch {
      fallar('Tu celular no pudo guardar los datos. Prueba de nuevo.');
    }
  }

  if (bloqueo) return <Bloqueado {...bloqueo} alProbar={() => setBloqueo(null)} />;

  return (
    <Fondo>
      <View style={estilos.formulario}>
        <Encabezado titulo="Ingresar" />
        <View style={[estilos.saludo, bajo && estilos.saludoBajo]}>
          <View style={estilos.sombra}>
            <Image
              source={tienda}
              resizeMode="contain"
              style={[estilos.tienda, bajo && estilos.tiendaBaja]}
            />
          </View>
          <Text style={estilos.hola} accessibilityRole="header">
            Hola de nuevo
          </Text>
        </View>
        <CampoCelular ref={campoCelular} valor={celular} alCambiar={setCelular} />
        <CampoPin ref={campoPin} rotulo="Tu PIN" valor={pin} alCambiar={setPin} />
        {aviso ? <Aviso texto={aviso} /> : null}
        <Olvido />
      </View>

      <View style={estilos.abajo}>
        <Text style={estilos.internet}>Para entrar necesitas internet.</Text>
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
  saludoBajo: { gap: 4, paddingTop: 0, paddingBottom: 0 },
  tienda: { width: 112, height: 112 },
  tiendaBaja: { width: 64, height: 64 },
  sombra: {
    filter: `drop-shadow(0px 12px 12px ${conAlfa(color.tinta, 0.18)})`,
  },
  hola: { fontFamily: letra.negrita, fontSize: 25, color: color.tinta },
  abajo: { marginTop: 'auto', paddingTop: 16, paddingBottom: 10, gap: 12 },
  internet: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    color: color.tintaSuave,
  },
  enlace: { marginTop: -4 },
});
