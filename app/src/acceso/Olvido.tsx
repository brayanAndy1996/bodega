import { useRouter } from 'expo-router';
import { StyleSheet, View } from 'react-native';

import { Enlace } from './Boton';

/** «¿Olvidaste tu PIN?»: abre «Olvidé mi PIN». `aLaIzquierda`: debajo de una casilla. */
export function Olvido({ aLaIzquierda = false }: { aLaIzquierda?: boolean }) {
  const router = useRouter();
  return (
    <View style={aLaIzquierda && estilos.aLaIzquierda}>
      <Enlace texto="¿Olvidaste tu PIN?" alTocar={() => router.navigate('/pin-olvidado')} />
    </View>
  );
}

const estilos = StyleSheet.create({
  aLaIzquierda: { alignSelf: 'flex-start' },
});
