// Mientras no hay lista (48 y 51): cargando, sin internet o lo que dijo el servidor.
import { ActivityIndicator, Image, StyleSheet, Text, View } from 'react-native';

import celular from '../../../docs/diseno/iconos/celular.webp';
import { Aviso } from '../acceso/Aviso';
import { Boton } from '../acceso/Boton';
import { color, conAlfa, letra, tamanos } from '../diseno';
import { actualizarCatalogo } from '../productos/catalogo';
import * as T from './textos';
import type { useVendedores } from './useVendedores';

export function SinLista({
  vendedores: { fallo, sinInternet, reintentar },
}: {
  vendedores: ReturnType<typeof useVendedores>;
}) {
  function probar() {
    void actualizarCatalogo();
    reintentar();
  }

  if (!fallo && !sinInternet) {
    return <ActivityIndicator size="large" color={color.verde} accessibilityLabel="Cargando" />;
  }
  return (
    <View style={estilos.caja}>
      {fallo?.tipo === 'rechazado' ? (
        <View style={estilos.ancho}>
          <Aviso texto={fallo.mensaje} />
        </View>
      ) : (
        <>
          <View style={estilos.sombra}>
            <Image source={celular} resizeMode="contain" style={estilos.dibujo} />
          </View>
          <Text style={estilos.texto} accessibilityRole="alert">
            {T.PARA_VER}
          </Text>
        </>
      )}
      <View style={estilos.ancho}>
        <Boton texto={T.PROBAR} alTocar={probar} />
      </View>
    </View>
  );
}

const estilos = StyleSheet.create({
  caja: { paddingTop: 46, paddingHorizontal: 10, alignItems: 'center', gap: 18 },
  sombra: { filter: `drop-shadow(0px 16px 16px ${conAlfa(color.tinta, 0.2)})` },
  dibujo: { width: 150, height: 150 },
  texto: {
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: tamanos.encabezado,
    lineHeight: 28,
    color: color.tinta,
  },
  ancho: { alignSelf: 'stretch' },
});
