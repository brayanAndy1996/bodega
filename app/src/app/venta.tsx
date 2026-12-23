// 05b Venta actual.
import type { Producto } from '@mi-bodega/cliente';
import { useIsFocused, useRouter } from 'expo-router';
import { useEffect, useRef, useState } from 'react';
import {
  ActivityIndicator,
  Pressable,
  StyleSheet,
  Text,
  TextInput,
  useWindowDimensions,
  View,
} from 'react-native';

import { Aviso } from '../acceso/Aviso';
import { Boton, BotonClaro } from '../acceso/Boton';
import { Encabezado } from '../acceso/Encabezado';
import { Fondo } from '../acceso/Fondo';
import { Icono, type NombreDeIcono } from '../acceso/Iconos';
import { estiloTarjeta, Marco } from '../acceso/Tarjeta';
import { escribirCantidad, escribirSoles, leerCantidad } from '../calculo';
import { color, conAlfa, espacio, letra, radio, tactil, tamanos } from '../diseno';
import { Ilustracion } from '../productos/Ilustracion';
import { precioDe } from '../productos/TarjetaProducto';
import { avisoDeCantidad, sinCortar } from '../productos/textos';
import { useCatalogo } from '../productos/useCatalogo';
import { type Abierta, ConHoja, paraCambiar } from '../ventas/ConHoja';
import {
  cambioDeForma,
  detalleDe,
  esDe,
  gramosDe,
  importeDe,
  type Linea,
  loQueSeLleva,
  nombreDe,
} from '../ventas/lineas';
import { Pie } from '../ventas/Pie';
import {
  AVISO_DE_TOPE,
  avisoDeStock,
  cambioAForma,
  NADA_EN_LA_VENTA,
  quitaPorForma,
} from '../ventas/textos';
import { montoExactoDe, useVentas, useVentasLeidas } from '../ventas/useVentas';
import { cambiarCantidad, quitarLinea, usarPrecio, vaciar } from '../ventas/ventas';

export default function VentaActual() {
  const router = useRouter();
  const enfocada = useIsFocused();
  const { sesion, catalogo } = useCatalogo();
  const ventas = useVentas();
  const leidas = useVentasLeidas(sesion);
  const [preguntando, setPreguntando] = useState(false);
  const [abierta, setAbierta] = useState<Abierta | null>(null);
  /** La cantidad que se está escribiendo. */
  const [escrita, setEscrita] = useState<{ id: string; texto: string } | null>(null);
  const [aviso, setAviso] = useState<{ id: string; texto: string } | null>(null);
  // La casilla se cierra con tres eventos seguidos: solo el primero cuenta.
  const pendiente = useRef(escrita);

  const { lineas, olvidada } = ventas;
  const productos = new Map(catalogo.productos.map((p) => [p.id, p]));
  const productoDe = (l: Linea) =>
    l.modo === 'otro' ? undefined : productos.get(l.producto_id);
  const deOtraForma = lineas.find((l) => cambioDeForma(l, productoDe(l)));
  const cambiado = deOtraForma && productoDe(deOtraForma);
  const lleva = loQueSeLleva(lineas);
  // El aviso de stock suma todas las pesadas y va una vez, bajo la última de cada producto.
  const ultimas = new Map<string, string>();
  for (const linea of lineas) {
    const producto = productoDe(linea);
    if (producto && esDe(linea, producto)) ultimas.set(producto.id, linea.clave);
  }
  /** El aviso que va bajo esa línea. */
  function sinStockBajo(linea: Linea): string | null {
    const producto = productoDe(linea);
    if (!producto || ultimas.get(producto.id) !== linea.clave) return null;
    return avisoDeStock(producto, lleva(producto));
  }

  // De hace rato: pregunta «Inicio».
  useEffect(() => {
    if (enfocada && olvidada) router.dismissTo('/inicio');
  }, [enfocada, olvidada, router]);

  function escribir(nueva: typeof escrita) {
    pendiente.current = nueva;
    setEscrita(nueva);
  }

  function cambiar(id: string, cantidad: number): boolean {
    const resultado = cambiarCantidad(id, cantidad);
    setAviso(resultado === 'listo' ? null : { id, texto: AVISO_DE_TOPE[resultado] });
    return resultado === 'listo';
  }

  /** Cierra la casilla. `false`: lo escrito no sirvió. */
  function terminar(): boolean {
    const actual = pendiente.current;
    if (!actual) return true;
    escribir(null);
    const cantidad = leerCantidad(actual.texto, 'unidad', 'hay');
    // Vacía o 0: vuelve la que había.
    if (cantidad === 'vacio' || cantidad === 'cero' || cantidad === 0) return true;
    if (typeof cantidad === 'number') return cambiar(actual.id, cantidad);
    const texto =
      cantidad === 'alto'
        ? AVISO_DE_TOPE.tope_cantidad
        : avisoDeCantidad(cantidad, 'unidad', 'hay');
    setAviso({ id: actual.id, texto });
    return false;
  }

  function conPrecioNuevo(id: string, producto: Producto) {
    const resultado = usarPrecio(producto);
    setAviso(
      resultado === 'listo' || resultado === 'por_kilo'
        ? null
        : { id, texto: AVISO_DE_TOPE[resultado] },
    );
  }

  const pie =
    lineas.length === 0 ? undefined : (
      <Pie>
        {preguntando ? (
          <View style={estilos.seguro}>
            <Text style={estilos.pregunta} accessibilityRole="alert">
              ¿Vaciar la venta?
            </Text>
            <View style={estilos.respuestas}>
              <Respuesta texto="No" alTocar={() => setPreguntando(false)} />
              <Respuesta
                texto="Sí, vaciar"
                fuerte
                alTocar={() => {
                  setPreguntando(false);
                  vaciar();
                }}
              />
            </View>
          </View>
        ) : (
          <>
            {cambiado ? <Aviso texto={quitaPorForma(cambiado)} /> : null}
            <View style={estilos.total} accessible>
              <Text style={estilos.rotulo}>Total</Text>
              <Text style={estilos.monto}>{escribirSoles(montoExactoDe(lineas))}</Text>
            </View>
            <Boton
              texto="Cobrar"
              apagado={cambiado !== undefined}
              alTocar={() => {
                if (terminar()) router.navigate('/cobrar');
              }}
            />
          </>
        )}
      </Pie>
    );

  return (
    <ConHoja abierta={abierta} productos={catalogo.productos} alCerrar={() => setAbierta(null)}>
    <Fondo barra={pie}>
      <View style={estilos.contenido}>
        <Encabezado
          titulo="Venta actual"
          derecha={
            lineas.length > 0 ? (
              <Pressable
                onPress={() => setPreguntando(true)}
                accessibilityRole="button"
                accessibilityLabel="Vaciar"
                style={estilos.vaciar}
              >
                <Text style={estilos.textoVaciar}>Vaciar</Text>
              </Pressable>
            ) : undefined
          }
        />
        {lineas.length === 0 ? (
          leidas ? (
            <View style={estilos.vacia}>
              <Text style={estilos.titulo}>Tu venta está vacía.</Text>
              <Text style={estilos.detalle}>{NADA_EN_LA_VENTA}</Text>
              <View style={estilos.escanear}>
                <Boton texto="Escanear" alTocar={() => router.dismissTo('/escanear')} />
              </View>
            </View>
          ) : (
            <ActivityIndicator size="large" color={color.verde} accessibilityLabel="Cargando" />
          )
        ) : (
          <>
            {lineas.map((linea) => (
              <TarjetaLinea
                key={linea.clave}
                linea={linea}
                producto={productoDe(linea)}
                escrita={escrita?.id === linea.clave ? escrita.texto : null}
                aviso={aviso?.id === linea.clave ? aviso.texto : null}
                alAbrir={(cantidad) => {
                  terminar();
                  setAviso(null);
                  escribir({ id: linea.clave, texto: String(cantidad) });
                }}
                alEscribir={(texto) => escribir({ id: linea.clave, texto })}
                alTerminar={terminar}
                alCambiar={(cantidad) => {
                  if (terminar()) cambiar(linea.clave, cantidad);
                }}
                alCambiarPrecio={(producto) => conPrecioNuevo(linea.clave, producto)}
                sinStock={sinStockBajo(linea)}
                alCambiarPesada={() => {
                  terminar();
                  setAviso(null);
                  setAbierta(paraCambiar(linea));
                }}
              />
            ))}
            <BotonClaro
              texto="Agregar otro producto"
              icono="mas"
              alTocar={() => router.dismissTo('/inicio')}
            />
          </>
        )}
      </View>
    </Fondo>
    </ConHoja>
  );
}

function TarjetaLinea({
  linea,
  producto,
  escrita,
  aviso,
  alAbrir,
  alEscribir,
  alTerminar,
  alCambiar,
  alCambiarPrecio,
  sinStock,
  alCambiarPesada,
}: {
  linea: Linea;
  /** El del catálogo, con el stock que se ve. */
  producto: Producto | undefined;
  escrita: string | null;
  aviso: string | null;
  alAbrir: (cantidad: number) => void;
  alEscribir: (texto: string) => void;
  alTerminar: () => void;
  /** Solo por unidad. */
  alCambiar: (cantidad: number) => void;
  alCambiarPrecio: (producto: Producto) => void;
  sinStock: string | null;
  /** Abre su hoja: las de kilo y «Otro monto». */
  alCambiarPesada: () => void;
}) {
  const nombre = nombreDe(linea);
  const cantidad = linea.modo === 'unidad' ? linea.cantidad : null;
  const chico = useWindowDimensions().width < 380;
  const otraForma = cambioDeForma(linea, producto);
  const cuesta = producto && `${precioDe(producto)}${cantidad === null ? ' el kilo' : ''}`;
  const pesa = gramosDe(linea);
  const sinHoja = pesa !== null && !producto;
  // Con esto el lector distingue dos pesadas del mismo producto.
  const cual = pesa === null ? escribirSoles(importeDe(linea)) : escribirCantidad(pesa, 'kilo');
  return (
    <View style={[estilos.linea, cantidad === null && estilos.lineaConCambiar]}>
      {/* Si no caben al lado, los botones bajan. */}
      <View style={[estilos.fila, chico && estilos.junta]}>
        <Marco lado={chico ? 48 : 60}>
          <Ilustracion nombre={linea.modo === 'otro' ? null : nombre} lado={chico ? 36 : 46} />
        </Marco>
        <View style={estilos.datos}>
          <Text style={estilos.nombre}>{nombre}</Text>
          <Text style={estilos.cada}>
            {linea.modo === 'unidad'
              ? `${escribirSoles(linea.precio)} c/u`
              : sinCortar(detalleDe(linea))}
          </Text>
          <Text style={estilos.importe}>{escribirSoles(importeDe(linea))}</Text>
        </View>
        {cantidad === null ? (
          <View style={estilos.deKilo}>
            <Pressable
              onPress={alCambiarPesada}
              // Sin la lista guardada no hay de dónde sacar la hoja, y se abriría sola al llegar.
              disabled={sinHoja}
              accessibilityRole="button"
              accessibilityState={{ disabled: sinHoja }}
              accessibilityLabel={
                pesa === null
                  ? `Cambiar ${nombre}, ${cual}`
                  : `Cambiar ${nombre}, ${cual}, ${escribirSoles(importeDe(linea))}`
              }
              style={({ pressed }) => [estilos.cambiar, (pressed || sinHoja) && estilos.apagado]}
            >
              <Text style={estilos.textoCambiar}>Cambiar</Text>
            </Pressable>
            <Paso
              icono="tacho"
              tinte={color.rojo}
              etiqueta={`Quitar ${nombre}, ${cual}`}
              alTocar={() => quitarLinea(linea.clave)}
            />
          </View>
        ) : (
          <View style={estilos.pasos}>
            {cantidad === 1 ? (
              <Paso
                icono="tacho"
                tinte={color.rojo}
                etiqueta={`Quitar ${nombre}`}
                alTocar={() => alCambiar(0)}
              />
            ) : (
              <Paso
                icono="menos"
                etiqueta={`Quitar uno de ${nombre}`}
                alTocar={() => alCambiar(cantidad - 1)}
              />
            )}
            {escrita === null ? (
              <Pressable
                onPress={() => alAbrir(cantidad)}
                accessibilityRole="button"
                accessibilityLabel={`Cantidad de ${nombre}, ${cantidad}`}
                hitSlop={{ left: 8, right: 8 }}
                style={estilos.cantidad}
              >
                <Text style={estilos.numero}>{cantidad}</Text>
              </Pressable>
            ) : (
              <TextInput
                value={escrita}
                onChangeText={alEscribir}
                onSubmitEditing={alTerminar}
                onBlur={alTerminar}
                onEndEditing={alTerminar}
                accessibilityLabel={`Cantidad de ${nombre}`}
                keyboardType="number-pad"
                autoFocus
                selectTextOnFocus
                style={[estilos.cantidad, estilos.casilla]}
              />
            )}
            <Paso
              icono="mas"
              etiqueta={`Agregar uno de ${nombre}`}
              alTocar={() => alCambiar(cantidad + 1)}
            />
          </View>
        )}
      </View>
      {aviso ? <Aviso texto={aviso} /> : null}
      {producto && otraForma ? <Aviso texto={cambioAForma(producto.se_vende_por)} /> : null}
      {producto && linea.modo !== 'otro' && !otraForma && producto.precio !== linea.precio ? (
        <Pressable
          onPress={() => alCambiarPrecio(producto)}
          accessibilityRole="button"
          accessibilityLabel={`Ahora cuesta ${cuesta}. Toca aquí para cambiarlo.`}
          style={({ pressed }) => [estilos.subio, pressed && estilos.apagado]}
        >
          <Text style={estilos.textoSubio}>
            {`Ahora cuesta ${cuesta}. Toca aquí para cambiarlo.`}
          </Text>
        </Pressable>
      ) : null}
      {sinStock ? (
        <Text style={estilos.bajo} accessibilityRole="alert">
          {sinStock}
        </Text>
      ) : null}
    </View>
  );
}

function Paso({
  icono,
  etiqueta,
  alTocar,
  tinte = color.verde,
}: {
  icono: NombreDeIcono;
  etiqueta: string;
  alTocar: () => void;
  tinte?: string;
}) {
  return (
    <Pressable
      onPress={alTocar}
      accessibilityRole="button"
      accessibilityLabel={etiqueta}
      hitSlop={{ left: 2, right: 2 }}
      style={({ pressed }) => [estilos.paso, pressed && estilos.apagado]}
    >
      <Icono nombre={icono} tamano={19} color={tinte} grosor={2.2} />
    </Pressable>
  );
}

/** «No» y «Sí, vaciar». */
function Respuesta({
  texto,
  alTocar,
  fuerte = false,
}: {
  texto: string;
  alTocar: () => void;
  fuerte?: boolean;
}) {
  return (
    <Pressable
      onPress={alTocar}
      accessibilityRole="button"
      accessibilityLabel={texto}
      style={({ pressed }) => [
        estilos.respuesta,
        fuerte && estilos.fuerte,
        pressed && estilos.apagado,
      ]}
    >
      <Text style={[estilos.textoRespuesta, fuerte && estilos.textoFuerte]}>{texto}</Text>
    </Pressable>
  );
}

const estilos = StyleSheet.create({
  contenido: { gap: 11, paddingBottom: espacio.margen },
  vaciar: { minHeight: tactil.minimo, minWidth: tactil.minimo, justifyContent: 'center' },
  textoVaciar: { fontFamily: letra.semi, fontSize: 15, color: color.rojo },
  linea: { ...estiloTarjeta, paddingVertical: 9, paddingLeft: 9, paddingRight: 10, gap: 8 },
  fila: { flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', gap: 12 },
  junta: { gap: 8 },
  datos: { flexGrow: 1, flexShrink: 1, flexBasis: 100, minWidth: 100 },
  nombre: { fontFamily: letra.semi, fontSize: 15, lineHeight: 19.5, color: color.tinta },
  cada: { fontFamily: letra.normal, fontSize: tamanos.detalle, color: color.tintaSuave },
  importe: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.tinta },
  pasos: {
    marginLeft: 'auto',
    flexDirection: 'row',
    alignItems: 'center',
    borderRadius: 24,
    backgroundColor: conAlfa(color.blanco, 0.9),
  },
  lineaConCambiar: { paddingRight: 4 },
  deKilo: { marginLeft: 'auto', flexDirection: 'row', alignItems: 'center' },
  cambiar: {
    minHeight: tactil.minimo,
    minWidth: tactil.minimo,
    paddingHorizontal: 12,
    borderRadius: 24,
    backgroundColor: color.verdeSuave,
    alignItems: 'center',
    justifyContent: 'center',
  },
  textoCambiar: { fontFamily: letra.semi, fontSize: 15, color: color.verde },
  paso: { width: 44, height: tactil.minimo, alignItems: 'center', justifyContent: 'center' },
  cantidad: {
    minWidth: 32,
    height: tactil.minimo,
    alignItems: 'center',
    justifyContent: 'center',
  },
  numero: {
    minWidth: 28,
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: tamanos.subtitulo,
    color: color.tinta,
    borderBottomWidth: 1.5,
    borderStyle: 'dashed',
    borderBottomColor: color.tintaSuave,
  },
  casilla: {
    width: 52,
    padding: 0,
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: tamanos.subtitulo,
    color: color.tinta,
    borderBottomWidth: 2,
    borderBottomColor: color.verde,
  },
  subio: {
    minHeight: tactil.minimo,
    paddingVertical: 8,
    paddingHorizontal: 14,
    borderRadius: 14,
    backgroundColor: color.verdeSuave,
    justifyContent: 'center',
  },
  textoSubio: {
    fontFamily: letra.semi,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.verde,
  },
  bajo: {
    paddingHorizontal: 6,
    paddingBottom: 2,
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  total: {
    ...estiloTarjeta,
    paddingVertical: 12,
    paddingHorizontal: 18,
    flexDirection: 'row',
    flexWrap: 'wrap',
    alignItems: 'center',
    justifyContent: 'space-between',
    columnGap: 10,
  },
  rotulo: { fontFamily: letra.media, fontSize: tamanos.cuerpo, color: color.tinta },
  monto: {
    marginLeft: 'auto',
    fontFamily: letra.negrita,
    fontSize: 30,
    lineHeight: 36,
    color: color.tinta,
  },
  seguro: {
    padding: 18,
    gap: 14,
    borderRadius: 24,
    backgroundColor: color.blanco,
    boxShadow: `0px 10px 30px ${conAlfa(color.tinta, 0.18)}`,
  },
  pregunta: {
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: 18,
    color: color.tinta,
  },
  respuestas: { flexDirection: 'row', gap: 10 },
  respuesta: {
    flex: 1,
    minHeight: tactil.boton,
    borderRadius: radio.boton,
    borderWidth: 1,
    borderColor: color.verdeSuave,
    alignItems: 'center',
    justifyContent: 'center',
  },
  fuerte: { backgroundColor: color.rojo, borderColor: color.rojo },
  textoRespuesta: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.verde },
  textoFuerte: { color: color.blanco },
  apagado: { opacity: 0.7 },
  vacia: { paddingTop: 80, paddingHorizontal: 10, alignItems: 'center', gap: 10 },
  titulo: { textAlign: 'center', fontFamily: letra.semi, fontSize: 21, color: color.tinta },
  detalle: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    color: color.tintaSuave,
  },
  escanear: { alignSelf: 'stretch', marginTop: 10 },
});
