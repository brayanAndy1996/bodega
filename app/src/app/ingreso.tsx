// 20 Ingreso.
import { type CelularAbierto, ingresar, salir, SIN_CONEXION } from '@mi-bodega/cliente';
import { useFocusEffect, useLocalSearchParams, useRouter } from 'expo-router';
import {
  type ComponentRef,
  useCallback,
  useEffect,
  useRef,
  useState,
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
import { irAInicio } from '../acceso/navegacion';
import { Olvido } from '../acceso/Olvido';
import { OpcionCerrar } from '../acceso/OpcionCerrar';
import { guardarSesion, leerDispositivo, leerPase, sesionGuardada } from '../acceso/sesion';
import { TopeDeCelulares } from '../acceso/TopeDeCelulares';
import { direccionDelServidor } from '../conexion/direccion';
import { color, conAlfa, letra, tamanos } from '../diseno';
import { useRecado } from '../productos/recados';
import { useVentasDelCelular, VentasDelCelular } from '../ventas/VentasDelCelular';

/** El mismo texto que da el servidor con `sesion_cerrada`. */
const SESION_CERRADA = 'Vuelve a entrar con tu celular y tu PIN.';

/** Con el tope lleno: los celulares de la bodega y cuál se marcó para cerrar. */
type Tope = { celulares: CelularAbierto[]; elegido: string | null; aviso: string | null };

export default function Ingreso() {
  const router = useRouter();
  // En un celular bajo el dibujo se achica: el botón tiene que verse.
  const bajo = useWindowDimensions().height < 750;
  /** Lo de las ventas de este celular va en lugar del dibujo y del saludo. */
  const ventas = useVentasDelCelular();
  const conVentas = ventas !== null;
  // Solo una marca: el texto no viaja en la dirección, porque un enlace ajeno puede traer otro.
  const { cerrada } = useLocalSearchParams<{ cerrada?: string }>();
  const [celular, setCelular] = useState('');
  const [pin, setPin] = useState('');
  // Lo que dijo el servidor al cerrar la sesión; se lee una vez.
  const cierre = useRecado('cierre');
  const [porQueCerro] = useState(cierre ?? (cerrada === 'si' ? SESION_CERRADA : null));
  const [aviso, setAviso] = useState<string | null>(porQueCerro);
  // Solo a quien sacó el servidor se le ofrece cerrar los demás, y siempre apagado: ningún enlace lo enciende.
  const loSacaron = porQueCerro !== null;
  const [cerrarDemas, setCerrarDemas] = useState(false);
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
        ...(cerrarDemas ? { cerrar_los_demas: true } : {}),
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
      const cerrados = resultado.datos.celulares_cerrados;
      const dijoCuantos = cerrarDemas && Number.isSafeInteger(cerrados) && cerrados! > 0;
      irAInicio(router, dijoCuantos ? { cerrados: cerrados! } : undefined);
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

  // Por qué se cerró va en lugar del dibujo y del saludo; lo que salga al entrar, junto a las casillas.
  const arriba = aviso !== null && aviso === porQueCerro;
  const lleno = conVentas || loSacaron;

  return (
    <Fondo>
      <View style={[estilos.formulario, lleno && bajo && estilos.formularioBajo]}>
        <Encabezado titulo="Ingresar" />
        {arriba ? <Aviso texto={aviso} /> : null}
        {ventas ? (
          <VentasDelCelular {...ventas} />
        ) : loSacaron ? null : (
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
        {loSacaron ? (
          <OpcionCerrar marcada={cerrarDemas} apagada={enviando} alCambiar={setCerrarDemas} />
        ) : null}
        {aviso && !arriba ? <Aviso texto={aviso} /> : null}
        {lleno && bajo ? null : <Olvido />}
      </View>

      <View style={[estilos.abajo, loSacaron && bajo && estilos.abajoJunto]}>
        {loSacaron && !conVentas ? null : (
          <Text style={estilos.internet}>Para entrar necesitas internet.</Text>
        )}
        <Boton texto="Ingresar" alTocar={() => void entrar()} ocupado={enviando} />
        {lleno && bajo ? <Olvido /> : null}
        <View style={estilos.enlace}>
          <Enlace texto="Crear mi bodega" alTocar={() => router.replace('/registro')} />
        </View>
      </View>
    </Fondo>
  );
}

const estilos = StyleSheet.create({
  formulario: { gap: 15 },
  formularioBajo: { gap: 8 },
  saludo: { alignItems: 'center', gap: 8, paddingTop: 12, paddingBottom: 4 },
  saludoBajo: { gap: 4, paddingTop: 0, paddingBottom: 0 },
  tienda: { width: 112, height: 112 },
  tiendaBaja: { width: 64, height: 64 },
  sombra: {
    filter: `drop-shadow(0px 12px 12px ${conAlfa(color.tinta, 0.18)})`,
  },
  hola: { fontFamily: letra.negrita, fontSize: 25, color: color.tinta },
  abajo: { marginTop: 'auto', paddingTop: 16, paddingBottom: 10, gap: 12 },
  abajoJunto: { paddingTop: 8, gap: 8 },
  internet: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    color: color.tintaSuave,
  },
  enlace: { marginTop: -4 },
});
