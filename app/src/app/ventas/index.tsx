// 25 «Ventas»: lo que se vendió cada día, de la más nueva a la más antigua.
import type { VentaDeLista, VentasDelDia } from '@mi-bodega/cliente';
import { useRouter } from 'expo-router';
import { type ReactNode, useEffect, useRef } from 'react';
import {
  ActivityIndicator,
  FlatList,
  Image,
  Pressable,
  StyleSheet,
  Text,
  View,
} from 'react-native';

import canasta from '../../../../docs/diseno/iconos/canasta.webp';
import celular from '../../../../docs/diseno/iconos/celular.webp';
import { Boton } from '../../acceso/Boton';
import { Encabezado } from '../../acceso/Encabezado';
import { Fondo } from '../../acceso/Fondo';
import { Icono } from '../../acceso/Iconos';
import { estiloTarjeta } from '../../acceso/Tarjeta';
import { centimos, escribirSoles } from '../../calculo';
import { color, conAlfa, espacio, letra, tactil, tamanos } from '../../diseno';
import { actualizarCatalogo } from '../../productos/catalogo';
import { NotaSinInternet } from '../../productos/Destacado';
import { useCatalogo } from '../../productos/useCatalogo';
import { useReintento } from '../../productos/useEnvio';
import { Flechas } from '../../ventas/Flechas';
import { PorEnviar } from '../../ventas/PorEnviar';
import { FilaPorRevisar } from '../../ventas/PorRevisar';
import { TarjetaSuma } from '../../ventas/TarjetaSuma';
import { escribirHora, MEDIOS, nombreDelDia } from '../../ventas/textos';
import { useMarcadas } from '../../ventas/useMarcadas';
import { useVentas } from '../../ventas/useVentas';
import { useVentasDelDia } from '../../ventas/useVentasDelDia';

const PARA_VER = 'Para ver tus ventas necesitas internet.';
const PUEDE_HABER_MAS = 'Sin internet. Puede haber ventas más nuevas.';
const NO_HAY_HOY = 'Hoy todavía no hay ventas.';
const NO_HUBO = 'Ese día no hubo ventas.';
const NO_MAS = 'No se pudieron traer más. Toca para probar otra vez.';

const soles = (monto: number) => escribirSoles(centimos(monto));

const ETIQUETAS_DE_DIA = ['Día anterior con ventas', 'Día siguiente'] as const;

export default function Ventas() {
  const router = useRouter();
  const { sinInternet } = useCatalogo();
  useReintento(sinInternet);
  const { pagina, ventas, estado, masFallo, trayendoMas, irA, traerMas, refrescar } =
    useVentasDelDia();
  const faltan = useVentas().porEnviar.length;
  const marcadas = useMarcadas();

  // Al volver la señal se pide otra vez.
  const faltaba = useRef(sinInternet);
  useEffect(() => {
    if (faltaba.current && !sinInternet) refrescar();
    faltaba.current = sinInternet;
  }, [sinInternet, refrescar]);

  function probarDeNuevo() {
    void actualizarCatalogo();
    refrescar();
  }

  const cargando = estado === 'cargando';

  return (
    <Fondo fijo>
      <View style={estilos.cabeza}>
        <Encabezado titulo="Ventas" />
      </View>
      {pagina ? (
        <FlatList
          key={pagina.dia}
          data={cargando ? [] : ventas}
          keyExtractor={(venta) => venta.id}
          initialNumToRender={10}
          maxToRenderPerBatch={10}
          windowSize={7}
          contentContainerStyle={estilos.lista}
          onEndReachedThreshold={0.5}
          // Si falló, solo prueba otra vez quien lo toca.
          onEndReached={() => {
            if (!masFallo) traerMas();
          }}
          // Con `gap` en la lista, la versión web calcula mal cada fila y se atasca al bajar mucho.
          ItemSeparatorComponent={Separador}
          ListHeaderComponent={
            <View style={estilos.arriba}>
              {sinInternet || estado === 'sin_conexion' ? (
                <NotaSinInternet texto={PUEDE_HABER_MAS} />
              ) : null}
              {/* Se mueve entre los días que tienen ventas. */}
              <Flechas
                texto={nombreDelDia(pagina.dia, pagina.hoy)}
                anterior={pagina.anterior}
                siguiente={pagina.siguiente}
                etiquetas={ETIQUETAS_DE_DIA}
                cargando={cargando}
                irA={irA}
              />
              {!cargando && ventas.length > 0 ? <Suma suma={pagina.suma} /> : null}
              {marcadas.ventas.length > 0 ? (
                <FilaPorRevisar
                  nuevas={marcadas.nuevas}
                  alTocar={() => router.navigate('/marcadas')}
                />
              ) : null}
              {faltan > 0 ? (
                <PorEnviar cuantas={faltan} alTocar={() => router.navigate('/por-enviar')} />
              ) : null}
            </View>
          }
          renderItem={({ item }) => (
            <Fila venta={item} alTocar={() => router.navigate(`/ventas/${item.id}`)} />
          )}
          ListEmptyComponent={
            cargando ? (
              <ActivityIndicator size="large" color={color.verde} accessibilityLabel="Cargando" />
            ) : (
              <SinVentas
                dibujo={canasta}
                texto={pagina.dia === pagina.hoy ? NO_HAY_HOY : NO_HUBO}
              />
            )
          }
          ListFooterComponent={
            trayendoMas ? (
              <ActivityIndicator
                style={estilos.trayendo}
                color={color.verde}
                accessibilityLabel="Cargando"
              />
            ) : masFallo && !cargando ? (
              <Pressable
                onPress={traerMas}
                accessibilityRole="button"
                accessibilityLabel={NO_MAS}
                style={({ pressed }) => [estilos.noMas, estilos.trayendo, pressed && estilos.tocado]}
              >
                <Text style={estilos.textoNoMas}>{NO_MAS}</Text>
              </Pressable>
            ) : undefined
          }
        />
      ) : estado === 'sin_conexion' ? (
        <View style={estilos.lista}>
          <SinVentas dibujo={celular} texto={PARA_VER}>
            <View style={estilos.ancho}>
              <Boton texto="Probar de nuevo" alTocar={probarDeNuevo} />
            </View>
          </SinVentas>
        </View>
      ) : (
        <View style={estilos.lista}>
          <ActivityIndicator size="large" color={color.verde} accessibilityLabel="Cargando" />
        </View>
      )}
    </Fondo>
  );
}

function Suma({ suma }: { suma: VentasDelDia['suma'] }) {
  const { ventas, vendido, anuladas, anulado } = suma;
  return (
    <TarjetaSuma
      titulo="Vendiste"
      monto={soles(vendido)}
      cuantas={`${ventas} ${ventas === 1 ? 'venta' : 'ventas'}`}
      detalle={
        anuladas === 0
          ? null
          : anuladas === 1
            ? `1 anulada de ${soles(anulado)}, no suma`
            : `${anuladas} anuladas, ${soles(anulado)}, no suman`
      }
    />
  );
}

function Fila({ venta, alTocar }: { venta: VentaDeLista; alTocar: () => void }) {
  const { primero, lineas, hora, medio, total, anulada } = venta;
  const nombre = lineas > 1 ? `${primero} y ${lineas - 1} más` : primero;
  const monto = soles(total);
  const cuando = escribirHora(hora);
  return (
    <Pressable
      onPress={alTocar}
      accessibilityRole="button"
      accessibilityLabel={
        anulada
          ? `Venta anulada, ${monto}, ${cuando}`
          : `${nombre}, ${monto}, ${cuando}, ${MEDIOS[medio]}`
      }
      style={({ pressed }) => [estilos.fila, pressed && estilos.tocado]}
    >
      <View style={estilos.datos}>
        <Text style={[estilos.nombre, anulada && estilos.gris]} numberOfLines={1}>
          {nombre}
        </Text>
        <Text style={estilos.detalle}>{`${cuando} · ${MEDIOS[medio]}`}</Text>
      </View>
      <View style={estilos.derecha}>
        <Text style={[estilos.monto, anulada && estilos.tachado]}>{monto}</Text>
        {anulada ? <Text style={estilos.detalle}>Anulada</Text> : null}
      </View>
      <Icono nombre="adelante" tamano={18} color={color.tintaSuave} grosor={1.9} />
    </Pressable>
  );
}

function SinVentas({
  dibujo,
  texto,
  children,
}: {
  dibujo: number;
  texto: string;
  children?: ReactNode;
}) {
  return (
    <View style={estilos.vacia}>
      <View style={estilos.sombra}>
        <Image source={dibujo} resizeMode="contain" style={estilos.dibujo} />
      </View>
      <Text style={estilos.queDice} accessibilityRole="alert">
        {texto}
      </Text>
      {children}
    </View>
  );
}

const Separador = () => <View style={estilos.separador} />;

const estilos = StyleSheet.create({
  cabeza: { paddingTop: 26, paddingHorizontal: espacio.margen },
  lista: {
    paddingTop: espacio.entre,
    paddingHorizontal: espacio.margen,
    paddingBottom: 24,
  },
  arriba: { gap: espacio.entre, paddingBottom: espacio.entre },
  separador: { height: espacio.entre },
  trayendo: { marginTop: espacio.entre },
  fila: {
    ...estiloTarjeta,
    minHeight: 66,
    paddingVertical: 12,
    paddingLeft: 16,
    paddingRight: 12,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 10,
  },
  tocado: { opacity: 0.7 },
  datos: { flex: 1, minWidth: 0 },
  nombre: { fontFamily: letra.semi, fontSize: 15, lineHeight: 21, color: color.tinta },
  gris: { color: color.tintaSuave },
  detalle: { fontFamily: letra.normal, fontSize: tamanos.detalle, color: color.tintaSuave },
  derecha: { alignItems: 'flex-end' },
  monto: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.tinta },
  tachado: { color: color.tintaSuave, textDecorationLine: 'line-through' },
  noMas: { minHeight: tactil.minimo, alignItems: 'center', justifyContent: 'center' },
  textoNoMas: {
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: 15,
    lineHeight: 22,
    color: color.verde,
  },
  vacia: { paddingTop: 48, paddingHorizontal: 10, alignItems: 'center', gap: 18 },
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
