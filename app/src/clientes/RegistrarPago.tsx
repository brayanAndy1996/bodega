// 29 «Registrar pago» de una persona (spec 011, contrato/valores.md, «Textos de «Registrar pago»»). Se
// paga contra lo que sabe el servidor; un pago que quedó sin respuesta manda sobre lo demás.
import { randomUUID } from 'expo-crypto';
import { LinearGradient } from 'expo-linear-gradient';
import { Stack, useFocusEffect, useRouter } from 'expo-router';
import { useCallback, useEffect, useRef, useState } from 'react';
import {
  Image,
  Keyboard,
  Pressable,
  StyleSheet,
  Text,
  TextInput,
  useWindowDimensions,
  View,
} from 'react-native';
import type { MedioDeCobro, MovimientoDeCuenta } from '@mi-bodega/cliente';

import billete from '../../../docs/diseno/iconos/billete.webp';
import celular from '../../../docs/diseno/iconos/celular.webp';
import tarjeta from '../../../docs/diseno/iconos/tarjeta.webp';
import { Aviso } from '../acceso/Aviso';
import { Boton } from '../acceso/Boton';
import { Encabezado } from '../acceso/Encabezado';
import { Fondo } from '../acceso/Fondo';
import { Icono } from '../acceso/Iconos';
import { NO_PUDO_CERRAR } from '../acceso/navegacion';
import { estiloTarjeta } from '../acceso/Tarjeta';
import {
  aFavor,
  type Centimos,
  escribirSoles,
  leerSoles,
  loQueDebe,
  masFiados,
  pagoDe,
  paraQuedarEnCero,
  saldo,
  type Saldo,
} from '../calculo';
import { color, conAlfa, degradado, letra, lineal, radio, tactil, tamanos } from '../diseno';
import { NoSeAnota, useSoloVer } from '../plan/NoSeAnota';
import { NotaSinInternet } from '../productos/Destacado';
import { AVISO_DE_COSTO, enCasilla } from '../productos/textos';
import { useSinVolver } from '../productos/useEnvio';
import { Pie } from '../ventas/Pie';
import { escribirRedondeo } from '../ventas/textos';
import { sumaDe } from '../ventas/useVentas';
import { SinCliente } from './FormularioCliente';
import { Inicial } from './Inicial';
import { Nota } from './Nota';
import { anotarPago, enviarSusFiados, pagoEnDuda, type PagoPorAnotar } from './pagos';
import { PagoAnotado } from './PagoAnotado';
import * as T from './textos';
import type { ClienteQueSeVe } from './useClientes';

const MEDIOS: { medio: MedioDeCobro; nombre: string; dibujo: number }[] = [
  { medio: 'efectivo', nombre: 'Efectivo', dibujo: billete },
  { medio: 'yape_plin', nombre: 'Yape / Plin', dibujo: celular },
  { medio: 'tarjeta', nombre: 'Tarjeta', dibujo: tarjeta },
];

type Forma = {
  /** El del pago: el mismo en cada intento, y sin respuesta no lo resta dos veces. */
  id: string;
  medio: MedioDeCobro;
  escrito: string;
  /** Se tocó «Todo» viendo esta deuda. Si cambia, hay que elegir otra vez. */
  todoDe: Saldo | null;
  /** El que se pidió con ese `id` y nadie contestó. */
  duda: PagoPorAnotar | null;
  /** La deuda al pedirlo. Si ya es otra, puede traerlo restado. */
  dudaCon: Saldo | null;
};

/** Con el que quedó sin respuesta, si hay; si no, sin nada elegido. */
function abrir(cliente: string): Forma {
  const duda = pagoEnDuda(cliente);
  return {
    id: duda?.id ?? randomUUID(),
    medio: duda?.medio ?? 'efectivo',
    escrito: duda ? enCasilla(duda.monto) : '',
    todoDe: null,
    duda,
    dudaCon: null,
  };
}

/** Lo que contestó el servidor, y si hay que mirar la cuenta. */
type Problema = { texto: string; mirarCuenta?: boolean };

export function RegistrarPago({
  cliente,
  sinInternet,
  noPudoCerrar,
}: {
  cliente: ClienteQueSeVe;
  sinInternet: boolean;
  noPudoCerrar: boolean;
}) {
  const { id: deQuien, deuda, deudaGuardada, porEnviar } = cliente;
  const router = useRouter();
  const bajo = useWindowDimensions().height < 750;
  const [forma, setForma] = useState(() => abrir(deQuien));
  const [enviandoLoSuyo, setEnviandoLoSuyo] = useState(true);
  const [anotando, setAnotando] = useState(false);
  const [problema, setProblema] = useState<Problema | null>(null);
  const [anotado, setAnotado] = useState<MovimientoDeCuenta | null>(null);
  const ocupado = useRef(false);
  useSinVolver(anotando);
  const soloVer = useSoloVer();

  useEffect(() => {
    let aqui = true;
    void enviarSusFiados(deQuien).then(() => {
      if (aqui) setEnviandoLoSuyo(false);
    });
    return () => {
      aqui = false;
    };
  }, [deQuien]);

  // Al volver a la pantalla puede haber uno en duda que se pidió desde otra parte.
  useFocusEffect(
    useCallback(() => {
      const duda = pagoEnDuda(deQuien);
      if (duda) setForma((antes) => (antes.id === duda.id ? antes : abrir(deQuien)));
    }, [deQuien]),
  );

  const { medio, escrito, duda } = forma;
  // «Todo» no cambia bajo el dedo.
  const seSuelta = forma.todoDe !== null && forma.todoDe !== deudaGuardada && !anotando;
  if (seSuelta) setForma({ ...forma, todoDe: null });
  const conTodo = forma.todoDe !== null && !seSuelta;

  const debe = loQueDebe(deudaGuardada);
  const todo = paraQuedarEnCero(deudaGuardada, medio);
  const leido = leerSoles(escrito);
  const monto = conTodo ? todo : typeof leido === 'number' ? leido : null;
  /** El que quedó en duda, tal cual: solo se repite, y no se mira contra una deuda que ya cambió. */
  const repite = duda !== null && monto === duda.monto && medio === duda.medio;
  const pago = monto === null ? null : pagoDe(deudaGuardada, monto, medio);
  const listo = repite || pago !== null;
  const resumen = !repite || forma.dudaCon === deudaGuardada ? pago : null;
  const esperando = enviandoLoSuyo && porEnviar.length > 0;

  const irASuCuenta = () => router.dismissTo(`/cuenta/${deQuien}`);

  function cambiar(cambios: Partial<Forma>) {
    setForma((antes) => ({ ...antes, ...cambios }));
    setProblema(null);
  }

  async function anotar() {
    if (ocupado.current || !listo || monto === null) return;
    ocupado.current = true;
    setAnotando(true);
    setProblema(null);
    const resultado = await anotarPago({ id: forma.id, cliente: deQuien, monto, medio });
    // Queda ocupado: lo que sigue es «Listo».
    if (resultado.estado === 'anotado') {
      setAnotado(resultado.pago);
      return setAnotando(false);
    }
    ocupado.current = false;
    setAnotando(false);
    switch (resultado.estado) {
      case 'cerrada':
        // `useCatalogo` lleva al ingreso.
        return;
      case 'ya_habia':
      case 'ya_anulado':
        // Con ese `id` ya no hay nada que terminar: el siguiente es otro pago.
        setForma(abrir(deQuien));
        return setProblema(
          resultado.estado === 'ya_habia'
            ? { texto: resultado.mensaje, mirarCuenta: true }
            : { texto: T.AVISO_DE_PAGO.yaAnulado },
        );
      case 'debe_menos':
      case 'fallo':
      case 'sin_conexion': {
        const enDuda = pagoEnDuda(deQuien);
        const suyo = enDuda?.id === forma.id ? enDuda : null;
        const esEste = suyo?.monto === monto && suyo.medio === medio;
        setForma((antes) => ({
          ...antes,
          duda: suyo,
          dudaCon: esEste ? deudaGuardada : null,
          // Queda escrito: «Todo» cambiaría con la deuda, y hay que repetir este mismo monto.
          ...(esEste ? { escrito: enCasilla(monto), todoDe: null } : {}),
        }));
        setProblema({
          texto:
            resultado.estado === 'sin_conexion'
              ? T.AVISO_DE_PAGO.sinRespuesta
              : resultado.mensaje,
        });
      }
    }
  }

  if (anotado) {
    return (
      <PagoAnotado nombre={cliente.nombre} pago={anotado} deuda={deuda} alTerminar={irASuCuenta} />
    );
  }

  // Pagó todo desde otro celular, o el enlace es de quien no debe.
  if (loQueDebe(deuda) === 0 && !duda && !anotando) {
    return (
      <Fondo>
        <View style={estilos.contenido}>
          <Encabezado titulo={T.REGISTRAR_PAGO} />
          {noPudoCerrar ? <Aviso texto={NO_PUDO_CERRAR} /> : null}
          {problema ? <Aviso texto={problema.texto} /> : null}
          <Quien cliente={cliente} />
          <SinCliente texto={T.NO_TE_DEBE} boton={T.VER_SU_CUENTA} alTocar={irASuCuenta} />
        </View>
      </Fondo>
    );
  }

  /** Por qué no sirve lo elegido, o `null`. */
  const porQueNo = (): string | null => {
    if (repite || debe === 0) return null;
    if (todo === 0) return T.AVISO_DE_PAGO.noHayMonedas(deudaGuardada);
    if (conTodo || pago || leido === 'vacio' || leido === 'cero') return null;
    if (leido === 'forma') return AVISO_DE_COSTO.forma;
    // Debe más de lo que sabe el servidor: ni vuelto ni «Debe…», sino lo que falta enviar.
    if (porEnviar.length > 0 && (leido === 'alto' || leido > debe)) return null;
    if (leido === 'alto') return T.AVISO_DE_PAGO.deMas(deudaGuardada);
    if (leido <= debe) return T.AVISO_DE_PAGO.centimosSueltos;
    return medio === 'efectivo'
      ? T.AVISO_DE_PAGO.deMasEnEfectivo(deudaGuardada, leido)
      : T.AVISO_DE_PAGO.deMas(deudaGuardada);
  };

  /** Uno a la vez: con el teclado abierto no entran más. */
  const aviso = () => {
    if (anotando) return null;
    if (sinInternet && !soloVer) {
      return <NotaSinInternet texto={T.AVISO_DE_PAGO.sinInternet} compacta={bajo} />;
    }
    if (problema) {
      return (
        <Aviso texto={problema.texto}>
          {problema.mirarCuenta ? <VerSuCuenta alTocar={irASuCuenta} /> : null}
        </Aviso>
      );
    }
    if (esperando) return <Nota icono="nube" texto={T.AVISO_DE_PAGO.enviando} compacta={bajo} />;
    const mal = porQueNo();
    if (mal) return <Aviso texto={mal} />;
    if (porEnviar.length === 0 || (repite && debe === 0)) return null;
    return (
      <Nota
        icono="nube"
        compacta={bajo}
        texto={
          debe === 0
            ? T.AVISO_DE_PAGO.faltaEnviarTodo
            : T.AVISO_DE_PAGO.faltaEnviar(sumaDe(porEnviar), deudaGuardada)
        }
      />
    );
  };

  return (
    <Fondo
      alFinal={escrito !== ''}
      // Cuenta sus renglones: al salir el del redondeo, también baja.
      bajarSi={resumen ? (resumen.redondeo > 0 ? 2 : 1) : 0}
      barra={
        <Pie>
          {noPudoCerrar ? <Aviso texto={NO_PUDO_CERRAR} /> : null}
          {aviso()}
          <NoSeAnota />
          <Boton
            texto={
              anotando
                ? T.ANOTANDO
                : listo && monto !== null
                  ? T.anotarPagoDe(monto)
                  : T.ELIGE_CUANTO
            }
            alTocar={() => void anotar()}
            ocupado={anotando}
            apagado={!anotando && (!listo || sinInternet || soloVer || esperando)}
          />
        </Pie>
      }
    >
      <Stack.Screen options={{ gestureEnabled: !anotando }} />
      <View style={[estilos.contenido, bajo && estilos.junto]}>
        <Encabezado titulo={T.REGISTRAR_PAGO} sinVolver={anotando} />
        <Quien cliente={cliente} />
        <Text style={estilos.titulo} accessibilityRole="header">
          {T.COMO_TE_PAGA}
        </Text>
        <View
          style={estilos.medios}
          accessibilityRole="radiogroup"
          accessibilityLabel={T.COMO_TE_PAGA}
        >
          {MEDIOS.map((uno) => (
            <Medio
              key={uno.medio}
              {...uno}
              elegido={uno.medio === medio}
              apagado={anotando}
              alTocar={() => cambiar({ medio: uno.medio })}
            />
          ))}
        </View>
        <Text style={estilos.titulo} accessibilityRole="header">
          {T.CUANTO_TE_PAGA}
        </Text>
        {todo > 0 ? (
          <Todo
            monto={todo}
            elegido={conTodo}
            apagado={anotando || esperando}
            alTocar={() => {
              Keyboard.dismiss();
              cambiar({ todoDe: deudaGuardada, escrito: '' });
            }}
          />
        ) : null}
        <View style={estilos.campo}>
          <Text style={estilos.rotulo}>{T.O_UNA_PARTE}</Text>
          <View style={[estilos.casilla, escrito !== '' && estilos.casillaLlena]}>
            <Text style={estilos.prefijo}>S/</Text>
            <TextInput
              value={escrito}
              onChangeText={(texto) => cambiar({ escrito: texto, todoDe: null })}
              editable={!anotando}
              accessibilityLabel={T.O_UNA_PARTE}
              keyboardType="decimal-pad"
              autoCorrect={false}
              style={estilos.entrada}
            />
          </View>
        </View>
        {resumen ? (
          <View
            style={[estilos.resumen, bajo && estilos.resumenBajo]}
            accessibilityLiveRegion="polite"
          >
            {resumen.redondeo > 0 ? (
              <Fila texto={T.REDONDEO} valor={escribirRedondeo(resumen.redondeo)} />
            ) : null}
            <Quedara
              // Lo que falta enviar también lo debe.
              queda={loQueDebe(
                masFiados(
                  saldo(resumen.queda),
                  porEnviar.map(({ total }) => total),
                ),
              )}
            />
          </View>
        ) : null}
      </View>
    </Fondo>
  );
}

/** Quién paga y, a la derecha, lo que debe. */
function Quien({ cliente: { nombre, deuda } }: { cliente: ClienteQueSeVe }) {
  const debe = loQueDebe(deuda);
  const sobra = aFavor(deuda);
  return (
    <View style={estilos.quien} accessible>
      <Inicial nombre={nombre} />
      <Text style={estilos.nombre} numberOfLines={2}>
        {nombre}
      </Text>
      {debe > 0 || sobra > 0 ? (
        <View>
          <Text style={estilos.teDebe}>{debe > 0 ? T.TE_DEBE : T.TIENE_A_FAVOR}</Text>
          <Text style={[estilos.deuda, sobra > 0 && estilos.enVerde]}>
            {escribirSoles(debe || sobra)}
          </Text>
        </View>
      ) : null}
    </View>
  );
}

function Medio({
  nombre,
  dibujo,
  elegido,
  apagado,
  alTocar,
}: {
  nombre: string;
  dibujo: number;
  elegido: boolean;
  apagado: boolean;
  alTocar: () => void;
}) {
  return (
    <Pressable
      onPress={alTocar}
      disabled={apagado}
      accessibilityRole="radio"
      accessibilityLabel={nombre}
      accessibilityState={{ checked: elegido, disabled: apagado }}
      style={[estilos.medio, elegido && estilos.medioElegido]}
    >
      <Image source={dibujo} resizeMode="contain" style={estilos.dibujo} />
      <Text style={[estilos.nombreMedio, elegido && estilos.nombreElegido]}>{nombre}</Text>
      <View style={[estilos.punto, elegido && estilos.puntoElegido]}>
        {elegido ? <Icono nombre="bien" tamano={13} color={color.blanco} grosor={3.4} /> : null}
      </View>
    </Pressable>
  );
}

function Todo({
  monto,
  elegido,
  apagado,
  alTocar,
}: {
  monto: Centimos;
  elegido: boolean;
  apagado: boolean;
  alTocar: () => void;
}) {
  const texto = T.todo(monto);
  return (
    <Pressable
      onPress={alTocar}
      disabled={apagado}
      accessibilityRole="button"
      accessibilityLabel={texto}
      accessibilityState={{ selected: elegido, disabled: apagado }}
      style={({ pressed }) => [estilos.todo, (pressed || apagado) && estilos.apagado]}
    >
      {elegido ? (
        <LinearGradient {...lineal(degradado.boton, 350, tactil.boton)} style={estilos.relleno}>
          <Icono nombre="bien" tamano={20} color={color.blanco} grosor={2.8} />
          <Text style={[estilos.textoTodo, estilos.enBlanco]}>{texto}</Text>
        </LinearGradient>
      ) : (
        <View style={estilos.relleno}>
          <Text style={estilos.textoTodo}>{texto}</Text>
        </View>
      )}
    </Pressable>
  );
}

function Quedara({ queda }: { queda: Centimos }) {
  return queda > 0 ? (
    <Fila texto={T.QUEDARA_DEBIENDO} valor={escribirSoles(queda)} fuerte />
  ) : (
    <Text style={estilos.fuerte}>{T.QUEDARA_EN_CERO}</Text>
  );
}

function Fila({ texto, valor, fuerte }: { texto: string; valor: string; fuerte?: boolean }) {
  return (
    <View style={estilos.fila} accessible>
      <Text style={fuerte ? estilos.fuerte : estilos.concepto}>{texto}</Text>
      <Text style={fuerte ? estilos.fuerte : estilos.valor}>{valor}</Text>
    </View>
  );
}

/** Va dentro del aviso. */
function VerSuCuenta({ alTocar }: { alTocar: () => void }) {
  return (
    <Pressable
      onPress={alTocar}
      accessibilityRole="button"
      accessibilityLabel={T.VER_SU_CUENTA}
      style={({ pressed }) => [estilos.verCuenta, pressed && estilos.apagado]}
    >
      <Text style={estilos.textoVerCuenta}>{T.VER_SU_CUENTA}</Text>
    </Pressable>
  );
}

const estilos = StyleSheet.create({
  contenido: { flexGrow: 1, gap: 14, paddingBottom: 8 },
  junto: { gap: 8 },
  quien: {
    ...estiloTarjeta,
    paddingVertical: 10,
    paddingLeft: 10,
    paddingRight: 16,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  nombre: {
    flex: 1,
    minWidth: 0,
    fontFamily: letra.semi,
    fontSize: tamanos.subtitulo,
    lineHeight: 23,
    color: color.tinta,
  },
  teDebe: {
    textAlign: 'right',
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 18,
    color: color.tintaSuave,
  },
  deuda: {
    textAlign: 'right',
    fontFamily: letra.negrita,
    fontSize: 21,
    lineHeight: 26,
    color: color.tinta,
  },
  enVerde: { color: color.verde },
  titulo: { fontFamily: letra.semi, fontSize: tamanos.subtitulo, color: color.tinta },
  medios: { ...estiloTarjeta, padding: 5, flexDirection: 'row', gap: 2 },
  medio: {
    flex: 1,
    minHeight: 64,
    paddingVertical: 6,
    borderRadius: 16,
    alignItems: 'center',
    justifyContent: 'center',
    gap: 2,
  },
  medioElegido: { backgroundColor: color.blanco },
  dibujo: { width: 32, height: 32 },
  nombreMedio: {
    textAlign: 'center',
    fontFamily: letra.media,
    fontSize: 15,
    color: color.tinta,
  },
  nombreElegido: { fontFamily: letra.semi },
  punto: {
    position: 'absolute',
    top: 5,
    right: 8,
    width: 22,
    height: 22,
    borderRadius: 11,
    borderWidth: 1.7,
    borderColor: conAlfa(color.tinta, 0.45),
    alignItems: 'center',
    justifyContent: 'center',
  },
  puntoElegido: { borderWidth: 0, backgroundColor: color.verde },
  todo: {
    minHeight: tactil.boton,
    borderRadius: radio.boton,
    borderWidth: 1,
    borderColor: color.blanco,
    backgroundColor: conAlfa(color.blanco, 0.85),
    overflow: 'hidden',
  },
  relleno: {
    flexGrow: 1,
    minHeight: tactil.boton - 2,
    paddingHorizontal: 16,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'center',
    gap: 10,
  },
  textoTodo: { fontFamily: letra.semi, fontSize: 18, color: color.verde },
  enBlanco: { color: color.blanco },
  apagado: { opacity: 0.6 },
  campo: { gap: 6 },
  rotulo: { fontFamily: letra.media, fontSize: tamanos.detalle, color: color.tinta },
  casilla: {
    height: 52,
    paddingHorizontal: 16,
    borderRadius: radio.imagen,
    borderWidth: 2,
    borderColor: color.blanco,
    backgroundColor: color.blanco,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 8,
  },
  casillaLlena: { borderColor: color.verde },
  prefijo: { fontFamily: letra.normal, fontSize: 15, color: color.tintaSuave },
  entrada: {
    // `width` en texto: en la web una casilla no se achica sola.
    flexGrow: 1,
    flexShrink: 1,
    width: '100%',
    height: 48,
    padding: 0,
    fontFamily: letra.semi,
    fontSize: tamanos.encabezado,
    color: color.tinta,
  },
  resumen: { ...estiloTarjeta, paddingVertical: 16, paddingHorizontal: 18, gap: 9 },
  resumenBajo: { paddingVertical: 11, gap: 6 },
  fila: { flexDirection: 'row', justifyContent: 'space-between', gap: 10 },
  concepto: { fontFamily: letra.normal, fontSize: 15, color: color.tintaSuave },
  valor: { fontFamily: letra.normal, fontSize: 15, color: color.tinta },
  fuerte: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.tinta },
  verCuenta: {
    marginTop: 4,
    minHeight: tactil.minimo,
    paddingHorizontal: 16,
    borderRadius: radio.boton,
    backgroundColor: color.blanco,
    alignItems: 'center',
    justifyContent: 'center',
  },
  textoVerCuenta: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.rojo },
});
