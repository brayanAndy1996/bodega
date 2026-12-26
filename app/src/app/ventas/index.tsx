// 25 «Ventas»: lo que se vendió cada día, de la más nueva a la más antigua.
import type { VentaDeLista, VentasDelDia } from '@mi-bodega/cliente';
import { LinearGradient } from 'expo-linear-gradient';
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
import { Icono, type NombreDeIcono } from '../../acceso/Iconos';
import { estiloTarjeta } from '../../acceso/Tarjeta';
import { centimos, escribirSoles } from '../../calculo';
import {
  color,
  conAlfa,
  degradado,
  espacio,
  letra,
  lineal,
  tactil,
  tamanos,
} from '../../diseno';
import { actualizarCatalogo } from '../../productos/catalogo';
import { NotaSinInternet } from '../../productos/Destacado';
import { useCatalogo } from '../../productos/useCatalogo';
import { useReintento } from '../../productos/useEnvio';
import { FilaPorRevisar } from '../../ventas/PorRevisar';
import { escribirHora, MEDIOS, nombreDelDia } from '../../ventas/textos';
import { useMarcadas } from '../../ventas/useMarcadas';
import { useVentas } from '../../ventas/useVentas';
import { useVentasDelDia } from '../../ventas/useVentasDelDia';

const PARA_VER = 'Para ver tus ventas necesitas internet.';
const PUEDE_HABER_MAS = 'Sin internet. Puede haber ventas más nuevas.';
const NO_HAY_HOY = 'Hoy todavía no hay ventas.';
const NO_HUBO = 'Ese día no hubo ventas.';
const NO_MAS = 'No se pudieron traer más. Toca para probar otra vez.';

const NOTA = {
  angulo: degradado.destacado.angulo,
  colores: [degradado.destacado.colores[0]!, degradado.destacado.colores[2]!],
  posiciones: [0, 1],
};

const soles = (monto: number) => escribirSoles(centimos(monto));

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
              <Dias pagina={pagina} cargando={cargando} irA={irA} />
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

/** Se mueve entre los días que tienen ventas. */
function Dias({
  pagina: { dia, hoy, anterior, siguiente },
  cargando,
  irA,
}: {
  pagina: VentasDelDia;
  cargando: boolean;
  irA: (dia: string) => void;
}) {
  return (
    <View style={estilos.dias}>
      <Flecha
        icono="atras"
        etiqueta="Día anterior con ventas"
        dia={anterior}
        cargando={cargando}
        irA={irA}
      />
      <Text style={estilos.dia}>{nombreDelDia(dia, hoy)}</Text>
      <Flecha
        icono="adelante"
        etiqueta="Día siguiente"
        dia={siguiente}
        cargando={cargando}
        irA={irA}
      />
    </View>
  );
}

function Flecha({
  icono,
  etiqueta,
  dia,
  cargando,
  irA,
}: {
  icono: NombreDeIcono;
  etiqueta: string;
  /** Vacío: no hay más por ese lado. */
  dia: string | null | undefined;
  cargando: boolean;
  irA: (dia: string) => void;
}) {
  const apagada = cargando || !dia;
  return (
    <Pressable
      onPress={() => {
        if (dia) irA(dia);
      }}
      disabled={apagada}
      accessibilityRole="button"
      accessibilityLabel={etiqueta}
      accessibilityState={{ disabled: apagada }}
      style={({ pressed }) => [estilos.flecha, pressed && estilos.tocado, !dia && estilos.sinUso]}
    >
      <Icono nombre={icono} tamano={20} color={color.verde} grosor={2.4} />
    </Pressable>
  );
}

function Suma({ suma }: { suma: VentasDelDia['suma'] }) {
  const { ventas, vendido, anuladas, anulado } = suma;
  return (
    <LinearGradient {...lineal(degradado.destacado, 350, 130)} style={estilos.suma} accessible>
      <Text style={estilos.vendiste}>Vendiste</Text>
      <View style={estilos.cuanto}>
        <Text style={estilos.vendido}>{soles(vendido)}</Text>
        <Text style={estilos.cuantas}>{`${ventas} ${ventas === 1 ? 'venta' : 'ventas'}`}</Text>
      </View>
      {anuladas > 0 ? (
        <Text style={estilos.detalle}>
          {anuladas === 1
            ? `1 anulada de ${soles(anulado)}, no suma`
            : `${anuladas} anuladas, ${soles(anulado)}, no suman`}
        </Text>
      ) : null}
    </LinearGradient>
  );
}

/** Lo de este celular que todavía no está en la suma. */
function PorEnviar({ cuantas, alTocar }: { cuantas: number; alTocar: () => void }) {
  const [falta, noEsta] =
    cuantas === 1
      ? ['Falta enviar 1 venta.', 'No está en esta suma.']
      : [`Faltan enviar ${cuantas} ventas.`, 'No están en esta suma.'];
  return (
    <Pressable
      onPress={alTocar}
      accessibilityRole="button"
      accessibilityLabel={`${falta} ${noEsta}`}
      style={({ pressed }) => [estilos.porEnviar, pressed && estilos.tocado]}
    >
      <LinearGradient {...lineal(NOTA, 350, 68)} style={estilos.nota}>
        <Icono nombre="nube" tamano={24} color={color.verde} grosor={1.9} />
        <Text style={estilos.textoNota}>
          <Text style={estilos.fuerte}>{falta}</Text> {noEsta}
        </Text>
        <Icono nombre="adelante" tamano={20} color={color.tinta} grosor={1.9} />
      </LinearGradient>
    </Pressable>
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
  dias: {
    ...estiloTarjeta,
    borderRadius: 26,
    alignSelf: 'center',
    minWidth: 240,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
  },
  flecha: { width: 52, height: tactil.minimo, alignItems: 'center', justifyContent: 'center' },
  sinUso: { opacity: 0.3 },
  dia: { fontFamily: letra.semi, fontSize: tamanos.subtitulo, color: color.tinta },
  suma: {
    paddingVertical: 16,
    paddingHorizontal: 18,
    borderRadius: 22,
    borderWidth: 1,
    borderColor: color.blanco,
    boxShadow: `0px 8px 22px ${conAlfa(color.tinta, 0.08)}`,
  },
  vendiste: { fontFamily: letra.normal, fontSize: 15, color: color.tinta },
  cuanto: {
    flexDirection: 'row',
    flexWrap: 'wrap',
    alignItems: 'baseline',
    justifyContent: 'space-between',
    columnGap: 10,
  },
  vendido: {
    fontFamily: letra.negrita,
    fontSize: tamanos.total,
    lineHeight: 43,
    color: color.tinta,
  },
  cuantas: { fontFamily: letra.media, fontSize: tamanos.cuerpo, color: color.tinta },
  porEnviar: { minHeight: tactil.minimo },
  nota: {
    paddingVertical: 12,
    paddingLeft: 16,
    paddingRight: 14,
    borderRadius: 16,
    borderWidth: 1,
    borderColor: color.blanco,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  textoNota: {
    flex: 1,
    fontFamily: letra.normal,
    fontSize: 15,
    lineHeight: 22,
    color: color.tinta,
  },
  fuerte: { fontFamily: letra.semi },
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
