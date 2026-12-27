// Las piezas de 16b «Resumen» (spec 015; docs/diseno/generar/spec_015.py). Solo muestran.
import type { MasVendido, Periodo, Resumen } from '@mi-bodega/cliente';
import { LinearGradient } from 'expo-linear-gradient';
import { Image, Pressable, StyleSheet, Text, View } from 'react-native';

import canasta from '../../../docs/diseno/iconos/canasta.webp';
import monedas from '../../../docs/diseno/iconos/monedas.webp';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { alturas, centimos, escribirSoles } from '../calculo';
import { color, conAlfa, degradado, letra, lineal, tactil, tamanos } from '../diseno';
import { Ilustracion } from '../productos/Ilustracion';
import {
  bajoLaBarra,
  BARRAS,
  CUADRAR,
  cuantoSeVendio,
  deDevuelto,
  deFiado,
  dePagos,
  PERIODOS,
  PRODUCTOS,
  ventasPorDia,
} from './textos';

export type Cual = (typeof PERIODOS)[number]['cual'];

const soles = (monto: number) => escribirSoles(centimos(monto));

/** Un monto de más de `caben` letras va sin «S/»: entero en un renglón. */
export const sinMonedaSiEsLargo = (monto: string, caben: number) =>
  monto.length > caben ? monto.replace(/^S\/\s/, '') : monto;

/** Uno de varios: los periodos del resumen, o «Gastos» y «Compras». */
export function Periodos<T extends string>({
  opciones,
  elegido,
  alElegir,
}: {
  opciones: readonly { cual: T; texto: string }[];
  elegido: T;
  alElegir: (cual: T) => void;
}) {
  return (
    <View style={estilos.periodos} accessibilityRole="tablist">
      {opciones.map(({ cual, texto }) => {
        const activo = cual === elegido;
        return (
          <Pressable
            key={cual}
            onPress={() => alElegir(cual)}
            accessibilityRole="tab"
            accessibilityLabel={texto}
            accessibilityState={{ selected: activo }}
            style={({ pressed }) => [
              estilos.periodo,
              activo && estilos.periodoElegido,
              pressed && estilos.apagado,
            ]}
          >
            <Text style={[estilos.textoPeriodo, activo && estilos.textoElegido]}>{texto}</Text>
          </Pressable>
        );
      })}
    </View>
  );
}

export function Vendiste({ vendido, baja }: { vendido: number; baja: boolean }) {
  const monto = soles(vendido);
  const [alto, arriba, tamano, lado] = baja ? [100, 14, 34, 80] : [128, 22, 38, 104];
  return (
    <LinearGradient
      {...lineal(degradado.destacado, 350, alto)}
      style={[estilos.vendiste, { minHeight: alto, paddingVertical: arriba }]}
    >
      <Text style={estilos.palabraVendiste}>Vendiste</Text>
      <Text
        style={[estilos.total, { fontSize: tamano, lineHeight: tamano * 1.25 }]}
        accessibilityLabel={monto}
        numberOfLines={1}
        adjustsFontSizeToFit
      >
        {sinMonedaSiEsLargo(monto, 10)}
      </Text>
      <Image
        source={monedas}
        resizeMode="contain"
        style={[
          estilos.monedas,
          { width: lado, height: lado, top: (alto - 2 - lado) / 2 },
        ]}
      />
    </LinearGradient>
  );
}

export type Cuadro = { valor: string; rotulo: string; tinte: string };

export function Cuadros({ cuadros }: { cuadros: Cuadro[] }) {
  return (
    <View style={estilos.cuadros}>
      {cuadros.map(({ valor, rotulo, tinte }) => (
        <View
          key={rotulo}
          style={estilos.cuadro}
          accessible
          accessibilityLabel={`${valor} ${rotulo}`}
        >
          <Text
            style={[estilos.valor, { color: tinte }]}
            numberOfLines={1}
            adjustsFontSizeToFit
            minimumFontScale={14 / 18}
          >
            {sinMonedaSiEsLargo(valor, 9)}
          </Text>
          <Text style={estilos.rotulo}>{rotulo}</Text>
        </View>
      ))}
    </View>
  );
}

export function Barras({ dias, hoy }: { dias: Resumen['dias']; hoy: string }) {
  const altos = alturas(dias.map(({ vendido }) => centimos(vendido)));
  return (
    <View style={estilos.barras}>
      <Text style={[estilos.tituloTarjeta, estilos.tituloBarras]} accessibilityRole="header">
        {BARRAS}
      </Text>
      <View
        style={estilos.dibujoBarras}
        accessible
        accessibilityRole="image"
        accessibilityLabel={ventasPorDia(dias, hoy)}
      >
        {dias.map(({ dia }, i) => {
          const esHoy = dia === hoy;
          const alto = altos[i]!;
          return (
            <View key={dia} style={estilos.columna}>
              <View
                style={[
                  estilos.barra,
                  alto === 0
                    ? estilos.raya
                    : {
                        height: alto,
                        borderTopLeftRadius: Math.min(6, alto),
                        borderTopRightRadius: Math.min(6, alto),
                        backgroundColor: esHoy ? color.verde : conAlfa(color.verde, 0.38),
                      },
                ]}
              />
              <Text style={[estilos.dia, esHoy && estilos.diaHoy]} numberOfLines={1}>
                {bajoLaBarra(dia, hoy)}
              </Text>
            </View>
          );
        })}
      </View>
    </View>
  );
}

export function MasVendiste({ productos }: { productos: MasVendido[] }) {
  return (
    <View style={estilos.productos}>
      <Text style={[estilos.tituloTarjeta, estilos.tituloProductos]} accessibilityRole="header">
        {PRODUCTOS}
      </Text>
      {productos.map((vendido) => (
        <View key={vendido.producto_id} style={estilos.producto} accessible>
          <Ilustracion nombre={vendido.nombre} lado={36} />
          <View style={estilos.quien}>
            <Text style={estilos.nombre} numberOfLines={2}>
              {vendido.nombre}
            </Text>
            {/* La cantidad no se parte: va entera al lado o debajo del nombre. */}
            <Text style={estilos.cuanto}>
              {`· ${cuantoSeVendio(vendido)}`.replace(/ /g, '\u00a0')}
            </Text>
          </View>
          <Text style={estilos.importe}>{soles(vendido.importe)}</Text>
        </View>
      ))}
    </View>
  );
}

export function SinVentas({ texto }: { texto: string }) {
  return (
    <View style={estilos.vacio}>
      <View style={estilos.sombra}>
        <Image source={canasta} resizeMode="contain" style={estilos.canasta} />
      </View>
      <Text style={estilos.queDice}>{texto}</Text>
    </View>
  );
}

/** Lo que explica por qué la caja no es lo vendido. Sin nada que decir, no sale. */
export function ParaCuadrar({ periodo }: { periodo: Periodo }) {
  const { fiado, de_pagos, devuelto } = periodo;
  const frases = [
    fiado > 0 ? deFiado(fiado) : null,
    de_pagos > 0 ? dePagos(de_pagos) : null,
    devuelto > 0 ? deDevuelto(devuelto) : null,
  ].filter((frase) => frase !== null);
  if (frases.length === 0) return null;
  return (
    <View style={estilos.cuadrar}>
      <Text style={estilos.tituloTarjeta} accessibilityRole="header">
        {CUADRAR}
      </Text>
      {frases.map((frase, i) => (
        <Text key={frase} style={[estilos.frase, i > 0 && estilos.conRaya]}>
          {frase}
        </Text>
      ))}
    </View>
  );
}

const estilos = StyleSheet.create({
  periodos: {
    flexDirection: 'row',
    gap: 4,
    padding: 4,
    borderRadius: 28,
    backgroundColor: conAlfa(color.blanco, 0.6),
  },
  periodo: {
    flex: 1,
    minHeight: tactil.minimo,
    borderRadius: 24,
    alignItems: 'center',
    justifyContent: 'center',
  },
  periodoElegido: {
    backgroundColor: color.blanco,
    boxShadow: `0px 4px 12px ${conAlfa(color.tinta, 0.12)}`,
  },
  textoPeriodo: { fontFamily: letra.semi, fontSize: 15, color: color.tinta },
  textoElegido: { color: color.verde },
  apagado: { opacity: 0.7 },
  vendiste: {
    paddingHorizontal: 20,
    borderRadius: 24,
    borderWidth: 1,
    borderColor: color.blanco,
    overflow: 'hidden',
    boxShadow: `0px 8px 22px ${conAlfa(color.tinta, 0.08)}`,
  },
  palabraVendiste: { fontFamily: letra.normal, fontSize: 15, color: color.tinta },
  total: { fontFamily: letra.negrita, color: color.tinta },
  monedas: { position: 'absolute', right: 16 },
  cuadros: { flexDirection: 'row', gap: 10 },
  cuadro: {
    ...estiloTarjeta,
    flex: 1,
    paddingVertical: 10,
    paddingHorizontal: 4,
    alignItems: 'center',
  },
  valor: { fontFamily: letra.negrita, fontSize: 18, lineHeight: 23.5 },
  rotulo: { fontFamily: letra.normal, fontSize: tamanos.detalle, color: color.tintaSuave },
  tituloTarjeta: { fontFamily: letra.semi, fontSize: 15, color: color.tinta },
  barras: { ...estiloTarjeta, paddingTop: 12, paddingHorizontal: 14, paddingBottom: 10 },
  tituloBarras: { marginBottom: 8 },
  dibujoBarras: { minHeight: 112, flexDirection: 'row' },
  columna: { flex: 1, alignItems: 'center', justifyContent: 'flex-end', gap: 6 },
  barra: { width: 24 },
  raya: { height: 2, borderRadius: 1, backgroundColor: conAlfa(color.tinta, 0.45) },
  dia: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 18,
    color: color.tintaSuave,
  },
  diaHoy: { fontFamily: letra.semi, color: color.tinta },
  productos: { ...estiloTarjeta, paddingTop: 12, paddingHorizontal: 16, paddingBottom: 9 },
  tituloProductos: { marginBottom: 4 },
  producto: {
    minHeight: 36,
    paddingVertical: 5,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  quien: {
    flex: 1,
    minWidth: 0,
    flexDirection: 'row',
    flexWrap: 'wrap',
    alignItems: 'baseline',
    columnGap: 4,
  },
  nombre: {
    flexShrink: 1,
    fontFamily: letra.media,
    fontSize: 15,
    lineHeight: 20,
    color: color.tinta,
  },
  cuanto: { fontFamily: letra.normal, fontSize: tamanos.detalle, color: color.tintaSuave },
  importe: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.tinta },
  vacio: { ...estiloTarjeta, padding: 16, flexDirection: 'row', alignItems: 'center', gap: 16 },
  sombra: { filter: `drop-shadow(0px 8px 8px ${conAlfa(color.tinta, 0.2)})` },
  canasta: { width: 84, height: 84 },
  queDice: {
    flex: 1,
    fontFamily: letra.semi,
    fontSize: 18,
    lineHeight: 25,
    color: color.tinta,
  },
  cuadrar: { ...estiloTarjeta, paddingTop: 14, paddingHorizontal: 16, paddingBottom: 6 },
  frase: {
    paddingVertical: 8,
    fontFamily: letra.normal,
    fontSize: 15,
    lineHeight: 22,
    color: color.tinta,
  },
  conRaya: { borderTopWidth: 1, borderTopColor: conAlfa(color.tinta, 0.1) },
});
