// 19 Registro.
import { registrarBodega, salir, SIN_CONEXION } from '@mi-bodega/cliente';
import { randomUUID } from 'expo-crypto';
import { LinearGradient } from 'expo-linear-gradient';
import { useFocusEffect, useRouter } from 'expo-router';
import { type ComponentRef, useCallback, useRef, useState } from 'react';
import { Image, StyleSheet, Text, type TextInput, View } from 'react-native';

import tienda from '../../../docs/diseno/iconos/tienda.webp';
import { Aviso } from '../acceso/Aviso';
import { Boton, Enlace } from '../acceso/Boton';
import { Campo, CampoCelular } from '../acceso/Campo';
import { CampoPin, LARGO_PIN } from '../acceso/CampoPin';
import { Encabezado } from '../acceso/Encabezado';
import { avisoDe } from '../acceso/espera';
import { Fondo } from '../acceso/Fondo';
import { modeloDelCelular } from '../acceso/modelo';
import { irAInicio } from '../acceso/navegacion';
import { NumeroConCuenta } from '../acceso/NumeroConCuenta';
import { guardarSesion, leerDispositivo, sesionGuardada } from '../acceso/sesion';
import { direccionDelServidor } from '../conexion/direccion';
import { color, degradado, letra, lineal, radio, tamanos } from '../diseno';

export default function Registro() {
  const router = useRouter();
  const [nombre, setNombre] = useState('');
  const [celular, setCelular] = useState('');
  const [pin, setPin] = useState('');
  const [repetido, setRepetido] = useState('');
  const [aviso, setAviso] = useState<string | null>(null);
  // Ese celular ya tiene cuenta, y la persona dice que no la creó.
  const [yaTiene, setYaTiene] = useState(false);
  const [esAjena, setEsAjena] = useState(false);
  const alFormulario = useCallback(() => setEsAjena(false), []);
  const [enviando, setEnviando] = useState(false);
  // El estado tarda en pintarse; la referencia frena el segundo toque al instante.
  const ocupado = useRef(false);
  // Reintentar con los mismos datos usa el mismo identificador de bodega (CA-14).
  const intento = useRef<{ datos: string; bodegaId: string } | null>(null);
  const campoNombre = useRef<ComponentRef<typeof TextInput>>(null);
  const campoCelular = useRef<ComponentRef<typeof TextInput>>(null);
  const campoPin = useRef<ComponentRef<typeof TextInput>>(null);
  const campoRepetido = useRef<ComponentRef<typeof TextInput>>(null);
  // Sube cuando la pantalla deja de verse.
  const salidas = useRef(0);
  useFocusEffect(
    useCallback(
      () => () => {
        salidas.current += 1;
      },
      [],
    ),
  );

  async function crear() {
    if (ocupado.current) return;
    // Si falta algo, se lleva a la persona a ese campo.
    const falta = !nombre.trim()
      ? campoNombre
      : !celular.trim()
        ? campoCelular
        : pin.length < LARGO_PIN
          ? campoPin
          : repetido.length < LARGO_PIN
            ? campoRepetido
            : null;
    if (falta) return falta.current?.focus();
    if (pin !== repetido) {
      setYaTiene(false);
      return setAviso('Los dos PIN no son iguales.');
    }

    ocupado.current = true;
    setEnviando(true);
    setAviso(null);
    setYaTiene(false);
    const salida = salidas.current;
    const fallar = (mensaje: string) => {
      ocupado.current = false;
      setEnviando(false);
      setAviso(mensaje);
    };
    try {
      const dispositivo = await leerDispositivo();
      // El mismo número, agrupado o no, es el mismo intento.
      const datos = JSON.stringify([nombre, celular.replace(/[ -]/g, ''), pin]);
      if (intento.current?.datos !== datos) intento.current = { datos, bodegaId: randomUUID() };
      const modelo = modeloDelCelular();

      const resultado = await registrarBodega(direccionDelServidor(), intento.current.bodegaId, {
        nombre,
        celular,
        pin,
        dispositivo,
        ...(modelo ? { modelo } : {}),
      });
      if (resultado.estado === 'sin_conexion') return fallar(SIN_CONEXION);
      if (resultado.estado === 'rechazado') {
        setYaTiene(resultado.codigo === 'celular_registrado');
        return fallar(avisoDe(resultado));
      }
      // Llegó tarde: se dejó la pantalla y ya se entró por otro lado.
      if (salidas.current !== salida) {
        if ((await sesionGuardada(resultado.datos.token)) === 'otra') {
          // Esa sesión no se usará: se cierra sin esperar. `salir` nunca lanza.
          void salir(direccionDelServidor(), resultado.datos.token);
          ocupado.current = false;
          return setEnviando(false);
        }
      }
      await guardarSesion(resultado.datos, celular);
      irAInicio(router);
    } catch {
      fallar('Tu celular no pudo guardar los datos. Prueba de nuevo.');
    }
  }

  const irAIngreso = () => router.replace('/ingreso');

  if (esAjena) return <NumeroConCuenta alVolver={alFormulario} alIngresar={irAIngreso} />;

  return (
    <Fondo>
      <View style={[estilos.formulario, yaTiene && estilos.junto]}>
        <Encabezado titulo="Crea tu bodega" />
        <LinearGradient {...lineal(degradado.destacado, 350, 80)} style={estilos.prueba}>
          <Image source={tienda} resizeMode="contain" style={estilos.tienda} />
          <View style={estilos.textos}>
            <Text style={estilos.dias}>15 días gratis</Text>
            <Text style={estilos.detalle}>Sin tarjeta. Pruebas todo.</Text>
          </View>
        </LinearGradient>
        <Campo
          ref={campoNombre}
          rotulo="Nombre de tu bodega"
          value={nombre}
          onChangeText={setNombre}
          autoCapitalize="words"
        />
        <CampoCelular ref={campoCelular} valor={celular} alCambiar={setCelular} />
        <Text style={[estilos.ayuda, estilos.pegada]}>Con este número entrarás a la app.</Text>
        <CampoPin
          ref={campoPin}
          rotulo="Crea un PIN de 6 números"
          valor={pin}
          alCambiar={setPin}
        />
        <View style={estilos.repetir}>
          <CampoPin
            ref={campoRepetido}
            rotulo="Repite el PIN"
            valor={repetido}
            alCambiar={setRepetido}
          />
          <Text style={estilos.ayuda}>No uses 123456, tu número ni números repetidos.</Text>
        </View>
      </View>

      <View style={[estilos.abajo, yaTiene && estilos.abajoJunto]}>
        {aviso ? (
          <View>
            <Aviso texto={aviso} />
            {yaTiene ? (
              <Enlace texto="Yo no creé esa cuenta" alTocar={() => setEsAjena(true)} />
            ) : null}
          </View>
        ) : null}
        {yaTiene ? null : (
          <Text style={estilos.internet}>Para crear tu cuenta necesitas internet.</Text>
        )}
        <Boton texto="Crear mi bodega" alTocar={() => void crear()} ocupado={enviando} />
        <View style={estilos.enlace}>
          <Enlace texto="Ya tengo cuenta" alTocar={irAIngreso} />
        </View>
      </View>
    </Fondo>
  );
}

const estilos = StyleSheet.create({
  formulario: { gap: 13 },
  // Con «Yo no creé esa cuenta» hay un renglón más.
  junto: { gap: 11 },
  prueba: {
    paddingVertical: 14,
    paddingHorizontal: 16,
    borderRadius: radio.tarjeta,
    borderWidth: 1,
    borderColor: color.blanco,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 14,
  },
  tienda: { width: 46, height: 46 },
  textos: { flex: 1 },
  dias: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.tinta },
  detalle: { fontFamily: letra.normal, fontSize: tamanos.detalle, color: color.tinta },
  ayuda: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  pegada: { marginTop: -4 },
  repetir: { gap: 6 },
  abajo: { marginTop: 'auto', paddingTop: 16, paddingBottom: 10, gap: 12 },
  abajoJunto: { paddingTop: 11 },
  internet: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    color: color.tintaSuave,
  },
  enlace: { marginTop: -4 },
});
