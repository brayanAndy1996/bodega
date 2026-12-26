// 26 «Venta»: una venta ya hecha, con «Anular venta». Un enlace solo la muestra: la pregunta llega
// abierta nada más que desde «Venta lista», por un recado.
import type { VentaDetalle } from '@mi-bodega/cliente';
import { LinearGradient } from 'expo-linear-gradient';
import { Stack, useFocusEffect, useLocalSearchParams, useRouter } from 'expo-router';
import { useCallback, useEffect, useRef, useState } from 'react';
import { ActivityIndicator, BackHandler, Image, StyleSheet, Text, View } from 'react-native';

import celular from '../../../../docs/diseno/iconos/celular.webp';
import { Aviso } from '../../acceso/Aviso';
import { Boton, BotonClaro } from '../../acceso/Boton';
import { Encabezado } from '../../acceso/Encabezado';
import { Fondo } from '../../acceso/Fondo';
import { Icono } from '../../acceso/Iconos';
import { estiloTarjeta } from '../../acceso/Tarjeta';
import { centimos, escribirCantidad, escribirSoles, vuelto } from '../../calculo';
import { comoQuedo, FIASTE } from '../../clientes/textos';
import { useClientes } from '../../clientes/useClientes';
import { color, conAlfa, degradado, espacio, letra, lineal, tamanos } from '../../diseno';
import { BotonWhatsapp, NoSeAbrio } from '../../mensajes/BotonWhatsapp';
import {
  ENVIAR_DETALLE,
  mensajeDeVenta,
  SIN_INTERNET_EN_VENTA,
} from '../../mensajes/textos';
import { useWhatsapp } from '../../mensajes/useWhatsapp';
import { actualizarCatalogo } from '../../productos/catalogo';
import { NotaSinInternet } from '../../productos/Destacado';
import { useRecado } from '../../productos/recados';
import { sinCortar } from '../../productos/textos';
import { useCatalogo } from '../../productos/useCatalogo';
import { useReintento } from '../../productos/useEnvio';
import { AvisoImpresion } from '../../tiquetera/AvisoImpresion';
import { BotonImprimir } from '../../tiquetera/BotonImprimir';
import { useTiquetera } from '../../tiquetera/elegida';
import { olvidarAviso } from '../../tiquetera/imprimir';
import { deEsteCelular, delServidor } from '../../tiquetera/venta';
import { BotonAnular } from '../../ventas/BotonAnular';
import { type Abierta, abrirVenta, anular, NO_EXISTE } from '../../ventas/hechas';
import { importeDe, resumenDe } from '../../ventas/lineas';
import { Pie } from '../../ventas/Pie';
import { Dinero, PreguntaAnular } from '../../ventas/PreguntaAnular';
import {
  avisosAlTerminar,
  devuelve,
  escribirCuando,
  escribirRedondeo,
  FIADO_NO_ENTRO,
  FIADO_SIGUE_EN_LA_COLA,
  FIADO_YA_ANULADO,
  habiaQueDevolver,
  NO_HACE_FALTA_ANULARLA,
  NO_LE_DEVUELVAS,
  seRestaron,
  SIGUE_EN_LA_COLA,
} from '../../ventas/textos';
import { useVentas } from '../../ventas/useVentas';

const PARA_ANULAR = 'Necesitas internet para anular.';
const PARA_VER = 'Necesitas internet para ver esta venta.';
const SIN_RESPUESTA =
  'No hay conexión con el servidor. Toca «Sí, anular» otra vez: no se anula dos veces.';

export default function Venta() {
  const { id: pedida } = useLocalSearchParams<{ id: string }>();
  // Un enlace puede traerlo en mayúsculas.
  const id = pedida.toLowerCase();
  const router = useRouter();
  const { sesion, sinInternet } = useCatalogo();
  useReintento(sinInternet);
  const { porEnviar } = useVentas();
  const { de } = useClientes();
  const tiquetera = useTiquetera();
  const whatsapp = useWhatsapp();
  const desdeVentaLista = useRecado('preguntar') === id;

  /** `null`: todavía se está abriendo. */
  const [abierta, setAbierta] = useState<Abierta | null>(null);
  const [preguntando, setPreguntando] = useState(desdeVentaLista);
  const [anulando, setAnulando] = useState(false);
  const [fallo, setFallo] = useState<string | null>(null);
  /** Como quedó al anularla desde aquí. */
  const [recien, setRecien] = useState<VentaDetalle | null>(null);
  /** El servidor dijo que ya la había anulado otro. */
  const [yaEstaba, setYaEstaba] = useState<string | null>(null);
  const enCurso = useRef(false);

  const cargar = useCallback(async () => {
    const resultado = await abrirVenta(id);
    // Si no se puede preguntar ahora, la pregunta no sale sola más tarde.
    if (resultado.estado !== 'guardada') setPreguntando(false);
    setAbierta(resultado);
  }, [id]);

  const token = sesion?.token;
  useEffect(() => {
    if (token) void cargar();
  }, [token, cargar]);

  // La que estaba en la cola ya salió de ella.
  const sigueEnLaCola = porEnviar.some((venta) => venta.id === id);
  useEffect(() => {
    if (abierta?.estado === 'por_enviar' && !sigueEnLaCola) void cargar();
  }, [abierta, sigueEnLaCola, cargar]);

  // Al volver la señal se abre sola.
  const faltaba = useRef(sinInternet);
  useEffect(() => {
    if (faltaba.current && !sinInternet && abierta?.estado === 'sin_conexion') void cargar();
    faltaba.current = sinInternet;
  }, [sinInternet, abierta, cargar]);

  const venta = recien ?? (abierta?.estado === 'guardada' ? abierta.venta : null);
  const local =
    abierta?.estado === 'por_enviar' || abierta?.estado === 'no_aceptada' ? abierta.venta : null;
  const anulada = venta !== null && (venta.anulada != null || yaEstaba !== null || recien !== null);
  const pago = venta?.pago ?? local?.pago;
  const fiado = pago?.medio === 'fiado';
  // Con el nombre y la deuda de ahora.
  const cliente = pago?.medio === 'fiado' ? de(pago.cliente_id) : undefined;
  const pregunta = preguntando && venta !== null && !anulada;
  /** Ya está hecho: se vuelve adonde se estaba o, si se vino de «Venta lista», a «Inicio». */
  const terminado = recien !== null || (desdeVentaLista && anulada);
  const salir = useCallback(() => {
    if (desdeVentaLista) router.dismissTo('/inicio');
    // Se llega desde «Ventas», desde una «Cuenta», desde «Ventas por revisar» y desde «Ventas por
    // enviar». Con un enlace no hay de dónde volver.
    else if (router.canGoBack()) router.back();
    else router.dismissTo('/ventas');
  }, [router, desdeVentaLista]);
  const noAnular = useCallback(() => {
    setPreguntando(false);
    setFallo(null);
  }, []);

  useFocusEffect(
    useCallback(() => {
      if (!anulando && !pregunta && !terminado) return;
      const atras = BackHandler.addEventListener('hardwareBackPress', () => {
        // Mientras se envía no se puede volver.
        if (anulando) return true;
        if (pregunta) noAnular();
        else salir();
        return true;
      });
      return () => atras.remove();
    }, [anulando, pregunta, terminado, noAnular, salir]),
  );

  async function siAnular() {
    if (enCurso.current) return;
    enCurso.current = true;
    setAnulando(true);
    setFallo(null);
    const resultado = await anular(id);
    enCurso.current = false;
    setAnulando(false);
    switch (resultado.estado) {
      case 'anulada':
        olvidarAviso(id);
        setRecien(resultado.venta);
        return setPreguntando(false);
      case 'ya_anulada': {
        olvidarAviso(id);
        // El del servidor habla de devolver dinero.
        setYaEstaba(fiado ? FIADO_YA_ANULADO : resultado.mensaje);
        setPreguntando(false);
        const como = await abrirVenta(id);
        if (como.estado === 'guardada') setAbierta(como);
        return;
      }
      case 'fallo':
        if (resultado.mensaje !== NO_EXISTE) return setFallo(resultado.mensaje);
        setPreguntando(false);
        return setAbierta({ estado: 'no_existe', mensaje: resultado.mensaje });
      case 'sin_conexion':
        return setFallo(SIN_RESPUESTA);
    }
  }

  function probarDeNuevo() {
    setAbierta(null);
    void actualizarCatalogo();
    void cargar();
  }

  const hora = venta?.hora ?? local?.hora;
  // Una que anuló otro y todavía no se volvió a leer no se imprime: el papel no lo diría.
  const hayPapel = venta ? !anulada || venta.anulada != null : local !== null;
  const imprimir =
    tiquetera && sesion && hayPapel ? (
      <>
        <AvisoImpresion
          id={id}
          nombre={tiquetera.nombre}
          guardada={abierta?.estado !== 'no_aceptada'}
        />
        <BotonImprimir
          id={id}
          venta={() =>
            venta
              ? delServidor(sesion.bodega.nombre, venta)
              : local && deEsteCelular(sesion.bodega.nombre, local)
          }
        />
      </>
    ) : null;
  function enviarDetalle() {
    if (!venta || !sesion) return;
    // El celular, solo si fue fiada a alguien que lo tiene: si no, WhatsApp pregunta a quién.
    const mensaje = mensajeDeVenta(delServidor(sesion.bodega.nombre, venta));
    whatsapp.abrir(cliente?.celular ?? null, mensaje);
  }
  const barra = recien ? (
    <Pie>
      <Boton texto="Listo" alTocar={salir} />
      {imprimir}
    </Pie>
  ) : local ? (
    <Pie>
      {abierta?.estado === 'por_enviar' ? (
        <NotaSinInternet texto={fiado ? FIADO_SIGUE_EN_LA_COLA : SIGUE_EN_LA_COLA} />
      ) : (
        <Aviso texto={fiado ? FIADO_NO_ENTRO : NO_HACE_FALTA_ANULARLA} />
      )}
      <BotonClaro texto="Ver ventas por enviar" alTocar={() => router.navigate('/por-enviar')} />
      {imprimir}
    </Pie>
  ) : venta && !pregunta && (!anulada || imprimir) ? (
    <Pie>
      {anulada ? null : (
        <>
          {whatsapp.fallo ? <NoSeAbrio /> : null}
          <BotonWhatsapp texto={ENVIAR_DETALLE} apagado={sinInternet} alTocar={enviarDetalle} />
        </>
      )}
      {imprimir}
      {anulada ? null : (
        <View>
          <BotonAnular apagado={sinInternet} alTocar={() => setPreguntando(true)} />
          {sinInternet ? <Text style={estilos.porque}>{SIN_INTERNET_EN_VENTA}</Text> : null}
        </View>
      )}
    </Pie>
  ) : undefined;

  return (
    <View style={estilos.todo}>
      <Stack.Screen options={{ gestureEnabled: !anulando && !terminado }} />
      {/* Con la pregunta puesta, lo de atrás no se lee. */}
      <View
        style={estilos.todo}
        accessibilityElementsHidden={pregunta}
        importantForAccessibility={pregunta ? 'no-hide-descendants' : 'auto'}
      >
        <Fondo barra={barra}>
          <View style={estilos.contenido}>
            <Encabezado
              titulo="Venta"
              sinVolver={anulando}
              alVolver={terminado ? salir : undefined}
            />
            {hora === undefined ? null : <Text style={estilos.cuando}>{escribirCuando(hora)}</Text>}

            {sinInternet && venta && !anulada ? <NotaSinInternet texto={PARA_ANULAR} /> : null}
            {yaEstaba ? <Aviso texto={yaEstaba} /> : null}
            {recien ? <RecienAnulada venta={recien} nombre={cliente?.nombre} /> : null}
            {!recien && venta && venta.anulada != null ? (
              <View style={estilos.antes} accessible>
                <Text style={estilos.antesTitulo}>{`Anulada ${escribirCuando(venta.anulada)}`}</Text>
                <Text style={estilos.antesTexto}>{habiaQueDevolver(venta)}</Text>
              </View>
            ) : null}

            {venta ? (
              <>
                <Total total={venta.total} anulada={anulada} fiado={fiado} />
                <Lineas
                  lineas={venta.lineas.map((linea) => ({
                    texto:
                      linea.modo === 'otro'
                        ? 'Otro monto'
                        : linea.modo === 'unidad'
                          ? `${linea.cantidad} × ${linea.nombre}`
                          : `${escribirCantidad(linea.gramos, 'kilo')} · ${linea.nombre}`,
                    importe: linea.importe,
                  }))}
                />
                {fiado ? (
                  <Fiado
                    aQuien={cliente?.nombre}
                    queda={recien && cliente ? comoQuedo(cliente.deuda) : null}
                  />
                ) : (
                  <ComoPago venta={venta} />
                )}
              </>
            ) : local ? (
              <>
                <Total total={local.total} anulada={false} fiado={fiado} />
                <Lineas
                  lineas={local.lineas.map((linea) => ({
                    texto: resumenDe(linea),
                    importe: importeDe(linea),
                  }))}
                />
                {fiado ? <Fiado aQuien={cliente?.nombre} /> : null}
              </>
            ) : abierta?.estado === 'no_existe' ? (
              <Text style={estilos.mensaje} accessibilityRole="alert">
                {abierta.mensaje}
              </Text>
            ) : abierta?.estado === 'sin_conexion' ? (
              <View style={estilos.sinInternet}>
                <View style={estilos.sombra}>
                  <Image source={celular} resizeMode="contain" style={estilos.dibujo} />
                </View>
                <Text style={estilos.mensaje} accessibilityRole="alert">
                  {PARA_VER}
                </Text>
                <View style={estilos.ancho}>
                  <Boton texto="Probar de nuevo" alTocar={probarDeNuevo} />
                </View>
              </View>
            ) : (
              <ActivityIndicator size="large" color={color.verde} accessibilityLabel="Cargando" />
            )}
          </View>
        </Fondo>
      </View>
      {pregunta ? (
        <PreguntaAnular
          venta={venta}
          cliente={cliente}
          anulando={anulando}
          fallo={fallo}
          alAnular={() => void siAnular()}
          alNo={noAnular}
        />
      ) : null}
    </View>
  );
}

function RecienAnulada({ venta, nombre }: { venta: VentaDetalle; nombre?: string }) {
  return (
    <>
      <LinearGradient
        {...lineal(degradado.boton, 350, 180)}
        style={estilos.hecha}
        accessibilityLiveRegion="polite"
      >
        <View style={estilos.hechaTitulo}>
          <Icono nombre="bien" tamano={22} color={color.blanco} grosor={2.8} />
          <Text style={estilos.hechaPalabras} accessibilityRole="header">
            Venta anulada
          </Text>
        </View>
        {venta.pago.medio === 'fiado' ? (
          <View style={estilos.hechaDinero} accessible>
            <Text style={estilos.hechaTexto}>{seRestaron(centimos(venta.total), nombre)}</Text>
            <Text style={estilos.hechaNoDevuelvas}>{NO_LE_DEVUELVAS}</Text>
          </View>
        ) : (
          <Dinero
            frase={devuelve(venta)}
            total={venta.total}
            style={estilos.hechaDinero}
            texto={estilos.hechaTexto}
            monto={estilos.hechaMonto}
          />
        )}
      </LinearGradient>
      {avisosAlTerminar(venta).map((aviso) => (
        <Text key={aviso} style={estilos.aviso}>
          {aviso}
        </Text>
      ))}
    </>
  );
}

function Total({
  total,
  anulada,
  fiado,
}: {
  total: number;
  anulada: boolean;
  fiado: boolean;
}) {
  const monto = escribirSoles(centimos(total));
  return (
    <View style={estilos.total} accessible>
      <Text style={estilos.rotulo}>{fiado ? FIASTE : 'Cobraste'}</Text>
      {/* Uno largo no cabe con la letra grande. */}
      <Text
        style={[estilos.monto, monto.length > 11 && estilos.largo, anulada && estilos.tachado]}
      >
        {monto}
      </Text>
    </View>
  );
}

function Lineas({ lineas }: { lineas: { texto: string; importe: number }[] }) {
  return (
    <View style={estilos.lineas}>
      {lineas.map((linea, i) => (
        <View key={i} style={estilos.fila} accessible>
          <Text style={estilos.producto}>{sinCortar(linea.texto)}</Text>
          <Text style={estilos.valor}>{escribirSoles(centimos(linea.importe))}</Text>
        </View>
      ))}
    </View>
  );
}

/**
 * A quién se le fió, con el nombre de ahora. Lo que debe se ve en «Cuenta»; aquí, `queda` solo al
 * acabar de anularla.
 */
function Fiado({ aQuien, queda = null }: { aQuien: string | undefined; queda?: string | null }) {
  return (
    <View style={estilos.pago}>
      <Fila texto={aQuien ? 'Fiado a' : 'Fiado'} valor={aQuien} />
      {queda ? <Text style={estilos.queda}>{queda}</Text> : null}
    </View>
  );
}

function ComoPago({ venta: { pago, total, monto_exacto, redondeo } }: { venta: VentaDetalle }) {
  const cambio =
    pago.medio === 'efectivo' ? vuelto(centimos(total), centimos(pago.paga_con)) : null;
  return (
    <View style={estilos.pago}>
      {redondeo > 0 ? (
        <>
          <Fila texto="Suma" valor={escribirSoles(centimos(monto_exacto))} />
          <Fila texto="Redondeo" valor={escribirRedondeo(centimos(redondeo))} />
        </>
      ) : null}
      {pago.medio === 'efectivo' ? (
        <Fila texto="Pagó en efectivo" valor={escribirSoles(centimos(pago.paga_con))} />
      ) : (
        <Fila texto={pago.medio === 'tarjeta' ? 'Pagó con tarjeta' : 'Pagó con Yape o Plin'} />
      )}
      {cambio?.tipo === 'vuelto' ? (
        <Fila texto="Vuelto" valor={escribirSoles(cambio.monto)} />
      ) : null}
    </View>
  );
}

function Fila({ texto, valor }: { texto: string; valor?: string }) {
  return (
    <View style={estilos.fila} accessible>
      <Text style={estilos.concepto}>{texto}</Text>
      {valor ? <Text style={estilos.valor}>{valor}</Text> : null}
    </View>
  );
}

const centrado = { textAlign: 'center', color: color.tinta } as const;

const estilos = StyleSheet.create({
  todo: { flex: 1 },
  contenido: { gap: 14, paddingBottom: 16 },
  cuando: {
    marginTop: -8,
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: 15,
    color: color.tintaSuave,
  },
  porque: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    color: color.tintaSuave,
  },
  antes: {
    paddingVertical: 14,
    paddingHorizontal: 18,
    borderRadius: 20,
    backgroundColor: conAlfa(color.tinta, 0.08),
  },
  antesTitulo: {
    fontFamily: letra.semi,
    fontSize: tamanos.cuerpo,
    lineHeight: 24,
    color: color.tinta,
  },
  antesTexto: {
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    lineHeight: 24,
    color: color.tinta,
  },
  hecha: { padding: 18, borderRadius: 24, gap: 2 },
  hechaTitulo: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'center',
    gap: 10,
  },
  hechaPalabras: { fontFamily: letra.semi, fontSize: 18, color: color.blanco },
  hechaDinero: { paddingTop: 6 },
  hechaTexto: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    color: color.blanco,
  },
  hechaNoDevuelvas: {
    paddingTop: 6,
    textAlign: 'center',
    fontFamily: letra.negrita,
    fontSize: 19,
    lineHeight: 27.5,
    color: color.blanco,
  },
  queda: {
    fontFamily: letra.semi,
    fontSize: tamanos.cuerpo,
    lineHeight: 22.4,
    color: color.verde,
  },
  hechaMonto: {
    textAlign: 'center',
    fontFamily: letra.negrita,
    fontSize: 44,
    lineHeight: 53,
    color: color.blanco,
  },
  aviso: {
    paddingHorizontal: 4,
    fontFamily: letra.normal,
    fontSize: 15,
    lineHeight: 22,
    color: color.tinta,
  },
  total: {
    ...estiloTarjeta,
    borderRadius: 24,
    paddingVertical: 14,
    paddingHorizontal: espacio.margen,
    alignItems: 'center',
  },
  rotulo: { fontFamily: letra.normal, fontSize: tamanos.cuerpo, color: color.tintaSuave },
  monto: { fontFamily: letra.negrita, fontSize: 44, lineHeight: 53, color: color.tinta },
  largo: { fontSize: tamanos.total, lineHeight: 41 },
  tachado: { color: color.tintaSuave, textDecorationLine: 'line-through' },
  lineas: { ...estiloTarjeta, paddingVertical: 14, paddingHorizontal: 18, gap: 9 },
  pago: { ...estiloTarjeta, paddingVertical: 16, paddingHorizontal: 18, gap: 9 },
  fila: { flexDirection: 'row', justifyContent: 'space-between', gap: 10 },
  producto: { flexShrink: 1, fontFamily: letra.normal, fontSize: 15, color: color.tinta },
  concepto: { fontFamily: letra.normal, fontSize: 15, color: color.tintaSuave },
  valor: { flexShrink: 1, fontFamily: letra.normal, fontSize: 15, color: color.tinta },
  mensaje: {
    ...centrado,
    fontFamily: letra.semi,
    fontSize: tamanos.encabezado,
    lineHeight: 28,
  },
  sinInternet: { paddingTop: 46, paddingHorizontal: 10, alignItems: 'center', gap: 18 },
  sombra: { filter: `drop-shadow(0px 16px 16px ${conAlfa(color.tinta, 0.2)})` },
  dibujo: { width: 150, height: 150 },
  ancho: { alignSelf: 'stretch' },
});
