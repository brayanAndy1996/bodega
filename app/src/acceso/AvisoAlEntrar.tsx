// 02l: lo que «Inicio» dice una vez a quien creó su PIN con un código o entró cerrando los demás (spec 021).
import { useFocusEffect, useRouter } from 'expo-router';
import { useCallback, useState } from 'react';
import { StyleSheet, Text, View } from 'react-native';

import { color, letra } from '../diseno';
import { Destacado } from '../productos/Destacado';
import { type AlEntrar, useRecado } from '../productos/recados';
import { conArticulo, escribirCuando } from '../ventas/textos';
import { BotonDeAviso } from './Boton';
import { Icono } from './Iconos';

const cerramos = (cuantos: number) =>
  `Cerramos ${cuantos} ${cuantos === 1 ? 'celular' : 'celulares'}. ¿Perdiste uno? Cambia también tu PIN.`;
const yaVale = (restablecido: number) =>
  `Listo. Ya vale tu PIN nuevo. El administrador lo restableció ${conArticulo(escribirCuando(restablecido))}`;

const YA_VALE = 'Listo. Ya vale tu PIN.';

/** Lo que haya que decir, hasta que se pase a otra pantalla. */
export function useAlEntrar(): AlEntrar | null {
  const recado = useRecado('alEntrar');
  const [visto, setVisto] = useState(false);
  useFocusEffect(useCallback(() => () => setVisto(true), []));
  return visto ? null : (recado ?? null);
}

export function AvisoAlEntrar({ aviso }: { aviso: AlEntrar }) {
  const router = useRouter();
  const conCodigo = !('cerrados' in aviso);
  return (
    <Destacado style={estilos.nota}>
      <View style={estilos.fila}>
        <Icono
          nombre={conCodigo ? 'bien' : 'celular'}
          tamano={24}
          color={color.verde}
          grosor={1.9}
        />
        <Text style={estilos.texto}>
          {'cerrados' in aviso
            ? cerramos(aviso.cerrados)
            : 'restablecido' in aviso
              ? yaVale(aviso.restablecido)
              : YA_VALE}
        </Text>
      </View>
      {conCodigo ? null : (
        <BotonDeAviso
          texto="Cambiar mi PIN"
          icono="candado"
          alTocar={() => router.navigate('/cambiar-pin')}
        />
      )}
    </Destacado>
  );
}

const estilos = StyleSheet.create({
  nota: { paddingVertical: 12, paddingHorizontal: 16, gap: 10 },
  fila: { flexDirection: 'row', alignItems: 'center', gap: 12 },
  texto: { flex: 1, fontFamily: letra.normal, fontSize: 15, lineHeight: 22, color: color.tinta },
});
