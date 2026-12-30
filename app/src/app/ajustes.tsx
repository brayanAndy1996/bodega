// 18 Ajustes. Abre sin internet: solo «Salir» llama al servidor.
import { salir, type SesionAbierta, SIN_CONEXION } from '@mi-bodega/cliente';
import { LinearGradient } from 'expo-linear-gradient';
import { useFocusEffect, useRouter } from 'expo-router';
import { type ReactNode, useCallback, useRef, useState } from 'react';
import { ActivityIndicator, Image, Pressable, StyleSheet, Text, View } from 'react-native';

import tienda from '../../../docs/diseno/iconos/tienda.webp';
import { Aviso } from '../acceso/Aviso';
import { AJUSTES_DETALLE, AJUSTES_SIN_INTERNET, TITULO } from '../acceso/celulares';
import { Encabezado } from '../acceso/Encabezado';
import { Fondo } from '../acceso/Fondo';
import { Icono } from '../acceso/Iconos';
import {
  type AvisoDelPin,
  irPorCierre,
  irSinVuelta,
  NO_PUDO_CERRAR,
  recibirAvisoDelPin,
  useSesion,
} from '../acceso/navegacion';
import { usePreferencias } from '../acceso/preferencias';
import { esDueno } from '../acceso/rol';
import { olvidarSesion, sesionGuardada } from '../acceso/sesion';
import { estiloTarjeta, Marco } from '../acceso/Tarjeta';
import { escribirSoles } from '../calculo';
import { direccionDelServidor } from '../conexion/direccion';
import { color, conAlfa, degradado, letra, lineal, tactil, tamanos } from '../diseno';
import { NotaDeFuente } from '../etiquetas/NotaDeFuente';
import {
  NO_SE_GUARDO,
  NOMBRES,
  NOMBRES_DETALLE,
  nombreDeTamano,
  TAMANO,
} from '../etiquetas/textos';
import { verCatalogo } from '../productos/catalogo';
import { detalleDelPlan, MI_PLAN } from '../plan/textos';
import { usePlan } from '../plan/usePlan';
import { useSinInternet } from '../productos/useSinInternet';
import { useTiquetera } from '../tiquetera/elegida';
import { enAjustes } from '../tiquetera/textos';
import {
  CARGANDO,
  conAcceso,
  NECESITA_INTERNET,
  tieneAcceso,
  TITULO as VENDEDORES,
} from '../vendedores/textos';
import { useVendedores } from '../vendedores/useVendedores';
import { Pie } from '../ventas/Pie';
import { seCuenta, yaEstabanSolas } from '../ventas/SinSenal';
import {
  cuantasVentas,
  faltanEnviar,
  porEnviarDeOtra,
  tocaParaVer,
  VENTAS_DE_OTRA,
  yaEstabanEnCuentas,
} from '../ventas/textos';
import { enviarConPlazo, sumaDe, useVentas } from '../ventas/useVentas';
import { abrirVentas, olvidarVentaActual, sesionDeVentas, verVentas } from '../ventas/ventas';

const HAY_PENDIENTES =
  'Hay ventas que todavía no se enviaron. Si sales, se enviarán solas cuando haya internet. No borres la app. Toca «Salir» otra vez para salir.';
const YA_SE_ENVIARON = 'Ya se enviaron. Toca «Salir» para salir.';

/**
 * Un envío encontró la sesión cerrada antes que «Salir». El fallo se olvida al borrar el catálogo,
 * y para entonces la sesión ya no está guardada: una de las dos cosas se ve siempre. Si hay otra, la
 * persona ya volvió a entrar: esa venta a medias es de ahora y no se toca.
 */
async function cerradaPorUnaVenta(token: string) {
  const { fallo } = verCatalogo();
  const hay = await sesionGuardada(token);
  const cerrada = fallo?.estado === 'rechazado' && fallo.codigo === 'sesion_cerrada';
  return hay === 'ninguna' || (hay === 'esa' && cerrada);
}

export default function Ajustes() {
  const router = useRouter();
  const sesion = useSesion();
  const sinInternet = useSinInternet();
  const delPlan = usePlan();
  const dueno = sesion !== null && esDueno(sesion);
  const vendedores = useVendedores(sesion);
  const cuantosConAcceso = vendedores.lista?.vendedores.filter(tieneAcceso).length;
  const { porEnviar, noAceptadas, deOtras } = useVentas();
  // Las que ya estaban en las cuentas no son de las que no entraron.
  const noEntradas = noAceptadas.filter((venta) => !venta.enCuentas);
  const yaEstaban = yaEstabanSolas({ porEnviar, noAceptadas }).length;
  const loDemas = `Lo demás${deOtras > 0 ? ' de esta bodega' : ''} ya está guardado en internet. No borres la app ni sus datos hasta que se envíen.`;
  const tiquetera = useTiquetera();
  const [preferencias, cambiarPreferencias] = usePreferencias();
  const nombres = preferencias?.nombres ?? true;
  const [aviso, setAviso] = useState<AvisoDelPin | null>(null);
  const [saliendo, setSaliendo] = useState(false);
  const ocupado = useRef(false);
  /** Las que faltaban enviar cuando se avisó. */
  const [avisadas, setAvisadas] = useState<ReadonlySet<string>>(new Set());

  // Ya no falta ninguna, con el aviso a la vista. Si alguna no se aceptó, o la sesión se cerró, no entraron.
  if (aviso?.texto === HAY_PENDIENTES && porEnviar.length === 0) {
    const entraron =
      sesionDeVentas()?.token === sesion?.token && !noAceptadas.some(({ id }) => avisadas.has(id));
    setAviso(entraron ? { texto: YA_SE_ENVIARON, bueno: true } : null);
  }

  useFocusEffect(useCallback(() => recibirAvisoDelPin(setAviso), []));

  async function alternarNombres() {
    const salio = await cambiarPreferencias({ nombres: !nombres });
    setAviso(salio === 'fallo' ? { texto: NO_SE_GUARDO } : null);
  }

  async function cerrar(abierta: SesionAbierta) {
    const { token } = abierta;
    if (ocupado.current) return;
    ocupado.current = true;
    setSaliendo(true);
    setAviso(null);
    const fallar = (texto: string | null) => {
      ocupado.current = false;
      setSaliendo(false);
      setAviso(texto ? { texto } : null);
    };

    // Primero salen las ventas. Se avisa si falta alguna que no estaba en el último aviso.
    await abrirVentas(abierta);
    const faltaAvisar = () => verVentas().porEnviar.some(({ id }) => !avisadas.has(id));
    if (faltaAvisar()) {
      await enviarConPlazo();
      // El envío pudo encontrar la sesión cerrada: quien sale igual no deja la venta a medias.
      if (await cerradaPorUnaVenta(token)) {
        await olvidarVentaActual().catch(() => {});
      } else if (faltaAvisar()) {
        setAvisadas(new Set(verVentas().porEnviar.map(({ id }) => id)));
        return fallar(HAY_PENDIENTES);
      }
    }

    // Con todas: en este celular no queda abierta la de nadie.
    const resultado = await salir(direccionDelServidor(), token, true);
    // Una venta pudo encontrarla cerrada mientras tanto (spec 007, CA-26).
    if (await cerradaPorUnaVenta(token)) await olvidarVentaActual().catch(() => {});
    if (resultado.estado === 'sin_conexion') return fallar(SIN_CONEXION);
    if (resultado.estado === 'rechazado' && resultado.codigo !== 'sesion_cerrada') {
      return fallar(resultado.mensaje);
    }
    // Sale la persona: la venta a medias se borra aunque el servidor ya hubiera cerrado la sesión.
    const cierre = await olvidarSesion(token);
    if (cierre === 'fallo') return fallar(NO_PUDO_CERRAR);
    if (cierre === 'otra') return fallar(null);
    // El servidor la cerró antes: la persona sale igual.
    if (cierre === 'ninguna') await olvidarVentaActual().catch(() => {});
    if (resultado.estado === 'listo') return irSinVuelta(router, '/');
    if (cierre === 'borrada') irPorCierre(router, resultado.mensaje);
  }

  return (
    <Fondo
      // Abajo y fijo: en un celular bajo, al final de lo desplazable no se vería.
      barra={
        aviso ? (
          <Pie>
            <Aviso {...aviso} />
          </Pie>
        ) : undefined
      }
    >
      <View style={estilos.contenido}>
        <Encabezado titulo="Ajustes" />
        {sesion ? (
          <>
            {seCuenta(porEnviar, sinInternet) || aviso?.texto === HAY_PENDIENTES ? (
              <Pressable
                onPress={() => router.push('/por-enviar')}
                accessibilityRole="button"
                accessibilityLabel={faltanEnviar(porEnviar.length)}
                accessibilityHint={loDemas}
                style={({ pressed }) => [estilos.tocable, pressed && estilos.apagado]}
              >
                <Nube titulo={faltanEnviar(porEnviar.length)} detalle={loDemas} abre />
              </Pressable>
            ) : deOtras > 0 ? (
              <Nube
                titulo="Lo de esta bodega está guardado en internet"
                detalle="Lo de otra bodega, todavía no. No borres la app ni sus datos."
              />
            ) : (
              <Nube
                titulo="Tus datos están guardados en internet"
                detalle="Si pierdes o cambias tu celular, entra con tu número y tu PIN."
              />
            )}

            <View style={estilos.filas}>
              <View style={estilos.fila} accessible>
                <Marco lado={44}>
                  <Image source={tienda} resizeMode="contain" style={estilos.tienda} />
                </Marco>
                <Textos titulo={sesion.bodega.nombre} detalle="Nombre de tu bodega" />
              </View>
              {/* Se quita solo cuando el servidor dice que no es el dueño. */}
              {delPlan.estado === 'no_es_dueno' ? null : (
                <Fila
                  icono="fecha"
                  titulo={MI_PLAN}
                  detalle={detalleDelPlan(delPlan.estado === 'listo' ? delPlan.plan : null)}
                  alTocar={() => router.push('/mi-plan')}
                >
                  <Icono nombre="adelante" tamano={20} color={color.tinta} grosor={1.9} />
                </Fila>
              )}
              {dueno ? (
                <Fila
                  icono="gente"
                  titulo={VENDEDORES}
                  detalle={
                    sinInternet || vendedores.fallo?.tipo === 'sin_conexion'
                      ? NECESITA_INTERNET
                      : cuantosConAcceso !== undefined
                        ? conAcceso(cuantosConAcceso)
                        : vendedores.fallo?.tipo === 'rechazado'
                          ? vendedores.fallo.mensaje
                          : CARGANDO
                  }
                  alTocar={() => router.push('/vendedores')}
                >
                  <Icono nombre="adelante" tamano={20} color={color.tinta} grosor={1.9} />
                </Fila>
              ) : null}
              <Fila
                icono="lupa"
                titulo={NOMBRES}
                detalle={NOMBRES_DETALLE}
                encendida={nombres}
                alTocar={() => void alternarNombres()}
              >
                <View style={[estilos.llave, nombres && estilos.llaveEncendida]}>
                  <View style={[estilos.perilla, nombres && estilos.perillaEncendida]} />
                </View>
              </Fila>
              <Fila
                icono="etiqueta"
                titulo={TAMANO}
                detalle={nombreDeTamano(preferencias?.tamano ?? 'a4')}
                alTocar={() => router.push('/etiquetas')}
              >
                <Icono nombre="adelante" tamano={20} color={color.tinta} grosor={1.9} />
              </Fila>
              <Fila
                icono="impresora"
                titulo="Tiquetera"
                detalle={enAjustes(tiquetera)}
                alTocar={() => router.push('/tiquetera')}
              >
                <Icono nombre="adelante" tamano={20} color={color.tinta} grosor={1.9} />
              </Fila>
              {noEntradas.length > 0 ? (
                <Fila
                  icono="lapiz"
                  titulo="Ventas que no entraron a tus cuentas"
                  detalle={`${cuantasVentas(noEntradas.length)} · ${escribirSoles(sumaDe(noEntradas))}`}
                  alTocar={() => router.push('/por-enviar')}
                >
                  <Icono nombre="adelante" tamano={20} color={color.tinta} grosor={1.9} />
                </Fila>
              ) : null}
              {yaEstaban > 0 ? (
                <Fila
                  icono="bien"
                  titulo={yaEstabanEnCuentas(yaEstaban)}
                  detalle={tocaParaVer(yaEstaban)}
                  alTocar={() => router.push('/por-enviar')}
                >
                  <Icono nombre="adelante" tamano={20} color={color.tinta} grosor={1.9} />
                </Fila>
              ) : null}
              {deOtras > 0 ? (
                <Fila
                  icono="nube"
                  titulo={VENTAS_DE_OTRA}
                  detalle={porEnviarDeOtra(deOtras)}
                  alTocar={() => router.push('/por-enviar')}
                >
                  <Icono nombre="adelante" tamano={20} color={color.tinta} grosor={1.9} />
                </Fila>
              ) : null}
              <Fila
                icono="candado"
                titulo="Cambiar mi PIN"
                detalle="Te pedirá el PIN de ahora"
                alTocar={() => router.push('/cambiar-pin')}
              >
                <Icono nombre="adelante" tamano={20} color={color.tinta} grosor={1.9} />
              </Fila>
              {dueno ? (
                <Fila
                  icono="celular"
                  titulo={TITULO}
                  detalle={sinInternet ? AJUSTES_SIN_INTERNET : AJUSTES_DETALLE}
                  alTocar={() => router.push('/celulares')}
                  apagado={sinInternet}
                >
                  <Icono nombre="adelante" tamano={20} color={color.tinta} grosor={1.9} />
                </Fila>
              ) : null}
              <Fila
                icono="salida"
                titulo="Salir"
                detalle={
                  sinInternet
                    ? 'Necesitas internet para salir'
                    : 'Para volver necesitas tu celular y tu PIN'
                }
                alTocar={() => void cerrar(sesion)}
                ocupado={saliendo}
                apagado={sinInternet}
              >
                {saliendo ? <ActivityIndicator color={color.verde} /> : null}
              </Fila>
            </View>

            <Text style={estilos.clave}>
              La app se abre sin pedir tu PIN. Ponle clave a la pantalla de tu celular.
            </Text>
            <NotaDeFuente />
          </>
        ) : (
          <ActivityIndicator size="large" color={color.verde} accessibilityLabel="Cargando" />
        )}
      </View>
    </Fondo>
  );
}

function Nube({ titulo, detalle, abre = false }: { titulo: string; detalle: string; abre?: boolean }) {
  return (
    <LinearGradient {...lineal(degradado.destacado, 350, 140)} style={estilos.nube}>
      <View style={estilos.cabeza}>
        <View style={estilos.circulo}>
          <Icono nombre="nube" tamano={26} color={color.verde} grosor={1.9} />
        </View>
        <Text style={estilos.guardados} accessibilityRole="header">
          {titulo}
        </Text>
        {abre ? <Icono nombre="adelante" tamano={20} color={color.tinta} grosor={1.9} /> : null}
      </View>
      <Text style={estilos.entra}>{detalle}</Text>
    </LinearGradient>
  );
}

function Textos({ titulo, detalle }: { titulo: string; detalle: string }) {
  return (
    <View style={estilos.textos}>
      <Text style={estilos.titulo}>{titulo}</Text>
      <Text style={estilos.detalle} textBreakStrategy="balanced">
        {detalle}
      </Text>
    </View>
  );
}

function Fila({
  icono,
  titulo,
  detalle,
  alTocar,
  ocupado = false,
  apagado = false,
  children,
  encendida,
}: {
  icono:
    | 'candado'
    | 'fecha'
    | 'salida'
    | 'lapiz'
    | 'impresora'
    | 'celular'
    | 'bien'
    | 'nube'
    | 'gente'
    | 'lupa'
    | 'etiqueta';
  /** La fila es una llave: dice si está puesta. */
  encendida?: boolean;
  titulo: string;
  detalle: string;
  alTocar: () => void;
  ocupado?: boolean;
  apagado?: boolean;
  children?: ReactNode;
}) {
  return (
    <Pressable
      onPress={alTocar}
      disabled={ocupado || apagado}
      accessibilityRole={encendida === undefined ? 'button' : 'switch'}
      accessibilityLabel={titulo}
      accessibilityHint={detalle}
      accessibilityState={{
        disabled: ocupado || apagado,
        busy: ocupado,
        ...(encendida === undefined ? {} : { checked: encendida }),
      }}
      style={({ pressed }) => [
        estilos.fila,
        (pressed || ocupado) && estilos.apagado,
        apagado && estilos.sinUso,
      ]}
    >
      <Marco lado={44} esquina={14}>
        <Icono nombre={icono} tamano={23} color={color.verde} grosor={1.9} />
      </Marco>
      <Textos titulo={titulo} detalle={detalle} />
      {children}
    </Pressable>
  );
}

const estilos = StyleSheet.create({
  contenido: { gap: 14, paddingBottom: 20 },
  nube: {
    padding: 18,
    gap: 12,
    borderRadius: 24,
    borderWidth: 1,
    borderColor: color.blanco,
  },
  cabeza: { flexDirection: 'row', alignItems: 'center', gap: 12 },
  circulo: {
    width: 50,
    height: 50,
    borderRadius: 25,
    backgroundColor: color.tarjeta,
    alignItems: 'center',
    justifyContent: 'center',
  },
  guardados: {
    flex: 1,
    fontFamily: letra.semi,
    fontSize: 18,
    lineHeight: 24,
    color: color.tinta,
  },
  entra: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tinta,
  },
  filas: { ...estiloTarjeta, paddingVertical: 6, paddingHorizontal: 12 },
  fila: {
    minHeight: 62,
    paddingVertical: 8,
    paddingHorizontal: 6,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 14,
  },
  apagado: { opacity: 0.7 },
  sinUso: { opacity: 0.5 },
  tocable: { minHeight: tactil.minimo },
  tienda: { width: 30, height: 30 },
  textos: { flex: 1 },
  titulo: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.tinta },
  detalle: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 19,
    color: color.tintaSuave,
  },
  llave: {
    width: 52,
    height: 32,
    padding: 3,
    borderRadius: 16,
    backgroundColor: conAlfa(color.tinta, 0.35),
  },
  llaveEncendida: { backgroundColor: color.verde },
  perilla: { width: 26, height: 26, borderRadius: 13, backgroundColor: color.blanco },
  perillaEncendida: { alignSelf: 'flex-end' },
  clave: {
    paddingHorizontal: 6,
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
});
