// Lo que va en «Productos» y en «Inicio» donde irían las tarjetas, cuando no hay ninguna (09b).
import { SIN_CONEXION } from '@mi-bodega/cliente';
import { ActivityIndicator, Image, StyleSheet, Text, useWindowDimensions, View } from 'react-native';

import canasta from '../../../docs/diseno/iconos/canasta.webp';
import { Aviso } from '../acceso/Aviso';
import { Boton } from '../acceso/Boton';
import { NO_PUDO_CERRAR } from '../acceso/navegacion';
import { color, conAlfa, letra, tamanos } from '../diseno';
import { NoSeAnota, useSoloVer } from '../plan/NoSeAnota';
import type { useCatalogo } from './useCatalogo';

const PERDIDO = 'Tu celular perdió la lista guardada. Conéctate a internet para bajarla otra vez.';

/** Lo que va donde irían las tarjetas. */
export function SinTarjetas({
  deCatalogo: { catalogo, noPudoCerrar, reintentar },
  alAgregar,
  yaSeDijo = false,
}: {
  deCatalogo: ReturnType<typeof useCatalogo>;
  alAgregar: () => void;
  /** La pantalla ya dice que en «Solo ver» no se anota. */
  yaSeDijo?: boolean;
}) {
  const soloVer = useSoloVer();
  const { productos, completo, perdido, fallo, bajando } = catalogo;
  // En un celular bajo el dibujo se achica, para que el botón no quede tras la barra.
  const lado = Math.max(96, Math.min(168, useWindowDimensions().height - 510));
  const probar = (mensaje: string) => (
    <View style={estilos.fallo}>
      <Aviso texto={mensaje} />
      <Boton texto="Probar de nuevo" alTocar={reintentar} ocupado={bajando} />
    </View>
  );

  if (noPudoCerrar) return probar(NO_PUDO_CERRAR);
  if (productos.length > 0) {
    return (
      <View style={estilos.centro}>
        <Text style={estilos.destacado}>No encontramos ese producto.</Text>
        <Text style={estilos.detalle}>Prueba con otra palabra o con el número del código.</Text>
      </View>
    );
  }
  if (completo) {
    return (
      <View style={estilos.centro}>
        {/* La sombra va en el marco: en la propia imagen se recorta en cuadrado. */}
        <View style={estilos.canasta}>
          <Image source={canasta} resizeMode="contain" style={{ width: lado, height: lado }} />
        </View>
        <Text style={estilos.destacado}>Todavía no tienes productos.</Text>
        <Text style={estilos.detalle}>Escanea el primero o escríbelo.</Text>
        <View style={estilos.agregar}>
          <Boton texto="Agregar producto" apagado={soloVer} alTocar={alAgregar} />
          {yaSeDijo ? null : <NoSeAnota />}
        </View>
      </View>
    );
  }
  if (fallo?.estado === 'sin_conexion') return probar(perdido ? PERDIDO : SIN_CONEXION);
  if (fallo && fallo.codigo !== 'sesion_cerrada') return probar(fallo.mensaje);
  return (
    <View style={estilos.centro}>
      <ActivityIndicator size="large" color={color.verde} />
      <Text style={estilos.detalle}>Bajando tus productos…</Text>
    </View>
  );
}

const estilos = StyleSheet.create({
  fallo: { paddingTop: 24, gap: 12 },
  centro: { paddingTop: 48, paddingHorizontal: 10, alignItems: 'center', gap: 10 },
  canasta: {
    marginBottom: 8,
    filter: `drop-shadow(0px 16px 16px ${conAlfa(color.tinta, 0.2)})`,
  },
  destacado: {
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: 21,
    color: color.tinta,
  },
  detalle: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    color: color.tintaSuave,
  },
  agregar: { alignSelf: 'stretch', marginTop: 10, gap: 8 },
});
