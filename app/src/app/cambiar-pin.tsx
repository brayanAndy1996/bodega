// 22 Cambiar mi PIN.
import { cambiarPin } from '@mi-bodega/cliente';
import { useNavigation, useRouter } from 'expo-router';
import { type ComponentRef, useRef, useState } from 'react';
import { StyleSheet, Text, type TextInput, View } from 'react-native';

import { Aviso } from '../acceso/Aviso';
import { Boton } from '../acceso/Boton';
import { CampoPin, LARGO_PIN } from '../acceso/CampoPin';
import { Encabezado } from '../acceso/Encabezado';
import { avisoDe } from '../acceso/espera';
import { Fondo } from '../acceso/Fondo';
import {
  cerradaPorElServidor,
  dejarAvisoDelPin,
  NO_PUDO_CERRAR,
  useSesion,
} from '../acceso/navegacion';
import { Olvido } from '../acceso/Olvido';
import { NotaDelCelular } from '../acceso/Tarjeta';
import { direccionDelServidor } from '../conexion/direccion';
import { color, letra, tamanos } from '../diseno';
import { NotaSinInternet } from '../productos/Destacado';
import { useSinInternet } from '../productos/useSinInternet';

/** Sin respuesta no se sabe si el PIN llegó a cambiar. */
const SIN_RESPUESTA =
  'No hay conexión con el servidor. Si al probar de nuevo dice que ese no es tu PIN de ahora, tu PIN ya cambió: usa el nuevo.';

export default function CambiarPin() {
  const router = useRouter();
  const navegacion = useNavigation();
  const sesion = useSesion();
  const sinInternet = useSinInternet();
  const [actual, setActual] = useState('');
  const [nuevo, setNuevo] = useState('');
  const [repetido, setRepetido] = useState('');
  const [aviso, setAviso] = useState<string | null>(null);
  const [enviando, setEnviando] = useState(false);
  const ocupado = useRef(false);
  const campoActual = useRef<ComponentRef<typeof TextInput>>(null);
  const campoNuevo = useRef<ComponentRef<typeof TextInput>>(null);
  const campoRepetido = useRef<ComponentRef<typeof TextInput>>(null);

  async function cambiar() {
    if (ocupado.current || !sesion) return;
    const falta =
      actual.length < LARGO_PIN
        ? campoActual
        : nuevo.length < LARGO_PIN
          ? campoNuevo
          : repetido.length < LARGO_PIN
            ? campoRepetido
            : null;
    if (falta) return falta.current?.focus();
    if (nuevo !== repetido) return setAviso('Los dos PIN nuevos no son iguales.');

    ocupado.current = true;
    setEnviando(true);
    setAviso(null);
    const fallar = (mensaje: string | null) => {
      // Si la persona ya volvió atrás, se lo dice la pantalla que abrió.
      if (mensaje && !navegacion.isFocused()) return dejarAvisoDelPin({ texto: mensaje });
      ocupado.current = false;
      setEnviando(false);
      setAviso(mensaje);
    };

    const resultado = await cambiarPin(direccionDelServidor(), sesion.token, { actual, nuevo });
    if (resultado.estado === 'sin_conexion') return fallar(SIN_RESPUESTA);
    if (resultado.estado === 'rechazado') {
      if (resultado.codigo === 'sesion_cerrada') {
        const cierre = await cerradaPorElServidor(router, sesion.token, resultado.mensaje);
        if (cierre !== 'borrada') fallar(cierre === 'fallo' ? NO_PUDO_CERRAR : null);
        return;
      }
      if (resultado.codigo === 'pin_actual_errado') setActual('');
      // La base pudo guardar el cambio sin alcanzar a responder.
      return fallar(resultado.codigo === 'no_disponible' ? SIN_RESPUESTA : avisoDe(resultado));
    }
    dejarAvisoDelPin({ texto: 'Listo. Tu PIN cambió.', bueno: true });
    // Si la persona ya volvió atrás, no se le cambia de pantalla.
    if (!navegacion.isFocused()) return;
    if (router.canGoBack()) router.back();
    else router.replace('/ajustes');
  }

  return (
    <Fondo>
      <View style={estilos.formulario}>
        <Encabezado titulo="Cambiar mi PIN" />
        {sinInternet ? <NotaSinInternet texto="Necesitas internet para cambiar tu PIN." /> : null}
        <View style={estilos.conOlvido}>
          <CampoPin
            ref={campoActual}
            rotulo="Tu PIN de ahora"
            valor={actual}
            alCambiar={setActual}
          />
          <Olvido aLaIzquierda />
        </View>
        <View style={estilos.conAyuda}>
          <CampoPin ref={campoNuevo} rotulo="Tu PIN nuevo" valor={nuevo} alCambiar={setNuevo} />
          <Text style={estilos.ayuda}>No uses 123456, tu número ni números repetidos.</Text>
        </View>
        <CampoPin
          ref={campoRepetido}
          rotulo="Repite tu PIN nuevo"
          valor={repetido}
          alCambiar={setRepetido}
        />
        <NotaDelCelular texto="Tus otros celulares tendrán que entrar con el PIN nuevo." />
      </View>

      <View style={estilos.abajo}>
        {aviso ? <Aviso texto={aviso} /> : null}
        <Boton
          texto="Cambiar mi PIN"
          alTocar={() => void cambiar()}
          ocupado={enviando}
          apagado={sinInternet}
        />
      </View>
    </Fondo>
  );
}

const estilos = StyleSheet.create({
  formulario: { gap: 16 },
  conOlvido: { gap: 2 },
  conAyuda: { gap: 6 },
  ayuda: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  abajo: { marginTop: 'auto', paddingTop: 16, paddingBottom: 20, gap: 12 },
});
