import { LinearGradient } from 'expo-linear-gradient';
import type { ReactNode } from 'react';
import {
  KeyboardAvoidingView,
  ScrollView,
  StyleSheet,
  useWindowDimensions,
} from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';

import { degradado, espacio, lineal } from '../diseno';

/** Fondo del diseño. Se desplaza para que el teclado no tape los campos ni el botón. */
export function Fondo({ children }: { children: ReactNode }) {
  const { width, height } = useWindowDimensions();
  return (
    <LinearGradient {...lineal(degradado.fondo, width, height)} style={estilos.todo}>
      <SafeAreaView style={estilos.todo}>
        <KeyboardAvoidingView behavior="padding" style={estilos.todo}>
          <ScrollView
            contentContainerStyle={estilos.contenido}
            keyboardShouldPersistTaps="handled"
          >
            {children}
          </ScrollView>
        </KeyboardAvoidingView>
      </SafeAreaView>
    </LinearGradient>
  );
}

const estilos = StyleSheet.create({
  todo: { flex: 1 },
  contenido: { flexGrow: 1, paddingTop: 26, paddingHorizontal: espacio.margen },
});
