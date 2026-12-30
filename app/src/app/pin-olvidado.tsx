// 43 Olvidé mi PIN (spec 021).
import { useRouter } from 'expo-router';
import { StyleSheet, Text, View } from 'react-native';

import celular from '../../../docs/diseno/iconos/celular.webp';
import { useAyuda } from '../acceso/ayuda';
import { useBajo } from '../acceso/DatosCelular';
import { Encabezado } from '../acceso/Encabezado';
import { BotonesDeAyuda, Dibujo, hayAQuien } from '../acceso/Escribirnos';
import { Fondo } from '../acceso/Fondo';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { color, letra, tamanos } from '../diseno';
import { NotaSinInternet } from '../productos/Destacado';

export default function PinOlvidado() {
  const router = useRouter();
  const ayuda = useAyuda();
  const bajo = useBajo();
  const pasos = [
    hayAQuien(ayuda)
      ? 'Escríbenos por WhatsApp desde el celular con el que te registraste.'
      : 'Escríbele por WhatsApp a quien te alquila la app, desde el celular con el que te registraste.',
    'Ahí te enviaremos un código de 12 números.',
    'Con ese código creas tu PIN nuevo.',
  ];

  return (
    <Fondo>
      <View style={[estilos.contenido, bajo && estilos.contenidoBajo]}>
        <Encabezado titulo="Olvidé mi PIN" />
        {ayuda.estado === 'sin_internet' ? (
          <NotaSinInternet texto="Necesitas internet para pedir tu código." compacta={bajo} />
        ) : null}
        <Dibujo imagen={celular} />
        <View style={estilos.pasos}>
          {pasos.map((paso, i) => (
            <View key={i} style={estilos.paso}>
              <Text style={estilos.numero}>{`${i + 1}.`}</Text>
              <Text style={estilos.texto}>{paso}</Text>
            </View>
          ))}
        </View>
        <BotonesDeAyuda
          ayuda={ayuda}
          mensaje="Hola. Olvidé mi PIN de Mi Bodega."
          otro="Ya tengo mi código"
          alTocarOtro={() => router.navigate('/crear-pin')}
        />
        <View style={estilos.abajo}>
          <Text style={estilos.detalle}>
            ¿Eres vendedor? Pídele un código al dueño: lo crea en «Ajustes», «Vendedores».
          </Text>
          <Text style={estilos.detalle}>
            ¿Perdiste el chip? Pide a tu operador el mismo número. Por seguridad, solo enviamos el
            código a ese número.
          </Text>
          <Text style={estilos.detalle}>
            Tus ventas por enviar no se pierden. No borres la app.
          </Text>
        </View>
      </View>
    </Fondo>
  );
}

const estilos = StyleSheet.create({
  contenido: { gap: 18, paddingBottom: 20 },
  contenidoBajo: { gap: 14 },
  pasos: { ...estiloTarjeta, padding: 16, gap: 10 },
  paso: { flexDirection: 'row', gap: 8 },
  numero: {
    minWidth: 20,
    fontFamily: letra.negrita,
    fontSize: tamanos.cuerpo,
    lineHeight: 23,
    color: color.verde,
  },
  texto: {
    flex: 1,
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    lineHeight: 23,
    color: color.tinta,
  },
  abajo: { paddingHorizontal: 4, gap: 8 },
  detalle: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
});
