// 06b Cobrar y, con «Fiado», 07b.
import { useIsFocused, useRouter, Stack } from 'expo-router';
import { useEffect, useRef, useState } from 'react';
import {
  ActivityIndicator,
  Image,
  Pressable,
  StyleSheet,
  Text,
  useWindowDimensions,
  View,
} from 'react-native';
import { LinearGradient } from 'expo-linear-gradient';

import billete from '../../../docs/diseno/iconos/billete.webp';
import celular from '../../../docs/diseno/iconos/celular.webp';
import libreta from '../../../docs/diseno/iconos/libreta.webp';
import tarjeta from '../../../docs/diseno/iconos/tarjeta.webp';
import { Aviso } from '../acceso/Aviso';
import { Boton } from '../acceso/Boton';
import { Campo } from '../acceso/Campo';
import { Encabezado } from '../acceso/Encabezado';
import { Fondo } from '../acceso/Fondo';
import { Icono } from '../acceso/Iconos';
import { estiloTarjeta } from '../acceso/Tarjeta';
import {
  billetesPara,
  centimos,
  cuentaDe,
  escribirSoles,
  leerSoles,
  type Centimos,
  type Medio,
  vuelto,
} from '../calculo';
import { ELIGE_A_QUIEN, fiarA } from '../clientes/textos';
import { color, conAlfa, degradado, espacio, letra, lineal, tactil, tamanos } from '../diseno';
import { dejar } from '../productos/recados';
import { AVISO_DE_COSTO } from '../productos/textos';
import { useCatalogo } from '../productos/useCatalogo';
import { useReintento, useSinVolver } from '../productos/useEnvio';
import { imprimirAlCobrar } from '../tiquetera/imprimir';
import { deEsteCelular } from '../tiquetera/venta';
import { AQuien } from '../ventas/AQuien';
import { HojaClientes } from '../ventas/HojaClientes';
import { cambioDeForma } from '../ventas/lineas';
import { Pie } from '../ventas/Pie';
import { CERO_EN_EFECTIVO, escribirBillete, escribirRedondeo } from '../ventas/textos';
import { useAQuien } from '../ventas/useAQuien';
import { useVentas, useVentasLeidas } from '../ventas/useVentas';
import {
  confirmar,
  enviarPendientes,
  importesDe,
  sesionDeVentas,
  verVentas,
} from '../ventas/ventas';

const MEDIOS: { medio: Medio; nombre: string; detalle: string; dibujo: number }[] = [
  { medio: 'efectivo', nombre: 'Efectivo', detalle: 'Calcula el vuelto', dibujo: billete },
  { medio: 'yape_plin', nombre: 'Yape / Plin', detalle: 'Pago con el celular', dibujo: celular },
  { medio: 'tarjeta', nombre: 'Tarjeta', detalle: 'Débito o crédito', dibujo: tarjeta },
  { medio: 'fiado', nombre: 'Fiado', detalle: 'Se anota en su cuenta', dibujo: libreta },
];

/** `boton`: cómo se le dice al que hay que tocar. */
const noPudoGuardar = (boton: string) =>
  `Tu celular no pudo guardar la venta. Toca ${boton} otra vez.`;
/** Desde el segundo fallo seguido (spec 007, CA-20). */
const sigueSinPoder = (boton: string) =>
  `Tu celular no puede guardar la venta. Quizá está lleno: borra fotos o videos y toca ${boton} otra vez. Si no puedes, anótala en tu cuaderno.`;
const SIN_MONTO = 'Escribe con cuánto paga.';

export default function Cobrar() {
  const router = useRouter();
  const enfocada = useIsFocused();
  // En un celular bajo los medios van en una fila: con cuánto paga tiene que verse sin desplazar.
  const bajo = useWindowDimensions().height < 750;
  const { sesion, catalogo, sinInternet, reintentar } = useCatalogo();
  const ventas = useVentas();
  const leidas = useVentasLeidas(sesion);
  const [medio, setMedio] = useState<Medio>('efectivo');
  const [con, setCon] = useState<'justo' | 'otro' | Centimos>('justo');
  const [otro, setOtro] = useState('');
  const [guardando, setGuardando] = useState(false);
  /** Intentos seguidos sin poder guardar la venta. */
  const [fallos, setFallos] = useState(0);
  const ocupado = useRef(false);
  const fiado = medio === 'fiado';
  const aQuien = useAQuien(bajo || sinInternet ? 2 : 3);
  const { elegido } = aQuien;
  // «+ Cliente nuevo» se enciende solo al volver la señal.
  useReintento(fiado && sinInternet);

  const { lineas, olvidada } = ventas;
  const otraForma = lineas.some(
    (l) =>
      l.modo !== 'otro' &&
      cambioDeForma(
        l,
        catalogo.productos.find((p) => p.id === l.producto_id),
      ),
  );

  useSinVolver(guardando);
  // Sin venta, o de hace rato, a «Inicio»; con algo que cambió de forma, a quitarlo.
  useEffect(() => {
    if (!enfocada || ocupado.current) return;
    // Sin sesión las ventas quedan vacías: ya se está yendo a «Ingreso», y «Inicio» le ganaría.
    if (!sesionDeVentas()) return;
    if (olvidada || (leidas && lineas.length === 0)) router.dismissTo('/inicio');
    else if (otraForma) router.dismissTo('/venta');
  }, [enfocada, olvidada, leidas, lineas.length, otraForma, router]);

  const cuenta = cuentaDe(importesDe(lineas), medio);
  const { total } = cuenta;
  const efectivo = medio === 'efectivo';
  const enCero = efectivo && total === 0;
  // Con cuánto paga, o por qué lo escrito no sirve.
  const pagaCon = con === 'justo' ? total : con === 'otro' ? leerSoles(otro) : con;
  const cambio = typeof pagaCon === 'number' ? vuelto(total, pagaCon) : null;
  const falta = efectivo && cambio?.tipo === 'falta';
  const listo = fiado
    ? elegido !== undefined
    : !enCero && (!efectivo || (cambio !== null && !falta));

  async function confirmarVenta() {
    if (ocupado.current || !listo) return;
    ocupado.current = true;
    setGuardando(true);
    const productos = lineas.length;
    const pago =
      medio === 'efectivo'
        ? { medio, paga_con: typeof pagaCon === 'number' ? pagaCon : 0 }
        : medio === 'fiado'
          ? { medio, cliente_id: elegido!.id }
          : { medio };
    const resultado = await confirmar(pago);
    if (resultado === 'fallo') {
      ocupado.current = false;
      setGuardando(false);
      return setFallos((n) => n + 1);
    }
    // El envío que ya empezó: si falla, «Venta registrada» lo sabe sin esperar.
    const envio = enviarPendientes();
    const { ultima } = verVentas();
    const hora = ultima?.hora ?? Date.now();
    // La venta ya está guardada: el papel sale por su lado, sin esperarlo.
    if (sesion) {
      const bodega = sesion.bodega.nombre;
      const papel = deEsteCelular(bodega, { lineas, pago, total, hora });
      imprimirAlCobrar(resultado.id, papel);
    }
    dejar('vendida', {
      ...cuenta,
      id: resultado.id,
      lineas,
      productos,
      pago,
      vuelto: ultima?.vuelto ?? centimos(0),
      hora,
      envio,
    });
    // Atrás no queda nada de la venta cobrada.
    router.dismissTo('/inicio');
    router.push('/venta-lista');
  }

  const suBoton = fiado ? 'el botón' : '«Confirmar venta»';
  const pie =
    lineas.length === 0 ? undefined : (
      <Pie>
        {fallos > 0 && !guardando ? (
          <Aviso texto={(fallos === 1 ? noPudoGuardar : sigueSinPoder)(suBoton)} />
        ) : null}
        {enCero ? <Aviso texto={CERO_EN_EFECTIVO} /> : null}
        {!efectivo || enCero ? null : cambio ? (
          falta ? (
            <Resumen texto="Falta" monto={escribirSoles(cambio.monto)} falta />
          ) : cambio.monto === 0 ? (
            <Resumen texto="Sin vuelto" />
          ) : (
            <Resumen texto="Vuelto" monto={escribirSoles(cambio.monto)} />
          )
        ) : pagaCon === 'forma' || pagaCon === 'alto' ? (
          <Aviso texto={AVISO_DE_COSTO[pagaCon]} />
        ) : (
          <Resumen texto={SIN_MONTO} />
        )}
        <Boton
          texto={
            !fiado ? 'Confirmar venta' : elegido ? fiarA(total, elegido.nombre) : ELIGE_A_QUIEN
          }
          conNombre={fiado && elegido !== undefined}
          alTocar={() => void confirmarVenta()}
          ocupado={guardando}
          apagado={!listo}
        />
      </Pie>
    );

  const pantalla = (
    <Fondo barra={pie} alFinal={con === 'otro' && efectivo}>
      <Stack.Screen options={{ gestureEnabled: !guardando }} />
      <View
        style={[
          estilos.contenido,
          fiado && (bajo ? estilos.contenidoFiadoBajo : estilos.contenidoFiado),
        ]}
      >
        <Encabezado titulo="Cobrar" sinVolver={guardando} />
        {lineas.length === 0 ? (
          <ActivityIndicator size="large" color={color.verde} accessibilityLabel="Cargando" />
        ) : (
          <>
            <View style={estilos.cuenta}>
              {cuenta.redondeo > 0 ? (
                <>
                  <Fila texto="Suma" monto={escribirSoles(cuenta.montoExacto)} />
                  <Fila texto="Redondeo" monto={escribirRedondeo(cuenta.redondeo)} />
                </>
              ) : null}
              <View style={estilos.aCobrar} accessible>
                <Text style={estilos.rotulo}>Total a cobrar</Text>
                <Text style={estilos.total}>{escribirSoles(total)}</Text>
              </View>
            </View>

            <Text style={estilos.titulo} accessibilityRole="header">
              ¿Cómo paga?
            </Text>
            <View
              style={[estilos.medios, bajo && estilos.enFila]}
              accessibilityLabel="¿Cómo paga?"
              accessibilityRole="radiogroup"
            >
              {MEDIOS.map((m) => {
                const elegido = medio === m.medio;
                return (
                  <Pressable
                    key={m.medio}
                    onPress={() => setMedio(m.medio)}
                    disabled={guardando}
                    accessibilityRole="radio"
                    accessibilityLabel={m.nombre}
                    accessibilityHint={m.detalle}
                    accessibilityState={{ checked: elegido, disabled: guardando }}
                    style={[
                      estilos.medio,
                      bajo && estilos.medioBajo,
                      elegido && estilos.medioElegido,
                    ]}
                  >
                    <Image source={m.dibujo} resizeMode="contain" style={bajo ? estilos.dibujoBajo : estilos.dibujo} />
                    <View style={!bajo && estilos.textos}>
                      <Text
                        style={[
                          estilos.nombre,
                          bajo && estilos.nombreBajo,
                          elegido && estilos.nombreElegido,
                        ]}
                      >
                        {m.nombre}
                      </Text>
                      {bajo ? null : <Text style={estilos.detalle}>{m.detalle}</Text>}
                    </View>
                    <View style={[
                        estilos.punto,
                        bajo && estilos.puntoBajo,
                        elegido && estilos.puntoElegido,
                      ]}>
                      {elegido ? (
                        <Icono nombre="bien" tamano={15} color={color.blanco} grosor={3.4} />
                      ) : null}
                    </View>
                  </Pressable>
                );
              })}
            </View>

            {medio === 'yape_plin' ? (
              <Text style={estilos.mira}>Mira en tu Yape o Plin que llegó el pago.</Text>
            ) : null}
            {fiado ? (
              <AQuien
                aQuien={aQuien}
                total={total}
                bajo={bajo}
                guardando={guardando}
                sinInternet={sinInternet}
                lista={catalogo.conexion?.lista ?? null}
                fallo={catalogo.fallo?.estado === 'rechazado' ? catalogo.fallo.mensaje : null}
                alReintentar={reintentar}
              />
            ) : null}
            {efectivo && !enCero ? (
              <>
                <Text style={estilos.titulo} accessibilityRole="header">
                  ¿Con cuánto paga?
                </Text>
                <View style={estilos.billetes}>
                  {(['justo', ...billetesPara(total), 'otro'] as const).map((opcion) => (
                    <Billete
                      key={opcion}
                      texto={
                        opcion === 'justo'
                          ? 'Justo'
                          : opcion === 'otro'
                            ? 'Otro'
                            : escribirBillete(opcion)
                      }
                      elegido={con === opcion}
                      apagado={guardando}
                      alTocar={() => setCon(opcion)}
                    />
                  ))}
                </View>
                {con === 'otro' ? (
                  <Campo
                    rotulo="¿Cuánto te da?"
                    prefijo="S/"
                    grande
                    value={otro}
                    onChangeText={setOtro}
                    editable={!guardando}
                    keyboardType="decimal-pad"
                    autoFocus
                  />
                ) : null}
              </>
            ) : null}
          </>
        )}
      </View>
    </Fondo>
  );

  return (
    <View style={estilos.todo}>
      {/* Con la hoja abierta, el lector de pantalla no anda por lo de atrás. */}
      <View
        style={estilos.todo}
        importantForAccessibility={aQuien.buscando ? 'no-hide-descendants' : 'auto'}
        pointerEvents={aQuien.reposa ? 'none' : 'auto'}
      >
        {pantalla}
      </View>
      {aQuien.buscando ? (
        <HojaClientes
          clientes={aQuien.ordenados}
          repetidos={aQuien.repetidos}
          sinInternet={sinInternet}
          alElegir={(id) => {
            aQuien.elegir(id);
            aQuien.cerrarHoja();
          }}
          alAgregar={aQuien.agregar}
          alCerrar={aQuien.cerrarHoja}
        />
      ) : null}
    </View>
  );
}

function Fila({ texto, monto }: { texto: string; monto: string }) {
  return (
    <View style={estilos.fila} accessible>
      <Text style={estilos.filaTexto}>{texto}</Text>
      <Text style={estilos.filaMonto}>{monto}</Text>
    </View>
  );
}

/** «Vuelto S/ 5.00», «Sin vuelto» o, en rojo, «Falta S/ 3.00». */
function Resumen({ texto, monto, falta = false }: { texto: string; monto?: string; falta?: boolean }) {
  const contenido = (
    <>
      <Text style={[estilos.queda, falta && estilos.enRojo]}>{texto}</Text>
      {monto ? <Text style={[estilos.vuelto, falta && estilos.enRojo]}>{monto}</Text> : null}
    </>
  );
  return falta ? (
    <View style={[estilos.resumen, estilos.rojo]} accessibilityRole="alert">
      {contenido}
    </View>
  ) : (
    <LinearGradient
      {...lineal(degradado.destacado, 350, 68)}
      style={estilos.resumen}
      accessibilityLiveRegion="polite"
    >
      {contenido}
    </LinearGradient>
  );
}

function Billete({
  texto,
  elegido,
  apagado,
  alTocar,
}: {
  texto: string;
  elegido: boolean;
  apagado: boolean;
  alTocar: () => void;
}) {
  return (
    <Pressable
      onPress={alTocar}
      disabled={apagado}
      accessibilityRole="radio"
      accessibilityLabel={texto}
      accessibilityState={{ checked: elegido, disabled: apagado }}
      style={estilos.billete}
    >
      {elegido ? (
        <LinearGradient {...lineal(degradado.boton, 70, 48)} style={estilos.relleno}>
          <Text style={[estilos.textoBillete, estilos.blanco]}>{texto}</Text>
        </LinearGradient>
      ) : (
        <View style={estilos.relleno}>
          <Text style={estilos.textoBillete}>{texto}</Text>
        </View>
      )}
    </Pressable>
  );
}

const estilos = StyleSheet.create({
  todo: { flex: 1 },
  contenido: { gap: 14, paddingBottom: 8 },
  contenidoFiado: { gap: 12 },
  contenidoFiadoBajo: { gap: 8 },
  cuenta: { gap: 4, paddingHorizontal: 4 },
  fila: { flexDirection: 'row', justifyContent: 'space-between', gap: 10 },
  filaTexto: { fontFamily: letra.normal, fontSize: 15, color: color.tintaSuave },
  filaMonto: { fontFamily: letra.normal, fontSize: 15, color: color.tinta },
  aCobrar: {
    flexDirection: 'row',
    flexWrap: 'wrap',
    alignItems: 'baseline',
    justifyContent: 'space-between',
    columnGap: 10,
  },
  rotulo: { fontFamily: letra.normal, fontSize: tamanos.cuerpo, color: color.tintaSuave },
  total: {
    marginLeft: 'auto',
    fontFamily: letra.negrita,
    fontSize: tamanos.total,
    lineHeight: 41,
    color: color.tinta,
  },
  titulo: { fontFamily: letra.semi, fontSize: tamanos.subtitulo, color: color.tinta },
  medios: { ...estiloTarjeta, padding: 6, gap: 2 },
  medio: {
    minHeight: 56,
    paddingVertical: 6,
    paddingLeft: 8,
    paddingRight: 14,
    borderRadius: 16,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  medioElegido: { backgroundColor: color.blanco },
  enFila: { flexDirection: 'row', padding: 5 },
  medioBajo: {
    flex: 1,
    flexDirection: 'column',
    justifyContent: 'center',
    minHeight: 64,
    paddingLeft: 0,
    paddingRight: 0,
    gap: 2,
  },
  dibujo: { width: 36, height: 36, marginHorizontal: 4 },
  dibujoBajo: { width: 32, height: 32 },
  textos: { flex: 1 },
  nombre: { fontFamily: letra.media, fontSize: tamanos.cuerpo, color: color.tinta },
  // «Yape / Plin» mide lo mismo que su cuarta parte: el margen le da un poco más.
  nombreBajo: { marginHorizontal: -3, fontSize: tamanos.detalle, textAlign: 'center' },
  nombreElegido: { fontFamily: letra.semi },
  detalle: { fontFamily: letra.normal, fontSize: tamanos.detalle, color: color.tintaSuave },
  punto: {
    width: 26,
    height: 26,
    borderRadius: 13,
    borderWidth: 2,
    borderColor: conAlfa(color.tinta, 0.45),
    alignItems: 'center',
    justifyContent: 'center',
  },
  puntoBajo: { position: 'absolute', top: 4, right: 4, width: 22, height: 22 },
  puntoElegido: { borderWidth: 0, backgroundColor: color.verde },
  mira: {
    paddingHorizontal: 4,
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    lineHeight: 24,
    color: color.tinta,
  },
  billetes: { flexDirection: 'row', flexWrap: 'wrap', gap: 5 },
  billete: { flexGrow: 1, minHeight: tactil.minimo },
  relleno: {
    minHeight: tactil.minimo,
    paddingHorizontal: 6,
    borderRadius: 24,
    borderWidth: 1,
    borderColor: color.blanco,
    backgroundColor: conAlfa(color.blanco, 0.78),
    alignItems: 'center',
    justifyContent: 'center',
  },
  textoBillete: { fontFamily: letra.semi, fontSize: 15, color: color.tinta },
  blanco: { color: color.blanco },
  resumen: {
    minHeight: 68,
    paddingVertical: espacio.entre,
    paddingHorizontal: 18,
    borderRadius: 20,
    borderWidth: 1,
    borderColor: color.blanco,
    flexDirection: 'row',
    flexWrap: 'wrap',
    alignItems: 'center',
    justifyContent: 'space-between',
    alignContent: 'center',
    columnGap: 10,
  },
  rojo: { backgroundColor: color.rojoSuave },
  queda: { fontFamily: letra.media, fontSize: tamanos.subtitulo, color: color.tinta },
  vuelto: {
    marginLeft: 'auto',
    fontFamily: letra.negrita,
    fontSize: 32,
    lineHeight: 39,
    color: color.verde,
  },
  enRojo: { color: color.rojo },
});
