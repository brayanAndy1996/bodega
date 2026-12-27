// 17b Avisos: lo que se está acabando y lo que vence, y la lista de compras.
import type { Producto } from '@mi-bodega/cliente';
import { useRouter } from 'expo-router';
import type { ReactElement } from 'react';
import {
  FlatList,
  Image,
  Pressable,
  StyleSheet,
  Text,
  useWindowDimensions,
  View,
} from 'react-native';

import calendario from '../../../docs/diseno/iconos/calendario.webp';
import { Encabezado } from '../acceso/Encabezado';
import { Fondo } from '../acceso/Fondo';
import { Icono } from '../acceso/Iconos';
import { estiloTarjeta, Marco } from '../acceso/Tarjeta';
import { diasParaVencer } from '../avisos/avisos';
import {
  comoSeAcaba,
  cuandoVence,
  ENVIAR_LISTA,
  lineaDeStock,
  NADA_SE_ACABA,
  NADA_VENCE,
  NECESITA_INTERNET,
  PON_LA_FECHA,
  queHacer,
  SE_ESTAN_ACABANDO,
  sinContarDicho,
  TITULO,
  VENCIMIENTOS,
} from '../avisos/textos';
import { useAvisos } from '../avisos/useAvisos';
import { color, espacio, letra, tactil, tamanos } from '../diseno';
import { BotonWhatsapp, NoSeAbrio } from '../mensajes/BotonWhatsapp';
import { listaDeCompras } from '../mensajes/textos';
import { useWhatsapp } from '../mensajes/useWhatsapp';
import { Barra } from '../productos/Barra';
import { Ilustracion } from '../productos/Ilustracion';
import { SinTarjetas } from '../productos/SinTarjetas';
import { useCatalogo } from '../productos/useCatalogo';

type Renglon = { clave: string; hace: () => ReactElement };

export default function Avisos() {
  const router = useRouter();
  const deCatalogo = useCatalogo();
  const { sesion, catalogo, sinInternet, noPudoCerrar } = deCatalogo;
  const { seAcaban, vencen, sinContar, hoy } = useAvisos(catalogo.productos);
  const { abrir, fallo } = useWhatsapp();
  const ver = (id: string) => router.navigate(`/producto/${id}`);
  const enviar = () => {
    const nombres = seAcaban.map((p) => p.nombre);
    abrir(null, listaDeCompras(sesion?.bodega.nombre ?? '', hoy, nombres));
  };

  const titulo = (texto: string, despues = false): Renglon => ({
    clave: texto,
    hace: () => (
      <Text
        style={[estilos.seccion, despues && estilos.otraSeccion]}
        accessibilityRole="header"
      >
        {texto}
      </Text>
    ),
  });
  const nada = (texto: string): Renglon => ({ clave: texto, hace: () => <Nada texto={texto} /> });

  const lista: Renglon = {
    clave: 'enviar',
    hace: () => (
      <View style={estilos.enviar}>
        <BotonWhatsapp
          texto={ENVIAR_LISTA}
          icono="compartir"
          apagado={sinInternet}
          alTocar={enviar}
        />
        {sinInternet ? <Text style={estilos.necesita}>{NECESITA_INTERNET}</Text> : null}
        {fallo ? <NoSeAbrio /> : null}
      </View>
    ),
  };
  const faltaContar: Renglon = {
    clave: 'sinContar',
    hace: () => <Text style={estilos.sinContar}>{sinContarDicho(sinContar)}</Text>,
  };

  // Con la lista vacía, «No se está acabando nada» mentiría.
  const sinTarjetas = catalogo.productos.length === 0 || noPudoCerrar;
  const renglones: Renglon[] = sinTarjetas
    ? []
    : [
        titulo(SE_ESTAN_ACABANDO),
        ...(seAcaban.length === 0 ? [nada(NADA_SE_ACABA)] : []),
        ...seAcaban.map((p) => ({
          clave: `acaba:${p.id}`,
          hace: () => (
            <Fila
              producto={p}
              debajo={lineaDeStock(p)}
              texto={comoSeAcaba(p)}
              rojo={p.stock <= 0}
              alTocar={ver}
            />
          ),
        })),
        ...(seAcaban.length > 0 ? [lista] : []),
        ...(sinContar > 0 ? [faltaContar] : []),
        titulo(VENCIMIENTOS, true),
        ...(vencen.length === 0 ? [nada(NADA_VENCE)] : []),
        ...vencen.map((p) => ({
          clave: `vence:${p.id}`,
          hace: () => (
            <Fila
              producto={p}
              debajo={queHacer(p.vence!, hoy)}
              texto={cuandoVence(p.vence!, hoy)}
              rojo={diasParaVencer(p.vence!, hoy) < 0}
              alTocar={ver}
            />
          ),
        })),
        { clave: 'consejo', hace: () => <Consejo /> },
      ];

  return (
    <Fondo fijo barra={<Barra en="inicio" regresa />}>
      <FlatList
        data={renglones}
        keyExtractor={(renglon) => renglon.clave}
        renderItem={({ item }) => item.hace()}
        ItemSeparatorComponent={Separador}
        initialNumToRender={20}
        contentContainerStyle={estilos.contenido}
        ListHeaderComponent={
          <View style={estilos.cabeza}>
            <Encabezado titulo={TITULO} />
          </View>
        }
        ListFooterComponent={
          sinTarjetas ? (
            <SinTarjetas
              deCatalogo={deCatalogo}
              alAgregar={() => router.navigate('/producto/nuevo')}
            />
          ) : undefined
        }
      />
    </Fondo>
  );
}

const Separador = () => <View style={estilos.separador} />;

/** Con menos que esto al lado de la etiqueta, las palabras se parten: la etiqueta baja. */
const ANCHO_DE_LOS_TEXTOS = 123;

function Fila({
  producto,
  debajo,
  texto,
  rojo,
  alTocar,
}: {
  producto: Producto;
  debajo: string;
  texto: string;
  rojo: boolean;
  alTocar: (id: string) => void;
}) {
  const { fontScale } = useWindowDimensions();
  return (
    <Pressable
      onPress={() => alTocar(producto.id)}
      accessibilityRole="button"
      accessibilityLabel={`${producto.nombre}, ${debajo}, ${texto}`}
      style={({ pressed }) => [estilos.fila, pressed && estilos.apagado]}
    >
      <Marco lado={56}>
        <Ilustracion nombre={producto.nombre} lado={42} />
      </Marco>
      <View style={estilos.alLado}>
        <View style={[estilos.datos, { flexBasis: ANCHO_DE_LOS_TEXTOS * fontScale }]}>
          <Text style={estilos.nombre}>{producto.nombre}</Text>
          <Text style={[estilos.debajo, rojo && estilos.rojo]}>{debajo}</Text>
        </View>
        <View style={[estilos.etiqueta, rojo && estilos.etiquetaRoja]}>
          <Text style={[estilos.textoEtiqueta, rojo && estilos.rojo]}>{texto}</Text>
        </View>
      </View>
    </Pressable>
  );
}

function Nada({ texto }: { texto: string }) {
  return (
    <View style={estilos.nada} accessibilityLiveRegion="polite">
      <View style={estilos.bien}>
        <Icono nombre="bien" tamano={18} color={color.verde} grosor={2.8} />
      </View>
      <Text style={estilos.textoNada}>{texto}</Text>
    </View>
  );
}

function Consejo() {
  return (
    <View style={estilos.consejo}>
      <Image source={calendario} resizeMode="contain" style={estilos.calendario} />
      <Text style={estilos.textoConsejo}>{PON_LA_FECHA}</Text>
    </View>
  );
}

const estilos = StyleSheet.create({
  // Abajo sobra lo que tapa la barra.
  contenido: { paddingTop: 26, paddingHorizontal: espacio.margen, paddingBottom: 40 },
  cabeza: { marginBottom: 11 },
  separador: { height: 11 },
  seccion: { fontFamily: letra.semi, fontSize: tamanos.subtitulo, color: color.tinta },
  otraSeccion: { marginTop: 13 },
  fila: {
    ...estiloTarjeta,
    minHeight: tactil.minimo,
    paddingVertical: 9,
    paddingLeft: 9,
    paddingRight: 12,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 11,
  },
  apagado: { opacity: 0.7 },
  alLado: {
    flex: 1,
    minWidth: 0,
    flexDirection: 'row',
    flexWrap: 'wrap',
    alignItems: 'center',
    columnGap: 11,
    rowGap: 5,
  },
  datos: { flexGrow: 1, flexShrink: 1, minWidth: 0 },
  nombre: { fontFamily: letra.semi, fontSize: 15, lineHeight: 19.5, color: color.tinta },
  debajo: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 19,
    color: color.tintaSuave,
  },
  etiqueta: {
    paddingVertical: 5,
    paddingHorizontal: 10,
    borderRadius: 13,
    backgroundColor: color.ambarSuave,
  },
  etiquetaRoja: { backgroundColor: color.rojoSuave },
  textoEtiqueta: { fontFamily: letra.semi, fontSize: tamanos.detalle, color: color.ambar },
  rojo: { color: color.rojo },
  enviar: { gap: 6 },
  necesita: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    color: color.tintaSuave,
  },
  sinContar: {
    paddingHorizontal: 6,
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  nada: {
    ...estiloTarjeta,
    paddingVertical: 14,
    paddingHorizontal: 16,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  bien: {
    width: 32,
    height: 32,
    borderRadius: 16,
    backgroundColor: color.verdeSuave,
    alignItems: 'center',
    justifyContent: 'center',
  },
  textoNada: { flex: 1, fontFamily: letra.normal, fontSize: 15, lineHeight: 22, color: color.tinta },
  consejo: {
    ...estiloTarjeta,
    paddingVertical: 14,
    paddingHorizontal: 16,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 14,
  },
  calendario: { width: 46, height: 46 },
  textoConsejo: {
    flex: 1,
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tinta,
  },
});
