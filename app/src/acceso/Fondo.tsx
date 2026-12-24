import { LinearGradient } from 'expo-linear-gradient';
import { type ComponentRef, type ReactNode, useEffect, useRef } from 'react';
import {
  KeyboardAvoidingView,
  ScrollView,
  StyleSheet,
  useWindowDimensions,
  View,
} from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';

import { degradado, espacio, lineal } from '../diseno';

/**
 * Fondo del diseño. Se desplaza para que el teclado no tape los campos ni el botón.
 * `fijo`: la pantalla se desplaza sola. `alFinal`: al salir el teclado, muestra lo de abajo.
 * `barra`: va pegada abajo, encima del contenido. `bajarSi`: al volverse cierto, muestra lo de abajo; un
 * número, cada vez que cambia y no es 0.
 * `subirSi`: cada vez que cambia y no es 0, vuelve arriba.
 */
export function Fondo({
  children,
  fijo = false,
  alFinal = false,
  bajarSi = false,
  subirSi = 0,
  barra,
}: {
  children: ReactNode;
  fijo?: boolean;
  alFinal?: boolean;
  bajarSi?: boolean | number;
  subirSi?: number;
  barra?: ReactNode;
}) {
  const { width, height } = useWindowDimensions();
  const desplazable = useRef<ComponentRef<typeof ScrollView>>(null);
  useEffect(() => {
    if (bajarSi) desplazable.current?.scrollToEnd();
  }, [bajarSi]);
  useEffect(() => {
    if (subirSi) desplazable.current?.scrollTo({ y: 0 });
  }, [subirSi]);
  return (
    <LinearGradient {...lineal(degradado.fondo, width, height)} style={estilos.todo}>
      <SafeAreaView
        style={estilos.todo}
        edges={barra ? ['top', 'left', 'right'] : ['top', 'left', 'right', 'bottom']}
      >
        <KeyboardAvoidingView behavior="padding" style={estilos.todo}>
          <View style={estilos.todo}>
            {fijo ? (
              children
            ) : (
              <ScrollView
                ref={desplazable}
                // Siempre puesto: `alFinal` puede encenderse con la pantalla ya abierta.
                onLayout={() => {
                  if (alFinal) desplazable.current?.scrollToEnd();
                }}
                contentContainerStyle={estilos.contenido}
                keyboardShouldPersistTaps="handled"
              >
                {children}
              </ScrollView>
            )}
            {barra}
          </View>
        </KeyboardAvoidingView>
      </SafeAreaView>
    </LinearGradient>
  );
}

const estilos = StyleSheet.create({
  todo: { flex: 1 },
  contenido: { flexGrow: 1, paddingTop: 26, paddingHorizontal: espacio.margen },
});
