// 35 «Gastos y compras» (spec 016): lo del mes, con su suma. Se llega desde la tarjeta de «Resumen».
// Cada compra abre su hoja (35b y 52, spec 023).
import type { Compra, Gasto } from '@mi-bodega/cliente';
import { useRouter } from 'expo-router';
import { type ReactNode, useEffect, useRef, useState, useSyncExternalStore } from 'react';
import {
  ActivityIndicator,
  FlatList,
  Image,
  Pressable,
  StyleSheet,
  Text,
  useWindowDimensions,
  View,
} from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import celular from '../../../docs/diseno/iconos/celular.webp';
import monedas from '../../../docs/diseno/iconos/monedas.webp';
import { Aviso } from '../acceso/Aviso';
import { Boton } from '../acceso/Boton';
import { Encabezado } from '../acceso/Encabezado';
import { Fondo } from '../acceso/Fondo';
import { Icono } from '../acceso/Iconos';
import { NO_PUDO_CERRAR } from '../acceso/navegacion';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { color, conAlfa, espacio, letra, tactil, tamanos } from '../diseno';
import { HojaCompra } from '../gastos/HojaCompra';
import { HojaGasto } from '../gastos/HojaGasto';
import { PreguntaQuitar } from '../gastos/PreguntaQuitar';
import {
  anotado,
  ANOTAR,
  cantidadDe,
  COMO_SE_ANOTA,
  cuantasCompras,
  cuantosGastos,
  FALTA_LO_PAGADO,
  laAnoto,
  LADOS,
  NECESITA_INTERNET,
  NO_MAS,
  nombreDelMes,
  pagadoDe,
  PARA_VER,
  PROBAR,
  PUEDE_FALTAR,
  quitarDicho,
  QUITASTE,
  sinLoPagado,
  sinNada,
  soles,
  TITULO,
} from '../gastos/textos';
import { type Fila, type Pagina, useMes } from '../gastos/useMes';
import { actualizarCatalogo } from '../productos/catalogo';
import { NotaSinInternet } from '../productos/Destacado';
import { NoSeAnota, useSoloVer } from '../plan/NoSeAnota';
import { useCatalogo } from '../productos/useCatalogo';
import { useReintento } from '../productos/useEnvio';
import { Periodos } from '../resumen/Piezas';
import { useReposo } from '../ventas/ConHoja';
import { Flechas } from '../ventas/Flechas';
import { TarjetaSuma } from '../ventas/TarjetaSuma';
import { nombreDelDia } from '../ventas/textos';
import { sesionDeVentas, suscribirVentas } from '../ventas/ventas';

const ETIQUETAS_DE_MES = ['Mes anterior', 'Mes siguiente'] as const;
const CADA_MS = 30_000;

export default function GastosYCompras() {
  const sesion = useSyncExternalStore(suscribirVentas, sesionDeVentas);
  const [deQuien, setDeQuien] = useState(sesion?.token);
  if (sesion && sesion.token !== deQuien) setDeQuien(sesion.token);
  // Con otra sesión se monta de nuevo: ni la lista, ni lo escrito, ni los avisos pasan a ella. Al
  // quedar sin ninguna no: montada de nuevo iría a la bienvenida, sin decir por qué se cerró.
  return <DeUnaSesion key={deQuien ?? ''} />;
}

function DeUnaSesion() {
  const router = useRouter();
  const { sesion, sinInternet, noPudoCerrar } = useCatalogo();
  useReintento(sinInternet);
  const {
    lado,
    pagina,
    filas,
    estado,
    mensaje,
    masFallo,
    trayendoMas,
    irA,
    elegir,
    traerMas,
    refrescar,
    renovar,
    soloDueno,
  } = useMes();
  const [anotando, setAnotando] = useState(false);
  const [quitando, setQuitando] = useState<{ gasto: Gasto; hoy: string } | null>(null);
  const [abierta, setAbierta] = useState<{ compra: Compra; hoy: string } | null>(null);
  const [aviso, setAviso] = useState<{ texto: string; bueno: boolean } | null>(null);
  const laLista = useRef<FlatList<Fila>>(null);
  const { reposa, reposar } = useReposo();
  const { height } = useWindowDimensions();
  const { bottom } = useSafeAreaInsets();
  const bajo = height < 750;
  const abajo = Math.max(bajo ? 14 : espacio.margen, bottom + 12);

  // Al volver la señal se pide otra vez.
  const faltaba = useRef(sinInternet);
  useEffect(() => {
    if (faltaba.current && !sinInternet) refrescar();
    faltaba.current = sinInternet;
  }, [sinInternet, refrescar]);
  // Si solo falló este pedido, sin nada que mostrar, se prueba solo.
  const fallaSolo = estado === 'sin_conexion' && !sinInternet && !pagina;
  useEffect(() => {
    if (!fallaSolo) return;
    const reloj = setInterval(refrescar, CADA_MS);
    return () => clearInterval(reloj);
  }, [fallaSolo, refrescar]);

  // Con la sesión cerrada que el celular no pudo borrar, tampoco queda nada a la vista.
  const ajeno = estado === 'solo_dueno' || noPudoCerrar;
  const cargando = estado === 'cargando';
  const sinRed = sinInternet || estado === 'sin_conexion';

  function probarDeNuevo() {
    void actualizarCatalogo();
    refrescar();
  }

  /** Se cierra lo que esté encima, sin que un segundo toque caiga en lo de atrás. */
  function cerrar() {
    reposar();
    setAnotando(false);
    setQuitando(null);
    setAbierta(null);
  }

  function conAviso(texto: string, bueno: boolean) {
    cerrar();
    setAviso({ texto, bueno });
    // El aviso va arriba de la lista: que se vea.
    laLista.current?.scrollToOffset({ offset: 0, animated: false });
    renovar();
  }

  function ajenoAhora(texto: string) {
    cerrar();
    setAviso(null);
    soloDueno(texto);
  }

  const conBoton = !ajeno && lado === 'gastos';
  // Sin lista, además, tampoco se ofrece anotar si el pedido no llegó.
  const soloVer = useSoloVer();
  const apagado = sinInternet || soloVer || (estado === 'sin_conexion' && !pagina);
  const barra = conBoton ? (
    <View style={[estilos.pie, { paddingBottom: abajo }]}>
      <Boton
        texto={ANOTAR}
        icono="mas"
        apagado={apagado}
        alTocar={() => {
          setAviso(null);
          setAnotando(true);
        }}
      />
      <NoSeAnota>
        {apagado ? <Text style={estilos.necesita}>{NECESITA_INTERNET}</Text> : null}
      </NoSeAnota>
    </View>
  ) : undefined;

  const encima = !ajeno && (anotando || quitando !== null || abierta !== null);

  return (
    <View style={estilos.todo}>
      {/* Con algo encima, el lector de pantalla no anda por lo de atrás. */}
      <View
        style={estilos.todo}
        importantForAccessibility={encima ? 'no-hide-descendants' : 'auto'}
        pointerEvents={reposa ? 'none' : 'auto'}
      >
        <Fondo fijo barra={barra}>
          <View style={estilos.cabeza}>
            <Encabezado titulo={TITULO} />
          </View>
          <FlatList
            ref={laLista}
            key={`${lado} ${pagina?.mes ?? ''}`}
            data={ajeno || cargando || !sesion ? [] : filas}
            keyExtractor={(fila) => fila.id}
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
              ajeno ? (
                <Aviso texto={noPudoCerrar ? NO_PUDO_CERRAR : (mensaje ?? '')} />
              ) : (
                <View style={estilos.arriba}>
                  <Periodos
                    opciones={LADOS}
                    elegido={lado}
                    alElegir={(otro) => {
                      setAviso(null);
                      elegir(otro);
                    }}
                  />
                  {aviso ? <Aviso texto={aviso.texto} bueno={aviso.bueno} /> : null}
                  {pagina && sinRed ? <NotaSinInternet texto={PUEDE_FALTAR} /> : null}
                  {pagina ? (
                    <Flechas
                      texto={nombreDelMes(pagina.mes, pagina.hoy)}
                      anterior={pagina.anterior}
                      siguiente={pagina.siguiente}
                      etiquetas={ETIQUETAS_DE_MES}
                      cargando={cargando}
                      irA={(mes) => {
                        setAviso(null);
                        irA(mes);
                      }}
                    />
                  ) : null}
                  {pagina && !cargando && filas.length > 0 ? (
                    <Suma pagina={pagina} junta={bajo} />
                  ) : null}
                </View>
              )
            }
            renderItem={({ item }) =>
              'concepto' in item ? (
                <FilaDeGasto
                  gasto={item}
                  hoy={pagina!.hoy}
                  apagado={soloVer}
                  alTocar={() => {
                    setAviso(null);
                    setQuitando({ gasto: item, hoy: pagina!.hoy });
                  }}
                />
              ) : (
                <FilaDeCompra
                  compra={item}
                  hoy={pagina!.hoy}
                  alTocar={() => {
                    setAviso(null);
                    setAbierta({ compra: item, hoy: pagina!.hoy });
                  }}
                />
              )
            }
            ListEmptyComponent={
              ajeno ? undefined : sesion && pagina && !cargando ? (
                <SinLista dibujo={monedas} texto={sinNada(lado, pagina.mes, pagina.hoy)} />
              ) : sesion && !pagina && estado === 'sin_conexion' ? (
                <SinLista dibujo={celular} texto={PARA_VER[lado]}>
                  <View style={estilos.ancho}>
                    <Boton texto={PROBAR} alTocar={probarDeNuevo} />
                  </View>
                </SinLista>
              ) : (
                <ActivityIndicator
                  style={estilos.despues}
                  size="large"
                  color={color.verde}
                  accessibilityLabel="Cargando"
                />
              )
            }
            ListFooterComponent={
              ajeno ? undefined : (
                <>
                  {trayendoMas ? (
                    <ActivityIndicator
                      style={estilos.despues}
                      color={color.verde}
                      accessibilityLabel="Cargando"
                    />
                  ) : masFallo && !cargando ? (
                    <Pressable
                      onPress={traerMas}
                      accessibilityRole="button"
                      accessibilityLabel={NO_MAS}
                      style={({ pressed }) => [estilos.noMas, pressed && estilos.tocado]}
                    >
                      <Text style={estilos.textoNoMas}>{NO_MAS}</Text>
                    </Pressable>
                  ) : null}
                  {lado === 'compras' && pagina && !cargando ? (
                    <Text style={estilos.como}>{COMO_SE_ANOTA}</Text>
                  ) : null}
                </>
              )
            }
          />
        </Fondo>
      </View>
      {anotando && sesion && !ajeno ? (
        <HojaGasto
          sinInternet={sinInternet}
          alCerrar={(duda) => {
            cerrar();
            if (duda) renovar();
          }}
          alAnotar={(gasto, repetido) => conAviso(anotado(gasto, repetido), true)}
          alCambiarLista={renovar}
          alSoloDueno={ajenoAhora}
        />
      ) : null}
      {quitando && sesion && !ajeno ? (
        <PreguntaQuitar
          gasto={quitando.gasto}
          hoy={quitando.hoy}
          sinInternet={sinInternet}
          abajo={abajo}
          alNo={(duda) => {
            cerrar();
            if (duda) renovar();
          }}
          alQuitar={() => conAviso(QUITASTE, true)}
          alNoExiste={(texto) => conAviso(texto, false)}
          alSoloDueno={ajenoAhora}
        />
      ) : null}
      {abierta && sesion && !ajeno ? (
        <HojaCompra
          compra={abierta.compra}
          hoy={abierta.hoy}
          sinInternet={sinInternet}
          abajo={abajo}
          alCerrar={(duda) => {
            cerrar();
            if (duda) renovar();
          }}
          alListo={(texto) => conAviso(texto, true)}
          alCambiada={(texto) => conAviso(texto, false)}
          alSoloDueno={ajenoAhora}
          alVerProducto={() => {
            cerrar();
            router.navigate(`/producto/${abierta.compra.producto_id}`);
          }}
        />
      ) : null}
    </View>
  );
}

function Suma({ pagina, junta }: { pagina: Pagina; junta: boolean }) {
  if ('gastos' in pagina) {
    const { gastos, gastado } = pagina.suma;
    return (
      <TarjetaSuma
        titulo="Gastaste"
        monto={soles(gastado)}
        cuantas={cuantosGastos(gastos)}
        junta={junta}
      />
    );
  }
  const { compras, pagado, sin_monto } = pagina.suma;
  return (
    <TarjetaSuma
      titulo="Compraste"
      monto={soles(pagado)}
      cuantas={cuantasCompras(compras)}
      detalle={sinLoPagado(sin_monto)}
      junta={junta}
    />
  );
}

/** El tacho y no «›»: al tocarlo se pregunta si se quita. */
function FilaDeGasto({
  gasto,
  hoy,
  apagado,
  alTocar,
}: {
  gasto: Gasto;
  hoy: string;
  /** Se sigue leyendo; el tacho se apaga. */
  apagado: boolean;
  alTocar: () => void;
}) {
  return (
    <Pressable
      onPress={alTocar}
      disabled={apagado}
      accessibilityRole="button"
      accessibilityLabel={quitarDicho(gasto, hoy)}
      accessibilityState={{ disabled: apagado }}
      style={({ pressed }) => [estilos.fila, pressed && estilos.tocado]}
    >
      <View style={estilos.datos}>
        <Text style={estilos.nombre}>{gasto.concepto}</Text>
        <Text style={estilos.detalle}>{nombreDelDia(gasto.fecha, hoy)}</Text>
      </View>
      <Text style={estilos.monto}>{soles(gasto.monto)}</Text>
      <View style={apagado && estilos.sinUso}>
        <Icono nombre="tacho" tamano={20} color={color.tintaSuave} grosor={1.9} />
      </View>
    </Pressable>
  );
}

/** Al tocarla se abre su hoja: ahí se escribe lo que falta o se anula. */
function FilaDeCompra({
  compra,
  hoy,
  alTocar,
}: {
  compra: Compra;
  hoy: string;
  alTocar: () => void;
}) {
  const { nombre, proveedor, dia } = compra;
  const cuanto = cantidadDe(compra);
  const cuando = nombreDelDia(dia, hoy);
  const monto = pagadoDe(compra);
  const quien = laAnoto(compra);
  const falta = compra.pagado == null ? FALTA_LO_PAGADO : null;
  return (
    <Pressable
      onPress={alTocar}
      accessibilityRole="button"
      accessibilityLabel={[nombre, cuanto, cuando, monto, proveedor, quien, falta]
        .filter(Boolean)
        .join(', ')}
      style={({ pressed }) => [estilos.fila, pressed && estilos.tocado]}
    >
      <View style={estilos.datos}>
        <Text style={estilos.nombre}>
          {nombre}
          {/* La cantidad no se parte. */}
          <Text style={estilos.cantidad}>{` · ${cuanto.replace(/ /g, '\u00a0')}`}</Text>
        </Text>
        <Text style={estilos.detalle}>{[cuando, proveedor, quien].filter(Boolean).join(' · ')}</Text>
        {falta ? (
          <Text style={estilos.falta} textBreakStrategy="balanced">
            {falta}
          </Text>
        ) : null}
      </View>
      <Text style={estilos.monto}>{monto}</Text>
      <Icono nombre="adelante" tamano={18} color={color.tintaSuave} grosor={1.9} />
    </Pressable>
  );
}

function SinLista({
  dibujo,
  texto,
  children,
}: {
  dibujo: number;
  texto: string;
  children?: ReactNode;
}) {
  return (
    <View style={estilos.vacia}>
      <View style={estilos.sombra}>
        <Image source={dibujo} resizeMode="contain" style={estilos.dibujo} />
      </View>
      <Text style={estilos.queDice} accessibilityRole="alert">
        {texto}
      </Text>
      {children}
    </View>
  );
}

const Separador = () => <View style={estilos.separador} />;

/** Lo que la hoja del botón se monta sobre la lista, por sus esquinas redondas. */
const MONTADO = 28;
const ENTRE = 11;

const estilos = StyleSheet.create({
  todo: { flex: 1 },
  cabeza: { paddingTop: 26, paddingHorizontal: espacio.margen },
  lista: { paddingTop: ENTRE, paddingHorizontal: espacio.margen, paddingBottom: 24 },
  bajoElBoton: { paddingBottom: MONTADO + ENTRE },
  arriba: { gap: ENTRE, paddingBottom: ENTRE },
  separador: { height: ENTRE },
  despues: { marginTop: ENTRE },
  fila: {
    ...estiloTarjeta,
    minHeight: 66,
    paddingVertical: 10,
    paddingLeft: 16,
    paddingRight: 12,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 10,
  },
  tocado: { opacity: 0.7 },
  datos: { flex: 1, minWidth: 0 },
  nombre: { fontFamily: letra.semi, fontSize: 15, lineHeight: 21, color: color.tinta },
  cantidad: { fontFamily: letra.normal, color: color.tintaSuave },
  detalle: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  monto: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.tinta },
  falta: {
    marginTop: 2,
    fontFamily: letra.media,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.ambar,
  },
  como: {
    marginTop: ENTRE,
    paddingHorizontal: 6,
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  vacia: { paddingTop: 49, paddingHorizontal: 10, alignItems: 'center', gap: 18 },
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
  noMas: {
    marginTop: ENTRE,
    minHeight: tactil.minimo,
    alignItems: 'center',
    justifyContent: 'center',
  },
  textoNoMas: {
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: 15,
    lineHeight: 22,
    color: color.verde,
  },
  pie: {
    marginTop: -MONTADO,
    paddingTop: 14,
    paddingHorizontal: espacio.margen,
    borderTopLeftRadius: MONTADO,
    borderTopRightRadius: MONTADO,
    backgroundColor: color.blanco,
    boxShadow: `0px -8px 24px ${conAlfa(color.tinta, 0.09)}`,
    gap: 6,
  },
  sinUso: { opacity: 0.5 },
  necesita: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    color: color.tintaSuave,
  },
});
