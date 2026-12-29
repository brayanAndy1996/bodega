// 47 Mi plan (spec 022): qué plan tiene la bodega, hasta cuándo, qué incluye y con quién hablar. No dice
// cuánto cuesta.
import type { MiSuscripcion } from '@mi-bodega/cliente';
import type { ReactNode } from 'react';
import {
  ActivityIndicator,
  Image,
  StyleSheet,
  Text,
  useWindowDimensions,
  View,
} from 'react-native';

import celular from '../../../docs/diseno/iconos/celular.webp';
import { Aviso } from '../acceso/Aviso';
import { useAyuda } from '../acceso/ayuda';
import { Boton } from '../acceso/Boton';
import { Encabezado } from '../acceso/Encabezado';
import { Fondo } from '../acceso/Fondo';
import { Icono } from '../acceso/Iconos';
import { NO_PUDO_CERRAR } from '../acceso/navegacion';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { circulos, color, conAlfa, letra, tamanos } from '../diseno';
import { NoSeAbrio } from '../mensajes/BotonWhatsapp';
import { useWhatsapp } from '../mensajes/useWhatsapp';
import {
  EL_OTRO_PLAN,
  ESCRIBIR_POR_WHATSAPP,
  ETIQUETAS,
  HABLA_CON_QUIEN_ALQUILA,
  hastaCuando,
  INCLUYE,
  MENSAJE_DE_WHATSAPP,
  MI_PLAN,
  nombreDelPlan,
  PARA_SEGUIR,
  PARA_VER_TU_PLAN,
  PROBAR_DE_NUEVO,
  QUE_INCLUYE,
} from '../plan/textos';
import { usePlan } from '../plan/usePlan';
import { useCatalogo } from '../productos/useCatalogo';

/** Fondo y letra de la etiqueta. */
const TINTES: Record<MiSuscripcion['estado'], [string, string]> = {
  prueba: circulos[1]!,
  activa: [color.verdeSuave, color.verdeOscuro],
  gracia: [color.ambarSuave, color.ambar],
  solo_ver: [conAlfa(color.tinta, 0.12), color.tinta],
};

export default function MiPlan() {
  const { catalogo, noPudoCerrar, reintentar } = useCatalogo();
  const { plan, estado, mensaje, refrescar } = usePlan();
  const bajo = useWindowDimensions().height < 750;

  function probar() {
    reintentar();
    refrescar();
  }

  return (
    <Fondo>
      <View style={[estilos.contenido, bajo && estilos.junto]}>
        <Encabezado titulo={MI_PLAN} />
        {noPudoCerrar ? <Aviso texto={NO_PUDO_CERRAR} /> : null}
        {estado === 'listo' && plan ? (
          <Detalle plan={plan} bajo={bajo} />
        ) : estado === 'no_es_dueno' ? (
          <Aviso texto={mensaje ?? ''} />
        ) : estado === 'sin_conexion' ? (
          <View style={estilos.sinInternet}>
            <View style={estilos.sombra}>
              <Image source={celular} resizeMode="contain" style={estilos.dibujo} />
            </View>
            <Text style={estilos.paraVer} accessibilityRole="alert">
              {PARA_VER_TU_PLAN}
            </Text>
            <View style={estilos.ancho}>
              <Boton texto={PROBAR_DE_NUEVO} ocupado={catalogo.bajando} alTocar={probar} />
            </View>
          </View>
        ) : (
          <ActivityIndicator size="large" color={color.verde} accessibilityLabel="Cargando" />
        )}
      </View>
    </Fondo>
  );
}

function Detalle({ plan, bajo }: { plan: MiSuscripcion; bajo: boolean }) {
  const [fondo, tinta] = TINTES[plan.estado];
  return (
    <>
      <Tarjeta baja={bajo} entre={bajo ? 4 : 8}>
        <View style={estilos.cabeza}>
          <Text style={estilos.nombre} accessibilityRole="header">
            {nombreDelPlan(plan)}
          </Text>
          <View style={[estilos.etiqueta, { backgroundColor: fondo }]}>
            <Text style={[estilos.textoEtiqueta, { color: tinta }]}>{ETIQUETAS[plan.estado]}</Text>
          </View>
        </View>
        <Text style={[estilos.hasta, bajo && estilos.hastaBajo]}>{hastaCuando(plan)}</Text>
      </Tarjeta>
      <Tarjeta baja={bajo} entre={8}>
        <Text style={estilos.titulo} accessibilityRole="header">
          {QUE_INCLUYE}
        </Text>
        <View style={estilos.lista}>
          {INCLUYE[plan.plan].map((cosa) => (
            <View key={cosa} style={estilos.cosa} accessible>
              <Icono nombre="bien" tamano={20} color={color.verde} grosor={2.6} />
              <Text style={estilos.textoCosa}>{cosa}</Text>
            </View>
          ))}
        </View>
        <Text style={estilos.elOtro}>{EL_OTRO_PLAN[plan.plan]}</Text>
      </Tarjeta>
      <ParaSeguir bajo={bajo} />
    </>
  );
}

/** Sin contacto no hay botón. */
function ParaSeguir({ bajo }: { bajo: boolean }) {
  const ayuda = useAyuda();
  const { abrir, fallo } = useWhatsapp();
  const contacto = ayuda.estado === 'listo' ? ayuda.contacto : null;
  return (
    <Tarjeta baja={bajo} entre={bajo ? 6 : 10}>
      <Text style={estilos.titulo} accessibilityRole="header">
        {PARA_SEGUIR}
      </Text>
      <Text style={estilos.habla}>{HABLA_CON_QUIEN_ALQUILA}</Text>
      {contacto ? (
        <>
          {fallo ? <NoSeAbrio /> : null}
          <Boton
            texto={ESCRIBIR_POR_WHATSAPP}
            icono="chat"
            alTocar={() => abrir(contacto, MENSAJE_DE_WHATSAPP)}
          />
        </>
      ) : null}
    </Tarjeta>
  );
}

function Tarjeta({
  baja,
  entre,
  children,
}: {
  baja: boolean;
  entre: number;
  children: ReactNode;
}) {
  return <View style={[estilos.tarjeta, baja && estilos.baja, { gap: entre }]}>{children}</View>;
}

const texto = { fontFamily: letra.normal, fontSize: 15, color: color.tinta } as const;

const estilos = StyleSheet.create({
  contenido: { gap: 14, paddingBottom: 20 },
  junto: { gap: 10 },
  tarjeta: { ...estiloTarjeta, padding: 16 },
  baja: { paddingVertical: 12 },
  // Con la letra grande, la etiqueta baja de renglón.
  cabeza: {
    flexDirection: 'row',
    flexWrap: 'wrap',
    alignItems: 'center',
    justifyContent: 'space-between',
    columnGap: 10,
  },
  nombre: { fontFamily: letra.negrita, fontSize: 22, lineHeight: 29, color: color.tinta },
  etiqueta: { paddingVertical: 4, paddingHorizontal: 12, borderRadius: 14 },
  textoEtiqueta: { fontFamily: letra.semi, fontSize: tamanos.detalle, lineHeight: 20 },
  hasta: { ...texto, fontSize: tamanos.cuerpo, lineHeight: 24 },
  hastaBajo: { fontSize: 15, lineHeight: 22 },
  titulo: {
    fontFamily: letra.semi,
    fontSize: tamanos.subtitulo,
    lineHeight: 23,
    color: color.tinta,
  },
  lista: { gap: 6 },
  cosa: { minHeight: 26, paddingTop: 1, flexDirection: 'row', gap: 10 },
  textoCosa: { ...texto, flex: 1, lineHeight: 22 },
  elOtro: {
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tintaSuave,
  },
  habla: { ...texto, lineHeight: 22 },
  sinInternet: { paddingTop: 46, paddingHorizontal: 10, alignItems: 'center', gap: 18 },
  sombra: { filter: `drop-shadow(0px 16px 16px ${conAlfa(color.tinta, 0.2)})` },
  dibujo: { width: 150, height: 150 },
  paraVer: {
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: tamanos.encabezado,
    lineHeight: 28,
    color: color.tinta,
  },
  ancho: { alignSelf: 'stretch' },
});
