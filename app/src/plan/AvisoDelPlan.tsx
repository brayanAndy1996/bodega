// 02m: el aviso de «Inicio» antes de vencer (spec 022). En el gris de las notas, nunca en rojo.
import type { MiSuscripcion } from '@mi-bodega/cliente';
import { useRouter } from 'expo-router';
import { Pressable, StyleSheet, Text } from 'react-native';

import { Icono } from '../acceso/Iconos';
import { color, conAlfa, letra, radio, tactil, tamanos } from '../diseno';
import { avisoDelPlan } from './textos';

export function AvisoDelPlan({ plan, junto = false }: { plan: MiSuscripcion; junto?: boolean }) {
  const router = useRouter();
  const texto = avisoDelPlan(plan);
  if (!texto) return null;
  // En la gracia, aunque el plan haya cambiado hoy, se avisa que terminó.
  const cambio = plan.cambio_hoy && plan.estado !== 'gracia';
  return (
    <Pressable
      onPress={() => router.navigate('/mi-plan')}
      accessibilityRole="button"
      accessibilityLabel={texto}
      accessibilityLiveRegion="polite"
      style={({ pressed }) => [estilos.aviso, junto && estilos.junto, pressed && estilos.tocado]}
    >
      <Icono
        nombre={cambio ? 'bien' : 'fecha'}
        tamano={24}
        color={cambio ? color.verde : color.tintaSuave}
        grosor={1.9}
      />
      <Text style={estilos.texto}>{texto}</Text>
      <Icono nombre="adelante" tamano={20} color={color.tinta} grosor={1.9} />
    </Pressable>
  );
}

const estilos = StyleSheet.create({
  aviso: {
    minHeight: tactil.minimo,
    paddingVertical: 9,
    paddingLeft: 14,
    paddingRight: 12,
    borderRadius: radio.imagen,
    backgroundColor: conAlfa(color.tinta, 0.08),
    flexDirection: 'row',
    alignItems: 'center',
    gap: 12,
  },
  junto: { paddingVertical: 7 },
  tocado: { opacity: 0.7 },
  texto: {
    flex: 1,
    fontFamily: letra.normal,
    fontSize: tamanos.detalle,
    lineHeight: 20,
    color: color.tinta,
  },
});
