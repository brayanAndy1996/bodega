// 15b Cuenta.
import type { MovimientoDeCuenta } from '@mi-bodega/cliente';
import { useLocalSearchParams, useRouter } from 'expo-router';
import { ActivityIndicator, FlatList, Pressable, StyleSheet, Text, View } from 'react-native';

import { Aviso } from '../../acceso/Aviso';
import { BotonRedondo, Encabezado } from '../../acceso/Encabezado';
import { Fondo } from '../../acceso/Fondo';
import { Icono } from '../../acceso/Iconos';
import { NO_PUDO_CERRAR } from '../../acceso/navegacion';
import { estiloTarjeta } from '../../acceso/Tarjeta';
import { centimos, escribirSoles, loQueDebe } from '../../calculo';
import { SinCliente } from '../../clientes/FormularioCliente';
import { Inicial } from '../../clientes/Inicial';
import * as T from '../../clientes/textos';
import { type ClienteQueSeVe, useClientes } from '../../clientes/useClientes';
import { useCuenta } from '../../clientes/useCuenta';
import { color, espacio, letra, radio, tactil, tamanos } from '../../diseno';
import { Barra } from '../../productos/Barra';
import { NotaSinInternet } from '../../productos/Destacado';
import { useCatalogo } from '../../productos/useCatalogo';
import { useReintento } from '../../productos/useEnvio';

type Renglon = ReturnType<typeof useCuenta>['movimientos'][number];

export default function Cuenta() {
  const router = useRouter();
  const { id } = useLocalSearchParams<{ id: string }>();
  const { catalogo, noPudoCerrar } = useCatalogo();
  const { sinInternet } = useClientes();
  useReintento(sinInternet);
  const { cliente, movimientos, estado, masFallo, trayendoMas, traerMas } = useCuenta(id);

  if (estado === 'no_existe') {
    return (
      <Fondo fijo barra={<Barra en="fiados" />}>
        <View style={[estilos.cabeza, estilos.todo]}>
          <Encabezado titulo={T.CUENTA} />
          <SinCliente
            texto={T.NO_EXISTE}
            boton={T.VER_MIS_FIADOS}
            alTocar={() => router.dismissTo('/fiados')}
          />
        </View>
      </Fondo>
    );
  }

  const abrir = (venta: string) => router.navigate(`/ventas/${venta}`);

  return (
    <Fondo fijo barra={<Barra en="fiados" />}>
      <View style={estilos.cabeza}>
        <Encabezado
          titulo={T.CUENTA}
          derecha={
            cliente ? (
              <BotonRedondo
                icono="lapiz"
                etiqueta={T.corregirA(cliente.nombre)}
                alTocar={() => router.navigate(`/cliente/${cliente.id}`)}
              />
            ) : undefined
          }
        />
      </View>
      <FlatList
        data={movimientos}
        keyExtractor={(renglon) => ('porEnviar' in renglon ? renglon.porEnviar.id : renglon.id)}
        renderItem={({ item, index }) => (
          <Movimiento
            renglon={item}
            primero={index === 0}
            ultimo={index === movimientos.length - 1}
            alTocar={abrir}
          />
        )}
        initialNumToRender={10}
        maxToRenderPerBatch={10}
        windowSize={7}
        contentContainerStyle={estilos.lista}
        onEndReachedThreshold={0.5}
        // Si falló, solo prueba otra vez quien lo toca.
        onEndReached={() => {
          if (!masFallo) traerMas();
        }}
        ListHeaderComponent={
          <View style={estilos.arriba}>
            {noPudoCerrar ? <Aviso texto={NO_PUDO_CERRAR} /> : null}
            {sinInternet ? (
              <NotaSinInternet texto={T.deudasDe(catalogo.conexion?.lista ?? null)} />
            ) : null}
            {cliente ? <Persona cliente={cliente} /> : null}
            <Text style={estilos.subtitulo} accessibilityRole="header">
              {T.MOVIMIENTOS}
            </Text>
          </View>
        }
        ListFooterComponent={
          estado === 'cargando' || trayendoMas ? (
            <ActivityIndicator
              style={estilos.trayendo}
              color={color.verde}
              accessibilityLabel="Cargando"
            />
          ) : estado === 'sin_conexion' ? (
            <Text style={estilos.nota}>{T.CUENTA_SIN_INTERNET}</Text>
          ) : masFallo ? (
            <Pressable
              onPress={traerMas}
              accessibilityRole="button"
              accessibilityLabel={T.NO_MAS}
              style={({ pressed }) => [estilos.noMas, pressed && estilos.tocado]}
            >
              <Text style={estilos.textoNoMas}>{T.NO_MAS}</Text>
            </Pressable>
          ) : movimientos.length === 0 ? (
            <Text style={estilos.nota}>{T.SIN_MOVIMIENTOS}</Text>
          ) : undefined
        }
      />
    </Fondo>
  );
}

function Persona({ cliente: { nombre, celular, deuda } }: { cliente: ClienteQueSeVe }) {
  const debe = loQueDebe(deuda);
  return (
    <View style={estilos.persona}>
      <Inicial nombre={nombre} lado={78} />
      <Text style={estilos.nombre} numberOfLines={2}>
        {nombre}
      </Text>
      {celular ? <Text style={estilos.suave}>{T.escribirCelular(celular)}</Text> : null}
      {debe > 0 ? (
        <>
          <Text style={[estilos.suave, estilos.teDebe]}>{T.TE_DEBE}</Text>
          <Text style={estilos.deuda} numberOfLines={1} adjustsFontSizeToFit>
            {escribirSoles(debe)}
          </Text>
        </>
      ) : (
        <Text style={estilos.alDia}>{T.NO_TE_DEBE}</Text>
      )}
    </View>
  );
}

/** Todos juntos forman una sola tarjeta. */
function Movimiento({
  renglon,
  primero,
  ultimo,
  alTocar,
}: {
  renglon: Renglon;
  primero: boolean;
  ultimo: boolean;
  alTocar: (venta: string) => void;
}) {
  const falta = 'porEnviar' in renglon;
  const { venta, cuando, monto } = falta
    ? { venta: renglon.porEnviar.id, cuando: T.POR_ENVIAR, monto: renglon.porEnviar.total }
    : delServidor(renglon);
  const cuanto = escribirSoles(monto);
  return (
    <Pressable
      onPress={() => {
        if (venta) alTocar(venta);
      }}
      disabled={!venta}
      accessibilityRole="button"
      accessibilityLabel={`${T.SE_LLEVO_FIADO}, ${cuando}, ${cuanto}`}
      style={({ pressed }) => [
        estilos.movimiento,
        primero && estilos.primero,
        ultimo && estilos.ultimo,
        pressed && estilos.tocado,
      ]}
    >
      <View style={estilos.circulo}>
        <Icono nombre="carrito" tamano={20} color={color.rojo} grosor={1.9} />
      </View>
      <View style={estilos.datos}>
        <Text style={estilos.que}>{T.SE_LLEVO_FIADO}</Text>
        <Text style={falta ? estilos.porEnviar : estilos.cuando}>{cuando}</Text>
      </View>
      <Text style={estilos.cuanto}>{cuanto}</Text>
      <Icono nombre="adelante" tamano={18} color={color.tintaSuave} grosor={1.9} />
    </Pressable>
  );
}

const delServidor = ({ venta_id, hora, cambio }: MovimientoDeCuenta) => ({
  venta: venta_id,
  cuando: T.cuandoFue(hora),
  // Hasta la 011 todo movimiento es un fiado: nunca bajo cero.
  monto: centimos(Math.abs(cambio)),
});

const estilos = StyleSheet.create({
  todo: { flex: 1 },
  cabeza: { paddingTop: 26, paddingHorizontal: espacio.margen },
  lista: { paddingTop: 14, paddingHorizontal: espacio.margen, paddingBottom: 40 },
  arriba: { gap: 14, paddingBottom: 14 },
  persona: {
    ...estiloTarjeta,
    borderRadius: 26,
    padding: 18,
    alignItems: 'center',
  },
  nombre: {
    marginTop: 8,
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: tamanos.encabezado,
    lineHeight: 27,
    color: color.tinta,
  },
  suave: { fontFamily: letra.normal, fontSize: 15, color: color.tintaSuave },
  teDebe: { paddingTop: 8 },
  deuda: { fontFamily: letra.negrita, fontSize: 42, lineHeight: 50, color: color.tinta },
  alDia: {
    paddingTop: 10,
    textAlign: 'center',
    fontFamily: letra.negrita,
    fontSize: 22,
    lineHeight: 30,
    color: color.verde,
  },
  subtitulo: { fontFamily: letra.semi, fontSize: tamanos.subtitulo, color: color.tinta },
  movimiento: {
    minHeight: tactil.minimo,
    paddingVertical: 11,
    paddingHorizontal: 16,
    backgroundColor: color.tarjeta,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  primero: { borderTopLeftRadius: radio.tarjeta, borderTopRightRadius: radio.tarjeta },
  ultimo: { borderBottomLeftRadius: radio.tarjeta, borderBottomRightRadius: radio.tarjeta },
  circulo: {
    width: 40,
    height: 40,
    borderRadius: 20,
    backgroundColor: color.rojoSuave,
    alignItems: 'center',
    justifyContent: 'center',
  },
  datos: { flex: 1, minWidth: 0 },
  que: { fontFamily: letra.semi, fontSize: 15, color: color.tinta },
  cuando: { fontFamily: letra.normal, fontSize: tamanos.detalle, color: color.tintaSuave },
  porEnviar: { fontFamily: letra.semi, fontSize: tamanos.detalle, color: color.verde },
  cuanto: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.tinta },
  tocado: { opacity: 0.7 },
  trayendo: { marginTop: espacio.entre },
  nota: {
    paddingTop: espacio.entre,
    paddingHorizontal: 6,
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  noMas: {
    marginTop: espacio.entre,
    minHeight: tactil.minimo,
    alignItems: 'center',
    justifyContent: 'center',
  },
  textoNoMas: {
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: 15,
    lineHeight: 22,
    color: color.verde,
  },
});
