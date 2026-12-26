// 20 Ingreso.
import { type CelularAbierto, ingresar, salir, SIN_CONEXION } from '@mi-bodega/cliente';
import { useFocusEffect, useLocalSearchParams, useRouter } from 'expo-router';
import {
  type ComponentRef,
  useCallback,
  useEffect,
  useRef,
  useState,
  useSyncExternalStore,
} from 'react';
import {
  AppState,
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
import { ENTRO_OTRO } from '../acceso/celulares';
import { Encabezado } from '../acceso/Encabezado';
import { avisoDe } from '../acceso/espera';
import { Fondo } from '../acceso/Fondo';
import { modeloDelCelular } from '../acceso/modelo';
import { irSinVuelta } from '../acceso/navegacion';
import { Olvido } from '../acceso/Olvido';
import { guardarSesion, leerDispositivo, leerPase, sesionGuardada } from '../acceso/sesion';
import { TopeDeCelulares } from '../acceso/TopeDeCelulares';
import { direccionDelServidor } from '../conexion/direccion';
import { color, conAlfa, letra, tamanos } from '../diseno';
import { useRecado } from '../productos/recados';
import { abrirEntrega } from '../ventas/entrega';
import { TarjetaEntrega } from '../ventas/TarjetaEntrega';
import { NotaDeNoAceptadas, sinAnotar } from '../ventas/SinSenal';
import { useEntrega } from '../ventas/useEntrega';
import { sesionDeVentas, suscribirVentas, verVentas } from '../ventas/ventas';

/** El mismo texto que da el servidor con `sesion_cerrada`. */
const SESION_CERRADA = 'Vuelve a entrar con tu celular y tu PIN.';

/** Con el tope lleno: los celulares de la bodega y cuál se marcó para cerrar. */
type Tope = { celulares: CelularAbierto[]; elegido: string | null; aviso: string | null };

export default function Ingreso() {
  const router = useRouter();
  // En un celular bajo el dibujo se achica: el botón tiene que verse.
  const bajo = useWindowDimensions().height < 750;
  const entrega = useEntrega();
  const { noAceptadas } = useSyncExternalStore(suscribirVentas, verVentas);
  const conSesion = useSyncExternalStore(suscribirVentas, sesionDeVentas) !== null;
  /** Lo de las ventas de este celular va en lugar del dibujo y del saludo. */
  const rechazadas = conSesion ? [] : sinAnotar(noAceptadas);
  const conVentas = entrega !== null || rechazadas.length > 0;
  // Solo una marca: el texto no viaja en la dirección, porque un enlace ajeno puede traer otro.
  const { cerrada } = useLocalSearchParams<{ cerrada?: string }>();
  const [celular, setCelular] = useState('');
  const [pin, setPin] = useState('');
  // Lo que dijo el servidor al cerrar la sesión; se lee una vez.
  const cierre = useRecado('cierre');
  const [porQueCerro] = useState(cierre ?? (cerrada === 'si' ? SESION_CERRADA : null));
  const [aviso, setAviso] = useState<string | null>(porQueCerro);
  const [tope, setTope] = useState<Tope | null>(null);
  const [bloqueo, setBloqueo] = useState<{ mensaje: string; hasta: number } | null>(null);
  const [enviando, setEnviando] = useState(false);
  const ocupado = useRef(false);
  const campoCelular = useRef<ComponentRef<typeof TextInput>>(null);
  const campoPin = useRef<ComponentRef<typeof TextInput>>(null);
  // Sube cada vez que la pantalla deja de verse o se vuelve al formulario: una lista que llegue
  // después ya no se muestra.
  const vuelta = useRef(0);
  // Sube solo cuando la pantalla deja de verse.
  const salidas = useRef(0);

  /** El PIN solo queda en memoria mientras la lista está a la vista. */
  const dejarElTope = useCallback(() => {
    vuelta.current += 1;
    setTope(null);
    setPin('');
  }, []);
  const hayTope = useRef(false);
  // Sin sesión, lo que falta enviar de este celular sale desde aquí. Si no se puede leer, se prueba
  // la próxima vez.
  useFocusEffect(
    useCallback(() => {
      abrirEntrega().catch(() => {});
    }, []),
  );
  useFocusEffect(
    useCallback(
      () => () => {
        vuelta.current += 1;
        salidas.current += 1;
        if (!hayTope.current) return;
        hayTope.current = false;
        dejarElTope();
        setAviso(null);
      },
      [dejarElTope],
    ),
  );
  const volver = useCallback(() => {
    hayTope.current = false;
    dejarElTope();
    setAviso(null);
  }, [dejarElTope]);

  // En segundo plano el PIN se olvida, también si la respuesta todavía viene. `inactive` (una
  // llamada, las notificaciones) no cuenta.
  useEffect(() => {
    const oyente = AppState.addEventListener('change', (estado) => {
      if (estado === 'background' && (hayTope.current || ocupado.current)) volver();
    });
    return () => oyente.remove();
  }, [volver]);

  async function entrar(cerrar?: string) {
    if (ocupado.current) return;
    const falta = !celular.trim() ? campoCelular : pin.length < LARGO_PIN ? campoPin : null;
    if (falta) return falta.current?.focus();

    ocupado.current = true;
    setEnviando(true);
    setAviso(null);
    setTope((t) => t && { ...t, aviso: null });
    const mia = vuelta.current;
    const salida = salidas.current;
    const terminar = () => {
      ocupado.current = false;
      setEnviando(false);
    };
    const fallar = (mensaje: string, sigueElTope = true) => {
      terminar();
      if (hayTope.current && sigueElTope) return setTope((t) => t && { ...t, aviso: mensaje });
      if (hayTope.current) volver();
      setAviso(mensaje);
    };
    try {
      const dispositivo = await leerDispositivo();
      const pase = await leerPase(celular);
      const modelo = modeloDelCelular();
      const resultado = await ingresar(direccionDelServidor(), {
        celular,
        pin,
        dispositivo,
        ...(pase ? { pase } : {}),
        ...(modelo ? { modelo } : {}),
        ...(cerrar ? { cerrar } : {}),
      });
      if (resultado.estado === 'sin_conexion') return fallar(SIN_CONEXION);
      if (resultado.estado === 'rechazado') {
        const { codigo, mensaje, esperaSegundos } = resultado;
        if (codigo === 'tope_de_celulares') {
          terminar();
          if (vuelta.current !== mia) return;
          const celulares = resultado.celulares ?? [];
          // Ya se estaba eligiendo: el lugar lo tomó otro.
          const otra = hayTope.current && celulares.length > 0;
          hayTope.current = true;
          return setTope({ celulares, elegido: null, aviso: otra ? ENTRO_OTRO : null });
        }
        if (codigo !== 'demasiados_intentos' || !esperaSegundos) {
          // Con una falla del servidor se puede repetir sin volver a elegir.
          return fallar(avisoDe(resultado), codigo === 'no_disponible');
        }
        terminar();
        volver();
        return setBloqueo({ mensaje, hasta: Date.now() + esperaSegundos * 1000 });
      }
      // Llegó tarde: se dejó la pantalla y ya se entró por otro lado.
      if (salidas.current !== salida) {
        if ((await sesionGuardada(resultado.datos.token)) === 'otra') {
          // Esa sesión no se usará: se cierra sin esperar. `salir` nunca lanza.
          void salir(direccionDelServidor(), resultado.datos.token);
          return terminar();
        }
      }
      await guardarSesion(resultado.datos, celular);
      irSinVuelta(router, '/inicio');
    } catch {
      fallar('Tu celular no pudo guardar los datos. Prueba de nuevo.');
    }
  }

  if (bloqueo) return <Bloqueado {...bloqueo} alProbar={() => setBloqueo(null)} />;

  if (tope) {
    return (
      <TopeDeCelulares
        {...tope}
        enviando={enviando}
        alElegir={(elegido) => setTope({ ...tope, elegido })}
        alEntrar={() => void entrar(tope.elegido ?? undefined)}
        alVolver={volver}
      />
    );
  }

  // Con la tarjeta, por qué se cerró va arriba de ella; lo que salga al entrar, junto a las casillas.
  const arriba = conVentas && aviso !== null && aviso === porQueCerro;
  const olvido = <Olvido cerrada={conVentas} />;

  return (
    <Fondo>
      <View style={[estilos.formulario, conVentas && bajo && estilos.formularioBajo]}>
        <Encabezado titulo="Ingresar" />
        {arriba ? <Aviso texto={aviso} /> : null}
        {entrega ? <TarjetaEntrega entrega={entrega} /> : null}
        <NotaDeNoAceptadas noAceptadas={rechazadas} />
        {conVentas ? null : (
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
        )}
        <CampoCelular ref={campoCelular} valor={celular} alCambiar={setCelular} />
        <CampoPin ref={campoPin} rotulo="Tu PIN" valor={pin} alCambiar={setPin} />
        {aviso && !arriba ? <Aviso texto={aviso} /> : null}
        {conVentas && bajo ? null : olvido}
      </View>

      <View style={estilos.abajo}>
        <Text style={estilos.internet}>Para entrar necesitas internet.</Text>
        <Boton texto="Ingresar" alTocar={() => void entrar()} ocupado={enviando} />
        {conVentas && bajo ? olvido : null}
        <View style={estilos.enlace}>
          <Enlace texto="Crear mi bodega" alTocar={() => router.replace('/registro')} />
        </View>
      </View>
    </Fondo>
  );
}

const estilos = StyleSheet.create({
  formulario: { gap: 15 },
  formularioBajo: { gap: 9 },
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
