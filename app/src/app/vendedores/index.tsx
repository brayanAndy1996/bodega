// 48 «Vendedores» (spec 023). No lee nada de la dirección.
import type { ListaVendedores, Vendedor } from '@mi-bodega/cliente';
import { useFocusEffect, useRouter } from 'expo-router';
import { useCallback, useState } from 'react';
import { FlatList, Image, StyleSheet, Text, useWindowDimensions, View } from 'react-native';

import tienda from '../../../../docs/diseno/iconos/tienda.webp';
import { Boton } from '../../acceso/Boton';
import { Encabezado } from '../../acceso/Encabezado';
import { Fondo } from '../../acceso/Fondo';
import { useSesion } from '../../acceso/navegacion';
import { QuedoHecho } from '../../acceso/QuedoHecho';
import { esDueno } from '../../acceso/rol';
import { SoloDueno } from '../../acceso/SoloDueno';
import { estiloTarjeta } from '../../acceso/Tarjeta';
import { color, conAlfa, espacio, letra, tamanos } from '../../diseno';
import { NoSeAnota, useSoloVer } from '../../plan/NoSeAnota';
import { NotaSinInternet } from '../../productos/Destacado';
import { tomar } from '../../productos/recados';
import { FilaDeVendedor } from '../../vendedores/FilaDeVendedor';
import { SinLista } from '../../vendedores/SinLista';
import * as T from '../../vendedores/textos';
import { useVendedores } from '../../vendedores/useVendedores';
import { Pie } from '../../ventas/Pie';

type Renglon = { rotulo: string } | { vendedor: Vendedor };

export default function Vendedores() {
  const sesion = useSesion();
  return sesion && !esDueno(sesion) ? <SoloDueno titulo={T.TITULO} /> : <Lista sesion={sesion} />;
}

function Lista({ sesion }: { sesion: ReturnType<typeof useSesion> }) {
  const router = useRouter();
  const vendedores = useVendedores(sesion);
  const { lista, sinInternet } = vendedores;
  const soloVer = useSoloVer();
  const bajo = useWindowDimensions().height < 750;
  /** A quien se acaba de quitar, hasta que se pase a otra pantalla. */
  const [quitado, setQuitado] = useState<Vendedor | null>(null);
  useFocusEffect(
    useCallback(() => {
      setQuitado(tomar('quitado') ?? null);
      return () => setQuitado(null);
    }, []),
  );

  // Mientras llega la lista nueva, quien se quitó ya no se ve con acceso.
  const todos = (lista?.vendedores ?? []).map((v) =>
    v.id === quitado?.id && T.tieneAcceso(v) ? quitado : v,
  );
  const con = todos.filter(T.tieneAcceso);
  const sin = todos.filter((v) => !T.tieneAcceso(v));
  const basico = lista?.tope === 0;
  const renglones: Renglon[] = [
    ...con.map((vendedor) => ({ vendedor })),
    ...(sin.length > 0 ? [{ rotulo: T.SIN_ACCESO }, ...sin.map((vendedor) => ({ vendedor }))] : []),
  ];

  const barra =
    lista && !basico ? (
      <Pie conFondo>
        <Boton
          texto={T.AGREGAR}
          icono="mas"
          apagado={sinInternet || soloVer}
          alTocar={() => router.navigate('/vendedores/nuevo')}
        />
        <NoSeAnota />
      </Pie>
    ) : undefined;

  return (
    <Fondo fijo barra={barra}>
      <View style={estilos.cabeza}>
        <Encabezado titulo={T.TITULO} />
      </View>
      <FlatList
        data={renglones}
        keyExtractor={(renglon) => ('vendedor' in renglon ? renglon.vendedor.id : renglon.rotulo)}
        // Son pocos: 10 con acceso y 20 sin él.
        initialNumToRender={31}
        contentContainerStyle={estilos.lista}
        // Con `gap` en la lista, la versión web calcula mal cada fila.
        ItemSeparatorComponent={() => <View style={{ height: bajo ? 10 : 12 }} />}
        ListHeaderComponent={
          lista ? (
            <View style={estilos.arriba}>
              {quitado ? (
                <QuedoHecho
                  titulo={T.yaNoEntra(quitado.nombre)}
                  detalle={T.SABE_TU_PIN}
                  alCambiar={() => router.navigate('/cambiar-pin')}
                />
              ) : null}
              {sinInternet ? <NotaSinInternet texto={T.PARA_VER} /> : null}
              <Arriba lista={lista} cuantos={con.length} hay={todos.length > 0} />
            </View>
          ) : (
            <SinLista vendedores={vendedores} />
          )
        }
        renderItem={({ item }) =>
          'vendedor' in item ? (
            <FilaDeVendedor
              vendedor={item.vendedor}
              alTocar={() => router.navigate(`/vendedores/${item.vendedor.id}`)}
            />
          ) : (
            <Text style={estilos.rotulo} accessibilityRole="header">
              {item.rotulo}
            </Text>
          )
        }
      />
    </Fondo>
  );
}

/** Lo que va sobre las filas: cuántos hay, o por qué no hay. */
function Arriba({
  lista: { tope },
  cuantos,
  hay,
}: {
  lista: ListaVendedores;
  cuantos: number;
  hay: boolean;
}) {
  if (tope === 0) {
    return (
      <View style={estilos.basico}>
        <Text style={estilos.texto}>{T.BASICO}</Text>
      </View>
    );
  }
  if (!hay) {
    return (
      <View style={estilos.ninguno}>
        <View style={estilos.sombra}>
          <Image source={tienda} resizeMode="contain" style={estilos.dibujo} />
        </View>
        <Text style={estilos.todavia}>{T.NINGUNO}</Text>
        <Text style={estilos.venderan} textBreakStrategy="balanced">
          {T.VENDERAN}
        </Text>
      </View>
    );
  }
  return (
    <View style={estilos.cuantos}>
      {cuantos === 0 ? (
        <Text style={estilos.cuenta}>{T.NADIE_CON_ACCESO}</Text>
      ) : (
        <>
          <Text style={estilos.cuenta}>{T.cuantosVendedores(cuantos)}</Text>
          <Text style={estilos.hasta}>{T.HASTA_CINCO}</Text>
        </>
      )}
    </View>
  );
}

const estilos = StyleSheet.create({
  cabeza: { paddingTop: 26, paddingHorizontal: espacio.margen },
  // Abajo sobra lo que el pie sube sobre la lista.
  lista: { paddingTop: 12, paddingHorizontal: espacio.margen, paddingBottom: 40 },
  arriba: { gap: 12, paddingBottom: 12 },
  cuantos: { paddingHorizontal: 6 },
  cuenta: { fontFamily: letra.semi, fontSize: 15, lineHeight: 22, color: color.tinta },
  hasta: { fontFamily: letra.normal, fontSize: 15, lineHeight: 22, color: color.tinta },
  rotulo: { fontFamily: letra.semi, fontSize: tamanos.subtitulo, color: color.tinta },
  basico: { ...estiloTarjeta, padding: 16 },
  texto: {
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    lineHeight: 24,
    color: color.tinta,
  },
  ninguno: { paddingTop: 48, alignItems: 'center', gap: 8 },
  sombra: { marginBottom: 10, filter: `drop-shadow(0px 16px 16px ${conAlfa(color.tinta, 0.2)})` },
  dibujo: { width: 150, height: 150 },
  todavia: {
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: tamanos.encabezado,
    lineHeight: 28,
    color: color.tinta,
  },
  venderan: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    lineHeight: 24,
    color: color.tintaSuave,
  },
});
