// 44 Crear mi PIN nuevo (spec 021). El código y los PIN viven solo en el estado de esta pantalla.
import { crearPinConCodigo } from '@mi-bodega/cliente';
import { useFocusEffect, useRouter } from 'expo-router';
import { type ComponentRef, useCallback, useEffect, useRef, useState } from 'react';
import { AppState, StyleSheet, Text, type TextInput, View } from 'react-native';

import { Aviso } from '../acceso/Aviso';
import { useAyuda } from '../acceso/ayuda';
import { Boton, BotonDeAviso } from '../acceso/Boton';
import { Campo, CampoCelular } from '../acceso/Campo';
import { CampoPin, LARGO_PIN } from '../acceso/CampoPin';
import { agruparCodigo, leerCodigo } from '../acceso/codigo';
import { useBajo } from '../acceso/DatosCelular';
import { Encabezado } from '../acceso/Encabezado';
import { avisoDe } from '../acceso/espera';
import { Fondo } from '../acceso/Fondo';
import { modeloDelCelular } from '../acceso/modelo';
import { irAInicio } from '../acceso/navegacion';
import { esDueno } from '../acceso/rol';
import { descartarSesion, guardarSesion, leerDispositivo, leerSesion } from '../acceso/sesion';
import { direccionDelServidor } from '../conexion/direccion';
import { color, letra, tamanos } from '../diseno';
import { Destacado, NotaSinInternet } from '../productos/Destacado';

/** Sin respuesta no se sabe si el código se llegó a usar. */
const SIN_RESPUESTA =
  'No hay conexión con el servidor. Prueba de nuevo. Si dice que el código no sirve, tu PIN ya cambió: entra con el nuevo.';

type QuePaso = { texto: string; pedirOtro?: boolean };

export default function CrearPin() {
  const router = useRouter();
  const bajo = useBajo();
  const sinInternet = useAyuda().estado === 'sin_internet';
  const [celular, setCelular] = useState('');
  const [codigo, setCodigo] = useState('');
  const [nuevo, setNuevo] = useState('');
  const [repetido, setRepetido] = useState('');
  const [aviso, setAviso] = useState<QuePaso | null>(null);
  // Sube con cada aviso: en un celular bajo quedaría a medias debajo de lo que se ve.
  const [avisos, setAvisos] = useState(0);
  const [enviando, setEnviando] = useState(false);
  const ocupado = useRef(false);
  const campoCelular = useRef<ComponentRef<typeof TextInput>>(null);
  const campoCodigo = useRef<ComponentRef<typeof TextInput>>(null);
  const campoNuevo = useRef<ComponentRef<typeof TextInput>>(null);
  const campoRepetido = useRef<ComponentRef<typeof TextInput>>(null);

  const avisar = (que: QuePaso) => {
    setAviso(que);
    setAvisos((n) => n + 1);
  };

  const borrarLosPin = useCallback(() => {
    setNuevo('');
    setRepetido('');
  }, []);

  // Sube cuando la pantalla deja de verse: ahí se olvida todo, también si queda debajo de otra.
  const salidas = useRef(0);
  useFocusEffect(
    useCallback(
      () => () => {
        salidas.current += 1;
        setCelular('');
        setCodigo('');
        borrarLosPin();
        setAviso(null);
      },
      [borrarLosPin],
    ),
  );

  // Quien va a WhatsApp por el código no lo pierde; los PIN, sí. `inactive` (una llamada, las
  // notificaciones) no cuenta.
  useEffect(() => {
    const oyente = AppState.addEventListener('change', (estado) => {
      if (estado === 'background') borrarLosPin();
    });
    return () => oyente.remove();
  }, [borrarLosPin]);

  async function crear() {
    if (ocupado.current) return;
    if (!celular.trim()) return campoCelular.current?.focus();
    if (!codigo.trim()) return campoCodigo.current?.focus();
    const doce = leerCodigo(codigo);
    if (!doce) return avisar({ texto: 'El código tiene 12 números.' });
    if (nuevo.length < LARGO_PIN) return campoNuevo.current?.focus();
    if (repetido.length < LARGO_PIN) return campoRepetido.current?.focus();
    if (nuevo !== repetido) return avisar({ texto: 'Los dos PIN nuevos no son iguales.' });

    ocupado.current = true;
    setEnviando(true);
    setAviso(null);
    const salida = salidas.current;
    const terminar = () => {
      ocupado.current = false;
      setEnviando(false);
    };
    const fallar = (que: QuePaso) => {
      terminar();
      if (salidas.current === salida) avisar(que);
    };
    try {
      const dispositivo = await leerDispositivo();
      const modelo = modeloDelCelular();
      // Desde «Cambiar mi PIN» hay una abierta: la nueva la reemplaza.
      const antes = (await leerSesion())?.token;
      const resultado = await crearPinConCodigo(direccionDelServidor(), {
        celular,
        codigo: doce,
        nuevo,
        dispositivo,
        ...(modelo ? { modelo } : {}),
      });
      if (resultado.estado === 'sin_conexion') return fallar({ texto: SIN_RESPUESTA });
      if (resultado.estado === 'rechazado') {
        // La base pudo guardar el cambio sin alcanzar a responder.
        if (resultado.codigo === 'no_disponible') return fallar({ texto: SIN_RESPUESTA });
        return fallar({
          texto: avisoDe(resultado),
          pedirOtro: resultado.codigo === 'codigo_de_pin_errado',
        });
      }
      const { token, restablecido } = resultado.datos;
      // Llegó tarde: se dejó la pantalla y ya se entró por otro lado.
      if (salidas.current !== salida) {
        const ahora = (await leerSesion())?.token;
        if (ahora && ahora !== antes) {
          // Esa sesión no se usará.
          descartarSesion(token);
          return terminar();
        }
      }
      await guardarSesion(resultado.datos, celular);
      // A un vendedor el código se lo dio su dueño, no el administrador.
      irAInicio(router, esDueno(resultado.datos) ? { restablecido } : { valeSuPin: true });
    } catch {
      fallar({ texto: 'Tu celular no pudo guardar los datos. Prueba de nuevo.' });
    }
  }

  return (
    <Fondo bajarSi={avisos}>
      <View
        style={[
          estilos.formulario,
          (bajo || aviso) && estilos.junto,
          aviso?.pedirOtro && estilos.masJunto,
        ]}
      >
        <Encabezado titulo="Crear mi PIN nuevo" />
        {sinInternet ? (
          <NotaSinInternet texto="Necesitas internet para crear tu PIN." compacta={bajo} />
        ) : null}
        <CampoCelular ref={campoCelular} valor={celular} alCambiar={setCelular} />
        <View style={estilos.conAyuda}>
          {/* Sin `maxLength`: Android cortaría el mensaje pegado. */}
          <Campo
            ref={campoCodigo}
            rotulo="El código que te dieron"
            value={codigo}
            onChangeText={(texto) => setCodigo((antes) => agruparCodigo(antes, texto))}
            keyboardType="number-pad"
            autoComplete="off"
          />
          <Text style={estilos.ayuda}>Puedes pegar el mensaje entero.</Text>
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
        <Destacado fija style={estilos.nota}>
          <Text style={estilos.textoNota}>
            Se cerrará tu cuenta en tus otros celulares. Nunca te llamaremos para pedirte este
            código.
          </Text>
        </Destacado>
        {aviso ? (
          <Aviso texto={aviso.texto}>
            {aviso.pedirOtro ? (
              <View style={estilos.pedirOtro}>
                <BotonDeAviso
                  rojo
                  texto="Pedir otro código"
                  alTocar={() => router.dismissTo('/pin-olvidado')}
                />
              </View>
            ) : null}
          </Aviso>
        ) : null}
        <Boton
          texto="Crear mi PIN"
          alTocar={() => void crear()}
          ocupado={enviando}
          apagado={sinInternet}
        />
      </View>
    </Fondo>
  );
}

const estilos = StyleSheet.create({
  formulario: { gap: 14, paddingBottom: 20 },
  junto: { gap: 12 },
  masJunto: { gap: 10 },
  conAyuda: { gap: 5 },
  ayuda: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  nota: { paddingVertical: 12, paddingHorizontal: 16 },
  textoNota: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tinta,
  },
  pedirOtro: { marginTop: 4 },
});
