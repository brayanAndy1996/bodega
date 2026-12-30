// 49 «Agregar vendedor» y 50, su código (spec 023). El código y el PIN viven solo en el estado de esta
// pantalla, y se olvidan cuando deja de verse. No lee nada de la dirección.
import { agregarVendedor, type VendedorConCodigo } from '@mi-bodega/cliente';
import { randomUUID } from 'expo-crypto';
import { Stack, useFocusEffect, useNavigation, useRouter } from 'expo-router';
import { type ComponentRef, useCallback, useEffect, useRef, useState } from 'react';
import { AppState, StyleSheet, Text, type TextInput, View } from 'react-native';

import { Aviso } from '../../acceso/Aviso';
import { Boton } from '../../acceso/Boton';
import { Campo } from '../../acceso/Campo';
import { CampoPin, LARGO_PIN } from '../../acceso/CampoPin';
import { Encabezado } from '../../acceso/Encabezado';
import { avisoDe } from '../../acceso/espera';
import { Fondo } from '../../acceso/Fondo';
import { cerradaPorElServidor, NO_PUDO_CERRAR, useSesion } from '../../acceso/navegacion';
import { esDueno } from '../../acceso/rol';
import { SoloDueno } from '../../acceso/SoloDueno';
import { direccionDelServidor } from '../../conexion/direccion';
import { color, letra, tamanos } from '../../diseno';
import { NoSeAnota, useSoloVer } from '../../plan/NoSeAnota';
import { NotaSinInternet } from '../../productos/Destacado';
import { useSinVolver } from '../../productos/useEnvio';
import { Codigo } from '../../vendedores/Codigo';
import * as T from '../../vendedores/textos';
import { useVendedores } from '../../vendedores/useVendedores';

/** «900000002» y «900 000 002» son el mismo. */
const cifras = (celular: string) => celular.replace(/[^0-9]/g, '');

export default function Nuevo() {
  const sesion = useSesion();
  return sesion && !esDueno(sesion) ? (
    <SoloDueno titulo={T.AGREGAR} />
  ) : (
    <Formulario sesion={sesion} />
  );
}

function Formulario({ sesion }: { sesion: ReturnType<typeof useSesion> }) {
  const router = useRouter();
  const navegacion = useNavigation();
  const { lista, sinInternet } = useVendedores(sesion);
  const soloVer = useSoloVer();
  // El mismo en cada reintento: el servidor no lo repite.
  const [id] = useState(() => randomUUID());
  const [nombre, setNombre] = useState('');
  const [celular, setCelular] = useState('');
  const [pin, setPin] = useState('');
  const [aviso, setAviso] = useState<string | null>(null);
  const [enviando, setEnviando] = useState(false);
  const [creado, setCreado] = useState<VendedorConCodigo | null>(null);
  const ocupado = useRef(false);
  const campoNombre = useRef<ComponentRef<typeof TextInput>>(null);
  const campoCelular = useRef<ComponentRef<typeof TextInput>>(null);
  const campoPin = useRef<ComponentRef<typeof TextInput>>(null);
  /** Sube cuando la pantalla deja de verse. */
  const salidas = useRef(0);
  /** Se dejó la pantalla con el código a la vista. */
  const seFueConCodigo = useRef(false);
  const hayCodigo = useRef(false);
  useEffect(() => {
    hayCodigo.current = creado !== null;
  }, [creado]);

  useSinVolver(enviando);

  useFocusEffect(
    useCallback(() => {
      if (seFueConCodigo.current) {
        seFueConCodigo.current = false;
        router.dismissTo('/vendedores');
      }
      return () => {
        salidas.current += 1;
        seFueConCodigo.current = hayCodigo.current;
        setCreado(null);
        setPin('');
        setAviso(null);
      };
    }, [router]),
  );

  // Quien va a WhatsApp no pierde el código; el PIN, sí.
  useEffect(() => {
    const oyente = AppState.addEventListener('change', (estado) => {
      if (estado === 'background') setPin('');
    });
    return () => oyente.remove();
  }, []);

  async function crear() {
    if (ocupado.current || !sesion) return;
    if (!nombre.trim()) return campoNombre.current?.focus();
    if (!celular.trim()) return campoCelular.current?.focus();
    if (pin.length < LARGO_PIN) return campoPin.current?.focus();
    const suyo = lista?.vendedores.find(
      (v) => v.id !== id && cifras(v.celular) === cifras(celular),
    );
    if (suyo) return setAviso(T.yaEsDe(suyo.nombre));

    ocupado.current = true;
    setEnviando(true);
    setAviso(null);
    const salida = salidas.current;
    const resultado = await agregarVendedor(direccionDelServidor(), sesion.token, id, {
      nombre,
      celular,
      pin,
    });
    ocupado.current = false;
    setEnviando(false);
    if (resultado.estado === 'rechazado' && resultado.codigo === 'sesion_cerrada') {
      const cierre = await cerradaPorElServidor(router, sesion.token, resultado.mensaje);
      if (cierre === 'fallo') setAviso(NO_PUDO_CERRAR);
      return;
    }
    // Llegó tarde: el código no se muestra encima de otra pantalla.
    if (salidas.current !== salida || !navegacion.isFocused()) return;
    if (resultado.estado === 'listo') {
      setPin('');
      return setCreado(resultado.datos);
    }
    // La base pudo guardar sin alcanzar a responder.
    if (resultado.estado === 'sin_conexion' || resultado.codigo === 'no_disponible') {
      return setAviso(T.NO_SABEMOS);
    }
    if (resultado.codigo === 'pin_actual_errado') setPin('');
    setAviso(avisoDe(resultado));
  }

  if (creado) {
    return <Codigo creado={creado} alListo={() => router.dismissTo('/vendedores')} />;
  }

  return (
    <Fondo>
      <Stack.Screen options={{ gestureEnabled: !enviando }} />
      <View style={estilos.formulario}>
        <Encabezado titulo={T.AGREGAR} sinVolver={enviando} />
        {sinInternet ? <NotaSinInternet texto={T.PARA_GUARDAR} /> : null}
        <Campo
          ref={campoNombre}
          rotulo={T.NOMBRE}
          value={nombre}
          onChangeText={setNombre}
          autoCapitalize="words"
        />
        <Campo
          ref={campoCelular}
          rotulo={T.CELULAR}
          prefijo="+51"
          value={celular}
          onChangeText={setCelular}
          keyboardType="phone-pad"
        />
        <View style={estilos.conAyuda}>
          <CampoPin ref={campoPin} rotulo={T.TU_PIN} valor={pin} alCambiar={setPin} />
          <Text style={estilos.ayuda} textBreakStrategy="balanced">
            {T.TE_LO_PEDIMOS}
          </Text>
        </View>
      </View>
      <View style={estilos.abajo}>
        {aviso ? <Aviso texto={aviso} /> : null}
        <NoSeAnota />
        <Boton
          texto={T.CREAR_CODIGO}
          alTocar={() => void crear()}
          ocupado={enviando}
          apagado={sinInternet || soloVer}
        />
      </View>
    </Fondo>
  );
}

const estilos = StyleSheet.create({
  formulario: { gap: 16 },
  conAyuda: { gap: 6 },
  ayuda: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  abajo: { marginTop: 'auto', paddingTop: 16, paddingBottom: 20, gap: 12 },
});
