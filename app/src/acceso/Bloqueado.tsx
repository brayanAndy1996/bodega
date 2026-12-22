// 21 Celular bloqueado: reemplaza al formulario del ingreso.
import { LinearGradient } from 'expo-linear-gradient';
import { useEffect, useState } from 'react';
import { AppState, Image, StyleSheet, Text, View } from 'react-native';

import celular from '../../../docs/diseno/iconos/celular.webp';
import { color, conAlfa, degradado, letra, lineal, radio, tamanos } from '../diseno';
import { Boton } from './Boton';
import { Encabezado } from './Encabezado';
import { cuandoProbar } from './espera';
import { Fondo } from './Fondo';
import { Olvido } from './Olvido';
import { NotaDelCelular } from './Tarjeta';

/** Segundos que faltan para `hasta`, según la hora real: sigue bien tras el segundo plano. */
function useSegundosHasta(hasta: number): number {
  const [ahora, setAhora] = useState(Date.now);

  useEffect(() => {
    const mirar = () => setAhora(Date.now());
    const reloj = setInterval(mirar, 1000);
    const estado = AppState.addEventListener('change', mirar);
    return () => {
      clearInterval(reloj);
      estado.remove();
    };
  }, []);

  return Math.ceil((hasta - ahora) / 1000);
}

export function Bloqueado({
  mensaje,
  hasta,
  alProbar,
}: {
  mensaje: string;
  hasta: number;
  alProbar: () => void;
}) {
  const faltan = useSegundosHasta(hasta);

  return (
    <Fondo>
      <View style={estilos.contenido}>
        <Encabezado titulo="Ingresar" />
        <View style={estilos.saludo}>
          <View style={estilos.sombra}>
            <Image source={celular} resizeMode="contain" style={estilos.dibujo} />
          </View>
          <Text style={estilos.titulo} accessibilityRole="header">
            Espera un momento
          </Text>
          <Text style={estilos.mensaje}>{mensaje}</Text>
        </View>
        <LinearGradient {...lineal(degradado.destacado, 350, 87)} style={estilos.destacado}>
          <Text style={estilos.espera} textBreakStrategy="balanced" accessibilityLiveRegion="polite">
            {faltan > 0
              ? // El número y su unidad no se separan.
                cuandoProbar(faltan).replace(/ (?=minuto|hora)/, '\u00a0')
              : 'Ya puedes probar otra vez.'}
          </Text>
        </LinearGradient>
        <NotaDelCelular texto="¿Usas la app en otro celular? Desde ese puedes entrar." />
        <Olvido />
      </View>

      {faltan > 0 ? null : (
        <View style={estilos.abajo}>
          <Boton texto="Probar de nuevo" alTocar={alProbar} />
        </View>
      )}
    </Fondo>
  );
}

const estilos = StyleSheet.create({
  contenido: { gap: 15, paddingBottom: 20 },
  saludo: { alignItems: 'center', gap: 10, paddingTop: 10, paddingBottom: 2 },
  sombra: { filter: `drop-shadow(0px 12px 12px ${conAlfa(color.tinta, 0.18)})` },
  dibujo: { width: 112, height: 112 },
  titulo: { textAlign: 'center', fontFamily: letra.negrita, fontSize: 25, color: color.tinta },
  mensaje: {
    maxWidth: 310,
    textAlign: 'center',
    fontFamily: letra.normal,
    fontSize: tamanos.cuerpo,
    lineHeight: 24,
    color: color.tintaSuave,
  },
  destacado: {
    paddingVertical: 18,
    paddingHorizontal: 20,
    borderRadius: radio.tarjeta,
    borderWidth: 1,
    borderColor: color.blanco,
  },
  espera: {
    textAlign: 'center',
    fontFamily: letra.semi,
    fontSize: 18,
    lineHeight: 25,
    color: color.tinta,
  },
  abajo: { marginTop: 'auto', paddingBottom: 20 },
});
