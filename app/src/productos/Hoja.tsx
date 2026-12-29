// Las hojas que suben sobre una pantalla: cómo se ven, y cómo envían las del detalle («Llegó
// mercadería», «Corregir el stock» y «Contar»; plan.md, «Las dos hojas»).
import type { Producto, Resultado } from '@mi-bodega/cliente';
import { randomUUID } from 'expo-crypto';
import { LinearGradient } from 'expo-linear-gradient';
import { Stack, useIsFocused, useRouter } from 'expo-router';
import { type ComponentRef, type ReactNode, useCallback, useEffect, useRef, useState } from 'react';
import {
  KeyboardAvoidingView,
  Pressable,
  ScrollView,
  StyleSheet,
  Text,
  useWindowDimensions,
  View,
} from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { Aviso } from '../acceso/Aviso';
import { Boton } from '../acceso/Boton';
import { BotonRedondo } from '../acceso/Encabezado';
import { cerradaPorElServidor, NO_PUDO_CERRAR } from '../acceso/navegacion';
import { Marco } from '../acceso/Tarjeta';
import { escribirCantidad } from '../calculo';
import { color, conAlfa, degradado, espacio, letra, lineal, radio, tamanos } from '../diseno';
import { NoSeAnota, useSoloVer } from '../plan/NoSeAnota';
import { actualizarCatalogo, guardarEnCatalogo } from './catalogo';
import { Ilustracion } from './Ilustracion';
import { dejar, pendientes } from './recados';
import { enviarConPlazo } from '../ventas/useVentas';
import { verVentas } from '../ventas/ventas';
import { resumenDeStock } from './textos';
import type { useCatalogo } from './useCatalogo';
import { useReintento, useSinVolver } from './useEnvio';

const SIN_RESPUESTA =
  'No hay conexión con el servidor. Toca el botón otra vez: no se va a repetir.';

export const VENTA_POR_ENVIAR =
  'Una venta de este producto todavía se está guardando. Espera un momento y toca el botón otra vez.';

export const faltaEnviar = (productoId: string) =>
  verVentas().porEnviar.some((v) =>
    v.lineas.some((l) => l.modo !== 'otro' && l.producto_id === productoId),
  );

const FONDO = {
  angulo: 160,
  colores: [degradado.fondo.colores[1]!, degradado.fondo.colores[2]!],
  posiciones: [0, 1],
};

/** Lo escrito en una hoja, con el identificador de lo que va a anotar. */
export type Borrador<T> = T & {
  id: string;
  forma: Producto['se_vende_por'];
  aviso: string | null;
  /** El aviso sigue aunque se escriba: el de que el stock cambió. */
  fijo?: boolean;
};

/** Cómo queda el stock, ya anotado. */
function loQueHay(producto: Producto): string {
  const { stock, se_vende_por: forma } = producto;
  return stock < 0
    ? `Todavía ${resumenDeStock(producto)}.`
    : `Ahora hay ${escribirCantidad(stock, forma)}.`;
}

/** Puede ser otra entrega igual a la que quedó sin respuesta: la persona tiene que saber que no sumó. */
const yaEstaba = (clase: 'llegada' | 'correccion', hay: string) =>
  `Ya estaba guardado de antes. ${hay}` +
  (clase === 'llegada' ? ' Si llegó más, toca «Llegó más» otra vez.' : '');

export function useHoja<T extends object>(
  clase: 'llegada' | 'correccion',
  productoId: string,
  nuevo: () => T & { forma: Producto['se_vende_por'] },
  { sesion, sinInternet, noPudoCerrar }: ReturnType<typeof useCatalogo>,
) {
  const router = useRouter();
  const enfocada = useIsFocused();
  const clave = `${clase}:${productoId}`;
  const [borrador, setBorrador] = useState<Borrador<T>>(
    () =>
      (pendientes.get(clave) as Borrador<T> | undefined) ?? {
        ...nuevo(),
        id: randomUUID(),
        aviso: null,
      },
  );
  const [enviando, setEnviando] = useState(false);
  const [yaGuardado, setYaGuardado] = useState<string | null>(null);
  const [anotado, setAnotado] = useState(false);
  const ocupado = useRef(false);

  const cerrar = useCallback(() => {
    if (router.canGoBack()) router.back();
    else router.replace(`/producto/${productoId}`);
  }, [router, productoId]);

  useSinVolver(enviando);
  useReintento(sinInternet);
  // Por si la red se cortó después de la última bajada: la hoja lo dice al abrir.
  useEffect(() => void actualizarCatalogo(), []);
  // Lo que se cambie tras quedar sin respuesta también se conserva.
  useEffect(() => {
    if (pendientes.has(clave)) pendientes.set(clave, borrador);
  }, [clave, borrador]);
  useEffect(() => {
    if (anotado && enfocada) cerrar();
  }, [anotado, enfocada, cerrar]);

  const escribir = (cambios: Partial<Borrador<T>>) =>
    setBorrador((b) => ({ ...b, ...cambios, ...(b.fijo ? {} : { aviso: null }) }));

  const avisar = (aviso: string | null) => setBorrador((b) => ({ ...b, aviso, fijo: false }));

  /**
   * `alChocar`: cómo sigue la hoja si el stock o la forma ya no son los que mostraba. El mismo
   * identificador sirve: eso no se anotó.
   */
  async function enviar(
    pedir: (token: string) => Promise<Resultado<Producto>>,
    alChocar: (codigo: string, producto: Producto, mensaje: string) => Partial<Borrador<T>>,
  ) {
    if (ocupado.current || !sesion) return;
    ocupado.current = true;
    setEnviando(true);
    const soltar = () => {
      ocupado.current = false;
      setEnviando(false);
    };
    // Lo vendido entra antes que lo que llegó o lo que se contó.
    if (verVentas().porEnviar.length > 0) {
      await enviarConPlazo();
      // Contar encima de una venta que aún no entra la restaría dos veces.
      if (clase === 'correccion' && faltaEnviar(productoId)) {
        soltar();
        return avisar(VENTA_POR_ENVIAR);
      }
    }
    const enDuda = pendientes.has(clave);
    const enviado = { ...borrador, aviso: null, fijo: false };
    // Antes de enviar: si la hoja se va sin respuesta, el identificador queda.
    pendientes.set(clave, enviado);
    setBorrador(enviado);

    const resultado = await pedir(sesion.token);

    if (resultado.estado === 'listo') {
      pendientes.delete(clave);
      await guardarEnCatalogo(sesion.token, resultado.datos);
      const hay = loQueHay(resultado.datos);
      const aviso = resultado.repetido ? yaEstaba(clase, hay) : `Listo. ${hay}`;
      dejar('guardado', { id: productoId, aviso });
      return setAnotado(true);
    }
    if (resultado.estado === 'sin_conexion') {
      soltar();
      return avisar(SIN_RESPUESTA);
    }
    const { codigo, mensaje, producto } = resultado;
    if (codigo === 'sesion_cerrada') {
      const cierre = await cerradaPorElServidor(router, sesion.token, mensaje);
      if (cierre !== 'borrada') {
        soltar();
        avisar(cierre === 'fallo' ? NO_PUDO_CERRAR : null);
      }
      return;
    }
    soltar();
    if (!producto) {
      // Un 503 o un rechazo sin producto no dicen si lo de antes llegó.
      if (!enDuda && codigo !== 'no_disponible') pendientes.delete(clave);
      return avisar(mensaje);
    }
    pendientes.delete(clave);
    void guardarEnCatalogo(sesion.token, producto);
    if (codigo === 'ya_guardado') return setYaGuardado(`${mensaje}\n${loQueHay(producto)}`);
    setBorrador((b) => ({ ...b, ...alChocar(codigo, producto, mensaje) }));
  }

  return {
    borrador,
    escribir,
    avisar,
    enviar,
    enviando,
    yaGuardado,
    cerrar,
    sinInternet,
    noPudoCerrar,
  };
}

/** El velo y la hoja. Lo de `pie` queda fijo abajo; lo demás se desplaza. */
export function Ventana({
  children,
  pie,
  compacta = false,
  encima = false,
  alCerrar,
  bloqueada = false,
  bajarSi = 0,
}: {
  children: ReactNode;
  pie?: ReactNode;
  /** En un celular bajo: menos aire, para que con el teclado quepa lo que importa. */
  compacta?: boolean;
  /** Va dentro de la pantalla, por encima de lo demás, y no como otra ruta. */
  encima?: boolean;
  alCerrar: () => void;
  bloqueada?: boolean;
  /** Mientras no sea 0 se muestra lo de abajo, también al salir el teclado; al cambiar, otra vez. */
  bajarSi?: number;
}) {
  const { width, height } = useWindowDimensions();
  const desplazable = useRef<ComponentRef<typeof ScrollView>>(null);
  useEffect(() => {
    if (bajarSi) desplazable.current?.scrollToEnd();
  }, [bajarSi]);
  const { top, bottom } = useSafeAreaInsets();
  const abajo = compacta
    ? Math.max(espacio.entre, bottom + 8)
    : Math.max(26, bottom + espacio.entre);
  return (
    <View
      style={[estilos.velo, encima && estilos.encima]}
      accessibilityViewIsModal={encima || undefined}
    >
      {/* El lector de pantalla cierra con «Cerrar»; tocar fuera es lo mismo. */}
      <Pressable
        style={StyleSheet.absoluteFill}
        onPress={alCerrar}
        disabled={bloqueada}
        accessible={false}
      />
      <KeyboardAvoidingView
        behavior="padding"
        pointerEvents="box-none"
        style={[estilos.lugar, { paddingTop: top + espacio.entre }]}
      >
        <LinearGradient {...lineal(FONDO, width, height * 0.7)} style={estilos.hoja}>
          <ScrollView
            ref={desplazable}
            onLayout={() => {
              if (bajarSi) desplazable.current?.scrollToEnd();
            }}
            style={estilos.desplazable}
            contentContainerStyle={[
              estilos.contenido,
              compacta && estilos.compacto,
              { paddingBottom: pie ? 4 : abajo },
            ]}
            keyboardShouldPersistTaps="handled"
          >
            {compacta ? null : <View style={estilos.asa} />}
            {children}
          </ScrollView>
          {pie ? (
            <View style={[estilos.pie, compacta && estilos.pieCompacto, { paddingBottom: abajo }]}>
              {pie}
            </View>
          ) : null}
        </LinearGradient>
      </KeyboardAvoidingView>
    </View>
  );
}

/** El dibujo, de qué es la hoja y la «X». */
export function Cabeza({
  dibujo,
  compacta = false,
  titulo,
  detalle,
  alCerrar,
  bloqueada,
}: {
  /** El nombre del que sale; `null`, las monedas. */
  dibujo: string | null;
  compacta?: boolean;
  titulo: string;
  detalle: string;
  alCerrar: () => void;
  bloqueada?: boolean;
}) {
  return (
    <View style={[estilos.cabeza, compacta && estilos.cabezaCompacta]}>
      <Marco lado={compacta ? 40 : 60}>
        <Ilustracion nombre={dibujo} lado={compacta ? 30 : 46} />
      </Marco>
      <View style={estilos.titulos}>
        <Text
          style={[estilos.titulo, compacta && estilos.tituloCompacto]}
          accessibilityRole="header"
        >
          {titulo}
        </Text>
        <Text style={[estilos.detalle, compacta && estilos.detalleCompacto]}>{detalle}</Text>
      </View>
      <BotonRedondo icono="cerrar" etiqueta="Cerrar" alTocar={alCerrar} apagado={bloqueada} />
    </View>
  );
}

export function Hoja({
  hoja,
  producto,
  titulo,
  detalle,
  boton,
  apagado = false,
  alTocar,
  bajarSi,
  children,
}: {
  bajarSi?: number;
  hoja: ReturnType<typeof useHoja<object>>;
  producto: Producto;
  titulo: string;
  detalle: string;
  boton: string;
  apagado?: boolean;
  alTocar: () => void;
  /** Las casillas. */
  children: ReactNode;
}) {
  const { borrador, enviando, yaGuardado, cerrar, sinInternet, noPudoCerrar } = hoja;
  const soloVer = useSoloVer();
  const pie = yaGuardado ? (
    <>
      <Aviso texto={yaGuardado} />
      <Boton texto="Entendido" alTocar={cerrar} />
    </>
  ) : (
    <>
      {noPudoCerrar ? <Aviso texto={NO_PUDO_CERRAR} /> : null}
      {borrador.aviso ? <Aviso texto={borrador.aviso} /> : null}
      <NoSeAnota>
        {sinInternet ? <Aviso texto="Necesitas internet para guardar." /> : null}
      </NoSeAnota>
      <Boton
        texto={boton}
        alTocar={alTocar}
        ocupado={enviando}
        apagado={sinInternet || soloVer || apagado}
      />
    </>
  );
  return (
    <>
      <Stack.Screen options={{ gestureEnabled: !enviando }} />
      <Ventana alCerrar={cerrar} bloqueada={enviando} pie={pie} bajarSi={bajarSi}>
        <Cabeza
          dibujo={producto.nombre}
          titulo={titulo}
          detalle={detalle}
          alCerrar={cerrar}
          bloqueada={enviando}
        />
        {yaGuardado ? null : children}
      </Ventana>
    </>
  );
}

const estilos = StyleSheet.create({
  velo: { flex: 1, backgroundColor: conAlfa(color.tinta, 0.45) },
  encima: { ...StyleSheet.absoluteFill, zIndex: 10 },
  lugar: { flex: 1, justifyContent: 'flex-end' },
  hoja: {
    flexShrink: 1,
    borderTopLeftRadius: radio.ventana,
    borderTopRightRadius: radio.ventana,
    overflow: 'hidden',
  },
  // Mide lo que su contenido y, si no cabe, se desplaza.
  desplazable: { flexGrow: 0 },
  contenido: { paddingTop: 14, paddingHorizontal: espacio.margen, gap: 16 },
  compacto: { paddingTop: 10, gap: 10 },
  pie: { paddingTop: espacio.entre, paddingHorizontal: espacio.margen, gap: espacio.entre },
  pieCompacto: { paddingTop: 8, gap: 8 },
  asa: {
    alignSelf: 'center',
    width: 44,
    height: 5,
    borderRadius: 3,
    backgroundColor: conAlfa(color.tinta, 0.22),
  },
  cabeza: { flexDirection: 'row', alignItems: 'center', gap: 14 },
  cabezaCompacta: { gap: 10 },
  titulos: { flex: 1, minWidth: 0 },
  tituloCompacto: { fontSize: 18, lineHeight: 22 },
  detalleCompacto: { fontSize: 14, lineHeight: 18 },
  titulo: {
    fontFamily: letra.semi,
    fontSize: tamanos.encabezado,
    lineHeight: 26,
    color: color.tinta,
  },
  detalle: { fontFamily: letra.normal, fontSize: 15, color: color.tintaSuave },
});
