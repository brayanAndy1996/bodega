// El «atrás» de Android con algo encima de la pantalla: cierra eso, no la pantalla.
import { useEffect, useRef } from 'react';
import { BackHandler } from 'react-native';

export function useAtras(cerrar: () => void) {
  const ultimo = useRef(cerrar);
  useEffect(() => {
    ultimo.current = cerrar;
  });
  useEffect(() => {
    const atras = BackHandler.addEventListener('hardwareBackPress', () => {
      ultimo.current();
      return true;
    });
    return () => atras.remove();
  }, []);
}
