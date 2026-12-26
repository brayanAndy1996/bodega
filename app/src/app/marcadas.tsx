// 34 Ventas por revisar (spec 014): las que llegaron tarde o con algo raro. Revisar no anula ni borra:
// solo pasan abajo.
import type { VentaMarcada } from '@mi-bodega/cliente';
import { LinearGradient } from 'expo-linear-gradient';
import { useRouter } from 'expo-router';
import { useEffect, useRef, useState } from 'react';
import {
  ActivityIndicator,
  FlatList,
  Pressable,
  StyleSheet,
  Text,
  useWindowDimensions,
  View,
} from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { Aviso } from '../acceso/Aviso';
import { Boton } from '../acceso/Boton';
import { Encabezado } from '../acceso/Encabezado';
import { Fondo } from '../acceso/Fondo';
import { Icono } from '../acceso/Iconos';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { centimos, escribirSoles } from '../calculo';
import { color, conAlfa, degradado, espacio, letra, lineal, tactil, tamanos } from '../diseno';
import { actualizarCatalogo } from '../productos/catalogo';
import { Destacado } from '../productos/Destacado';
import { useCatalogo } from '../productos/useCatalogo';
import { useReintento } from '../productos/useEnvio';
import {
  escribirCuando,
  GUARDANDO,
  MEDIOS,
  NINGUNA_POR_REVISAR,
  NUEVAS,
  PARA_VER_MARCADAS,
  POR_REVISAR,
  porQue,
  PUEDE_HABER_MAS,
  SI_LLEGA_UNA,
  YA_LAS_REVISASTE,
  yaRevise,
} from '../ventas/textos';
import { useMarcadas } from '../ventas/useMarcadas';

const NO_MAS = 'No se pudieron traer más. Toca para probar otra vez.';
const CADA_MS = 30_000;

type Fila = { tipo: 'parte'; titulo: string } | { tipo: 'venta'; marcada: VentaMarcada };

export default function VentasPorRevisar() {
  const router = useRouter();
  const { sesion, sinInternet } = useCatalogo();
  useReintento(sinInternet);
  const { ventas, nuevas, estado, mensaje, masFallo, traerMas, refrescar, revisar } =
    useMarcadas();
  const [guardando, setGuardando] = useState(false);
  const [fallo, setFallo] = useState<string | null>(null);
  const { width, height } = useWindowDimensions();
  const { bottom } = useSafeAreaInsets();

  // Al abrirla se piden siempre.
  useEffect(() => {
    if (sesion) refrescar();
  }, [sesion, refrescar]);

  // Al volver la señal se piden otra vez.
  const faltaba = useRef(sinInternet);
  useEffect(() => {
    if (faltaba.current && !sinInternet) refrescar();
    faltaba.current = sinInternet;
  }, [sinInternet, refrescar]);

  // Si solo falló este pedido, con la lista a la vista, se prueba solo.
  const hayLista = ventas.length > 0;
  const fallaSolo = estado === 'sin_conexion' && !sinInternet && hayLista;
  useEffect(() => {
    if (!fallaSolo) return;
    const reloj = setInterval(refrescar, CADA_MS);
    return () => clearInterval(reloj);
  }, [fallaSolo, refrescar]);

  const sinRed = sinInternet || estado === 'sin_conexion';

  async function marcar() {
    setFallo(null);
    setGuardando(true);
    const resultado = await revisar();
    setGuardando(false);
    if (resultado.estado === 'fallo') setFallo(resultado.mensaje);
  }

  function probarDeNuevo() {
    void actualizarCatalogo();
    refrescar();
  }

  const parte = (titulo: string, cuales: VentaMarcada[]): Fila[] =>
    cuales.length > 0
      ? [{ tipo: 'parte', titulo }, ...cuales.map((marcada) => ({ tipo: 'venta' as const, marcada }))]
      : [];
  const filas = [
    ...parte(
      NUEVAS,
      ventas.filter((v) => v.nueva),
    ),
    ...parte(
      YA_LAS_REVISASTE,
      ventas.filter((v) => !v.nueva),
    ),
  ];

  const conBoton = sesion !== null && nuevas > 0;
  const barra = conBoton ? (
    <View
      style={[estilos.pie, { paddingBottom: Math.max(height < 750 ? 14 : espacio.margen, bottom + 12) }]}
    >
      {sinRed ? (
        <Destacado style={estilos.sinInternet}>
          <Text style={estilos.textoAviso}>{PUEDE_HABER_MAS}</Text>
        </Destacado>
      ) : fallo ? (
        <Aviso texto={fallo} />
      ) : null}
      <Boton
        texto={guardando ? GUARDANDO : yaRevise(nuevas)}
        ocupado={guardando}
        apagado={sinRed}
        sinFlecha
        alTocar={() => void marcar()}
      />
    </View>
  ) : undefined;

  return (
    <Fondo fijo barra={barra}>
      <View style={estilos.cabeza}>
        <Encabezado titulo={POR_REVISAR} />
      </View>
      <FlatList
        data={sesion ? filas : []}
        keyExtractor={(fila) => (fila.tipo === 'venta' ? fila.marcada.venta.id : fila.titulo)}
        initialNumToRender={10}
        maxToRenderPerBatch={10}
        windowSize={7}
        contentContainerStyle={[estilos.lista, conBoton && estilos.bajoElBoton]}
        onEndReachedThreshold={0.5}
        // Si falló, solo prueba otra vez quien lo toca.
        onEndReached={() => {
          if (!masFallo) traerMas();
        }}
        // Con `gap` en la lista, la versión web calcula mal cada fila y se atasca al bajar mucho.
        ItemSeparatorComponent={Separador}
        ListHeaderComponent={
          // Sin botón, el aviso va con la lista.
          sinRed && !conBoton && filas.length > 0 ? (
            <Destacado style={[estilos.sinInternet, estilos.arriba]}>
              <Text style={estilos.textoAviso}>{PUEDE_HABER_MAS}</Text>
            </Destacado>
          ) : undefined
        }
        renderItem={({ item }) =>
          item.tipo === 'parte' ? (
            <Text style={estilos.parte} accessibilityRole="header">
              {item.titulo}
            </Text>
          ) : (
            <Tarjeta
              marcada={item.marcada}
              angosta={width < 380}
              alTocar={() => router.navigate(`/ventas/${item.marcada.venta.id}`)}
            />
          )
        }
        ListEmptyComponent={
          estado === 'solo_dueno' ? (
            <Aviso texto={mensaje ?? ''} />
          ) : sesion && estado === 'sin_conexion' ? (
            <View style={estilos.vacia}>
              <Text style={estilos.queDice} accessibilityRole="alert">
                {PARA_VER_MARCADAS}
              </Text>
              <View style={estilos.ancho}>
                <Boton texto="Probar de nuevo" alTocar={probarDeNuevo} />
              </View>
            </View>
          ) : sesion && estado === 'lista' ? (
            <Ninguna />
          ) : (
            <ActivityIndicator size="large" color={color.verde} accessibilityLabel="Cargando" />
          )
        }
        ListFooterComponent={
          masFallo ? (
            <Pressable
              onPress={traerMas}
              accessibilityRole="button"
              accessibilityLabel={NO_MAS}
              style={({ pressed }) => [estilos.noMas, pressed && estilos.tocado]}
            >
              <Text style={estilos.textoNoMas}>{NO_MAS}</Text>
            </Pressable>
          ) : undefined
        }
      />
    </Fondo>
  );
}

/** Toda se toca y abre «Venta». */
function Tarjeta({
  marcada,
  angosta,
  alTocar,
}: {
  marcada: VentaMarcada;
  angosta: boolean;
  alTocar: () => void;
}) {
  const { venta, nueva } = marcada;
  const { primero, lineas, hora, medio, total, anulada } = venta;
  const nombre = lineas > 1 ? `${primero} y ${lineas - 1} más` : primero;
  const monto = escribirSoles(centimos(total));
  const cuando = escribirCuando(hora);
  const motivos = porQue(marcada);
  const oido = [
    'Venta por revisar',
    monto,
    cuando,
    MEDIOS[medio],
    nombre,
    ...(anulada ? ['Anulada'] : []),
  ].join(', ');
  return (
    <Pressable
      onPress={alTocar}
      accessibilityRole="button"
      accessibilityLabel={`${oido}. ${motivos.join(' ')}`}
      style={({ pressed }) => [
        estilos.tarjeta,
        angosta && estilos.tarjetaAngosta,
        pressed && estilos.tocado,
      ]}
    >
      <View style={[estilos.fila, angosta && estilos.filaAngosta]}>
        <View style={estilos.datos}>
          <Text style={[estilos.nombre, anulada && estilos.gris]}>{nombre}</Text>
          <Text style={estilos.detalle}>{`${cuando} · ${MEDIOS[medio]}`}</Text>
        </View>
        <View style={estilos.derecha}>
          <Text style={[estilos.monto, anulada && estilos.tachado]}>{monto}</Text>
          {anulada ? <Text style={estilos.detalle}>Anulada</Text> : null}
        </View>
        <Icono nombre="adelante" tamano={18} color={color.tintaSuave} grosor={1.9} />
      </View>
      <View style={estilos.motivos}>
        {motivos.map((texto, i) => (
          <View key={i} style={estilos.motivo}>
            <View style={[estilos.punto, !nueva && estilos.puntoGris]} />
            <Text style={[estilos.textoMotivo, !nueva && estilos.gris]}>{texto}</Text>
          </View>
        ))}
      </View>
    </Pressable>
  );
}

function Ninguna() {
  // En un celular bajo, más arriba.
  const bajo = useWindowDimensions().height < 750;
  return (
    <View style={[estilos.vacia, !bajo && estilos.vaciaAlta]}>
      <View style={estilos.halo}>
        <LinearGradient {...lineal(degradado.boton, 80, 80)} style={estilos.sello}>
          <Icono nombre="bien" tamano={42} color={color.blanco} grosor={2.8} />
        </LinearGradient>
      </View>
      <Text style={estilos.queDice}>{NINGUNA_POR_REVISAR}</Text>
      <Text style={estilos.siLlega}>{SI_LLEGA_UNA}</Text>
    </View>
  );
}

const Separador = () => <View style={estilos.separador} />;

/** Lo que la hoja del botón se monta sobre la lista, por sus esquinas redondas. */
const MONTADO = 28;

const estilos = StyleSheet.create({
  cabeza: { paddingTop: 26, paddingHorizontal: espacio.margen },
  lista: { paddingTop: espacio.entre, paddingHorizontal: espacio.margen, paddingBottom: 24 },
  bajoElBoton: { paddingBottom: MONTADO + espacio.entre },
  separador: { height: espacio.entre },
  arriba: { marginBottom: espacio.entre },
  parte: { fontFamily: letra.semi, fontSize: tamanos.subtitulo, color: color.tinta },
  tarjeta: {
    ...estiloTarjeta,
    minHeight: tactil.minimo,
    paddingTop: 12,
    paddingRight: 12,
    paddingBottom: 14,
    paddingLeft: 16,
    gap: 10,
  },
  tarjetaAngosta: { paddingRight: 8, paddingLeft: 12 },
  fila: { flexDirection: 'row', alignItems: 'center', gap: 10 },
  filaAngosta: { gap: 6 },
  datos: { flex: 1, minWidth: 0 },
  nombre: { fontFamily: letra.semi, fontSize: 15, lineHeight: 21, color: color.tinta },
  detalle: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  derecha: { alignItems: 'flex-end' },
  monto: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.tinta },
  tachado: { color: color.tintaSuave, textDecorationLine: 'line-through' },
  gris: { color: color.tintaSuave },
  motivos: {
    marginRight: 4,
    paddingTop: 10,
    borderTopWidth: 1,
    borderTopColor: conAlfa(color.tinta, 0.1),
    gap: 8,
  },
  motivo: { flexDirection: 'row', gap: 10 },
  punto: { width: 9, height: 9, borderRadius: 5, marginTop: 7, backgroundColor: color.ambar },
  puntoGris: { backgroundColor: conAlfa(color.tintaSuave, 0.6) },
  textoMotivo: {
    flex: 1,
    fontFamily: letra.normal,
    fontSize: 15,
    lineHeight: 22,
    color: color.tinta,
  },
  pie: {
    marginTop: -MONTADO,
    paddingTop: 14,
    paddingHorizontal: espacio.margen,
    borderTopLeftRadius: MONTADO,
    borderTopRightRadius: MONTADO,
    backgroundColor: color.blanco,
    boxShadow: `0px -8px 24px ${conAlfa(color.tinta, 0.09)}`,
    gap: espacio.entre,
  },
  sinInternet: { paddingVertical: 12, paddingHorizontal: 16 },
  textoAviso: { fontFamily: letra.normal, fontSize: 15, lineHeight: 22, color: color.tinta },
  vacia: { paddingTop: 24, paddingHorizontal: 10, alignItems: 'center', gap: 18 },
  vaciaAlta: { paddingTop: 58 },
  halo: {
    width: 112,
    height: 112,
    borderRadius: 56,
    backgroundColor: conAlfa(color.blanco, 0.6),
    alignItems: 'center',
    justifyContent: 'center',
  },
  sello: {
    width: 80,
    height: 80,
    borderRadius: 40,
    alignItems: 'center',
    justifyContent: 'center',
  },
  queDice: {
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: tamanos.encabezado,
    lineHeight: 28,
    color: color.tinta,
  },
  siLlega: {
    marginTop: -8,
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    lineHeight: 24,
    color: color.tintaSuave,
  },
  ancho: { alignSelf: 'stretch' },
  noMas: {
    marginTop: espacio.entre,
    minHeight: tactil.minimo,
    alignItems: 'center',
    justifyContent: 'center',
  },
  tocado: { opacity: 0.7 },
  textoNoMas: {
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: 15,
    lineHeight: 22,
    color: color.verde,
  },
});
