// «¿A quién le fías?» dentro de «Cobrar» (07b).
import { ActivityIndicator, Pressable, StyleSheet, Text, View } from 'react-native';

import { Aviso } from '../acceso/Aviso';
import { BotonClaro } from '../acceso/Boton';
import { Icono } from '../acceso/Iconos';
import { estiloTarjeta } from '../acceso/Tarjeta';
import type { Centimos } from '../calculo';
import {
  A_QUIEN,
  BUSCAR_OTRO,
  CLIENTE_NUEVO,
  deudasDe,
  NECESITA_INTERNET,
  PRIMERO_CON_INTERNET,
  SIN_CLIENTES_AL_FIAR,
  TRAYENDO_CLIENTES,
} from '../clientes/textos';
import { color, letra, tactil, tamanos } from '../diseno';
import { NoSeAnota, useSoloVer } from '../plan/NoSeAnota';
import { NO_SE_ANOTA } from '../plan/textos';
import { NotaSinInternet } from '../productos/Destacado';
import { FilaDeCliente } from './FilaDeCliente';
import type { useAQuien } from './useAQuien';

export function AQuien({
  aQuien,
  total,
  bajo,
  guardando,
  sinInternet,
  lista,
  fallo,
  alReintentar,
}: {
  aQuien: ReturnType<typeof useAQuien>;
  total: Centimos;
  /** En un celular bajo todo se aprieta: lo que hace falta se ve sin desplazar. */
  bajo: boolean;
  guardando: boolean;
  sinInternet: boolean;
  /** De cuándo son las deudas. */
  lista: number | null;
  /** Lo que respondió el servidor si no pudo dar la lista. */
  fallo: string | null;
  alReintentar: () => void;
}) {
  const { estado, aLaVista, hayMas, repetidos, elegido, elegir, buscar } = aQuien;
  const agregar = () => aQuien.agregar();
  const nadie = aLaVista.length === 0;
  const soloVer = useSoloVer();
  const sinAgregar = sinInternet || soloVer;
  return (
    <>
      <View style={estilos.cabeza}>
        <Text style={estilos.titulo} accessibilityRole="header">
          {A_QUIEN}
        </Text>
        <Pressable
          onPress={agregar}
          disabled={sinAgregar || guardando}
          accessibilityRole="button"
          accessibilityLabel={CLIENTE_NUEVO}
          accessibilityHint={
            soloVer ? NO_SE_ANOTA : sinInternet ? NECESITA_INTERNET : undefined
          }
          accessibilityState={{ disabled: sinAgregar || guardando }}
          style={({ pressed }) => [estilos.nuevo, pressed && estilos.tocado]}
        >
          <Text style={[estilos.enlace, sinAgregar && estilos.apagado]}>{`+ ${CLIENTE_NUEVO}`}</Text>
          {sinInternet && !soloVer ? (
            <Text style={estilos.porque}>{NECESITA_INTERNET}</Text>
          ) : null}
        </Pressable>
      </View>
      {/* Es más larga: al lado del título no entra. */}
      <NoSeAnota style={estilos.aLaDerecha} />

      {sinInternet && !nadie ? <NotaSinInternet texto={deudasDe(lista)} compacta={bajo} /> : null}

      {nadie ? null : (
        <View style={estilos.personas} accessibilityRole="radiogroup" accessibilityLabel={A_QUIEN}>
          {aLaVista.map((cliente) => (
            <FilaDeCliente
              key={cliente.id}
              cliente={cliente}
              repetido={repetidos.has(cliente.id)}
              elegible={{ elegido: cliente === elegido, total }}
              apagada={guardando}
              alTocar={elegir}
            />
          ))}
          {hayMas ? (
            <Pressable
              onPress={buscar}
              disabled={guardando}
              accessibilityRole="button"
              accessibilityLabel={BUSCAR_OTRO}
              accessibilityState={{ disabled: guardando }}
              style={({ pressed }) => [estilos.buscar, pressed && estilos.tocado]}
            >
              <View style={estilos.lupa}>
                <Icono nombre="lupa" tamano={22} color={color.verde} grosor={1.9} />
              </View>
              <Text style={[estilos.enlace, estilos.textoBuscar]}>{BUSCAR_OTRO}</Text>
            </Pressable>
          ) : null}
        </View>
      )}

      {estado === 'cargando' ? (
        <View style={[estilos.tarjeta, estilos.trayendo]} accessibilityLiveRegion="polite">
          <ActivityIndicator color={color.verde} />
          <Text style={[estilos.texto, estilos.queda]}>{TRAYENDO_CLIENTES}</Text>
        </View>
      ) : !nadie ? null : sinInternet ? (
        <View style={estilos.tarjeta} accessibilityLiveRegion="polite">
          <Text style={estilos.texto}>{PRIMERO_CON_INTERNET}</Text>
        </View>
      ) : estado === 'lista' ? (
        <View style={estilos.tarjeta} accessibilityLiveRegion="polite">
          <Text style={estilos.texto}>{SIN_CLIENTES_AL_FIAR}</Text>
          <BotonClaro
            texto="Agregar cliente"
            icono="mas"
            suave
            apagado={guardando || soloVer}
            alTocar={agregar}
          />
        </View>
      ) : (
        <View style={estilos.fallo}>
          {fallo ? <Aviso texto={fallo} /> : null}
          <BotonClaro texto="Probar de nuevo" alTocar={alReintentar} />
        </View>
      )}
    </>
  );
}

const estilos = StyleSheet.create({
  cabeza: {
    marginVertical: -6,
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: 10,
  },
  titulo: {
    flexShrink: 1,
    fontFamily: letra.semi,
    fontSize: tamanos.subtitulo,
    color: color.tinta,
  },
  nuevo: { minHeight: tactil.minimo, alignItems: 'flex-end', justifyContent: 'center' },
  enlace: { fontFamily: letra.semi, fontSize: 15, lineHeight: 19.5, color: color.verde },
  apagado: { opacity: 0.5 },
  tocado: { opacity: 0.7 },
  aLaDerecha: { marginTop: -8, textAlign: 'right' },
  porque: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 18.2,
    color: color.tintaSuave,
  },
  personas: { ...estiloTarjeta, padding: 6, gap: 2 },
  buscar: {
    minHeight: tactil.minimo,
    paddingLeft: 8,
    paddingRight: 14,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  lupa: { width: 46, alignItems: 'center' },
  textoBuscar: { flexShrink: 1, fontSize: tamanos.cuerpo, lineHeight: 21.6 },
  tarjeta: { ...estiloTarjeta, padding: 18, gap: 14 },
  trayendo: { flexDirection: 'row', alignItems: 'center' },
  texto: {
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    lineHeight: 24,
    color: color.tinta,
  },
  queda: { flex: 1 },
  fallo: { gap: 12 },
});
