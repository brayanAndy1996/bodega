// Cómo salió el papel: en «Venta lista», en «Venta», en la prueba y en «Inicio» (spec 028;
// plan.md, «Si no sale» y «Pantallas»).
import { useIsFocused, useRouter } from 'expo-router';
import { useEffect } from 'react';
import { Linking, Pressable, StyleSheet, Text, View } from 'react-native';

import { Icono } from '../acceso/Iconos';
import { color, conAlfa, letra, radio, tactil, tamanos } from '../diseno';
import { Destacado } from '../productos/Destacado';
import { type Impresion, marcarVista, useImpresiones } from './imprimir';
import { type Falla, pedirPermiso } from './nativo';
import { botonPara, ENVIADO, NO_SE_PUDO, noSalio, queRevisar, YA_GUARDADA } from './textos';

/** La falla con la que terminó, o `null` si salió, si todavía sale o si no se pidió. */
export const fallaDe = (una: Impresion | undefined): Falla | null =>
  !una || una.estado === 'imprimiendo' || una.estado === 'enviado' ? null : una.estado;

/** Los ajustes de Bluetooth del celular; si no abren, los de la app. */
export async function abrirBluetooth() {
  try {
    await Linking.sendIntent('android.settings.BLUETOOTH_SETTINGS');
  } catch {
    await Linking.openSettings().catch(() => {});
  }
}

/** Negado para siempre, el celular ya no pregunta: solo quedan los ajustes. */
async function darPermiso() {
  if ((await pedirPermiso()) === 'nunca') await Linking.openSettings().catch(() => {});
}

/** El recuadro rojo, con el botón que lo arregla si lo hay. */
export function RecuadroDeFalla({
  falla,
  nombre,
  guardada = false,
}: {
  falla: Falla;
  /** El de la tiquetera elegida. */
  nombre: string;
  /** Es de una venta que ya está en las cuentas o por llegar a ellas. */
  guardada?: boolean;
}) {
  const boton = botonPara(falla);
  const que = queRevisar(falla, nombre);
  return (
    <View style={estilos.falla} accessibilityRole="alert" accessibilityLiveRegion="polite">
      <Text style={estilos.fuerte}>{NO_SE_PUDO}</Text>
      <Text style={estilos.que}>{guardada ? `${que} ${YA_GUARDADA}` : que}</Text>
      {boton ? (
        <Pressable
          onPress={() => void (boton === 'Dar permiso' ? darPermiso() : abrirBluetooth())}
          accessibilityRole="button"
          accessibilityLabel={boton}
          style={({ pressed }) => [estilos.arreglar, pressed && estilos.apagado]}
        >
          <Text style={estilos.textoArreglar}>{boton}</Text>
        </Pressable>
      ) : null}
    </View>
  );
}

/** «Enviado» o el recuadro, de esa venta. Con la pantalla a la vista, el aviso queda visto. */
export function AvisoImpresion({
  id,
  nombre,
  guardada,
}: {
  id: string;
  nombre: string;
  guardada: boolean;
}) {
  const una = useImpresiones().find((otra) => otra.id === id);
  const aLaVista = useIsFocused();
  const sinVer = una !== undefined && una.estado !== 'imprimiendo' && !una.vista;
  useEffect(() => {
    if (sinVer && aLaVista) marcarVista(id);
  }, [sinVer, aLaVista, id]);

  if (una?.estado === 'enviado') {
    return (
      <Destacado style={estilos.enviado}>
        <Icono nombre="impresora" tamano={24} color={color.verde} grosor={1.9} />
        <Text style={estilos.textoEnviado}>{ENVIADO}</Text>
      </Destacado>
    );
  }
  const falla = fallaDe(una);
  return falla ? <RecuadroDeFalla falla={falla} nombre={nombre} guardada={guardada} /> : null;
}

/** La nota de «Inicio» (02f): el papel más nuevo que falló y nadie vio. */
export function NotaNoSalio() {
  const router = useRouter();
  const perdidas = useImpresiones().filter((una) => fallaDe(una) && !una.vista);
  const perdida = perdidas.at(-1);
  if (!perdida) return null;
  const { id, total } = perdida;
  const texto = noSalio(total);
  return (
    <Pressable
      onPress={() => {
        // Las anteriores también: si no, al volver saldría una por una.
        perdidas.forEach((una) => marcarVista(una.id));
        router.navigate(`/ventas/${id}`);
      }}
      accessibilityRole="button"
      accessibilityLabel={texto}
      style={({ pressed }) => [estilos.nota, pressed && estilos.apagado]}
    >
      <Icono nombre="impresora" tamano={24} color={color.tintaSuave} grosor={1.9} />
      <Text style={estilos.textoNota}>{texto}</Text>
      <Icono nombre="adelante" tamano={20} color={color.tinta} grosor={1.9} />
    </Pressable>
  );
}

const estilos = StyleSheet.create({
  falla: {
    paddingVertical: 12,
    paddingHorizontal: 16,
    borderRadius: radio.imagen,
    backgroundColor: color.rojoSuave,
  },
  fuerte: { fontFamily: letra.semi, fontSize: 15, lineHeight: 22, color: color.rojo },
  que: { fontFamily: letra.normal, fontSize: 15, lineHeight: 22, color: color.rojo },
  arreglar: {
    marginTop: 10,
    minHeight: tactil.minimo,
    paddingVertical: 8,
    paddingHorizontal: 16,
    borderRadius: 24,
    backgroundColor: color.blanco,
    alignItems: 'center',
    justifyContent: 'center',
  },
  textoArreglar: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.rojo },
  apagado: { opacity: 0.7 },
  enviado: {
    paddingVertical: 12,
    paddingHorizontal: 16,
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  textoEnviado: {
    flex: 1,
    fontFamily: letra.normal,
    fontSize: 15,
    lineHeight: 21,
    color: color.tinta,
  },
  nota: {
    minHeight: tactil.minimo,
    paddingVertical: 12,
    paddingLeft: 16,
    paddingRight: 14,
    borderRadius: radio.imagen,
    backgroundColor: conAlfa(color.tinta, 0.08),
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  textoNota: {
    flex: 1,
    fontFamily: letra.normal,
    fontSize: 15,
    lineHeight: 22,
    color: color.tinta,
  },
});
