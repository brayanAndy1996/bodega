// 24 Ventas por enviar (spec 007). Nada de aquí borra una venta que el servidor no tiene. Sin sesión
// (spec 014) muestra solo lo vendido en este celular.
import type { SesionAbierta } from '@mi-bodega/cliente';
import { LinearGradient } from 'expo-linear-gradient';
import { useFocusEffect, useRouter } from 'expo-router';
import { useCallback, useRef, useState } from 'react';
import { ActivityIndicator, FlatList, Pressable, StyleSheet, Text, View } from 'react-native';

import { Aviso } from '../acceso/Aviso';
import { Boton, BotonClaro } from '../acceso/Boton';
import { Encabezado } from '../acceso/Encabezado';
import { Fondo } from '../acceso/Fondo';
import { Icono } from '../acceso/Iconos';
import { useHaySesion } from '../acceso/useHaySesion';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { escribirSoles, type Centimos } from '../calculo';
import { fiadoA } from '../clientes/textos';
import { useClientes } from '../clientes/useClientes';
import { color, conAlfa, degradado, espacio, letra, lineal, tamanos } from '../diseno';
import { verCatalogo } from '../productos/catalogo';
import { useCatalogo } from '../productos/useCatalogo';
import { sinCortar } from '../productos/textos';
import { abrirEntrega } from '../ventas/entrega';
import { importeDe, type Linea, resumenDe } from '../ventas/lineas';
import {
  cuantasVentas,
  cuantosProductos,
  dondeEstan,
  escribirCuando,
  faltanDeOtra,
  faltanEnviar,
  ILEGIBLE,
  MEDIOS,
  noEntraron,
  TODAVIA_NO,
  VER_LA_QUE_VALE,
  YA_ESTABA,
  YA_ESTABA_SIN_SESION,
  YA_LA_VI,
} from '../ventas/textos';
import { sinAnotar, yaEstaban as lasQueYaEstaban } from '../ventas/SinSenal';
import { useEntrega, useQuedaron } from '../ventas/useEntrega';
import { sumaDe, useVentas, useVentasLeidas } from '../ventas/useVentas';
import {
  enviarPendientes,
  type NoAceptada,
  type PorEnviar,
  probarOtraVez,
  verVentas,
  yaLaAnote,
} from '../ventas/ventas';

const NO_BORRES = 'No borres la app ni sus datos: estas ventas se perderían.';
const NO_TODAS = 'No todas entraron. La app sigue probando sola.';
const TRABADA = 'El servidor todavía no pudo recibirla. La app sigue probando.';
const AVISALE = 'Avísale a quien te alquila la app.';
const TAMPOCO = 'Tampoco entró esta vez. Anótala en tu cuaderno y toca «Ya la anoté».';
const NO_PUDO_ANOTAR = 'Tu celular no pudo guardarlo. Toca otra vez.';
const DIA_MS = 24 * 60 * 60 * 1000;

const detalleDe = ({ hora, lineas }: PorEnviar | NoAceptada) =>
  `${escribirCuando(hora)} · ${cuantosProductos(lineas.length)}`;

type Fila =
  | { tipo: 'venta'; venta: PorEnviar | NoAceptada }
  | { tipo: 'no_borres' }
  | { tipo: 'anotadas'; cuantas: number; suma: Centimos };

export default function VentasPorEnviar() {
  const hay = useHaySesion();
  if (hay === null) return <Cargando />;
  return hay === 'si' ? <ConSesion /> : <SinSesion noSeSabe={hay === 'no_se_sabe'} />;
}

function Cargando() {
  return (
    <Fondo>
      <ActivityIndicator size="large" color={color.verde} accessibilityLabel="Cargando" />
    </Fondo>
  );
}

function ConSesion() {
  const { sesion } = useCatalogo();
  const leidas = useVentasLeidas(sesion);
  const { de } = useClientes();
  // Mientras tanto no se muestra nada: si se cerró, `useCatalogo` ya está yendo a «Ingreso».
  if (!sesion || !leidas) return <Cargando />;
  return <Lista sesion={sesion} nombreDe={(id) => de(id)?.nombre} />;
}

/** Lo que falta sale solo desde aquí, con el pase de cada bodega. */
function SinSesion({
  noSeSabe,
}: {
  /** El celular no pudo leer si hay una sesión: puede haber ventas que aquí no se ven. */
  noSeSabe: boolean;
}) {
  const [leida, setLeida] = useState(false);
  useFocusEffect(
    useCallback(() => {
      void abrirEntrega().then(() => setLeida(true));
    }, []),
  );
  if (!leida) return <Cargando />;
  return <Lista sesion={null} ilegible={noSeSabe} />;
}

function Lista({
  sesion,
  nombreDe,
  ilegible = false,
}: {
  /** `null`: sin sesión no se ve nada de la bodega, ni se puede probar otra vez. */
  sesion: SesionAbierta | null;
  nombreDe?: (cliente: string) => string | undefined;
  ilegible?: boolean;
}) {
  const router = useRouter();
  const ventas = useVentas();
  const [abiertas, setAbiertas] = useState<ReadonlySet<string>>(new Set());
  const [enviando, setEnviando] = useState(false);
  const ocupado = useRef(false);
  /** Cómo quedó el último toque; vale mientras sigan faltando las mismas. */
  const [quedo, setQuedo] = useState<{ texto: string; cuantas: number } | null>(null);
  const quedaron = useQuedaron();
  /** Sin sesión, después de tocar dice cómo le fue al último intento, también a los que hace sola. */
  const debajo =
    quedo && quedaron
      ? { texto: quedaron.sinRed ? TODAVIA_NO : NO_TODAS, cuantas: quedaron.cuantas }
      : quedo;
  /** Una que se probó sin red: se dice también arriba, que es donde se tocó. */
  const [sinRed, setSinRed] = useState(false);
  // Las que se están probando siguen con las no aceptadas hasta que se sepa en qué quedaron.
  const [probando, setProbando] = useState<NoAceptada[]>([]);
  const enCurso = useRef(new Set<string>());
  const [avisos, setAvisos] = useState<Record<string, string>>({});
  const noSeLee = ventas.ilegible || ilegible;

  const enPrueba = new Set(probando.map((venta) => venta.id));
  const porEnviar = ventas.porEnviar.filter((venta) => !enPrueba.has(venta.id));
  // Sin sesión, las que no tienen con qué salir esperan a que alguien vuelva a entrar.
  const salen = porEnviar.length - (useEntrega()?.alEntrar ?? 0);
  const noAceptadas = [
    ...sinAnotar(ventas.noAceptadas),
    ...probando.filter((venta) => ventas.porEnviar.some((v) => v.id === venta.id)),
  ].sort((a, b) => a.hora - b.hora);
  const yaEstaban = lasQueYaEstaban(ventas.noAceptadas);
  const anotadas = ventas.noAceptadas.filter((venta) => venta.anotada && !venta.enCuentas);

  const comoFila = (venta: PorEnviar | NoAceptada): Fila => ({ tipo: 'venta', venta });
  const filas: Fila[] = [
    ...porEnviar.map(comoFila),
    ...(porEnviar.length > 0 ? [{ tipo: 'no_borres' as const }] : []),
    ...(anotadas.length > 0
      ? [{ tipo: 'anotadas' as const, cuantas: anotadas.length, suma: sumaDe(anotadas) }]
      : []),
    ...anotadas.map(comoFila),
  ];

  /** Un fiado dice a quién, si se sabe su nombre. */
  const tituloDe = ({ total, pago }: PorEnviar | NoAceptada) =>
    `${escribirSoles(total)} · ${
      pago.medio === 'fiado' ? fiadoA(nombreDe?.(pago.cliente_id)) : MEDIOS[pago.medio]
    }`;

  async function enviar() {
    if (ocupado.current) return;
    ocupado.current = true;
    setEnviando(true);
    setQuedo(null);
    setSinRed(false);
    const antes = verVentas().porEnviar.length;
    await enviarPendientes();
    const quedan = verVentas().porEnviar;
    const noHayRed =
      !quedan.some((venta) => venta.trabada) ||
      (quedan.length === antes && verCatalogo().fallo?.estado === 'sin_conexion');
    setQuedo({ texto: noHayRed ? TODAVIA_NO : NO_TODAS, cuantas: quedan.length });
    ocupado.current = false;
    setEnviando(false);
  }

  const avisar = (id: string, texto: string) => setAvisos((a) => ({ ...a, [id]: texto }));

  async function probar(venta: NoAceptada) {
    // El segundo toque puede llegar antes de que el botón se apague.
    if (enCurso.current.has(venta.id)) return;
    enCurso.current.add(venta.id);
    setProbando((p) => [...p, venta]);
    setSinRed(false);
    avisar(venta.id, '');
    const resultado = await probarOtraVez(venta.id);
    enCurso.current.delete(venta.id);
    setProbando((p) => p.filter((v) => v.id !== venta.id));
    if (resultado === 'fallo') return avisar(venta.id, NO_PUDO_ANOTAR);
    const { noAceptadas: rechazadas, porEnviar: faltan } = verVentas();
    if (rechazadas.some((v) => v.id === venta.id)) return avisar(venta.id, TAMPOCO);
    if (faltan.some((v) => v.id === venta.id && !v.trabada)) {
      setQuedo({ texto: TODAVIA_NO, cuantas: faltan.length });
      setSinRed(true);
    }
  }

  async function anotar(id: string) {
    avisar(id, '');
    if ((await yaLaAnote(id)) === 'fallo') avisar(id, NO_PUDO_ANOTAR);
  }

  const tocar = (id: string) =>
    setAbiertas((a) => {
      const nuevas = new Set(a);
      if (!nuevas.delete(id)) nuevas.add(id);
      return nuevas;
    });

  return (
    <Fondo fijo>
      <View style={estilos.cabeza}>
        <Encabezado
          titulo="Ventas por enviar"
          alVolver={
            sesion
              ? undefined
              : () => (router.canGoBack() ? router.back() : router.replace('/ingreso'))
          }
        />
      </View>
      <FlatList
        data={filas}
        keyExtractor={(fila) => (fila.tipo === 'venta' ? fila.venta.id : fila.tipo)}
        initialNumToRender={10}
        maxToRenderPerBatch={10}
        windowSize={7}
        extraData={[abiertas, nombreDe]}
        contentContainerStyle={estilos.lista}
        ListHeaderComponent={
          <View style={estilos.arriba}>
            {noAceptadas.length > 0 ? (
              <View style={estilos.noEntraron}>
                <View style={estilos.cuales} accessibilityRole="alert">
                  <Text style={estilos.tituloRojo}>
                    {noEntraron(noAceptadas.length, sumaDe(noAceptadas))}
                  </Text>
                  <Text style={estilos.textoRojo}>
                    {noAceptadas.length === 1
                      ? 'Anótala en tu cuaderno.'
                      : 'Anótalas en tu cuaderno.'}
                  </Text>
                  {sinRed ? <Text style={estilos.textoRojo}>{TODAVIA_NO}</Text> : null}
                </View>
                {noAceptadas.map((venta) => (
                  <NoEntro
                    key={venta.id}
                    venta={venta}
                    titulo={tituloDe(venta)}
                    probando={enPrueba.has(venta.id)}
                    aviso={avisos[venta.id]}
                    alProbar={sesion ? () => void probar(venta) : undefined}
                    alAnotar={() => void anotar(venta.id)}
                  />
                ))}
              </View>
            ) : null}
            {yaEstaban.map((venta) => (
              <YaEstaba
                key={venta.id}
                venta={venta}
                titulo={tituloDe(venta)}
                aviso={avisos[venta.id]}
                alVer={sesion ? () => router.navigate(`/ventas/${venta.id}`) : undefined}
                alVista={() => void anotar(venta.id)}
              />
            ))}
            {noSeLee ? <Aviso texto={ILEGIBLE} /> : null}
            {porEnviar.length > 0 ? (
              <LinearGradient {...lineal(degradado.destacado, 350, 250)} style={estilos.tarjeta}>
                <View style={estilos.cuantas}>
                  <View style={estilos.circulo}>
                    <Icono nombre="nube" tamano={26} color={color.verde} grosor={1.9} />
                  </View>
                  <View style={estilos.datos}>
                    <Text style={estilos.faltan} accessibilityRole="header">
                      {faltanEnviar(porEnviar.length)}
                    </Text>
                    <Text style={estilos.suma}>{escribirSoles(sumaDe(porEnviar))}</Text>
                  </View>
                </View>
                <Text style={estilos.explica} accessibilityLiveRegion="polite">
                  {dondeEstan(porEnviar.length, salen)}
                </Text>
                {salen > 0 ? (
                  <Boton
                    texto={enviando ? 'Enviando…' : 'Enviar ahora'}
                    ocupado={enviando}
                    alTocar={() => void enviar()}
                  />
                ) : null}
                {salen > 0 && debajo?.cuantas === salen ? (
                  <Text style={estilos.explica} accessibilityRole="alert">
                    {debajo.texto}
                  </Text>
                ) : null}
              </LinearGradient>
            ) : noAceptadas.length === 0 &&
              yaEstaban.length === 0 &&
              ventas.deOtras === 0 &&
              !noSeLee ? (
              <Vacia />
            ) : null}
          </View>
        }
        ListFooterComponent={
          ventas.deOtras > 0 ? (
            <View style={estilos.yaEstaba}>
              <Text style={estilos.queDice}>{faltanDeOtra(ventas.deOtras)}</Text>
            </View>
          ) : undefined
        }
        renderItem={({ item }) =>
          item.tipo === 'venta' ? (
            <Venta
              venta={item.venta}
              titulo={tituloDe(item.venta)}
              abierta={abiertas.has(item.venta.id)}
              alTocar={() => tocar(item.venta.id)}
            />
          ) : item.tipo === 'no_borres' ? (
            <Text style={estilos.noBorres}>{NO_BORRES}</Text>
          ) : (
            <View style={estilos.anotadas}>
              <Text style={estilos.tituloAnotadas} accessibilityRole="header">
                Anotadas aparte
              </Text>
              <Text style={estilos.detalle}>
                {`${cuantasVentas(item.cuantas)} · ${escribirSoles(item.suma)}`}
              </Text>
            </View>
          )
        }
      />
    </Fondo>
  );
}

function Venta({
  venta,
  titulo,
  abierta,
  alTocar,
}: {
  venta: PorEnviar | NoAceptada;
  titulo: string;
  abierta: boolean;
  alTocar: () => void;
}) {
  // Una anotada no tiene `trabada`: ya no se envía.
  const trabada = 'trabada' in venta && venta.trabada;
  /** Lo que dijo el servidor: entrará cuando se active. */
  const enEspera = 'enEspera' in venta ? venta.enEspera : undefined;
  return (
    <View style={estilos.venta}>
      <Pressable
        onPress={alTocar}
        accessibilityRole="button"
        accessibilityLabel={`${titulo}, ${detalleDe(venta)}`}
        accessibilityState={{ expanded: abierta }}
        style={({ pressed }) => [estilos.fila, pressed && estilos.tocado]}
      >
        <View style={estilos.datos}>
          <Text style={estilos.titulo}>{titulo}</Text>
          <Text style={estilos.detalle}>{detalleDe(venta)}</Text>
        </View>
        <View style={abierta ? estilos.arribaFlecha : estilos.abajoFlecha}>
          <Icono nombre="adelante" tamano={20} color={color.tintaSuave} grosor={1.9} />
        </View>
      </Pressable>
      {abierta ? <Lineas lineas={venta.lineas} /> : null}
      {enEspera ? (
        <Text style={estilos.nota}>{enEspera}</Text>
      ) : trabada ? (
        <View>
          <Text style={estilos.nota}>{TRABADA}</Text>
          {Date.now() - venta.hora >= DIA_MS ? <Text style={estilos.nota}>{AVISALE}</Text> : null}
        </View>
      ) : null}
    </View>
  );
}

function Lineas({ lineas }: { lineas: Linea[] }) {
  return (
    <View style={estilos.lineas}>
      {lineas.map((linea) => (
        <View key={linea.clave} style={estilos.linea} accessible>
          <Text style={estilos.producto}>{sinCortar(resumenDe(linea))}</Text>
          <Text style={estilos.importe}>{escribirSoles(importeDe(linea))}</Text>
        </View>
      ))}
    </View>
  );
}

/** Una que el servidor no aceptó, con sus líneas siempre a la vista. */
function NoEntro({
  venta,
  titulo,
  probando,
  aviso,
  alProbar,
  alAnotar,
}: {
  venta: NoAceptada;
  titulo: string;
  probando: boolean;
  aviso: string | undefined;
  /** Sin sesión no hay: se prueba al volver a entrar. */
  alProbar: (() => void) | undefined;
  alAnotar: () => void;
}) {
  const [pregunta, setPregunta] = useState(false);
  return (
    <View style={estilos.noEntro}>
      <View>
        <Text style={estilos.titulo}>{titulo}</Text>
        <Text style={estilos.detalle}>{detalleDe(venta)}</Text>
      </View>
      <Lineas lineas={venta.lineas} />
      <Text style={[estilos.nota, estilos.enRojo]}>{venta.mensaje}</Text>
      {aviso ? (
        <Text style={[estilos.nota, estilos.fuerte]} accessibilityRole="alert">
          {aviso}
        </Text>
      ) : null}
      {pregunta ? <Text style={estilos.pregunta}>¿Ya está en tu cuaderno?</Text> : null}
      <View style={estilos.botones}>
        {pregunta ? (
          <>
            <View style={estilos.datos}>
              <BotonClaro texto="Sí, ya la anoté" suave compacto alTocar={alAnotar} />
            </View>
            <View style={estilos.datos}>
              <BotonClaro texto="No" suave compacto alTocar={() => setPregunta(false)} />
            </View>
          </>
        ) : (
          <>
            {alProbar ? (
              <View style={estilos.datos}>
                <BotonClaro
                  texto={probando ? 'Enviando…' : 'Probar otra vez'}
                  suave
                  compacto
                  ocupado={probando}
                  alTocar={alProbar}
                />
              </View>
            ) : null}
            <View style={estilos.datos}>
              <BotonClaro
                texto="Ya la anoté"
                suave
                compacto
                apagado={probando}
                alTocar={() => setPregunta(true)}
              />
            </View>
          </>
        )}
      </View>
    </View>
  );
}

/** Una que ya estaba en las cuentas con otros datos: ni suma ni va al cuaderno. */
function YaEstaba({
  venta,
  titulo,
  aviso,
  alVer,
  alVista,
}: {
  venta: NoAceptada;
  titulo: string;
  aviso: string | undefined;
  /** Sin sesión no se puede abrir la que vale. */
  alVer: (() => void) | undefined;
  alVista: () => void;
}) {
  return (
    <View style={estilos.yaEstaba}>
      <Text style={estilos.queDice} accessibilityRole="alert">
        {alVer ? YA_ESTABA : YA_ESTABA_SIN_SESION}
      </Text>
      <View style={estilos.noEntro}>
        <View accessible>
          <Text style={estilos.titulo}>{titulo}</Text>
          <Text style={estilos.detalle}>{detalleDe(venta)}</Text>
        </View>
        <Lineas lineas={venta.lineas} />
        {aviso ? (
          <Text style={[estilos.nota, estilos.fuerte]} accessibilityRole="alert">
            {aviso}
          </Text>
        ) : null}
        <View style={estilos.botones}>
          {alVer ? (
            <View style={estilos.datos}>
              <BotonClaro texto={VER_LA_QUE_VALE} suave compacto alTocar={alVer} />
            </View>
          ) : null}
          <View style={estilos.datos}>
            <BotonClaro texto={YA_LA_VI} suave compacto alTocar={alVista} />
          </View>
        </View>
      </View>
    </View>
  );
}

function Vacia() {
  return (
    <View style={estilos.vacia}>
      <View style={estilos.halo}>
        <LinearGradient {...lineal(degradado.boton, 80, 80)} style={estilos.sello}>
          <Icono nombre="bien" tamano={42} color={color.blanco} grosor={2.8} />
        </LinearGradient>
      </View>
      <Text style={estilos.ninguna}>No falta enviar ninguna venta.</Text>
    </View>
  );
}

const texto = { fontFamily: letra.normal, fontSize: 15, color: color.tinta } as const;

const estilos = StyleSheet.create({
  cabeza: { paddingTop: 26, paddingHorizontal: espacio.margen },
  lista: {
    paddingTop: espacio.entre,
    paddingHorizontal: espacio.margen,
    paddingBottom: 24,
    gap: espacio.entre,
  },
  arriba: { gap: espacio.entre },
  noEntraron: { borderRadius: 24, backgroundColor: color.rojoSuave, padding: 16, gap: 12 },
  cuales: { paddingHorizontal: 2 },
  yaEstaba: { borderRadius: 24, backgroundColor: conAlfa(color.tinta, 0.08), padding: 16, gap: 12 },
  queDice: { ...texto, lineHeight: 22, paddingHorizontal: 2 },
  tituloRojo: {
    fontFamily: letra.semi,
    fontSize: tamanos.subtitulo,
    lineHeight: 24,
    color: color.rojo,
  },
  textoRojo: { ...texto, color: color.rojo },
  noEntro: {
    borderRadius: 18,
    backgroundColor: conAlfa(color.blanco, 0.88),
    paddingVertical: 14,
    paddingHorizontal: 16,
    gap: 10,
  },
  botones: { flexDirection: 'row', gap: 10 },
  pregunta: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.tinta },
  tarjeta: {
    borderRadius: 24,
    borderWidth: 1,
    borderColor: color.blanco,
    padding: 18,
    gap: 12,
  },
  cuantas: { flexDirection: 'row', alignItems: 'center', gap: 12 },
  circulo: {
    width: 50,
    height: 50,
    borderRadius: 25,
    backgroundColor: color.tarjeta,
    alignItems: 'center',
    justifyContent: 'center',
  },
  datos: { flex: 1, minWidth: 0 },
  faltan: { fontFamily: letra.semi, fontSize: 18, lineHeight: 24, color: color.tinta },
  suma: { fontFamily: letra.negrita, fontSize: 26, lineHeight: 31, color: color.tinta },
  explica: { ...texto, fontSize: tamanos.detalle, lineHeight: 20 },
  venta: { ...estiloTarjeta, paddingVertical: 12, paddingHorizontal: 16, gap: 10 },
  fila: { minHeight: 48, flexDirection: 'row', alignItems: 'center', gap: 10 },
  tocado: { opacity: 0.7 },
  titulo: {
    fontFamily: letra.semi,
    fontSize: tamanos.cuerpo,
    lineHeight: 22,
    color: color.tinta,
  },
  detalle: { fontFamily: letra.normal, fontSize: tamanos.detalle, color: color.tintaSuave },
  abajoFlecha: { transform: [{ rotate: '90deg' }] },
  arribaFlecha: { transform: [{ rotate: '-90deg' }] },
  lineas: {
    paddingTop: 10,
    borderTopWidth: 1,
    borderTopColor: conAlfa(color.tinta, 0.1),
    gap: 6,
  },
  linea: { flexDirection: 'row', justifyContent: 'space-between', gap: 10 },
  producto: { ...texto, flexShrink: 1 },
  importe: texto,
  nota: { ...texto, fontSize: tamanos.detalle, lineHeight: 20 },
  enRojo: { color: color.rojo },
  fuerte: { fontFamily: letra.semi },
  noBorres: {
    paddingHorizontal: 6,
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  anotadas: {
    paddingTop: espacio.entre,
    flexDirection: 'row',
    flexWrap: 'wrap',
    alignItems: 'baseline',
    justifyContent: 'space-between',
    columnGap: 10,
  },
  tituloAnotadas: { fontFamily: letra.semi, fontSize: tamanos.subtitulo, color: color.tinta },
  vacia: { paddingVertical: 40, paddingHorizontal: 10, alignItems: 'center', gap: 18 },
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
  ninguna: {
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: tamanos.encabezado,
    lineHeight: 28,
    color: color.tinta,
  },
});
