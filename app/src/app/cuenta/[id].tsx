// 15c Cuenta: fiados y pagos. Tocar un fiado abre su venta; un pago, su hoja.
import type { MovimientoDeCuenta } from '@mi-bodega/cliente';
import { Stack, useFocusEffect, useLocalSearchParams, useRouter } from 'expo-router';
import { useCallback, useRef, useState } from 'react';
import {
  ActivityIndicator,
  FlatList,
  Pressable,
  StyleSheet,
  Text,
  useWindowDimensions,
  View,
} from 'react-native';

import { Aviso } from '../../acceso/Aviso';
import { Boton } from '../../acceso/Boton';
import { BotonRedondo, Encabezado } from '../../acceso/Encabezado';
import { Fondo } from '../../acceso/Fondo';
import { Icono } from '../../acceso/Iconos';
import { NO_PUDO_CERRAR } from '../../acceso/navegacion';
import { estiloTarjeta } from '../../acceso/Tarjeta';
import { useEsDueno } from '../../acceso/useEsDueno';
import {
  aFavor,
  type Centimos,
  centimos,
  escribirSoles,
  loQueDebe,
  masFiados,
  montoDe,
  saldo,
} from '../../calculo';
import { SinCliente } from '../../clientes/FormularioCliente';
import { HojaPago } from '../../clientes/HojaPago';
import { Inicial } from '../../clientes/Inicial';
import { Nota } from '../../clientes/Nota';
import { pagoEnDuda, type PagoPorAnotar } from '../../clientes/pagos';
import * as T from '../../clientes/textos';
import { type ClienteQueSeVe, useClientes } from '../../clientes/useClientes';
import { useCuenta } from '../../clientes/useCuenta';
import { color, conAlfa, espacio, letra, radio, tactil, tamanos } from '../../diseno';
import { BotonWhatsapp, NoSeAbrio } from '../../mensajes/BotonWhatsapp';
import { horarioRestringido, type Restringido } from '../../mensajes/horario';
import { PreguntaHorario } from '../../mensajes/PreguntaHorario';
import * as M from '../../mensajes/textos';
import { useWhatsapp } from '../../mensajes/useWhatsapp';
import { NoSeAnota, useSoloVer } from '../../plan/NoSeAnota';
import { Barra } from '../../productos/Barra';
import { NotaSinInternet } from '../../productos/Destacado';
import { useCatalogo } from '../../productos/useCatalogo';
import { useReintento } from '../../productos/useEnvio';
import { useReposo } from '../../ventas/ConHoja';
import { escribirRedondeo } from '../../ventas/textos';

/** Lo que queda a la vista encima del aviso de WhatsApp al subir hasta él: el botón y algo más. */
const SOBRE_EL_AVISO = 200;

type Renglon = ReturnType<typeof useCuenta>['movimientos'][number];

export default function Cuenta() {
  const router = useRouter();
  const { id } = useLocalSearchParams<{ id: string }>();
  const { sesion, catalogo, noPudoCerrar } = useCatalogo();
  const { sinInternet } = useClientes();
  const soloVer = useSoloVer();
  /** Corregir al cliente y anular un pago son del dueño. */
  const dueno = useEsDueno() === true;
  useReintento(sinInternet);
  const { cliente, movimientos, estado, masFallo, trayendoMas, traerMas, refrescar } =
    useCuenta(id);
  const lista = useRef<FlatList<Renglon>>(null);
  /** El pago de la hoja, como estaba al abrirla. */
  const [abierto, setAbierto] = useState<MovimientoDeCuenta | null>(null);
  /** Se acaba de anular uno desde aquí. */
  const [anulado, setAnulado] = useState(false);
  const [duda, setDuda] = useState<PagoPorAnotar | null>(null);
  const { reposa, reposar } = useReposo();
  const whatsapp = useWhatsapp();
  const bajo = useWindowDimensions().height < 750;
  /** Por qué se pregunta antes de recordarle. `null`: no se pregunta. */
  const [motivo, setMotivo] = useState<Restringido | null>(null);
  const deQuien = cliente?.id;

  // Al volver a la pantalla y cuando llegan movimientos: si el pago ya está en su cuenta, no hay duda.
  useFocusEffect(
    useCallback(() => {
      setDuda(deQuien && movimientos ? pagoEnDuda(deQuien) : null);
    }, [deQuien, movimientos]),
  );
  // Dos toques seguidos abren una sola pantalla.
  const pedida = useRef(false);
  useFocusEffect(
    useCallback(() => {
      pedida.current = false;
      return () => setAnulado(false);
    }, []),
  );
  const cerrarHoja = useCallback(() => {
    reposar();
    setAbierto(null);
  }, [reposar]);
  const cerrarPregunta = useCallback(() => {
    reposar();
    setMotivo(null);
  }, [reposar]);

  if (estado === 'no_existe') {
    return (
      <Fondo fijo barra={<Barra en="fiados" />}>
        <View style={[estilos.cabeza, estilos.todo]}>
          <Encabezado titulo={T.CUENTA} />
          <SinCliente
            texto={T.NO_EXISTE}
            boton={T.VER_MIS_FIADOS}
            alTocar={() => router.dismissTo('/fiados')}
          />
        </View>
      </Fondo>
    );
  }

  function registrarPago() {
    if (pedida.current || !cliente) return;
    pedida.current = true;
    router.navigate(`/pagar/${cliente.id}`);
  }

  // Solo se recuerda lo que está en el servidor, aunque en pantalla se vea más.
  const enServidor = cliente ? loQueDebe(cliente.deudaGuardada) : 0;
  const porEnviarSuyo = cliente?.porEnviar;
  const celular = cliente?.celular;
  const puedeRecordar = enServidor > 0 && !!celular && !sinInternet && !duda;
  // Si con la pregunta puesta deja de poderse, se quita y no vuelve sola.
  if (motivo && !puedeRecordar) setMotivo(null);
  const bajoElBoton = sinInternet
    ? T.NECESITA_INTERNET
    : !celular
      ? dueno
        ? M.SIN_CELULAR
        : M.SIN_CELULAR_VENDEDOR
      : duda
        ? M.PAGO_EN_DUDA
        : porEnviarSuyo?.length
          ? M.faltaEnviar(
              centimos(enServidor),
              loQueDebe(
                masFiados(
                  saldo(0),
                  porEnviarSuyo.map(({ total }) => total),
                ),
              ),
            )
          : null;

  function abrirRecordatorio() {
    if (!cliente || !sesion || !puedeRecordar) return;
    const mensaje = M.mensajeDeDeuda(sesion.bodega.nombre, loQueDebe(cliente.deudaGuardada));
    whatsapp.abrir(cliente.celular, mensaje);
  }
  function recordar() {
    const restringido = horarioRestringido(Date.now());
    if (restringido) setMotivo(restringido);
    else abrirRecordatorio();
  }

  // Si otro celular lo anula con la hoja abierta, la hoja lo dice.
  const pago =
    abierto &&
    (movimientos.find((uno): uno is MovimientoDeCuenta => 'id' in uno && uno.id === abierto.id) ??
      abierto);

  const sinConfirmar = duda ? (
    <Nota icono="campana" texto={T.sinConfirmar(duda.monto)} alTocar={registrarPago} />
  ) : null;

  const pantalla = (
    <Fondo fijo barra={<Barra en="fiados" />}>
      <View style={estilos.cabeza}>
        <Encabezado
          titulo={T.CUENTA}
          derecha={
            cliente && dueno ? (
              <BotonRedondo
                icono="lapiz"
                etiqueta={T.corregirA(cliente.nombre)}
                apagado={soloVer}
                alTocar={() => router.navigate(`/cliente/${cliente.id}`)}
              />
            ) : undefined
          }
        />
      </View>
      <FlatList
        ref={lista}
        data={movimientos}
        keyExtractor={(renglon) => ('porEnviar' in renglon ? renglon.porEnviar.id : renglon.id)}
        renderItem={({ item, index }) => (
          <Movimiento
            renglon={item}
            primero={index === 0}
            ultimo={index === movimientos.length - 1}
            alAbrirVenta={(venta) => router.navigate(`/ventas/${venta}`)}
            alAbrirPago={setAbierto}
          />
        )}
        initialNumToRender={10}
        maxToRenderPerBatch={10}
        windowSize={7}
        contentContainerStyle={estilos.lista}
        onEndReachedThreshold={0.5}
        // Si falló, solo prueba otra vez quien lo toca.
        onEndReached={() => {
          if (!masFallo) traerMas();
        }}
        ListHeaderComponent={
          <View style={estilos.arriba}>
            {noPudoCerrar ? <Aviso texto={NO_PUDO_CERRAR} /> : null}
            {/* Antes que las demás notas: si no, en un celular bajo quedaría bajo la barra. */}
            {sinInternet ? sinConfirmar : null}
            {sinInternet ? (
              <NotaSinInternet texto={T.deudasDe(catalogo.conexion?.lista ?? null)} />
            ) : null}
            {/* Sin internet hay una nota más: en un celular bajo se achica, o su motivo no se ve. */}
            {cliente ? <Persona cliente={cliente} chica={bajo && sinInternet} /> : null}
            {cliente && loQueDebe(cliente.deuda) > 0 ? (
              <View style={estilos.cobrar}>
                <View style={estilos.pagar}>
                  <Boton
                    texto={T.REGISTRAR_PAGO}
                    apagado={sinInternet || soloVer}
                    alTocar={registrarPago}
                  />
                  <NoSeAnota />
                </View>
                {enServidor > 0 ? (
                  <View style={estilos.pagar}>
                    <BotonWhatsapp
                      texto={M.RECORDAR}
                      apagado={!puedeRecordar}
                      alTocar={recordar}
                    />
                    {bajoElBoton ? <Text style={estilos.porque}>{bajoElBoton}</Text> : null}
                  </View>
                ) : sinInternet && !soloVer ? (
                  <Text style={[estilos.porque, estilos.pegado]}>{T.NECESITA_INTERNET}</Text>
                ) : null}
              </View>
            ) : cliente ? (
              // Sin deuda no hay qué pagar, y el lápiz también está apagado.
              <NoSeAnota />
            ) : null}
            {whatsapp.fallo ? (
              // En un celular bajo quedaría bajo la barra: se sube hasta que se vea.
              <View
                onLayout={({ nativeEvent: { layout } }) => {
                  if (bajo) lista.current?.scrollToOffset({ offset: layout.y - SOBRE_EL_AVISO });
                }}
              >
                <NoSeAbrio />
              </View>
            ) : null}
            {sinInternet ? null : sinConfirmar}
            {anulado && cliente ? <Nota icono="bien" texto={T.pagoAnulado(cliente.deuda)} /> : null}
            <Text style={estilos.subtitulo} accessibilityRole="header">
              {T.MOVIMIENTOS}
            </Text>
          </View>
        }
        ListFooterComponent={
          estado === 'cargando' || trayendoMas ? (
            <ActivityIndicator
              style={estilos.trayendo}
              color={color.verde}
              accessibilityLabel="Cargando"
            />
          ) : estado === 'sin_conexion' ? (
            <Text style={estilos.nota}>{T.CUENTA_SIN_INTERNET}</Text>
          ) : masFallo ? (
            <Pressable
              onPress={traerMas}
              accessibilityRole="button"
              accessibilityLabel={T.NO_MAS}
              style={({ pressed }) => [estilos.noMas, pressed && estilos.tocado]}
            >
              <Text style={estilos.textoNoMas}>{T.NO_MAS}</Text>
            </Pressable>
          ) : movimientos.length === 0 ? (
            <Text style={estilos.nota}>{T.SIN_MOVIMIENTOS}</Text>
          ) : undefined
        }
      />
    </Fondo>
  );
  return (
    <View style={estilos.todo}>
      <Stack.Screen options={{ gestureEnabled: !pago && !motivo }} />
      {/* Con una hoja abierta, el lector de pantalla no anda por lo de atrás. */}
      <View
        style={estilos.todo}
        accessibilityElementsHidden={pago !== null || motivo !== null}
        importantForAccessibility={pago || motivo ? 'no-hide-descendants' : 'auto'}
        pointerEvents={reposa ? 'none' : 'auto'}
      >
        {pantalla}
      </View>
      {pago ? (
        <HojaPago
          key={pago.id}
          pago={pago}
          puedeAnular={dueno}
          sinInternet={sinInternet}
          alCerrar={cerrarHoja}
          alAnular={() => {
            cerrarHoja();
            setAnulado(true);
            // El aviso va arriba, y el pago podía estar muy abajo.
            lista.current?.scrollToOffset({ offset: 0, animated: false });
            refrescar();
          }}
        />
      ) : null}
      {motivo ? (
        <PreguntaHorario
          motivo={motivo}
          alDespues={cerrarPregunta}
          alRecordar={() => {
            cerrarPregunta();
            abrirRecordatorio();
          }}
        />
      ) : null}
    </View>
  );
}

function Persona({
  cliente: { nombre, celular, deuda },
  chica,
}: {
  cliente: ClienteQueSeVe;
  chica: boolean;
}) {
  const debe = loQueDebe(deuda);
  const sobra = aFavor(deuda);
  return (
    <View style={[estilos.persona, chica && estilos.personaChica]}>
      <Inicial nombre={nombre} lado={chica ? 52 : 78} />
      <Text style={estilos.nombre} numberOfLines={2}>
        {nombre}
      </Text>
      {celular ? <Text style={estilos.suave}>{T.escribirCelular(celular)}</Text> : null}
      {debe > 0 || sobra > 0 ? (
        <>
          <Text style={[estilos.suave, estilos.teDebe]}>
            {debe > 0 ? T.TE_DEBE : T.TIENE_A_FAVOR}
          </Text>
          <Text
            style={[estilos.deuda, sobra > 0 && estilos.enVerde]}
            numberOfLines={1}
            adjustsFontSizeToFit
          >
            {escribirSoles(debe || sobra)}
          </Text>
          {sobra > 0 ? <Text style={estilos.seDescuenta}>{T.SE_DESCUENTA_SOLO}</Text> : null}
        </>
      ) : (
        <Text style={estilos.alDia}>{T.NO_TE_DEBE}</Text>
      )}
    </View>
  );
}

/** Todos juntos forman una sola tarjeta. */
function Movimiento({
  renglon,
  primero,
  ultimo,
  alAbrirVenta,
  alAbrirPago,
}: {
  renglon: Renglon;
  primero: boolean;
  ultimo: boolean;
  alAbrirVenta: (venta: string) => void;
  alAbrirPago: (pago: MovimientoDeCuenta) => void;
}) {
  const angosta = useWindowDimensions().width < 375;
  const falta = 'porEnviar' in renglon;
  const { que, cuando, cuanto, etiqueta, esPago, anulado, redondeo } = falta
    ? porEnviar(renglon.porEnviar.total)
    : delServidor(renglon);
  const venta = falta ? renglon.porEnviar.id : renglon.venta_id;
  const tinte = anulado ? color.tintaSuave : esPago ? color.verde : color.rojo;
  return (
    <Pressable
      onPress={() => {
        if (esPago && !falta) alAbrirPago(renglon);
        else if (venta) alAbrirVenta(venta);
      }}
      disabled={!esPago && !venta}
      accessibilityRole="button"
      accessibilityLabel={etiqueta}
      style={({ pressed }) => [
        estilos.movimiento,
        angosta && estilos.angosto,
        primero && estilos.primero,
        ultimo && estilos.ultimo,
        pressed && estilos.tocado,
      ]}
    >
      <View
        style={[
          estilos.circulo,
          esPago && estilos.circuloPago,
          anulado && estilos.circuloAnulado,
        ]}
      >
        <Icono nombre={esPago ? 'bien' : 'carrito'} tamano={20} color={tinte} grosor={1.9} />
      </View>
      <View style={estilos.datos}>
        <Text style={[estilos.que, anulado && estilos.enGris]}>{que}</Text>
        <Text style={falta ? estilos.porEnviar : estilos.cuando}>{cuando}</Text>
        {redondeo ? <Text style={[estilos.cuando, estilos.redondeo]}>{redondeo}</Text> : null}
      </View>
      <View
        style={[
          estilos.alLado,
          angosta && estilos.alLadoAngosto,
          redondeo !== null && estilos.conRedondeo,
        ]}
      >
        <Text
          style={[estilos.cuanto, esPago && estilos.enVerde, anulado && estilos.tachado]}
        >
          {cuanto}
        </Text>
        <Icono nombre="adelante" tamano={18} color={color.tintaSuave} grosor={1.9} />
      </View>
    </Pressable>
  );
}

type EnLaCuenta = {
  que: string;
  cuando: string;
  cuanto: string;
  /** Para el lector de pantalla. */
  etiqueta: string;
  esPago: boolean;
  anulado: boolean;
  redondeo: string | null;
};

function porEnviar(total: Centimos): EnLaCuenta {
  const cuanto = escribirSoles(total);
  return {
    que: T.SE_LLEVO_FIADO,
    cuando: T.POR_ENVIAR,
    cuanto,
    etiqueta: `${T.SE_LLEVO_FIADO}, ${T.POR_ENVIAR}, ${cuanto}`,
    esPago: false,
    anulado: false,
    redondeo: null,
  };
}

function delServidor(movimiento: MovimientoDeCuenta): EnLaCuenta {
  const { tipo, medio, hora } = movimiento;
  const monto = montoDe(movimiento);
  const esPago = tipo === 'pago';
  const anulado = movimiento.anulado != null;
  const que = esPago ? (medio ? T.pagoCon(medio) : T.PAGO) : T.SE_LLEVO_FIADO;
  const cuando = anulado ? T.ANULADO : T.cuandoFue(hora);
  const cuanto = esPago ? escribirRedondeo(monto) : escribirSoles(monto);
  const redondeo =
    movimiento.redondeo > 0 ? T.masRedondeo(centimos(movimiento.redondeo)) : null;
  return {
    que,
    cuando,
    cuanto,
    etiqueta: anulado
      ? T.anuladoDe(tipo, monto)
      : [que, cuando, cuanto, redondeo].filter(Boolean).join(', '),
    esPago,
    anulado,
    redondeo,
  };
}

const estilos = StyleSheet.create({
  todo: { flex: 1 },
  cabeza: { paddingTop: 26, paddingHorizontal: espacio.margen },
  lista: { paddingTop: 14, paddingHorizontal: espacio.margen, paddingBottom: 40 },
  arriba: { gap: 14, paddingBottom: 14 },
  persona: {
    ...estiloTarjeta,
    borderRadius: 26,
    padding: 18,
    alignItems: 'center',
  },
  personaChica: { padding: 10 },
  nombre: {
    marginTop: 8,
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: tamanos.encabezado,
    lineHeight: 27,
    color: color.tinta,
  },
  suave: { fontFamily: letra.normal, fontSize: 15, color: color.tintaSuave },
  teDebe: { paddingTop: 8 },
  deuda: { fontFamily: letra.negrita, fontSize: 42, lineHeight: 50, color: color.tinta },
  enVerde: { color: color.verde },
  seDescuenta: {
    paddingTop: 4,
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: 15,
    lineHeight: 22,
    color: color.tinta,
  },
  cobrar: { gap: 14 },
  pagar: { gap: 6 },
  // Sin el otro botón, el motivo va junto a «Registrar pago».
  pegado: { marginTop: -8 },
  porque: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  alDia: {
    paddingTop: 10,
    textAlign: 'center',
    fontFamily: letra.negrita,
    fontSize: 22,
    lineHeight: 30,
    color: color.verde,
  },
  subtitulo: { fontFamily: letra.semi, fontSize: tamanos.subtitulo, color: color.tinta },
  movimiento: {
    minHeight: tactil.minimo,
    paddingVertical: 11,
    paddingHorizontal: 16,
    backgroundColor: color.tarjeta,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  primero: { borderTopLeftRadius: radio.tarjeta, borderTopRightRadius: radio.tarjeta },
  ultimo: { borderBottomLeftRadius: radio.tarjeta, borderBottomRightRadius: radio.tarjeta },
  circulo: {
    width: 40,
    height: 40,
    borderRadius: 20,
    backgroundColor: color.rojoSuave,
    alignItems: 'center',
    justifyContent: 'center',
  },
  circuloPago: { backgroundColor: color.verdeSuave },
  circuloAnulado: { backgroundColor: conAlfa(color.tinta, 0.08) },
  datos: { flex: 1, minWidth: 0 },
  // Sigue por debajo del monto, que le deja ese renglón libre: así entra en uno.
  redondeo: { marginRight: -90 },
  alLado: { flexDirection: 'row', alignItems: 'center', gap: 12 },
  conRedondeo: { paddingBottom: 20 },
  // Para que «Pagó en efectivo» entre en un renglón.
  alLadoAngosto: { gap: 8 },
  angosto: { paddingHorizontal: 12 },
  enGris: { color: color.tintaSuave },
  tachado: { color: color.tintaSuave, textDecorationLine: 'line-through' },
  que: { fontFamily: letra.semi, fontSize: 15, color: color.tinta },
  cuando: { fontFamily: letra.normal, fontSize: tamanos.detalle, color: color.tintaSuave },
  porEnviar: { fontFamily: letra.semi, fontSize: tamanos.detalle, color: color.verde },
  cuanto: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.tinta },
  tocado: { opacity: 0.7 },
  trayendo: { marginTop: espacio.entre },
  nota: {
    paddingTop: espacio.entre,
    paddingHorizontal: 6,
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  noMas: {
    marginTop: espacio.entre,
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
});
