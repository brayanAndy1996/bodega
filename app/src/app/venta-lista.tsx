// 08b Venta lista.
import { LinearGradient } from 'expo-linear-gradient';
import { Redirect, useFocusEffect, useRouter } from 'expo-router';
import { useCallback, useEffect, useRef, useState } from 'react';
import { StyleSheet, Text, useWindowDimensions, View } from 'react-native';

import { Aviso } from '../acceso/Aviso';
import { Boton, BotonClaro } from '../acceso/Boton';
import { Fondo } from '../acceso/Fondo';
import { Icono } from '../acceso/Iconos';
import { useSesion } from '../acceso/navegacion';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { centimos, escribirSoles, loQueDebe } from '../calculo';
import { AHORA_DEBE, comoQuedo, FIASTE, leFiasteA } from '../clientes/textos';
import { useClientes } from '../clientes/useClientes';
import { color, conAlfa, degradado, espacio, letra, lineal, tamanos } from '../diseno';
import { BotonWhatsapp, NoSeAbrio } from '../mensajes/BotonWhatsapp';
import { ENVIAR_DETALLE, mensajeDeVenta, SIN_INTERNET_EN_VENTA } from '../mensajes/textos';
import { useWhatsapp } from '../mensajes/useWhatsapp';
import { NotaSinInternet } from '../productos/Destacado';
import { dejar, type Vendida, useRecado } from '../productos/recados';
import { useSinInternet } from '../productos/useSinInternet';
import { AvisoImpresion, fallaDe } from '../tiquetera/AvisoImpresion';
import { BotonImprimir } from '../tiquetera/BotonImprimir';
import { useTiquetera } from '../tiquetera/elegida';
import { useImpresiones } from '../tiquetera/imprimir';
import { botonPara } from '../tiquetera/textos';
import { deEsteCelular } from '../tiquetera/venta';
import { BotonAnular } from '../ventas/BotonAnular';
import { Pie } from '../ventas/Pie';
import {
  cuantosProductos,
  escribirCuando,
  escribirHora,
  escribirRedondeo,
  GUARDADA,
  RECHAZADA,
  YA_ESTABA,
} from '../ventas/textos';
import { useVentas } from '../ventas/useVentas';

/** Cuánto se espera la respuesta antes de decir que quedó en el celular. */
const ESPERA_MS = 3000;

export default function VentaLista() {
  // Sin una venta recién cobrada no hay nada que mostrar: un enlace ajeno no la trae.
  const vendida = useRecado('vendida');
  return vendida ? <Registrada vendida={vendida} /> : <Redirect href="/inicio" />;
}

function Registrada({ vendida }: { vendida: Vendida }) {
  const router = useRouter();
  const sinInternet = useSinInternet();
  const { porEnviar, noAceptadas, permiso } = useVentas();
  const [tarde, setTarde] = useState(false);
  // En un celular bajo el sello se achica: el aviso de abajo tiene que verse.
  const { height: alto } = useWindowDimensions();
  const bajo = alto < 750;
  const { id, productos, montoExacto, redondeo, total, pago, vuelto, hora, envio } = vendida;
  const { de } = useClientes();
  const fiado = pago.medio === 'fiado';
  // Con el nombre y la deuda de ahora, que ya cuenta esta venta.
  const cliente = pago.medio === 'fiado' ? de(pago.cliente_id) : undefined;
  const sesion = useSesion();
  const tiquetera = useTiquetera();
  const falla = fallaDe(useImpresiones().find((una) => una.id === id));
  const whatsapp = useWhatsapp();

  useEffect(() => {
    const reloj = setTimeout(setTarde, ESPERA_MS, true);
    void envio.then(() => setTarde(true));
    return () => clearTimeout(reloj);
  }, [envio]);

  // Si no llegó y el envío ya falló, tampoco hay internet para anularla.
  const sinSenal =
    sinInternet || (tarde && porEnviar.some((venta) => venta.id === id && !venta.trabada));
  const noEntro = noAceptadas.some((venta) => venta.id === id);
  // Dos toques seguidos la abren una sola vez.
  const pedida = useRef(false);
  useFocusEffect(
    useCallback(() => {
      pedida.current = false;
    }, []),
  );
  function anular() {
    if (pedida.current) return;
    pedida.current = true;
    dejar('preguntar', id);
    router.navigate(`/ventas/${id}`);
  }

  const rechazo = noAceptadas.find((venta) => venta.id === id && !venta.anotada);
  const limite = permiso.estado === 'puede' ? permiso.hasta : null;
  const efectivo = pago.medio === 'efectivo';
  const aviso = rechazo?.enCuentas ? (
    <Aviso texto={YA_ESTABA} />
  ) : rechazo ? (
    <Aviso texto={RECHAZADA}>
      <Text style={estilos.motivo}>{rechazo.mensaje}</Text>
    </Aviso>
  ) : tarde && porEnviar.some((venta) => venta.id === id) ? (
    <NotaSinInternet
      texto={
        limite
          ? `Guardada en tu celular. Tienes hasta ${escribirCuando(limite)}, para conectarte.`
          : GUARDADA
      }
    />
  ) : null;
  const papel = tiquetera ? (
    <AvisoImpresion id={id} nombre={tiquetera.nombre} guardada={!noEntro} />
  ) : null;
  // Si el papel no salió, eso va primero: en un celular bajo, detrás de la nota no se vería.
  const noSalio = tiquetera !== null && falla !== null;
  // Con un aviso de la venta, o el botón para arreglar la tiquetera, no entra todo: se acomoda como
  // en un celular bajo.
  const apretada =
    bajo ||
    aviso !== null ||
    (noSalio && botonPara(falla) !== null) ||
    // Bajo las filas quedaría detrás de los botones.
    (whatsapp.fallo && alto < 830);
  const avisos = (
    <>
      {noSalio ? papel : null}
      {whatsapp.fallo ? <NoSeAbrio /> : null}
      {aviso}
      {noSalio ? null : papel}
    </>
  );
  const volver = () => router.dismissTo('/inicio');
  // La misma venta para el papel y para el mensaje.
  const laVenta = () =>
    sesion && deEsteCelular(sesion.bodega.nombre, { lineas: vendida.lineas, pago, total, hora });
  function enviarDetalle() {
    const venta = laVenta();
    // El celular, solo si fue fiada a alguien que lo tiene: si no, WhatsApp pregunta a quién.
    if (venta) whatsapp.abrir(cliente?.celular ?? null, mensajeDeVenta(venta));
  }

  return (
    <Fondo
      barra={
        <Pie>
          <Boton texto="Nueva venta" alTocar={() => router.replace('/escanear')} />
          {bajo && !noEntro ? (
            // En un celular bajo, los tres en una fila (08h): si no, no entran los avisos.
            <View style={estilos.fila3}>
              <View style={estilos.mitad}>
                <BotonWhatsapp
                  texto="WhatsApp"
                  etiqueta={ENVIAR_DETALLE}
                  apagado={sinSenal}
                  encima
                  alTocar={enviarDetalle}
                />
              </View>
              {tiquetera ? (
                <View style={estilos.mitad}>
                  <BotonImprimir id={id} venta={laVenta} encima />
                </View>
              ) : null}
              <View style={estilos.mitad}>
                <BotonClaro
                  texto="Inicio"
                  etiqueta={tiquetera ? 'Ir al inicio' : 'Volver al inicio'}
                  icono="inicio"
                  encima
                  alTocar={volver}
                />
              </View>
            </View>
          ) : (
            <>
              {noEntro ? null : (
                <BotonWhatsapp texto={ENVIAR_DETALLE} apagado={sinSenal} alTocar={enviarDetalle} />
              )}
              {tiquetera ? (
                <View style={estilos.dos}>
                  <View style={estilos.mitad}>
                    <BotonImprimir id={id} venta={laVenta} />
                  </View>
                  <View style={estilos.mitad}>
                    <BotonClaro texto="Ir al inicio" alTocar={volver} />
                  </View>
                </View>
              ) : (
                <BotonClaro texto="Volver al inicio" alTocar={volver} />
              )}
            </>
          )}
          {noEntro ? null : (
            <View style={[estilos.anular, sinSenal && estilos.anularApagado]}>
              <BotonAnular apagado={sinSenal} alTocar={anular} />
              {sinSenal ? <Text style={estilos.porque}>{SIN_INTERNET_EN_VENTA}</Text> : null}
            </View>
          )}
        </Pie>
      }
    >
      <View style={[estilos.contenido, bajo && estilos.contenidoBajo]}>
        <View
          style={[
            estilos.arriba,
            (apretada || whatsapp.fallo) && estilos.arribaBajo,
            bajo && estilos.arribaEnFila,
          ]}
        >
          <View
            style={[estilos.halo, apretada && estilos.haloBajo, bajo && estilos.haloEnFila]}
          >
            <LinearGradient
              {...lineal(degradado.boton, 80, 80)}
              style={[estilos.sello, apretada && estilos.selloBajo, bajo && estilos.selloEnFila]}
            >
              <Icono nombre="bien" tamano={apretada ? 30 : 42} color={color.blanco} grosor={2.8} />
            </LinearGradient>
          </View>
          <Text style={[estilos.titulo, bajo && estilos.tituloBajo]} accessibilityRole="header">
            Venta registrada
          </Text>
        </View>

        <View
          style={[estilos.destacado, apretada && estilos.destacadoBajo]}
          accessible
        >
          {fiado ? (
            <>
              {cliente ? (
                <Text style={[estilos.rotulo, estilos.aQuien]}>
                  {leFiasteA('')}
                  <Text style={estilos.nombre}>{cliente.nombre}</Text>
                </Text>
              ) : (
                <Text style={estilos.rotulo}>{FIASTE}</Text>
              )}
              <Monto monto={escribirSoles(total)} bajo={apretada} />
            </>
          ) : !efectivo ? (
            <Cifra rotulo="Cobraste" monto={escribirSoles(total)} bajo={bajo} />
          ) : vuelto > 0 ? (
            <Cifra rotulo="Dale de vuelto" monto={escribirSoles(vuelto)} bajo={bajo} />
          ) : (
            <Text style={estilos.sinVuelto}>Sin vuelto</Text>
          )}
        </View>

        {/* En un celular bajo, el aviso va antes que las filas: tiene que verse sin desplazar. */}
        {apretada ? avisos : null}

        <View style={[estilos.filas, bajo && estilos.filasBajas]}>
          <Fila texto={cuantosProductos(productos)} valor={escribirSoles(montoExacto)} />
          {redondeo > 0 ? (
            <>
              <Fila texto="Redondeo" valor={escribirRedondeo(redondeo)} />
              <Fila texto="Cobraste" valor={escribirSoles(total)} />
            </>
          ) : null}
          {pago.medio === 'fiado' ? (
            cliente && !noEntro ? (
              loQueDebe(cliente.deuda) > 0 ? (
                <Fila texto={AHORA_DEBE} valor={escribirSoles(loQueDebe(cliente.deuda))} fuerte />
              ) : (
                <Text style={estilos.enCero}>{comoQuedo(cliente.deuda)}</Text>
              )
            ) : null
          ) : pago.medio === 'efectivo' ? (
            <Fila texto="Pagó en efectivo" valor={escribirSoles(centimos(pago.paga_con))} />
          ) : (
            <Fila
              texto={pago.medio === 'tarjeta' ? 'Pagó con tarjeta' : 'Pagó con Yape o Plin'}
            />
          )}
          <Fila texto="Hora" valor={escribirHora(hora)} />
        </View>

        {apretada ? null : avisos}
      </View>
    </Fondo>
  );
}

function Cifra({ rotulo, monto, bajo }: { rotulo: string; monto: string; bajo: boolean }) {
  return (
    <>
      <Text style={estilos.rotulo}>{rotulo}</Text>
      <Monto monto={monto} bajo={bajo} />
    </>
  );
}

function Monto({ monto, bajo = false }: { monto: string; bajo?: boolean }) {
  return (
    // Uno largo no cabe con la letra grande.
    <Text
      style={[estilos.monto, bajo && estilos.montoBajo, monto.length > 10 && estilos.largo]}
    >
      {monto}
    </Text>
  );
}

function Fila({
  texto,
  valor,
  fuerte = false,
}: {
  texto: string;
  valor?: string;
  fuerte?: boolean;
}) {
  return (
    <View style={estilos.fila} accessible>
      <Text style={estilos.filaTexto}>{texto}</Text>
      {valor ? <Text style={[estilos.filaValor, fuerte && estilos.fuerte]}>{valor}</Text> : null}
    </View>
  );
}

const estilos = StyleSheet.create({
  contenido: { gap: 14, paddingBottom: 12 },
  contenidoBajo: { gap: 9 },
  arriba: { alignItems: 'center', gap: 12, paddingTop: 34 },
  arribaBajo: { gap: 6, paddingTop: 0 },
  arribaEnFila: { flexDirection: 'row', justifyContent: 'center', gap: 12 },
  halo: {
    width: 112,
    height: 112,
    borderRadius: 56,
    backgroundColor: conAlfa(color.blanco, 0.6),
    alignItems: 'center',
    justifyContent: 'center',
  },
  haloBajo: { width: 72, height: 72, borderRadius: 36 },
  haloEnFila: { width: 48, height: 48, borderRadius: 24 },
  selloBajo: { width: 52, height: 52, borderRadius: 26 },
  selloEnFila: { width: 48, height: 48, borderRadius: 24 },
  sello: {
    width: 80,
    height: 80,
    borderRadius: 40,
    alignItems: 'center',
    justifyContent: 'center',
    boxShadow: `0px 12px 24px ${conAlfa(degradado.boton.colores[1]!, 0.3)}`,
  },
  titulo: {
    // Con letra grande baja de renglón: al lado del sello se saldría.
    flexShrink: 1,
    textAlign: 'center',
    fontFamily: letra.negrita,
    fontSize: 28,
    color: color.tinta,
  },
  tituloBajo: { fontSize: tamanos.titulo, lineHeight: 34 },
  destacado: {
    ...estiloTarjeta,
    borderRadius: 26,
    paddingVertical: 18,
    paddingHorizontal: espacio.margen,
    alignItems: 'center',
  },
  destacadoBajo: { paddingVertical: 8, paddingHorizontal: 16 },
  aQuien: { textAlign: 'center', lineHeight: 22.4 },
  nombre: { fontFamily: letra.semi, color: color.tinta },
  rotulo: { fontFamily: letra.normal, fontSize: tamanos.cuerpo, color: color.tintaSuave },
  monto: { fontFamily: letra.negrita, fontSize: 56, lineHeight: 67, color: color.verde },
  montoBajo: { fontSize: 40, lineHeight: 48 },
  largo: { fontSize: tamanos.total, lineHeight: 41 },
  sinVuelto: { fontFamily: letra.negrita, fontSize: tamanos.total, color: color.verde },
  filas: { ...estiloTarjeta, paddingVertical: 16, paddingHorizontal: 18, gap: 9 },
  filasBajas: { paddingVertical: 11, gap: 6 },
  fila: { flexDirection: 'row', justifyContent: 'space-between', gap: 10 },
  filaTexto: { fontFamily: letra.normal, fontSize: 15, color: color.tintaSuave },
  filaValor: { fontFamily: letra.normal, fontSize: 15, color: color.tinta },
  fuerte: { fontFamily: letra.semi },
  enCero: {
    fontFamily: letra.semi,
    fontSize: tamanos.cuerpo,
    lineHeight: 22.4,
    color: color.verde,
  },
  dos: { flexDirection: 'row', gap: 10 },
  mitad: { flex: 1 },
  fila3: { flexDirection: 'row', gap: 8 },
  anular: { marginTop: -2, marginBottom: -10 },
  // El motivo va pegado a «Anular venta».
  anularApagado: { marginTop: -4, marginBottom: -4 },
  porque: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  motivo: { fontFamily: letra.normal, fontSize: 15, color: color.rojo },
});
