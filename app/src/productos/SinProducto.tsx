// Lo que ven el detalle y la edición cuando el producto no está guardado.
import { useRouter } from 'expo-router';
import { ActivityIndicator, StyleSheet, Text, View } from 'react-native';

import { Aviso } from '../acceso/Aviso';
import { Boton } from '../acceso/Boton';
import { Encabezado } from '../acceso/Encabezado';
import { Fondo } from '../acceso/Fondo';
import { NO_PUDO_CERRAR } from '../acceso/navegacion';
import { color, letra, tamanos } from '../diseno';
import type { useCatalogo } from './useCatalogo';

export function SinProducto({
  titulo,
  deCatalogo: { catalogo, noPudoCerrar, reintentar },
}: {
  titulo: string;
  deCatalogo: ReturnType<typeof useCatalogo>;
}) {
  const router = useRouter();
  // Mientras no se sepa si está, no se dice que no está.
  const cargando =
    !catalogo.completo &&
    (!catalogo.fallo ||
      (catalogo.fallo.estado === 'rechazado' && catalogo.fallo.codigo === 'sesion_cerrada'));

  return (
    <Fondo>
      <View style={estilos.contenido}>
        <Encabezado titulo={titulo} />
        {noPudoCerrar ? (
          <>
            <Aviso texto={NO_PUDO_CERRAR} />
            <Boton texto="Probar de nuevo" alTocar={reintentar} />
          </>
        ) : cargando ? (
          <ActivityIndicator size="large" color={color.verde} accessibilityLabel="Cargando" />
        ) : (
          <>
            <Text style={estilos.texto}>No encontramos ese producto en tu celular.</Text>
            <Boton texto="Ver mis productos" alTocar={() => router.dismissTo('/productos')} />
          </>
        )}
      </View>
    </Fondo>
  );
}

const estilos = StyleSheet.create({
  contenido: { gap: 24, paddingBottom: 20 },
  texto: {
    paddingTop: 24,
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    lineHeight: 24,
    color: color.tintaSuave,
  },
});
