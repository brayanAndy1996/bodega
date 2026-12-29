// 43 «Mi número ya tiene cuenta»: reemplaza al formulario de «Registro», como 21 al de «Ingreso». No tiene
// dirección propia: solo se llega desde ahí (spec 021).
import { useFocusEffect } from 'expo-router';
import { useCallback } from 'react';
import { BackHandler, StyleSheet, Text, View } from 'react-native';

import tienda from '../../../docs/diseno/iconos/tienda.webp';
import { color, letra, tamanos } from '../diseno';
import { useAyuda } from './ayuda';
import { useBajo } from './DatosCelular';
import { Encabezado } from './Encabezado';
import { BotonesDeAyuda, Dibujo, hayAQuien } from './Escribirnos';
import { Fondo } from './Fondo';
import { estiloTarjeta } from './Tarjeta';

export function NumeroConCuenta({
  alVolver,
  alIngresar,
}: {
  alVolver: () => void;
  alIngresar: () => void;
}) {
  const ayuda = useAyuda();
  const bajo = useBajo();

  // El botón de atrás vuelve al formulario.
  useFocusEffect(
    useCallback(() => {
      const oyente = BackHandler.addEventListener('hardwareBackPress', () => {
        alVolver();
        return true;
      });
      return () => oyente.remove();
    }, [alVolver]),
  );

  return (
    <Fondo>
      <View style={[estilos.contenido, bajo && estilos.contenidoBajo]}>
        <Encabezado
          titulo="Mi número ya tiene cuenta"
          largo
          derecha={<View style={estilos.hueco} />}
          alVolver={alVolver}
        />
        <Dibujo imagen={tienda} />
        <View style={estilos.tarjeta}>
          <Text style={estilos.texto}>Si la cuenta es tuya, entra con tu PIN.</Text>
          <Text style={estilos.texto}>
            {hayAQuien(ayuda)
              ? 'Si otra persona usó tu número, escríbenos por WhatsApp desde ese celular. Lo revisamos y te avisamos cuando quede libre.'
              : 'Si otra persona usó tu número, escríbele por WhatsApp a quien te alquila la app, desde ese celular. Lo revisa y te avisa cuando quede libre.'}
          </Text>
        </View>
        <BotonesDeAyuda
          ayuda={ayuda}
          mensaje="Hola. Mi número ya tiene una cuenta en Mi Bodega y yo no la creé."
          otro="Ya tengo cuenta"
          alTocarOtro={alIngresar}
        />
      </View>
    </Fondo>
  );
}

const estilos = StyleSheet.create({
  contenido: { gap: 18, paddingBottom: 20 },
  contenidoBajo: { gap: 14 },
  // El título, más largo, le toma su lugar.
  hueco: { width: 6 },
  tarjeta: { ...estiloTarjeta, padding: 18, gap: 12 },
  texto: { fontFamily: letra.normal, fontSize: tamanos.cuerpo, lineHeight: 24, color: color.tinta },
});
