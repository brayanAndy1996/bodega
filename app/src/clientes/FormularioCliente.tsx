// 28 «Cliente nuevo» y «Corregir cliente», y lo que comparten «Fiados», «Cuenta» y ellas.
import type { Cliente } from '@mi-bodega/cliente';
import { randomUUID } from 'expo-crypto';
import { Stack, useRouter } from 'expo-router';
import { useRef, useState } from 'react';
import { Image, Pressable, StyleSheet, Text, useWindowDimensions, View } from 'react-native';

import libreta from '../../../docs/diseno/iconos/libreta.webp';
import { Aviso } from '../acceso/Aviso';
import { Boton } from '../acceso/Boton';
import { Campo } from '../acceso/Campo';
import { Encabezado } from '../acceso/Encabezado';
import { Fondo } from '../acceso/Fondo';
import { NO_PUDO_CERRAR } from '../acceso/navegacion';
import { color, conAlfa, letra, radio, tactil, tamanos } from '../diseno';
import { NoSeAnota, useSoloVer } from '../plan/NoSeAnota';
import { NotaSinInternet } from '../productos/Destacado';
import { dejar } from '../productos/recados';
import type { useCatalogo } from '../productos/useCatalogo';
import { useReintento, useSinVolver } from '../productos/useEnvio';
import { Pie } from '../ventas/Pie';
import { avisoDeCliente, corregir, guardarNuevo, parecidoA } from './clientes';
import * as T from './textos';
import { type ClienteQueSeVe, useClientes } from './useClientes';

/** El aviso y, si es por otra persona, el botón para ir a ella. */
type Problema = { texto: string; otro?: Pick<Cliente, 'id' | 'nombre'> };

/**
 * Con `original` se corrige a esa persona; sin él se crea una. `nombreEscrito` lo deja «Cobrar»,
 * aunque vacío: si está, al terminar se vuelve allí con la persona elegida.
 */
export function FormularioCliente({
  original,
  nombreEscrito,
  deCatalogo: { noPudoCerrar },
}: {
  original?: ClienteQueSeVe;
  nombreEscrito?: string;
  deCatalogo: ReturnType<typeof useCatalogo>;
}) {
  const router = useRouter();
  const bajo = useWindowDimensions().height < 750;
  const { clientes, sinInternet } = useClientes();
  const soloVer = useSoloVer();
  // El mismo en cada intento: sin respuesta, repetirlo no crea a otro.
  const [id] = useState(() => original?.id ?? randomUUID());
  const [desdeCobrar] = useState(nombreEscrito !== undefined);
  const [nombre, setNombre] = useState(original?.nombre ?? nombreEscrito ?? '');
  const [celular, setCelular] = useState(
    original?.celular ? T.escribirCelular(original.celular) : '',
  );
  const [edicion, setEdicion] = useState(original?.edicion ?? 0);
  const [problema, setProblema] = useState<Problema | null>(null);
  const [enviando, setEnviando] = useState(false);
  const ocupado = useRef(false);

  useSinVolver(enviando);
  useReintento(sinInternet);

  /** Con esa persona ya lista: de vuelta a «Cobrar», o a su cuenta. */
  function irA(cliente: string) {
    if (desdeCobrar) {
      dejar('elegido', cliente);
      router.back();
    } else router.replace(`/cuenta/${cliente}`);
  }

  async function guardar() {
    if (ocupado.current) return;
    const datos = {
      nombre: nombre.trim().replace(/\s+/g, ' '),
      celular: celular.replace(/\s/g, '') || null,
    };
    const aviso = avisoDeCliente(datos);
    if (aviso) return setProblema({ texto: aviso });
    const parecido = parecidoA(datos, clientes, id);
    if (parecido) {
      const { cliente, por } = parecido;
      return setProblema({ texto: T.yaLoTiene(por, cliente.nombre), otro: cliente });
    }

    ocupado.current = true;
    setEnviando(true);
    setProblema(null);
    const resultado = original
      ? await corregir(id, { ...datos, edicion })
      : await guardarNuevo(id, datos);
    if (resultado.estado === 'listo') {
      // Queda ocupado: ya se está yendo.
      if (!original) return irA(id);
      return router.canGoBack() ? router.back() : router.replace(`/cuenta/${id}`);
    }
    ocupado.current = false;
    setEnviando(false);
    // Con la sesión cerrada, `useCatalogo` lleva al ingreso.
    if (resultado.estado === 'cerrada') return;
    if (resultado.estado === 'sin_conexion') {
      const { sinRespuesta, sinRespuestaAlCorregir } = T.AVISO_DE_CLIENTE;
      return setProblema({ texto: original ? sinRespuestaAlCorregir : sinRespuesta });
    }
    if (resultado.estado === 'cambiado') setEdicion(resultado.cliente.edicion);
    setProblema({
      texto: resultado.mensaje,
      otro: resultado.estado === 'ya_estaba' ? resultado.cliente : undefined,
    });
  }

  function escribir(poner: (texto: string) => void) {
    return (texto: string) => {
      poner(texto);
      setProblema(null);
    };
  }

  const otro = problema?.otro;
  const boton = otro ? (desdeCobrar ? T.elegirA(otro.nombre) : T.VER_SU_CUENTA) : '';

  // Fijo abajo: se ve con el teclado abierto.
  const pie = (
    <Pie>
      {noPudoCerrar ? <Aviso texto={NO_PUDO_CERRAR} /> : null}
      {problema ? (
        <Aviso texto={problema.texto}>
          {otro ? (
            <Pressable
              onPress={() => irA(otro.id)}
              accessibilityRole="button"
              accessibilityLabel={boton}
              style={({ pressed }) => [estilos.otro, pressed && estilos.tocado]}
            >
              <Text style={estilos.textoOtro} numberOfLines={1}>
                {boton}
              </Text>
            </Pressable>
          ) : null}
        </Aviso>
      ) : null}
      <NoSeAnota />
      <Boton
        texto={enviando ? T.GUARDANDO : original ? T.GUARDAR_CAMBIOS : T.GUARDAR_CLIENTE}
        alTocar={() => void guardar()}
        ocupado={enviando}
        apagado={sinInternet || soloVer}
      />
    </Pie>
  );

  return (
    <Fondo barra={pie}>
      <Stack.Screen options={{ gestureEnabled: !enviando }} />
      <View style={[estilos.formulario, bajo && estilos.junto]}>
        <Encabezado
          titulo={original ? T.CORREGIR_CLIENTE : T.CLIENTE_NUEVO}
          sinVolver={enviando}
        />
        {sinInternet && !soloVer ? (
          <NotaSinInternet texto={T.AVISO_DE_CLIENTE.sinInternet} />
        ) : null}
        <View style={estilos.conAyuda}>
          <Campo
            rotulo={T.COMO_SE_LLAMA}
            value={nombre}
            onChangeText={escribir(setNombre)}
            editable={!enviando}
          />
          {bajo ? null : <Text style={estilos.ayuda}>{T.AYUDA_NOMBRE}</Text>}
        </View>
        <View style={estilos.conAyuda}>
          <Campo
            rotulo={T.CELULAR_OPCIONAL}
            value={celular}
            onChangeText={escribir(setCelular)}
            keyboardType="number-pad"
            editable={!enviando}
          />
          {bajo ? null : <Text style={estilos.ayuda}>{T.AYUDA_CELULAR}</Text>}
        </View>
      </View>
    </Fondo>
  );
}

// ---------------------------------------------------------------- lo compartido

/** El cuaderno, una frase y qué hacer: sin clientes, o alguien que no está. */
export function SinCliente({
  texto,
  boton,
  apagado = false,
  alTocar,
}: {
  texto: string;
  boton: string;
  apagado?: boolean;
  alTocar: () => void;
}) {
  return (
    <View style={estilos.vacia}>
      <View style={estilos.sombra}>
        <Image source={libreta} resizeMode="contain" style={estilos.dibujo} />
      </View>
      <Text style={estilos.queDice} accessibilityRole="alert">
        {texto}
      </Text>
      <View style={estilos.ancho}>
        <Boton texto={boton} apagado={apagado} alTocar={alTocar} />
      </View>
    </View>
  );
}

const estilos = StyleSheet.create({
  formulario: { gap: 18, paddingBottom: 8 },
  junto: { gap: 10 },
  conAyuda: { gap: 6 },
  ayuda: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  otro: {
    marginTop: 4,
    minHeight: tactil.minimo,
    paddingHorizontal: 16,
    borderRadius: radio.boton,
    backgroundColor: color.blanco,
    alignItems: 'center',
    justifyContent: 'center',
  },
  textoOtro: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.rojo },
  tocado: { opacity: 0.7 },
  vacia: { paddingTop: 48, paddingHorizontal: 10, alignItems: 'center', gap: 18 },
  sombra: { filter: `drop-shadow(0px 16px 16px ${conAlfa(color.tinta, 0.2)})` },
  dibujo: { width: 150, height: 150 },
  queDice: {
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: tamanos.encabezado,
    lineHeight: 28,
    color: color.tinta,
  },
  ancho: { alignSelf: 'stretch' },
});
