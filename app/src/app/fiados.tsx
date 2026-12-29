// 14b Fiados.
import { LinearGradient } from 'expo-linear-gradient';
import { useRouter } from 'expo-router';
import { memo, useCallback, useDeferredValue, useMemo, useState } from 'react';
import {
  ActivityIndicator,
  FlatList,
  Image,
  Pressable,
  StyleSheet,
  Text,
  TextInput,
  View,
} from 'react-native';

import libreta from '../../../docs/diseno/iconos/libreta.webp';
import { Aviso } from '../acceso/Aviso';
import { Boton } from '../acceso/Boton';
import { Fondo } from '../acceso/Fondo';
import { Icono } from '../acceso/Iconos';
import { NO_PUDO_CERRAR } from '../acceso/navegacion';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { aFavor, type Centimos, escribirSoles, loQueDebe } from '../calculo';
import { buscarClientes, conElMismoNombre, paraFiados } from '../clientes/clientes';
import { SinCliente } from '../clientes/FormularioCliente';
import { Inicial } from '../clientes/Inicial';
import * as T from '../clientes/textos';
import { type ClienteQueSeVe, useClientes } from '../clientes/useClientes';
import { color, conAlfa, degradado, espacio, letra, lineal, tactil, tamanos } from '../diseno';
import { NoSeAnota, useSoloVer } from '../plan/NoSeAnota';
import { Barra } from '../productos/Barra';
import { Destacado, NotaSinInternet } from '../productos/Destacado';
import { useCatalogo } from '../productos/useCatalogo';
import { useReintento } from '../productos/useEnvio';
import { seCuenta } from '../ventas/SinSenal';
import { sumaDe } from '../ventas/useVentas';

export default function Fiados() {
  const router = useRouter();
  const { catalogo, noPudoCerrar, reintentar } = useCatalogo();
  const { clientes, estado, teDeben, sinInternet } = useClientes();
  useReintento(sinInternet);
  const soloVer = useSoloVer();
  const [texto, setTexto] = useState('');
  // La casilla responde al instante; la lista se filtra después.
  const buscado = useDeferredValue(texto);
  const ordenados = useMemo(() => paraFiados(clientes), [clientes]);
  const lista = useMemo(() => buscarClientes(ordenados, buscado), [ordenados, buscado]);
  const repetidos = useMemo(() => conElMismoNombre(clientes), [clientes]);
  const abrir = useCallback((id: string) => router.navigate(`/cuenta/${id}`), [router]);
  const nuevo = () => router.navigate('/cliente/nuevo');

  const hayClientes = estado === 'lista' && clientes.length > 0;
  const { fallo } = catalogo;

  const sinLista = () => {
    if (estado === 'lista') {
      return (
        <SinCliente
          texto={T.SIN_CLIENTES}
          boton={T.AGREGAR_CLIENTE}
          apagado={soloVer}
          alTocar={nuevo}
        />
      );
    }
    if (estado === 'cargando') {
      return <ActivityIndicator size="large" color={color.verde} accessibilityLabel="Cargando" />;
    }
    return (
      <View style={estilos.fallo}>
        <Aviso texto={fallo?.estado === 'rechazado' ? fallo.mensaje : T.SIN_LISTA} />
        <Boton texto="Probar de nuevo" alTocar={reintentar} ocupado={catalogo.bajando} />
      </View>
    );
  };

  return (
    <Fondo fijo barra={<Barra en="fiados" />}>
      <View style={estilos.cabeza}>
        <Text style={estilos.titulo} accessibilityRole="header">
          {T.FIADOS}
        </Text>
        <Pressable
          onPress={nuevo}
          disabled={soloVer}
          accessibilityRole="button"
          accessibilityLabel={T.CLIENTE_NUEVO}
          accessibilityState={{ disabled: soloVer }}
          style={({ pressed }) => [
            estilos.mas,
            pressed && estilos.tocado,
            soloVer && estilos.sinUso,
          ]}
        >
          <LinearGradient {...lineal(degradado.boton, 48, 48)} style={estilos.relleno}>
            <Icono nombre="mas" tamano={22} color={color.blanco} grosor={2.4} />
          </LinearGradient>
        </Pressable>
      </View>
      <NoSeAnota style={estilos.noSeAnota} />
      <FlatList
        data={hayClientes ? lista : []}
        keyExtractor={(cliente) => cliente.id}
        renderItem={({ item }) => (
          <Fila cliente={item} repetido={repetidos.has(item.id)} alTocar={abrir} />
        )}
        ItemSeparatorComponent={Separador}
        initialNumToRender={10}
        maxToRenderPerBatch={10}
        windowSize={7}
        keyboardShouldPersistTaps="handled"
        keyboardDismissMode="on-drag"
        contentContainerStyle={estilos.lista}
        ListHeaderComponent={
          <View style={estilos.arriba}>
            {noPudoCerrar ? <Aviso texto={NO_PUDO_CERRAR} /> : null}
            {hayClientes ? (
              <>
                <Total clientes={clientes} teDeben={teDeben} />
                {sinInternet ? (
                  <NotaSinInternet texto={T.deudasDe(catalogo.conexion?.lista ?? null)} />
                ) : null}
                <PorEnviar clientes={clientes} sinInternet={sinInternet} />
                <View style={estilos.casilla}>
                  <Icono nombre="lupa" tamano={21} color={color.tintaSuave} grosor={1.9} />
                  <TextInput
                    value={texto}
                    onChangeText={setTexto}
                    placeholder={T.BUSCAR_CLIENTE}
                    placeholderTextColor={color.tintaSuave}
                    accessibilityLabel={T.BUSCAR_CLIENTE}
                    autoCorrect={false}
                    returnKeyType="search"
                    style={estilos.entrada}
                  />
                </View>
                <Text style={estilos.subtitulo} accessibilityRole="header">
                  {T.CLIENTES}
                </Text>
              </>
            ) : null}
          </View>
        }
        ListEmptyComponent={
          hayClientes ? (
            <Text style={estilos.nadie}>{T.noEncuentro(buscado)}</Text>
          ) : (
            sinLista()
          )
        }
      />
    </Fondo>
  );
}

function Total({ clientes, teDeben }: { clientes: ClienteQueSeVe[]; teDeben: Centimos }) {
  const cuantos = clientes.filter(({ deuda }) => loQueDebe(deuda) > 0).length;
  return (
    <LinearGradient {...lineal(degradado.destacado, 350, 128)} style={estilos.total} accessible>
      <Text style={estilos.enTotal}>{T.TE_DEBEN}</Text>
      <Text style={estilos.monto} numberOfLines={1} adjustsFontSizeToFit>
        {escribirSoles(teDeben)}
      </Text>
      <Text style={estilos.enTotal}>{T.cuantosTeDeben(cuantos)}</Text>
      <Image source={libreta} resizeMode="contain" style={estilos.libreta} />
    </LinearGradient>
  );
}

/** Los fiados de este celular que ya están en la suma y todavía no en las cuentas. */
function PorEnviar({
  clientes,
  sinInternet,
}: {
  clientes: ClienteQueSeVe[];
  sinInternet: boolean;
}) {
  const router = useRouter();
  const faltan = clientes.flatMap((c) => c.porEnviar).sort((a, b) => a.hora - b.hora);
  if (!seCuenta(faltan, sinInternet)) return null;
  const texto = T.fiadosPorEnviar(faltan.length, sumaDe(faltan));
  return (
    <Pressable
      onPress={() => router.navigate('/por-enviar')}
      accessibilityRole="button"
      accessibilityLabel={texto}
      accessibilityLiveRegion="polite"
      style={({ pressed }) => [estilos.porEnviar, pressed && estilos.tocado]}
    >
      <Destacado style={estilos.nota}>
        <Icono nombre="nube" tamano={24} color={color.verde} grosor={1.9} />
        <Text style={estilos.textoNota}>{texto}</Text>
        <Icono nombre="adelante" tamano={20} color={color.tinta} grosor={1.9} />
      </Destacado>
    </Pressable>
  );
}

const Fila = memo(function Fila({
  cliente: { id, nombre, celular, deuda, ultimaVez },
  repetido,
  alTocar,
}: {
  cliente: ClienteQueSeVe;
  repetido: boolean;
  alTocar: (id: string) => void;
}) {
  const debe = loQueDebe(deuda);
  const detalle = T.cuandoFio(deuda, ultimaVez) + (repetido ? T.paraDistinguir(celular) : '');
  const sobra = aFavor(deuda);
  const monto = debe > 0 || sobra > 0 ? escribirSoles(debe || sobra) : null;
  return (
    <Pressable
      onPress={() => alTocar(id)}
      accessibilityRole="button"
      accessibilityLabel={[nombre, detalle, monto ?? T.AL_DIA].join(', ')}
      style={({ pressed }) => [estilos.fila, pressed && estilos.tocado]}
    >
      <Inicial nombre={nombre} lado={52} />
      <View style={estilos.datos}>
        <Text style={estilos.nombre} numberOfLines={2}>
          {nombre}
        </Text>
        <Text style={estilos.detalle}>{detalle}</Text>
      </View>
      {monto ? (
        <Text style={[estilos.deuda, sobra > 0 && estilos.aFavor]}>{monto}</Text>
      ) : (
        <Text style={estilos.alDia}>{T.AL_DIA}</Text>
      )}
      <Icono nombre="adelante" tamano={18} color={color.tintaSuave} grosor={1.9} />
    </Pressable>
  );
});

const Separador = () => <View style={estilos.separador} />;

const estilos = StyleSheet.create({
  cabeza: {
    paddingTop: 26,
    paddingHorizontal: espacio.margen,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: 12,
  },
  titulo: {
    fontFamily: letra.negrita,
    fontSize: tamanos.titulo,
    lineHeight: 32.5,
    color: color.tinta,
  },
  mas: {
    width: 48,
    height: 48,
    borderRadius: 24,
    boxShadow: `0px 8px 18px ${conAlfa(degradado.boton.colores[1]!, 0.28)}`,
  },
  relleno: { flex: 1, borderRadius: 24, alignItems: 'center', justifyContent: 'center' },
  tocado: { opacity: 0.7 },
  sinUso: { opacity: 0.5, boxShadow: 'none' },
  noSeAnota: { paddingTop: 8, paddingHorizontal: espacio.margen, textAlign: 'left' },
  // Abajo sobra lo que tapa la barra.
  lista: { paddingTop: 13, paddingHorizontal: espacio.margen, paddingBottom: 40 },
  arriba: { gap: 13, paddingBottom: 13 },
  separador: { height: espacio.entre },
  fallo: { paddingTop: 24, gap: 12 },
  total: {
    minHeight: 128,
    paddingVertical: 14,
    paddingHorizontal: 20,
    borderRadius: 24,
    borderWidth: 1,
    borderColor: color.blanco,
    boxShadow: `0px 8px 22px ${conAlfa(color.tinta, 0.08)}`,
  },
  enTotal: { marginRight: 112, fontFamily: letra.normal, fontSize: 15, color: color.tinta },
  monto: {
    marginRight: 112,
    fontFamily: letra.negrita,
    fontSize: 38,
    lineHeight: 47.5,
    color: color.tinta,
  },
  libreta: { position: 'absolute', right: 16, top: 13, width: 104, height: 104 },
  porEnviar: { minHeight: tactil.minimo },
  nota: {
    paddingVertical: 12,
    paddingLeft: 16,
    paddingRight: 14,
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
  subtitulo: { fontFamily: letra.semi, fontSize: tamanos.subtitulo, color: color.tinta },
  nadie: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    color: color.tinta,
  },
  fila: {
    ...estiloTarjeta,
    minHeight: 74,
    paddingVertical: 10,
    paddingLeft: 10,
    paddingRight: 14,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  datos: { flex: 1, minWidth: 0 },
  nombre: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.tinta },
  detalle: { fontFamily: letra.normal, fontSize: tamanos.detalle, color: color.tintaSuave },
  deuda: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.rojo },
  aFavor: { color: color.verde },
  alDia: {
    paddingVertical: 5,
    paddingHorizontal: 11,
    borderRadius: 13,
    overflow: 'hidden',
    backgroundColor: color.verdeSuave,
    fontFamily: letra.semi,
    fontSize: tamanos.detalle,
    color: color.verdeOscuro,
  },
});
