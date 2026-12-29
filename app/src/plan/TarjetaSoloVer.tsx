// 02m y 03h: la tarjeta de «Solo ver», en lugar de lo de vender en «Inicio» y de la cámara en «Escanear»
// (spec 022).
import { useRouter } from 'expo-router';
import { useState } from 'react';
import { Image, StyleSheet, Text, useWindowDimensions, View } from 'react-native';

import calendario from '../../../docs/diseno/iconos/calendario.webp';
import { Boton, BotonClaro } from '../acceso/Boton';
import { estiloTarjeta } from '../acceso/Tarjeta';
import { color, conAlfa, letra, tamanos } from '../diseno';
import { actualizarCatalogo, verCatalogo } from '../productos/catalogo';
import {
  AVISALE_AL_DUENO,
  CONECTATE_PARA_SABER,
  EN_SOLO_VER,
  PROBAR_DE_NUEVO,
  TODAVIA_NO_ESTA_ACTIVO,
  tuPlanTermino,
  VER_MI_PLAN,
} from './textos';
import { usePlan } from './usePlan';

/** «Solo ver» no se parte entre dos renglones. */
const TITULO = EN_SOLO_VER.replace('Solo ver', 'Solo\u00a0ver');

export function TarjetaSoloVer({ sinInternet }: { sinInternet: boolean }) {
  const router = useRouter();
  const { plan, estado, refrescar } = usePlan();
  const [probando, setProbando] = useState(false);
  /** Cómo le fue al último toque. */
  const [sigue, setSigue] = useState<string | null>(null);
  // En un celular bajo va sin su dibujo: los botones tienen que verse.
  const bajo = useWindowDimensions().height < 750;

  async function probar() {
    setProbando(true);
    setSigue(null);
    if (!plan) refrescar();
    // Si ya se activó, la tarjeta se va sola.
    await actualizarCatalogo();
    const { fallo } = verCatalogo();
    setSigue(fallo?.estado === 'rechazado' ? fallo.mensaje : TODAVIA_NO_ESTA_ACTIVO);
    setProbando(false);
  }

  // Mientras no se sepa si es el dueño, se le habla al dueño.
  const esDueno = estado !== 'no_es_dueno';
  const debajo = sinInternet ? CONECTATE_PARA_SABER : sigue;
  return (
    <View style={[estilos.tarjeta, bajo && estilos.baja]}>
      {bajo ? null : (
        <View style={estilos.sombra}>
          <Image source={calendario} resizeMode="contain" style={estilos.dibujo} />
        </View>
      )}
      <View style={estilos.textos} accessibilityRole="alert" accessibilityLiveRegion="polite">
        <Text style={estilos.titulo} textBreakStrategy="balanced">
          {TITULO}
        </Text>
        <Text style={estilos.explica} textBreakStrategy="balanced">
          {esDueno ? tuPlanTermino(plan) : AVISALE_AL_DUENO}
        </Text>
        {debajo ? (
          <Text style={estilos.debajo} textBreakStrategy="balanced">
            {debajo}
          </Text>
        ) : null}
      </View>
      {esDueno ? (
        <>
          <Boton texto={VER_MI_PLAN} alTocar={() => router.navigate('/mi-plan')} />
          <BotonClaro
            texto={PROBAR_DE_NUEVO}
            suave
            alto
            ocupado={probando}
            alTocar={() => void probar()}
          />
        </>
      ) : (
        <Boton texto={PROBAR_DE_NUEVO} ocupado={probando} alTocar={() => void probar()} />
      )}
    </View>
  );
}

const estilos = StyleSheet.create({
  tarjeta: {
    ...estiloTarjeta,
    borderRadius: 26,
    paddingTop: 22,
    paddingHorizontal: 20,
    paddingBottom: 18,
    gap: 12,
  },
  baja: { paddingTop: 18 },
  sombra: {
    alignSelf: 'center',
    filter: `drop-shadow(0px 12px 12px ${conAlfa(color.tinta, 0.2)})`,
  },
  dibujo: { width: 92, height: 92 },
  textos: { gap: 8 },
  titulo: {
    textAlign: 'center',
    fontFamily: letra.negrita,
    fontSize: 21,
    lineHeight: 28,
    color: color.tinta,
  },
  explica: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    lineHeight: 24,
    color: color.tinta,
  },
  debajo: {
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 21,
    color: color.tintaSuave,
  },
});
