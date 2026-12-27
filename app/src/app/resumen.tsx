// 16b «Resumen»: cuánto se vendió hoy, en 7 días y en el mes (spec 015).
import { useRouter } from 'expo-router';
import { useState } from 'react';
import {
  ActivityIndicator,
  Image,
  ScrollView,
  StyleSheet,
  Text,
  useWindowDimensions,
  View,
} from 'react-native';

import celular from '../../../docs/diseno/iconos/celular.webp';
import { Aviso } from '../acceso/Aviso';
import { Boton } from '../acceso/Boton';
import { BotonRedondo } from '../acceso/Encabezado';
import { Fondo } from '../acceso/Fondo';
import { NO_PUDO_CERRAR } from '../acceso/navegacion';
import { centimos, escribirSoles } from '../calculo';
import { color, conAlfa, espacio, letra, tamanos } from '../diseno';
import { Barra } from '../productos/Barra';
import { actualizarCatalogo } from '../productos/catalogo';
import { Destacado, NotaSinInternet } from '../productos/Destacado';
import { useCatalogo } from '../productos/useCatalogo';
import { TarjetaGastos } from '../gastos/TarjetaGastos';
import { useReintento } from '../productos/useEnvio';
import type { Cifras } from '../resumen/resumen';
import {
  Barras,
  type Cuadro,
  Cuadros,
  type Cual,
  MasVendiste,
  ParaCuadrar,
  Periodos,
  SinVentas,
  Vendiste,
} from '../resumen/Piezas';
import {
  avisoDeCosto,
  cuadroDeGanancia,
  PERIODOS,
  PROBAR,
  SIN_INTERNET_CON_CIFRAS,
  SIN_INTERNET_SIN_CIFRAS,
} from '../resumen/textos';
import { useResumen } from '../resumen/useResumen';
import { PorEnviar } from '../ventas/PorEnviar';
import { useVentas } from '../ventas/useVentas';

export default function Resumen() {
  const router = useRouter();
  const { sinInternet, noPudoCerrar } = useCatalogo();
  useReintento(sinInternet);
  const { cifras, estado, refrescar } = useResumen();
  const porEnviar = useVentas().porEnviar.length;
  const bajo = useWindowDimensions().height < 750;
  const [cual, setCual] = useState<Cual>('de_hoy');

  function probarDeNuevo() {
    void actualizarCatalogo();
    refrescar();
  }

  return (
    <Fondo fijo barra={<Barra en="resumen" />}>
      <ScrollView contentContainerStyle={[estilos.lista, bajo && estilos.junto]}>
        <View style={estilos.cabeza}>
          <Text style={estilos.titulo} accessibilityRole="header">
            Resumen
          </Text>
          <BotonRedondo
            icono="ajustes"
            etiqueta="Ajustes"
            alTocar={() => router.navigate('/ajustes')}
          />
        </View>
        {noPudoCerrar ? <Aviso texto={NO_PUDO_CERRAR} /> : null}
        {cifras ? (
          <ConCifras
            // Con la sesión cerrada que el celular no pudo borrar, sin la ganancia ni los gastos.
            cifras={noPudoCerrar ? { ...cifras, ganancias: null } : cifras}
            cual={cual}
            alElegir={setCual}
            sinInternet={sinInternet || estado === 'sin_conexion'}
            porEnviar={porEnviar}
            bajo={bajo}
            alVerPorEnviar={() => router.navigate('/por-enviar')}
            alVerGastos={() => router.navigate('/gastos')}
          />
        ) : noPudoCerrar ? null : estado === 'sin_conexion' ? (
          <View style={estilos.sinCifras}>
            <View style={estilos.sombra}>
              <Image source={celular} resizeMode="contain" style={estilos.dibujo} />
            </View>
            <Text style={estilos.queDice} accessibilityRole="alert">
              {SIN_INTERNET_SIN_CIFRAS}
            </Text>
            <View style={estilos.ancho}>
              <Boton texto={PROBAR} alTocar={probarDeNuevo} />
            </View>
          </View>
        ) : (
          <ActivityIndicator size="large" color={color.verde} accessibilityLabel="Cargando" />
        )}
      </ScrollView>
    </Fondo>
  );
}

function ConCifras({
  cifras: { resumen, ganancias },
  cual,
  alElegir,
  sinInternet,
  porEnviar,
  bajo,
  alVerPorEnviar,
  alVerGastos,
}: {
  cifras: Cifras;
  cual: Cual;
  alElegir: (cual: Cual) => void;
  sinInternet: boolean;
  porEnviar: number;
  bajo: boolean;
  alVerPorEnviar: () => void;
  alVerGastos: () => void;
}) {
  const periodo = resumen[cual];
  // `null`: no es el dueño, y no se dice nada de ganancias ni de costos.
  const suya = ganancias?.[cual] ?? null;

  const cuadros: Cuadro[] = [];
  if (suya) {
    const { monto, palabra, perdida } = cuadroDeGanancia(suya.ganancia);
    const tinte = perdida ? color.rojo : suya.ganancia == null ? color.tinta : color.verde;
    cuadros.push({ valor: monto, rotulo: palabra, tinte });
  }
  cuadros.push(
    {
      valor: String(periodo.ventas),
      rotulo: periodo.ventas === 1 ? 'venta' : 'ventas',
      tinte: color.tinta,
    },
    {
      valor: escribirSoles(centimos(periodo.efectivo)),
      rotulo: 'en efectivo',
      tinte: color.tinta,
    },
  );
  const aviso = suya ? avisoDeCosto(suya) : null;

  return (
    <>
      <Periodos opciones={PERIODOS} elegido={cual} alElegir={alElegir} />
      <Vendiste vendido={periodo.vendido} baja={bajo || (sinInternet && porEnviar > 0)} />
      {sinInternet ? <NotaSinInternet texto={SIN_INTERNET_CON_CIFRAS} compacta={bajo} /> : null}
      {porEnviar > 0 ? <PorEnviar cuantas={porEnviar} alTocar={alVerPorEnviar} /> : null}
      <Cuadros cuadros={cuadros} />
      {aviso ? (
        <Destacado style={[estilos.nota, bajo && estilos.notaJunta]}>
          <Text style={estilos.textoNota}>{aviso}</Text>
        </Destacado>
      ) : null}
      <Barras dias={resumen.dias} hoy={resumen.hoy} />
      {periodo.mas_vendidos.length > 0 ? (
        <MasVendiste productos={periodo.mas_vendidos} />
      ) : periodo.ventas === 0 ? (
        <SinVentas texto={PERIODOS.find((p) => p.cual === cual)!.sinVentas} />
      ) : null}
      {suya ? <TarjetaGastos gastos={suya.gastos} alVer={alVerGastos} /> : null}
      <ParaCuadrar periodo={periodo} />
    </>
  );
}

const estilos = StyleSheet.create({
  // Abajo sobra lo que tapa la barra.
  lista: { paddingTop: 26, paddingHorizontal: espacio.margen, paddingBottom: 40, gap: 11 },
  junto: { gap: 8 },
  cabeza: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: 8,
  },
  titulo: {
    flexShrink: 1,
    fontFamily: letra.negrita,
    fontSize: tamanos.titulo,
    color: color.tinta,
  },
  nota: { paddingVertical: 12, paddingHorizontal: 16 },
  notaJunta: { paddingVertical: 9, paddingHorizontal: 14 },
  textoNota: { fontFamily: letra.normal, fontSize: 15, lineHeight: 22, color: color.tinta },
  sinCifras: { paddingTop: 48, paddingHorizontal: 10, alignItems: 'center', gap: 18 },
  sombra: { filter: `drop-shadow(0px 16px 16px ${conAlfa(color.tinta, 0.2)})` },
  dibujo: { width: 150, height: 150 },
  queDice: {
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: tamanos.encabezado,
    lineHeight: 28,
    color: color.tinta,
  },
  ancho: { alignSelf: 'stretch' },
});
