// Lo que comparten «Olvidé mi PIN» y «Mi número ya tiene cuenta» (43): su dibujo y sus dos botones (spec 021).
import { Image, type ImageSourcePropType, StyleSheet, View } from 'react-native';

import { color, conAlfa } from '../diseno';
import { useWhatsapp } from '../mensajes/useWhatsapp';
import { Aviso } from './Aviso';
import type { Ayuda } from './ayuda';
import { Boton, BotonClaro } from './Boton';
import { useBajo } from './DatosCelular';

/** Si se le puede escribir a alguien, o todavía no se sabe. */
export const hayAQuien = (ayuda: Ayuda) =>
  ayuda.estado === 'cargando' || (ayuda.estado === 'listo' && ayuda.contacto !== null);

/** En un celular bajo no va: los botones tienen que verse. */
export function Dibujo({ imagen }: { imagen: ImageSourcePropType }) {
  if (useBajo()) return null;
  return (
    <View style={estilos.dibujo}>
      <View style={estilos.sombra}>
        <Image source={imagen} resizeMode="contain" style={estilos.imagen} />
      </View>
    </View>
  );
}

/** «Escribir por WhatsApp» y lo otro que se puede hacer, que va solo si no hay a quién escribirle. */
export function BotonesDeAyuda({
  ayuda,
  mensaje,
  otro,
  alTocarOtro,
}: {
  ayuda: Ayuda;
  mensaje: string;
  otro: string;
  alTocarOtro: () => void;
}) {
  const { abrir, fallo } = useWhatsapp();
  if (!hayAQuien(ayuda)) return <Boton texto={otro} alTocar={alTocarOtro} />;
  const contacto = ayuda.estado === 'listo' ? ayuda.contacto : null;
  return (
    <View style={estilos.botones}>
      <Boton
        texto="Escribir por WhatsApp"
        icono="chat"
        ocupado={!contacto}
        alTocar={() => abrir(contacto, mensaje)}
      />
      {fallo && contacto ? (
        <Aviso
          texto={`Tu celular no pudo abrir WhatsApp. Escríbenos al ${contacto.replace(/(...)(?=.)/g, '$1\u00a0')}.`}
        />
      ) : null}
      <BotonClaro texto={otro} alTocar={alTocarOtro} />
    </View>
  );
}

const estilos = StyleSheet.create({
  dibujo: { alignItems: 'center' },
  sombra: { filter: `drop-shadow(0px 12px 12px ${conAlfa(color.tinta, 0.18)})` },
  imagen: { width: 120, height: 120 },
  botones: { gap: 10 },
});
