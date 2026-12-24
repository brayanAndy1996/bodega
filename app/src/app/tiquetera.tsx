// 27 «Tiquetera»: elegir la tiquetera y probarla. No lee nada de la dirección: un enlace ajeno no
// elige ni imprime (spec 028, CA-22).
import { useEffect, useState } from 'react';
import { ActivityIndicator, StyleSheet, View } from 'react-native';

import { Encabezado } from '../acceso/Encabezado';
import { Fondo } from '../acceso/Fondo';
import { useSesion } from '../acceso/navegacion';
import { color } from '../diseno';
import { ElegirTiquetera } from '../tiquetera/ElegirTiquetera';
import { leerTiquetera, useTiquetera } from '../tiquetera/elegida';
import { useCatalogo } from '../productos/useCatalogo';
import { nativo } from '../tiquetera/nativo';
import { NoSePuedeImprimir } from '../tiquetera/NoSePuedeImprimir';
import { TiqueteraElegida } from '../tiquetera/TiqueteraElegida';

export default function Tiquetera() {
  // También aquí se entera de que el servidor cerró la sesión, aunque la abra un enlace.
  useCatalogo();
  const sesion = useSesion();
  const tiquetera = useTiquetera();
  const [leida, setLeida] = useState(false);
  const [cambiando, setCambiando] = useState(false);
  useEffect(() => void leerTiquetera().then(() => setLeida(true)), []);

  if (!nativo) {
    return (
      <NoSePuedeImprimir
        titulo="Esta app no puede imprimir."
        detalle="Para usar tu tiquetera, instala «Mi Bodega» con su archivo. Lo demás funciona igual."
      />
    );
  }
  if (nativo.bluetooth() === 'no_hay') {
    return <NoSePuedeImprimir titulo="Este celular no tiene Bluetooth." />;
  }
  if (!leida || !sesion) {
    return (
      <Fondo>
        <View style={estilos.cargando}>
          <Encabezado titulo="Tiquetera" />
          <ActivityIndicator size="large" color={color.verde} accessibilityLabel="Cargando" />
        </View>
      </Fondo>
    );
  }
  return tiquetera && !cambiando ? (
    <TiqueteraElegida
      tiquetera={tiquetera}
      bodega={sesion.bodega.nombre}
      alCambiar={() => setCambiando(true)}
    />
  ) : (
    <ElegirTiquetera alElegir={() => setCambiando(false)} />
  );
}

const estilos = StyleSheet.create({ cargando: { gap: 16 } });
