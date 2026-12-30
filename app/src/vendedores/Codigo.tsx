// 50 «Código para María» (spec 023). El código llega por las propiedades, de la pantalla que lo creó: no se
// guarda ni va en la dirección. Sin «Volver»: se sale con «Listo».
import type { VendedorConCodigo } from '@mi-bodega/cliente';
import { LinearGradient } from 'expo-linear-gradient';
import { StyleSheet, Text, useWindowDimensions, View } from 'react-native';

import { Aviso } from '../acceso/Aviso';
import { Boton, BotonClaro } from '../acceso/Boton';
import { Fondo } from '../acceso/Fondo';
import { color, degradado, letra, lineal, tamanos } from '../diseno';
import { useWhatsapp } from '../mensajes/useWhatsapp';
import { abrirWhatsappDirecto } from '../mensajes/whatsapp';
import * as T from './textos';

export function Codigo({
  creado: { vendedor, codigo, vence },
  alListo,
}: {
  creado: VendedorConCodigo;
  alListo: () => void;
}) {
  const { width, height } = useWindowDimensions();
  const bajo = height < 750;
  const whatsapp = useWhatsapp(abrirWhatsappDirecto);
  return (
    <Fondo>
      <View style={[estilos.contenido, bajo && estilos.junto]}>
        <View style={estilos.cabeza}>
          <Text style={estilos.titulo} accessibilityRole="header">
            {T.codigoPara(vendedor.nombre)}
          </Text>
        </View>
        <LinearGradient
          {...lineal(degradado.destacado, width - 40, bajo ? 130 : 150)}
          style={[estilos.caja, bajo && estilos.cajaBaja]}
        >
          <Text style={estilos.codigo} numberOfLines={1} adjustsFontSizeToFit>
            {T.agrupado(codigo)}
          </Text>
          <Text style={[estilos.vence, bajo && estilos.venceBajo]}>{T.venceYSirve(vence)}</Text>
        </LinearGradient>
        <View style={estilos.dice}>
          <Text style={estilos.texto}>{T.CON_EL}</Text>
          {/* `con_acceso`: ya tenía PIN. */}
          {vendedor.estado === 'con_acceso' ? (
            <Text style={estilos.texto} textBreakStrategy="balanced">
              {T.MIENTRAS}
            </Text>
          ) : null}
        </View>
        {whatsapp.fallo ? <Aviso texto={T.NO_SE_ABRIO} /> : null}
        <View style={estilos.botones}>
          <Boton
            texto={T.ENVIAR}
            icono="chat"
            alTocar={() =>
              whatsapp.abrir(vendedor.celular, T.mensajeDelCodigo(vendedor.nombre, codigo, vence))
            }
          />
          <BotonClaro texto={T.LISTO} alTocar={alListo} />
        </View>
        <Text style={estilos.alSalir}>{T.AL_SALIR}</Text>
      </View>
    </Fondo>
  );
}

const estilos = StyleSheet.create({
  contenido: { gap: 18, paddingBottom: 20 },
  junto: { gap: 14 },
  cabeza: { minHeight: 48, alignItems: 'center', justifyContent: 'center' },
  titulo: {
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: tamanos.encabezado,
    color: color.tinta,
  },
  caja: {
    paddingVertical: 24,
    paddingHorizontal: 8,
    borderRadius: 22,
    borderWidth: 1,
    borderColor: color.blanco,
  },
  cajaBaja: { paddingVertical: 16 },
  codigo: {
    textAlign: 'center',
    fontFamily: letra.negrita,
    fontSize: 32,
    lineHeight: 43,
    color: color.tinta,
  },
  vence: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: 15,
    lineHeight: 22,
    color: color.tinta,
  },
  venceBajo: { fontSize: tamanos.detalle, lineHeight: 20 },
  dice: { paddingHorizontal: 4, gap: 6 },
  texto: {
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    lineHeight: 24,
    color: color.tinta,
  },
  botones: { gap: 10 },
  alSalir: {
    paddingHorizontal: 4,
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
});
