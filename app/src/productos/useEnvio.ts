// Lo que hace toda pantalla que guarda: el formulario y las hojas.
import { useFocusEffect } from 'expo-router';
import { useCallback, useEffect } from 'react';
import { BackHandler } from 'react-native';

import { actualizarCatalogo } from './catalogo';

/** Mientras se guarda no se puede volver atrás: la persona siempre ve en qué quedó. */
export function useSinVolver(enviando: boolean) {
  useEffect(() => {
    if (!enviando) return;
    const atras = BackHandler.addEventListener('hardwareBackPress', () => true);
    return () => atras.remove();
  }, [enviando]);
}

/** Sin internet se comprueba cada 5 segundos, para habilitar el botón solo. */
export function useReintento(sinInternet: boolean) {
  useFocusEffect(
    useCallback(() => {
      if (!sinInternet) return;
      const reloj = setInterval(() => void actualizarCatalogo(), 5000);
      return () => clearInterval(reloj);
    }, [sinInternet]),
  );
}
