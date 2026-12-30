// 10c Detalle del producto.
import type { Producto } from '@mi-bodega/cliente';
import { LinearGradient } from 'expo-linear-gradient';
import { useFocusEffect, useLocalSearchParams, useRouter } from 'expo-router';
import { useCallback, useState } from 'react';
import { Image, Pressable, StyleSheet, Text, useWindowDimensions, View } from 'react-native';

import hoja from '../../../../docs/diseno/iconos/hoja.webp';
import { Aviso } from '../../acceso/Aviso';
import { Boton, BotonClaro } from '../../acceso/Boton';
import { BotonRedondo, Volver } from '../../acceso/Encabezado';
import { Fondo } from '../../acceso/Fondo';
import { Icono } from '../../acceso/Iconos';
import { useEsDueno } from '../../acceso/useEsDueno';
import { estiloTarjeta } from '../../acceso/Tarjeta';
import { venceEnDetalle } from '../../avisos/textos';
import { useHoy } from '../../avisos/useAvisos';
import { centimos, costoDe, escribirCantidad, escribirSoles, ganancia, uno } from '../../calculo';
import { color, conAlfa, espacio, letra, lineal, tactil, tamanos } from '../../diseno';
import { anchoDe, anchoDePalabra } from '../../etiquetas/ancho';
import { FotoDeProducto } from '../../fotos/FotoDeProducto';
import { FOTO } from '../../fotos/textos';
import { NoSeAnota, useSoloVer } from '../../plan/NoSeAnota';
import { Barra } from '../../productos/Barra';
import { Barras } from '../../productos/Barras';
import { Ilustracion } from '../../productos/Ilustracion';
import { Pista } from '../../productos/Pista';
import { tomar } from '../../productos/recados';
import { SinProducto } from '../../productos/SinProducto';
import { precioDe } from '../../productos/TarjetaProducto';
import { escribirCosto } from '../../productos/textos';
import { useCatalogo } from '../../productos/useCatalogo';
import { type CostoVisto, useCosto } from '../../productos/useCosto';

/** Desde este ancho, un nombre largo ya se lee bien en varios renglones al lado del precio. */
const ANCHO_DEL_NOMBRE = 180;

const VELO = {
  angulo: 170,
  colores: [conAlfa(color.blanco, 0), conAlfa(color.blanco, 0.55)],
  posiciones: [0, 1],
};

export default function Detalle() {
  const { id } = useLocalSearchParams<{ id: string }>();
  const router = useRouter();
  const deCatalogo = useCatalogo();
  const { width, height, fontScale } = useWindowDimensions();
  const soloVer = useSoloVer();
  const [aviso, setAviso] = useState<string | null>(null);
  const hoy = useHoy();
  useFocusEffect(
    useCallback(() => {
      const guardado = tomar('guardado');
      setAviso(guardado?.id === id ? guardado.aviso : null);
    }, [id]),
  );

  const producto = deCatalogo.catalogo.productos.find((p) => p.id === id);
  /** A un vendedor no se le enseña nada de lo que cuesta. */
  const dueno = useEsDueno() === true;
  const [costo] = useCosto(
    producto?.id ?? null,
    deCatalogo.sesion?.token,
    producto?.version,
  );
  if (!producto) return <SinProducto titulo="Detalle del producto" deCatalogo={deCatalogo} />;

  // En un celular chico el dibujo se achica entero.
  const escala = Math.min(1, width / 390, height / 844);
  const lugar = (lado: number, desdeElCentro: number, arriba: number, giro: number) => ({
    position: 'absolute' as const,
    width: lado * escala,
    height: lado * escala,
    left: width / 2 + desdeElCentro * escala,
    top: arriba * escala,
    transform: [{ rotate: `${giro}deg` }],
  });
  const editar = () => router.navigate(`/editar/${producto.id}`);
  const vence = producto.vence ? venceEnDetalle(producto.vence, hoy) : null;
  // Lo menos que pide el nombre al lado del precio: con menos, el precio baja de renglón.
  const anchoDelNombre =
    Math.max(
      anchoDePalabra(producto.nombre, 25),
      Math.min(anchoDe(producto.nombre, 25), ANCHO_DEL_NOMBRE),
    ) * fontScale;

  return (
    <Fondo barra={<Barra />}>
      <LinearGradient
        {...lineal(VELO, width, 250 * escala)}
        style={[estilos.arriba, { height: 250 * escala }]}
      >
        {/* La foto va donde el dibujo, sin hojas. */}
        <FotoDeProducto
          id={producto.foto}
          lado={196 * escala}
          esquina={24 * escala}
          estilo={lugar(196, -98, 34, 0)}
          etiqueta={FOTO}
        >
          <View
            style={StyleSheet.absoluteFill}
            pointerEvents="none"
            accessibilityElementsHidden
            importantForAccessibility="no-hide-descendants"
          >
            {[lugar(56, -121, 66, -30), lugar(56, 71, 148, 50)].map((donde, i) => (
              <Image key={i} source={hoja} resizeMode="contain" style={[donde, estilos.hoja]} />
            ))}
            <View style={[lugar(180, -90, 50, 0), estilos.sombra]}>
              <Ilustracion nombre={producto.nombre} lado={180 * escala} />
            </View>
          </View>
        </FotoDeProducto>
        <View style={estilos.botones}>
          <Volver />
          <BotonRedondo
            icono="lapiz"
            etiqueta="Editar producto"
            apagado={soloVer}
            alTocar={editar}
          />
        </View>
      </LinearGradient>

      <View style={estilos.contenido}>
        {aviso ? <Aviso texto={aviso} bueno /> : null}
        <View style={estilos.titulos}>
          <View style={[estilos.nombreConForma, { flexBasis: anchoDelNombre }]}>
            <Text style={estilos.nombre} accessibilityRole="header">
              {/* La medida no se separa de su número: «400 g». */}
              {producto.nombre.replace(/(\d) (?=(g|kg|ml|L)\b)/g, '$1\u00a0')}
            </Text>
            <Text style={estilos.forma}>
              {producto.se_vende_por === 'kilo' ? 'Se vende por kilo' : 'Se vende por unidad'}
            </Text>
          </View>
          <View style={estilos.precios}>
            <Text style={estilos.precio}>{precioDe(producto)}</Text>
            {producto.se_vende_por === 'kilo' ? <Text style={estilos.forma}>el kilo</Text> : null}
          </View>
        </View>
        {vence ? (
          <Text style={[estilos.forma, estilos.vence, vence.vencido && estilos.vencido]}>
            {vence.texto}
          </Text>
        ) : null}
        <Cuadros
          producto={producto}
          costo={costo}
          conCostos={dueno}
          alEscribirCosto={soloVer ? undefined : editar}
        />
        <View style={estilos.conSuPorque}>
          <View style={estilos.acciones}>
            <View style={estilos.accion}>
              <Boton
                texto="Llegó más"
                icono="camion"
                apagado={soloVer}
                alTocar={() => router.navigate(`/llegada/${producto.id}`)}
              />
            </View>
            <View style={estilos.accion}>
              <BotonClaro
                texto={producto.contado ? 'Corregir' : 'Contar'}
                icono="lapiz"
                alto
                apagado={soloVer}
                alTocar={() => router.navigate(`/corregir/${producto.id}`)}
              />
            </View>
          </View>
          <NoSeAnota />
        </View>
        <View style={estilos.tarjeta}>
          <Barras codigo={producto.codigo} />
          <Text style={estilos.codigo}>{producto.codigo}</Text>
          <Text style={estilos.origen}>
            {producto.codigo.startsWith('2') ? 'Código creado por la app' : 'Código de fábrica'}
          </Text>
          <View style={estilos.imprimir}>
            <BotonClaro
              texto="Imprimir etiqueta"
              icono="etiqueta"
              suave
              alTocar={() => router.navigate(`/etiquetas?producto=${producto.id}`)}
            />
          </View>
        </View>
      </View>
    </Fondo>
  );
}

/** El stock, lo que cuesta y lo que se gana, y debajo lo que hay que avisar. */
function Cuadros({
  producto,
  costo,
  conCostos,
  alEscribirCosto,
}: {
  producto: Producto;
  costo: CostoVisto;
  /** Sin ellos, solo el cuadro del stock, a todo lo ancho. */
  conCostos: boolean;
  /** Sin él no se puede escribir ahora. */
  alEscribirCosto: (() => void) | undefined;
}) {
  const { stock, contado, se_vende_por: forma, precio } = producto;
  const kilo = forma === 'kilo';
  const teCuesta = kilo ? 'te cuesta el kilo' : 'te cuesta';
  const porCadaUno = kilo ? 'por kilo' : 'c/u';
  // El de la otra forma no vale: se espera el nuevo.
  const visto = costo === 'fallo' || costo?.forma === forma ? costo : undefined;
  let pierde = false;

  function deCostos() {
    if (visto === 'fallo') {
      return (
        <View style={[estilos.cuadro, estilos.doble]}>
          <Pista>Para ver lo que te cuesta y lo que ganas necesitas internet.</Pista>
        </View>
      );
    }
    if (!visto) {
      return (
        <>
          <Cuadro valor="…" rotulo={teCuesta} />
          <Cuadro valor="…" rotulo={`ganas ${porCadaUno}`} />
        </>
      );
    }
    if (!visto.par) {
      return (
        <Pressable
          onPress={alEscribirCosto}
          disabled={!alEscribirCosto}
          accessibilityRole="button"
          accessibilityLabel="Falta lo que te costó. Escríbelo y verás cuánto ganas."
          accessibilityState={{ disabled: !alEscribirCosto }}
          style={({ pressed }) => [
            estilos.cuadro,
            estilos.doble,
            estilos.invita,
            pressed && estilos.apagado,
            !alEscribirCosto && estilos.sinUso,
          ]}
        >
          <View style={estilos.nombres}>
            <Text style={estilos.falta}>Falta lo que te costó</Text>
            <Text style={estilos.invitacion}>Escríbelo y verás cuánto ganas.</Text>
          </View>
          <Icono nombre="adelante" tamano={20} color={color.verde} grosor={1.9} />
        </Pressable>
      );
    }
    const deUno = costoDe(uno(forma), visto.par);
    const { tipo, monto } = ganancia(centimos(precio), deUno);
    pierde = tipo === 'pierde';
    return (
      <>
        <Cuadro valor={escribirCosto(deUno)} rotulo={teCuesta} />
        <Cuadro
          valor={escribirSoles(monto)}
          rotulo={`${pierde ? 'pierdes' : 'ganas'} ${porCadaUno}`}
          tono={pierde ? color.rojo : color.verde}
        />
      </>
    );
  }

  const costos = conCostos ? deCostos() : null;
  // Sin contar no se dice ningún número, aunque esté bajo cero.
  const falta = contado && stock < 0 ? escribirCantidad(-stock, forma) : null;
  return (
    <>
      <View style={estilos.cuadros}>
        {falta ? (
          <Cuadro
            valor={falta}
            rotulo={-stock === uno(forma) ? 'falta registrar' : 'faltan registrar'}
            tono={color.rojo}
          />
        ) : contado ? (
          <Cuadro valor={escribirCantidad(stock, forma)} rotulo="en stock" />
        ) : (
          <Cuadro valor="—" rotulo="sin contar" tono={color.tintaSuave} />
        )}
        {costos}
      </View>
      {pierde || falta ? (
        <View style={estilos.notas}>
          {pierde ? <Pista tono={color.rojo}>Lo vendes a menos de lo que te cuesta.</Pista> : null}
          {falta ? (
            <Pista tono={color.rojo}>
              Vendiste más de lo que tenías anotado. Toca «Llegó más» o «Corregir».
            </Pista>
          ) : null}
        </View>
      ) : null}
    </>
  );
}

function Cuadro({
  valor,
  rotulo,
  tono = color.tinta,
}: {
  valor: string;
  rotulo: string;
  tono?: string;
}) {
  return (
    <View style={[estilos.cuadro, estilos.centrado]} accessible>
      {/* Uno largo, como «menos de S/ 0.01», no cabe con la letra grande. */}
      <Text style={[estilos.valor, valor.length > 9 && estilos.largo, { color: tono }]}>
        {valor}
      </Text>
      <Text style={estilos.rotulo}>{rotulo}</Text>
    </View>
  );
}

const estilos = StyleSheet.create({
  arriba: {
    marginTop: -26,
    marginHorizontal: -espacio.margen,
    paddingTop: 26,
    paddingHorizontal: espacio.margen,
    borderBottomLeftRadius: 36,
    borderBottomRightRadius: 36,
  },
  botones: { flexDirection: 'row', justifyContent: 'space-between' },
  hoja: { opacity: 0.8 },
  sombra: { filter: `drop-shadow(0px 18px 16px ${conAlfa(color.tinta, 0.2)})` },
  contenido: { gap: 14, paddingTop: 14, paddingBottom: 40 },
  titulos: { flexDirection: 'row', flexWrap: 'wrap', alignItems: 'flex-end', gap: 10 },
  nombreConForma: { flexGrow: 1, flexShrink: 1, minWidth: 0 },
  nombres: { flex: 1 },
  imprimir: { alignSelf: 'stretch', marginTop: 4 },
  nombre: { fontFamily: letra.negrita, fontSize: 25, lineHeight: 31, color: color.tinta },
  forma: { fontFamily: letra.normal, fontSize: 15, color: color.tintaSuave },
  precios: { marginLeft: 'auto', alignItems: 'flex-end' },
  // Pegada a «Se vende por…»: el espacio de la columna es de 14.
  vence: { marginTop: -12 },
  vencido: { color: color.rojo },
  precio: { fontFamily: letra.negrita, fontSize: 30, lineHeight: 36, color: color.tinta },
  cuadros: { flexDirection: 'row', gap: 10 },
  cuadro: { ...estiloTarjeta, flexGrow: 1, flexBasis: 0, paddingVertical: 12, paddingHorizontal: 6 },
  centrado: { alignItems: 'center' },
  // Ocupa dos de las tres columnas, con el espacio que iría entre ellas.
  doble: { flexGrow: 2, flexBasis: 10, paddingHorizontal: 14, justifyContent: 'center' },
  invita: {
    minHeight: tactil.minimo,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'flex-start',
    gap: 8,
  },
  falta: { fontFamily: letra.semi, fontSize: 15, lineHeight: 20, color: color.verde },
  invitacion: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 24,
    color: color.tintaSuave,
  },
  valor: {
    textAlign: 'center',
    fontFamily: letra.negrita,
    fontSize: tamanos.encabezado,
    lineHeight: 26,
  },
  largo: { fontSize: tamanos.cuerpo },
  rotulo: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 24,
    color: color.tintaSuave,
  },
  notas: { gap: 6, paddingHorizontal: 4 },
  conSuPorque: { gap: 8 },
  acciones: { flexDirection: 'row', gap: 10 },
  accion: { flex: 1 },
  apagado: { opacity: 0.7 },
  sinUso: { opacity: 0.5 },
  tarjeta: {
    ...estiloTarjeta,
    paddingTop: 16,
    paddingHorizontal: 16,
    paddingBottom: 14,
    alignItems: 'center',
    gap: 6,
  },
  codigo: { fontFamily: letra.normal, fontSize: 15, letterSpacing: 2.5, color: color.tinta },
  origen: { fontFamily: letra.normal, fontSize: tamanos.detalle, color: color.tintaSuave },
});
