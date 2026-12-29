// Lo que se dice en «Inicio» y «Escanear» cuando las ventas no salen o no se puede empezar otra
// (spec 007; plan.md, «Pantallas»).
import { LinearGradient } from 'expo-linear-gradient';
import { useRouter } from 'expo-router';
import { useState } from 'react';
import {
  Image,
  Linking,
  Pressable,
  StyleSheet,
  Text,
  useWindowDimensions,
  View,
} from 'react-native';

import celular from '../../../docs/diseno/iconos/celular.webp';
import { Boton, BotonClaro } from '../acceso/Boton';
import { Icono, type NombreDeIcono } from '../acceso/Iconos';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { color, conAlfa, degradado, letra, lineal, radio, tactil } from '../diseno';
import { TERMINA_ESTA_VENTA } from '../plan/textos';
import { actualizarCatalogo, verCatalogo } from '../productos/catalogo';
import { Destacado } from '../productos/Destacado';
import type { Permiso } from './permiso';
import {
  escribirCuando,
  escribirFechaEntera,
  faltanEnviar,
  noEntraron,
  tocaParaVer,
  TODAVIA_NO,
  yaEstabanEnCuentas,
} from './textos';
import { sumaDe } from './useVentas';
import type { NoAceptada, PorEnviar, Ventas } from './ventas';

const SIN_INTERNET = 'Sin internet. Puedes seguir vendiendo: las ventas se guardan en tu celular.';
const TERMINA = 'Termina esta venta. Para empezar otra, conéctate a internet.';
const DIA_MS = 24 * 60 * 60 * 1000;
/** Con internet, lo que espera menos que esto todavía no se cuenta. */
const RECIEN_MS = 60 * 1000;

/** Si hay que decir cuántas faltan: sin internet siempre; con internet, si ya esperan. */
export const seCuenta = (porEnviar: PorEnviar[], sinInternet: boolean) =>
  porEnviar.length > 0 && (sinInternet || Date.now() - porEnviar[0]!.hora >= RECIEN_MS);

/** La única nota de conexión de «Inicio»: la primera que se cumpla. */
export function NotaDeConexion({
  permiso,
  porEnviar,
  sinInternet,
  hayProductos,
  aMedias,
}: {
  permiso: Permiso;
  porEnviar: PorEnviar[];
  sinInternet: boolean;
  hayProductos: boolean;
  aMedias: boolean;
}) {
  const router = useRouter();
  const cuantas = porEnviar.length;
  let icono: NombreDeIcono = 'sinInternet';
  let texto: string;
  let fuerte: string | null = null;
  if (permiso.estado === 'solo_ver') {
    if (!aMedias) return null;
    // No se toca: habla de esta venta, y las que faltan enviar van aparte.
    return (
      <>
        <Destacado style={estilos.nota}>
          <Icono nombre="fecha" tamano={24} color={color.verde} grosor={1.9} />
          <Text style={estilos.textoNota}>{TERMINA_ESTA_VENTA}</Text>
        </Destacado>
        {seCuenta(porEnviar, sinInternet) ? <FaltanEnviar cuantas={cuantas} /> : null}
      </>
    );
  }
  if (permiso.estado !== 'puede') {
    if (!aMedias) return null;
    texto = TERMINA;
  } else if (permiso.hasta) {
    texto = `Llevas 2 días sin internet. Tienes hasta ${escribirCuando(permiso.hasta)}, para conectarte. Después no podrás empezar otra venta.`;
  } else if (sinInternet && cuantas === 0) {
    if (!hayProductos) return null;
    texto = SIN_INTERNET;
  } else if (sinInternet) {
    texto = 'Sin internet. Puedes seguir vendiendo.';
    fuerte = `${faltanEnviar(cuantas)}.`;
  } else if (seCuenta(porEnviar, sinInternet)) {
    icono = 'nube';
    const trabadas = porEnviar.every((venta) => venta.trabada);
    texto = `${faltanEnviar(cuantas)}. ${trabadas ? 'La app sigue probando.' : 'Deja la app abierta hasta que terminen.'}`;
  } else return null;

  const contenido = (
    <>
      <Icono nombre={icono} tamano={24} color={color.verde} grosor={1.9} />
      <Text style={estilos.textoNota}>
        {texto}
        {fuerte ? <Text style={estilos.fuerte}>{`\n${fuerte}`}</Text> : null}
      </Text>
    </>
  );
  // Sin nada por enviar no hay lista que abrir.
  if (cuantas === 0) return <Destacado style={estilos.nota}>{contenido}</Destacado>;
  return (
    <Pressable
      onPress={() => router.navigate('/por-enviar')}
      accessibilityRole="button"
      accessibilityLabel={fuerte ? `${texto} ${fuerte}` : texto}
      accessibilityLiveRegion="polite"
      style={({ pressed }) => [estilos.tocable, pressed && estilos.tocado]}
    >
      <LinearGradient {...lineal(degradado.destacado, 350, 68)} style={[estilos.caja, estilos.nota]}>
        {contenido}
        <Icono nombre="adelante" tamano={20} color={color.tinta} grosor={1.9} />
      </LinearGradient>
    </Pressable>
  );
}

/** Las que no entraron y faltan anotar. Una que ya estaba en las cuentas no es de estas. */
export const sinAnotar = (noAceptadas: NoAceptada[]) =>
  noAceptadas.filter((venta) => !venta.anotada && !venta.enCuentas);

/** Las que ya estaban en las cuentas y nadie ha visto todavía. */
export const yaEstaban = (noAceptadas: NoAceptada[]) =>
  noAceptadas.filter((venta) => venta.enCuentas && !venta.anotada);

/** De esas, las que se avisan fuera de «Ventas por enviar»: solo si no hay nada más urgente. */
export const yaEstabanSolas = ({
  porEnviar,
  noAceptadas,
}: Pick<Ventas, 'porEnviar' | 'noAceptadas'>) =>
  porEnviar.length === 0 && sinAnotar(noAceptadas).length === 0 ? yaEstaban(noAceptadas) : [];

/**
 * En rojo, lo que no entró a las cuentas y todavía no se anotó. Si no hay de esas ni falta enviar nada,
 * en gris, las que ya estaban.
 */
export function NotaDeNoAceptadas(ventas: Pick<Ventas, 'porEnviar' | 'noAceptadas'>) {
  const router = useRouter();
  const faltan = sinAnotar(ventas.noAceptadas);
  const enRojo = faltan.length > 0;
  const cuantas = enRojo ? faltan.length : yaEstabanSolas(ventas).length;
  if (cuantas === 0) return null;
  const que = enRojo ? noEntraron(cuantas, sumaDe(faltan)) : yaEstabanEnCuentas(cuantas);
  const texto = `${que}. ${tocaParaVer(cuantas)}`;
  return (
    <Pressable
      onPress={() => router.navigate('/por-enviar')}
      accessibilityRole="button"
      accessibilityLabel={texto}
      accessibilityLiveRegion="polite"
      style={({ pressed }) => [
        estilos.caja,
        estilos.nota,
        estilos.tocable,
        enRojo ? estilos.roja : estilos.gris,
        pressed && estilos.tocado,
      ]}
    >
      <Text style={[estilos.textoNota, enRojo && estilos.textoRojo]}>{texto}</Text>
      <Icono
        nombre="adelante"
        tamano={20}
        color={enRojo ? color.rojo : color.tinta}
        grosor={1.9}
      />
    </Pressable>
  );
}

function arreglarLaHora() {
  // No todos los celulares abren la fecha y la hora: quedan los ajustes de la app.
  void Linking.sendIntent('android.settings.DATE_SETTINGS').catch(() => Linking.openSettings());
}

/** Por la conexión o por el reloj. En «Solo ver» va `TarjetaSoloVer`. */
export type Bloqueo = Extract<Permiso, { estado: 'sin_contacto' | 'reloj' }>;

/** En lugar de todo lo de vender, con lo que falta enviar debajo. */
export function TarjetaBloqueo({
  permiso,
  porEnviar,
}: {
  permiso: Bloqueo;
  porEnviar: number;
}) {
  const [probando, setProbando] = useState(false);
  const [sinConexion, setSinConexion] = useState(false);
  // En un celular bajo los botones tienen que verse: el dibujo se achica o se va.
  const bajo = useWindowDimensions().height < 750;
  const reloj = permiso.estado === 'reloj';
  const contacto = verCatalogo().conexion?.contacto ?? Date.now();
  const dias = Math.floor((Date.now() - contacto) / DIA_MS);
  const lado = bajo ? 64 : 104;

  async function probar() {
    setProbando(true);
    setSinConexion(false);
    // Si hay conexión, la tarjeta se va con la primera respuesta, sin esperar a que termine.
    await actualizarCatalogo();
    setSinConexion(verCatalogo().fallo?.estado === 'sin_conexion');
    setProbando(false);
  }

  return (
    <View style={[estilos.bloqueo, !bajo && { marginTop: reloj ? 22 : 44 }]}>
      <View style={[estilos.tarjeta, bajo && estilos.tarjetaBaja]}>
        {bajo && reloj ? null : (
          <View style={estilos.sombra}>
            <Image source={celular} resizeMode="contain" style={{ width: lado, height: lado }} />
          </View>
        )}
        <View style={estilos.textos} accessibilityRole="alert" accessibilityLiveRegion="polite">
          <Text style={[estilos.titulo, bajo && estilos.tituloBajo]}>
            {reloj ? 'La hora de tu celular cambió' : 'Conéctate para seguir vendiendo'}
          </Text>
          <Text style={[estilos.explica, bajo && estilos.explicaBaja]}>
            {reloj
              ? 'Está más atrasada que antes. Ponla bien, o conéctate a internet, para seguir vendiendo. Tus ventas están guardadas.'
              : `Llevas ${dias} días sin internet. Tus ventas están guardadas en tu celular.`}
          </Text>
          <Text style={estilos.fecha}>
            {`Según tu celular, hoy es ${escribirFechaEntera(Date.now())}`}
          </Text>
          {sinConexion ? <Text style={estilos.todavia}>{TODAVIA_NO}</Text> : null}
        </View>
        {reloj ? (
          <>
            <Boton texto="Arreglar la hora" alTocar={arreglarLaHora} />
            <BotonClaro
              texto="Probar de nuevo"
              suave
              alto
              ocupado={probando}
              alTocar={() => void probar()}
            />
          </>
        ) : (
          <Boton texto="Probar de nuevo" ocupado={probando} alTocar={() => void probar()} />
        )}
      </View>
      <FaltanEnviar cuantas={porEnviar} />
    </View>
  );
}

/** Bajo la tarjeta que va en lugar de lo de vender, y con una a medias en «Solo ver». Al tocarlo se ven. */
export function FaltanEnviar({ cuantas }: { cuantas: number }) {
  const router = useRouter();
  if (cuantas === 0) return null;
  const texto = faltanEnviar(cuantas);
  return (
    <Pressable
      onPress={() => router.navigate('/por-enviar')}
      accessibilityRole="button"
      accessibilityLabel={texto}
      style={({ pressed }) => [estilos.tocable, pressed && estilos.tocado]}
    >
      <LinearGradient
        {...lineal(degradado.destacado, 350, 50)}
        style={[estilos.caja, estilos.nota, estilos.faltan]}
      >
        <Icono nombre="nube" tamano={24} color={color.verde} grosor={1.9} />
        <Text style={[estilos.textoNota, estilos.fuerte]}>{texto}</Text>
        <Icono nombre="adelante" tamano={20} color={color.tinta} grosor={1.9} />
      </LinearGradient>
    </Pressable>
  );
}

const estilos = StyleSheet.create({
  caja: { borderRadius: radio.imagen, borderWidth: 1, borderColor: color.blanco },
  nota: {
    paddingVertical: 12,
    paddingLeft: 16,
    paddingRight: 14,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  faltan: { minHeight: 50 },
  roja: { backgroundColor: color.rojoSuave, borderColor: color.rojoSuave },
  gris: { backgroundColor: conAlfa(color.tinta, 0.08), borderColor: 'transparent' },
  textoNota: {
    flex: 1,
    fontFamily: letra.normal,
    fontSize: 15,
    lineHeight: 21,
    color: color.tinta,
  },
  fuerte: { fontFamily: letra.semi },
  textoRojo: { fontFamily: letra.media, color: color.rojo },
  tocado: { opacity: 0.7 },
  tocable: { minHeight: tactil.minimo },
  bloqueo: { gap: 16 },
  tarjeta: {
    ...estiloTarjeta,
    borderRadius: 26,
    paddingTop: 24,
    paddingHorizontal: 20,
    paddingBottom: 20,
    gap: 12,
  },
  tarjetaBaja: { paddingTop: 16, paddingBottom: 16, gap: 10 },
  sombra: {
    alignSelf: 'center',
    filter: `drop-shadow(0px 12px 12px ${conAlfa(color.tinta, 0.2)})`,
  },
  textos: { gap: 8 },
  titulo: {
    textAlign: 'center',
    fontFamily: letra.negrita,
    fontSize: 21,
    lineHeight: 28,
    color: color.tinta,
  },
  tituloBajo: { fontSize: 19, lineHeight: 25 },
  explica: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: 16,
    lineHeight: 24,
    color: color.tinta,
  },
  explicaBaja: { fontSize: 15, lineHeight: 22 },
  fecha: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: 14,
    lineHeight: 21,
    color: color.tintaSuave,
  },
  todavia: {
    textAlign: 'center',
    fontFamily: letra.media,
    fontSize: 15,
    lineHeight: 21,
    color: color.tinta,
  },
});
