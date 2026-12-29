// 07c «¿A quién le fías?»: buscar entre todos los clientes, sobre «Cobrar» (spec 010).
import { LinearGradient } from 'expo-linear-gradient';
import { useFocusEffect } from 'expo-router';
import { useCallback, useDeferredValue, useMemo, useState } from 'react';
import {
  BackHandler,
  FlatList,
  Keyboard,
  KeyboardAvoidingView,
  Pressable,
  StyleSheet,
  Text,
  TextInput,
  useWindowDimensions,
  View,
} from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { Boton } from '../acceso/Boton';
import { BotonRedondo } from '../acceso/Encabezado';
import { Icono } from '../acceso/Iconos';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { buscarClientes } from '../clientes/clientes';
import {
  A_QUIEN,
  AGREGAR_NUEVO,
  BUSCAR_CLIENTE,
  NECESITA_INTERNET,
  noEncuentro,
} from '../clientes/textos';
import type { ClienteQueSeVe } from '../clientes/useClientes';
import { color, conAlfa, degradado, espacio, letra, lineal, radio, tamanos } from '../diseno';
import { NoSeAnota, useSoloVer } from '../plan/NoSeAnota';
import { FilaDeCliente } from './FilaDeCliente';
import { useCompacta } from './HojaDeVenta';

const FONDO = {
  angulo: 160,
  colores: [degradado.fondo.colores[1]!, degradado.fondo.colores[2]!],
  posiciones: [0, 1],
};

export function HojaClientes({
  clientes,
  repetidos,
  sinInternet,
  alElegir,
  alAgregar,
  alCerrar,
}: {
  /** En el orden en que se muestran. */
  clientes: ClienteQueSeVe[];
  repetidos: Set<string>;
  sinInternet: boolean;
  alElegir: (id: string) => void;
  /** Alguien que no está, con lo que se buscó. */
  alAgregar: (nombre: string) => void;
  alCerrar: () => void;
}) {
  const { width, height } = useWindowDimensions();
  const { top, bottom } = useSafeAreaInsets();
  const compacta = useCompacta();
  const soloVer = useSoloVer();
  const [texto, setTexto] = useState('');
  // La casilla responde al instante; la lista se filtra después.
  const buscado = useDeferredValue(texto);
  const hallados = useMemo(() => buscarClientes(clientes, buscado), [clientes, buscado]);

  const cerrar = useCallback(() => {
    Keyboard.dismiss();
    alCerrar();
  }, [alCerrar]);
  // El botón de atrás cierra la hoja, no la pantalla.
  useFocusEffect(
    useCallback(() => {
      const oyente = BackHandler.addEventListener('hardwareBackPress', () => {
        cerrar();
        return true;
      });
      return () => oyente.remove();
    }, [cerrar]),
  );

  return (
    <View style={estilos.velo} accessibilityViewIsModal>
      {/* El lector de pantalla cierra con «Cerrar»; tocar fuera es lo mismo. */}
      <Pressable style={StyleSheet.absoluteFill} onPress={cerrar} accessible={false} />
      <KeyboardAvoidingView
        behavior="padding"
        pointerEvents="box-none"
        style={[estilos.lugar, { paddingTop: top + (compacta ? espacio.entre : 60) }]}
      >
        <LinearGradient
          {...lineal(FONDO, width, height - 60)}
          style={[
            estilos.hoja,
            compacta && estilos.compacta,
            { paddingBottom: Math.max(espacio.margen, bottom + espacio.entre) },
          ]}
        >
          <View style={estilos.cabeza}>
            <Text style={estilos.titulo} accessibilityRole="header">
              {A_QUIEN}
            </Text>
            <BotonRedondo icono="cerrar" etiqueta="Cerrar" alTocar={cerrar} />
          </View>
          <View style={estilos.casilla}>
            <Icono nombre="lupa" tamano={21} color={color.tintaSuave} grosor={1.9} />
            <TextInput
              value={texto}
              onChangeText={setTexto}
              placeholder={BUSCAR_CLIENTE}
              placeholderTextColor={color.tintaSuave}
              accessibilityLabel={BUSCAR_CLIENTE}
              autoCorrect={false}
              autoFocus
              returnKeyType="search"
              style={estilos.entrada}
            />
          </View>
          {hallados.length > 0 ? (
            <FlatList
              data={hallados}
              keyExtractor={(cliente) => cliente.id}
              renderItem={({ item }) => (
                <FilaDeCliente
                  cliente={item}
                  repetido={repetidos.has(item.id)}
                  alTocar={(id) => {
                    Keyboard.dismiss();
                    alElegir(id);
                  }}
                />
              )}
              ItemSeparatorComponent={Entre}
              extraData={repetidos}
              initialNumToRender={10}
              maxToRenderPerBatch={10}
              windowSize={7}
              keyboardShouldPersistTaps="handled"
              style={estilos.tarjeta}
              contentContainerStyle={estilos.filas}
            />
          ) : buscado.trim() ? (
            <>
              <Text style={estilos.nada} accessibilityLiveRegion="polite">
                {noEncuentro(buscado)}
              </Text>
              <Boton
                texto={AGREGAR_NUEVO}
                apagado={sinInternet || soloVer}
                alTocar={() => {
                  Keyboard.dismiss();
                  alAgregar(buscado.trim());
                }}
              />
              <NoSeAnota>
                {sinInternet ? <Text style={estilos.porque}>{NECESITA_INTERNET}</Text> : null}
              </NoSeAnota>
            </>
          ) : null}
        </LinearGradient>
      </KeyboardAvoidingView>
    </View>
  );
}

const Entre = () => <View style={estilos.entre} />;

const estilos = StyleSheet.create({
  velo: {
    ...StyleSheet.absoluteFill,
    zIndex: 10,
    backgroundColor: conAlfa(color.tinta, 0.45),
  },
  lugar: { flex: 1 },
  hoja: {
    flex: 1,
    paddingTop: 20,
    paddingHorizontal: espacio.margen,
    borderTopLeftRadius: radio.ventana,
    borderTopRightRadius: radio.ventana,
    overflow: 'hidden',
    gap: 14,
  },
  compacta: { paddingTop: 10, gap: 10 },
  cabeza: { flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', gap: 8 },
  titulo: { flexShrink: 1, fontFamily: letra.semi, fontSize: 21, color: color.tinta },
  casilla: {
    ...estiloTarjeta,
    height: 52,
    paddingHorizontal: 18,
    borderRadius: 26,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 10,
  },
  entrada: {
    flexGrow: 1,
    flexShrink: 1,
    width: '100%',
    height: 50,
    padding: 0,
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    color: color.tinta,
  },
  // Mide lo que sus filas y, si no caben, se desplazan dentro.
  tarjeta: { ...estiloTarjeta, flexGrow: 0, flexShrink: 1 },
  filas: { padding: 6 },
  entre: { height: 2 },
  nada: {
    marginTop: 6,
    marginHorizontal: 4,
    fontFamily: letra.media,
    fontSize: tamanos.subtitulo,
    lineHeight: 24.7,
    color: color.tinta,
  },
  porque: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    color: color.tintaSuave,
  },
});
