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
  const bajo = useWindowDimensions().height < 750;
  const { id, productos, montoExacto, redondeo, total, pago, vuelto, hora, envio } = vendida;
  const { de } = useClientes();
  const fiado = pago.medio === 'fiado';
  // Con el nombre y la deuda de ahora, que ya cuenta esta venta.
  const cliente = pago.medio === 'fiado' ? de(pago.cliente_id) : undefined;
  const sesion = useSesion();
  const tiquetera = useTiquetera();
  const falla = fallaDe(useImpresiones().find((una) => una.id === id));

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
  const aviso = rechazo ? (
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
  // Con botón, o con la nota de la cola detrás, no entra todo: se acomoda como en un celular bajo.
  const apretada = bajo || (noSalio && (botonPara(falla) !== null || aviso !== null));
  const avisos = (
    <>
      {noSalio ? papel : null}
      {aviso}
      {noSalio ? null : papel}
    </>
  );
  // Y ahí, o en un fiado (08g), el sello va al lado del título, para que entren todos los botones.
  const enFila = bajo && (noSalio || fiado);
  const volver = () => router.dismissTo('/inicio');

  return (
    <Fondo
      barra={
        <Pie>
          <Boton texto="Nueva venta" alTocar={() => router.replace('/escanear')} />
          {tiquetera ? (
            <View style={estilos.dos}>
              <View style={estilos.mitad}>
                <BotonImprimir
                  id={id}
                  venta={() =>
                    sesion &&
                    deEsteCelular(sesion.bodega.nombre, {
                      lineas: vendida.lineas,
                      pago,
                      total,
                      hora,
                    })
                  }
                />
              </View>
              <View style={estilos.mitad}>
                <BotonClaro texto="Ir al inicio" alTocar={volver} />
              </View>
            </View>
          ) : (
            <BotonClaro texto="Volver al inicio" alTocar={volver} />
          )}
          {noEntro ? null : (
            <View style={estilos.anular}>
              <BotonAnular apagado={sinSenal} alTocar={anular} />
              {sinSenal ? <Text style={estilos.porque}>Necesita internet</Text> : null}
            </View>
          )}
        </Pie>
      }
    >
      <View style={[estilos.contenido, fiado && apretada && estilos.contenidoBajo]}>
        <View
          style={[estilos.arriba, apretada && estilos.arribaBajo, enFila && estilos.arribaEnFila]}
        >
          <View
            style={[estilos.halo, apretada && estilos.haloBajo, enFila && estilos.haloEnFila]}
          >
            <LinearGradient
              {...lineal(degradado.boton, 80, 80)}
              style={[estilos.sello, apretada && estilos.selloBajo]}
            >
              <Icono nombre="bien" tamano={apretada ? 30 : 42} color={color.blanco} grosor={2.8} />
            </LinearGradient>
          </View>
          <Text style={estilos.titulo} accessibilityRole="header">
            Venta registrada
          </Text>
        </View>

        <View
          style={[estilos.destacado, fiado && apretada && estilos.destacadoBajo]}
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
            <Cifra rotulo="Cobraste" monto={escribirSoles(total)} />
          ) : vuelto > 0 ? (
            <Cifra rotulo="Dale de vuelto" monto={escribirSoles(vuelto)} />
          ) : (
            <Text style={estilos.sinVuelto}>Sin vuelto</Text>
          )}
        </View>

        {/* En un celular bajo, el aviso va antes que las filas: tiene que verse sin desplazar. */}
        {apretada ? avisos : null}

        <View style={estilos.filas}>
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

function Cifra({ rotulo, monto }: { rotulo: string; monto: string }) {
  return (
    <>
      <Text style={estilos.rotulo}>{rotulo}</Text>
      <Monto monto={monto} />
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
  contenidoBajo: { gap: 10 },
  arriba: { alignItems: 'center', gap: 12, paddingTop: 34 },
  arribaBajo: { gap: 6, paddingTop: 0 },
  arribaEnFila: { flexDirection: 'row', justifyContent: 'center', gap: 10 },
  halo: {
    width: 112,
    height: 112,
    borderRadius: 56,
    backgroundColor: conAlfa(color.blanco, 0.6),
    alignItems: 'center',
    justifyContent: 'center',
  },
  haloBajo: { width: 72, height: 72, borderRadius: 36 },
  haloEnFila: { width: 52, height: 52, borderRadius: 26 },
  selloBajo: { width: 52, height: 52, borderRadius: 26 },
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
  destacado: {
    ...estiloTarjeta,
    borderRadius: 26,
    paddingVertical: 18,
    paddingHorizontal: espacio.margen,
    alignItems: 'center',
  },
  destacadoBajo: { paddingVertical: 10, paddingHorizontal: 16 },
  aQuien: { textAlign: 'center', lineHeight: 22.4 },
  nombre: { fontFamily: letra.semi, color: color.tinta },
  rotulo: { fontFamily: letra.normal, fontSize: tamanos.cuerpo, color: color.tintaSuave },
  monto: { fontFamily: letra.negrita, fontSize: 56, lineHeight: 67, color: color.verde },
  montoBajo: { fontSize: 44, lineHeight: 53 },
  largo: { fontSize: tamanos.total, lineHeight: 41 },
  sinVuelto: { fontFamily: letra.negrita, fontSize: tamanos.total, color: color.verde },
  filas: { ...estiloTarjeta, paddingVertical: 16, paddingHorizontal: 18, gap: 9 },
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
  anular: { marginTop: -2, marginBottom: -10 },
  porque: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    color: color.tintaSuave,
  },
  motivo: { fontFamily: letra.normal, fontSize: 15, color: color.rojo },
});
