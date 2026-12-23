// 27 «Tiquetera», elegir: los tres pasos y lo unido al Bluetooth, o lo que falta para verlo
// (spec 028; plan.md, «Pantallas»).
import { LinearGradient } from 'expo-linear-gradient';
import { type ReactNode, useCallback, useEffect, useState } from 'react';
import {
  ActivityIndicator,
  AppState,
  Linking,
  Pressable,
  StyleSheet,
  Text,
  View,
} from 'react-native';

import { Aviso } from '../acceso/Aviso';
import { Boton, BotonClaro } from '../acceso/Boton';
import { Encabezado } from '../acceso/Encabezado';
import { Fondo } from '../acceso/Fondo';
import { Icono } from '../acceso/Iconos';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { color, degradado, letra, lineal, tamanos } from '../diseno';
import { abrirBluetooth } from './AvisoImpresion';
import { guardarTiquetera, useTiquetera } from './elegida';
import { impresorasPrimero, nativo, pedirPermiso, type Unida } from './nativo';
import { NO_SE_GUARDO, nombreDeAparato } from './textos';

const PASOS = [
  'Prende tu tiquetera.',
  'Conéctala en el Bluetooth de tu celular. Si pide una clave, prueba con 0000 o 1234.',
  'Vuelve aquí y tócala en la lista.',
];
const FALTA_PERMISO =
  'Para ver tu tiquetera, la app necesita un permiso. Tu celular lo llama «Dispositivos cercanos». No usa tu ubicación.';
const NEGADO =
  'Sin ese permiso no se puede imprimir. En los ajustes, toca «Permisos», «Dispositivos cercanos» y «Permitir».';
const APAGADO = 'El Bluetooth de tu celular está apagado.';
const NINGUNA = 'Tu celular todavía no está conectado a ninguna tiquetera.';

type Celular = {
  apagado: boolean;
  /** `null`: falta el permiso. */
  unidas: Unida[] | null;
};

/** Solo se pinta con el módulo. */
export function ElegirTiquetera({ alElegir }: { alElegir: () => void }) {
  const antes = useTiquetera();
  /** `null` mientras se pregunta al celular. */
  const [celular, setCelular] = useState<Celular | null>(null);
  /** El celular ya no vuelve a preguntar por el permiso. */
  const [paraSiempre, setParaSiempre] = useState(false);
  const [noGuardo, setNoGuardo] = useState(false);

  const leer = useCallback(async () => {
    const unidas = await nativo!.unidas().catch((): Unida[] => []);
    setCelular({ apagado: nativo!.bluetooth() === 'apagado', unidas });
  }, []);

  // La lista se rehace al volver a la app: de los ajustes se vuelve con otra.
  useEffect(() => {
    void leer();
    const oyente = AppState.addEventListener('change', (estado) => {
      if (estado === 'active') void leer();
    });
    return () => oyente.remove();
  }, [leer]);

  async function darPermiso() {
    setParaSiempre((await pedirPermiso()) === 'nunca');
    await leer();
  }

  async function elegir({ direccion, nombre }: Unida) {
    // La misma conserva su ancho y sus letras.
    const nueva =
      antes?.direccion === direccion
        ? { ...antes, nombre }
        : {
            direccion,
            nombre,
            ancho: 32 as const,
            letras: 1 as const,
            siempre: antes?.siempre ?? false,
          };
    if ((await guardarTiquetera(nueva)) === 'fallo') setNoGuardo(true);
    else alElegir();
  }

  // Sin permiso no se sabe qué hay: va antes que el Bluetooth apagado.
  const faltaPermiso = celular !== null && celular.unidas === null;
  const apagado = !faltaPermiso && celular?.apagado === true;

  function loDeAbajo() {
    if (!celular) {
      return <ActivityIndicator size="large" color={color.verde} accessibilityLabel="Cargando" />;
    }
    const { unidas } = celular;
    if (unidas === null) {
      return paraSiempre ? (
        <Caja texto={NEGADO}>
          <Boton
            texto="Abrir los ajustes"
            sinFlecha
            alTocar={() => void Linking.openSettings().catch(() => {})}
          />
        </Caja>
      ) : (
        <Caja texto={FALTA_PERMISO}>
          <Boton texto="Dar permiso" sinFlecha alTocar={() => void darPermiso()} />
        </Caja>
      );
    }
    if (apagado) {
      return (
        <Caja texto={APAGADO}>
          <Boton texto="Abrir el Bluetooth" sinFlecha alTocar={() => void abrirBluetooth()} />
        </Caja>
      );
    }
    if (unidas.length === 0) return <Caja texto={NINGUNA} />;
    return (
      <View style={estilos.lista}>
        {impresorasPrimero(unidas).map((unida) => (
          <Pressable
            key={unida.direccion}
            onPress={() => void elegir(unida)}
            accessibilityRole="button"
            accessibilityLabel={nombreDeAparato(unida.nombre)}
            style={({ pressed }) => [estilos.aparato, pressed && estilos.apretado]}
          >
            <Text style={estilos.nombre}>{nombreDeAparato(unida.nombre)}</Text>
            <Icono nombre="adelante" tamano={20} color={color.tinta} grosor={1.9} />
          </Pressable>
        ))}
      </View>
    );
  }

  return (
    <Fondo>
      <View style={estilos.contenido}>
        <Encabezado titulo="Tiquetera" />
        <View style={estilos.pasos}>
          {PASOS.map((paso, i) => (
            <View key={paso} style={estilos.paso} accessible>
              <LinearGradient {...lineal(degradado.boton, 28, 28)} style={estilos.circulo}>
                <Text style={estilos.numero}>{i + 1}</Text>
              </LinearGradient>
              <Text style={estilos.textoPaso}>{paso}</Text>
            </View>
          ))}
        </View>
        {/* Apagado, el botón va dentro del recuadro: una sola vez en la pantalla. */}
        {apagado ? null : (
          <BotonClaro texto="Abrir el Bluetooth" alTocar={() => void abrirBluetooth()} />
        )}
        <Text style={estilos.titulo} accessibilityRole="header">
          ¿Cuál es tu tiquetera?
        </Text>
        {noGuardo ? <Aviso texto={NO_SE_GUARDO} /> : null}
        {loDeAbajo()}
      </View>
    </Fondo>
  );
}

function Caja({ texto, children }: { texto: string; children?: ReactNode }) {
  return (
    <View style={estilos.caja} accessibilityLiveRegion="polite">
      <Text style={estilos.textoCaja}>{texto}</Text>
      {children}
    </View>
  );
}

const estilos = StyleSheet.create({
  contenido: { gap: 16, paddingBottom: 20 },
  pasos: { ...estiloTarjeta, padding: 18, gap: 14 },
  paso: { flexDirection: 'row', alignItems: 'flex-start', gap: 12 },
  circulo: {
    width: 28,
    height: 28,
    borderRadius: 14,
    alignItems: 'center',
    justifyContent: 'center',
  },
  numero: { fontFamily: letra.semi, fontSize: 15, color: color.blanco },
  textoPaso: {
    flex: 1,
    paddingTop: 2,
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    lineHeight: 23,
    color: color.tinta,
  },
  titulo: { fontFamily: letra.semi, fontSize: tamanos.subtitulo, color: color.tinta },
  caja: { ...estiloTarjeta, paddingVertical: 16, paddingHorizontal: 18, gap: 14 },
  textoCaja: {
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    lineHeight: 24,
    color: color.tinta,
  },
  lista: { ...estiloTarjeta, paddingVertical: 6, paddingHorizontal: 12 },
  aparato: {
    minHeight: 60,
    padding: 6,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 14,
  },
  apretado: { opacity: 0.7 },
  nombre: { flex: 1, fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.tinta },
});
