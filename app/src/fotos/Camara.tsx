// Lo de la cámara que comparten «Escanear» y «Foto»: el permiso, lo que se dice cuando no se puede
// usar y las esquinas del cuadro.
import { useCameraPermissions } from 'expo-camera';
import { PermissionStatus } from 'expo';
import { useEffect, useRef, useState } from 'react';
import { AppState, Pressable, StyleSheet, Text, View } from 'react-native';

import { Icono } from '../acceso/Iconos';
import { color, conAlfa, letra, radio, tamanos } from '../diseno';

export const FONDO_CAMARA = {
  angulo: 145,
  colores: [color.verdeOscuro, color.tinta],
  posiciones: [0, 1],
};

/** El permiso, que se pide solo la primera vez, y si la app está abierta. */
export function useCamara() {
  const [permiso, pedirPermiso, releerPermiso] = useCameraPermissions();
  const [appAbierta, setAppAbierta] = useState(AppState.currentState !== 'background');
  const preguntado = useRef(false);

  useEffect(() => {
    const oyente = AppState.addEventListener('change', (estado) => {
      setAppAbierta(estado === 'active');
      // Al volver de los ajustes del celular el permiso pudo cambiar.
      if (estado === 'active') void releerPermiso();
    });
    return () => oyente.remove();
  }, [releerPermiso]);

  useEffect(() => {
    if (preguntado.current || permiso?.status !== PermissionStatus.UNDETERMINED) return;
    preguntado.current = true;
    void pedirPermiso();
  }, [permiso, pedirPermiso]);

  return { permiso, pedirPermiso, appAbierta };
}

/** Lo que se dice en el lugar de la cámara cuando no se puede usar. */
export function EnLaCamara({
  texto,
  boton,
  alTocar,
}: {
  texto: string;
  boton: string;
  alTocar: () => void;
}) {
  return (
    <View style={estilos.sinCamara}>
      <View style={estilos.circulo}>
        <Icono nombre="camara" tamano={36} color={color.blanco} grosor={1.9} />
      </View>
      <Text style={estilos.explica}>{texto}</Text>
      <Pressable
        onPress={alTocar}
        accessibilityRole="button"
        accessibilityLabel={boton}
        style={({ pressed }) => [estilos.blanco, pressed && estilos.apagado]}
      >
        <Text style={estilos.textoBlanco}>{boton}</Text>
      </Pressable>
    </View>
  );
}

/** Las cuatro esquinas del cuadro, en los bordes de donde se pongan. */
export function Esquinas() {
  return (
    <>
      <View style={[estilos.esquina, estilos.arribaIzquierda]} />
      <View style={[estilos.esquina, estilos.arribaDerecha]} />
      <View style={[estilos.esquina, estilos.abajoIzquierda]} />
      <View style={[estilos.esquina, estilos.abajoDerecha]} />
    </>
  );
}

const estilos = StyleSheet.create({
  sinCamara: { paddingHorizontal: 34, alignItems: 'center', gap: 18 },
  circulo: {
    width: 74,
    height: 74,
    borderRadius: 37,
    backgroundColor: conAlfa(color.blanco, 0.16),
    alignItems: 'center',
    justifyContent: 'center',
  },
  explica: {
    textAlign: 'center',
    fontFamily: letra.media,
    fontSize: 18,
    lineHeight: 26,
    color: color.blanco,
  },
  blanco: {
    minHeight: 52,
    paddingHorizontal: 26,
    borderRadius: radio.boton,
    backgroundColor: color.blanco,
    justifyContent: 'center',
  },
  textoBlanco: { fontFamily: letra.semi, fontSize: tamanos.cuerpo, color: color.verde },
  apagado: { opacity: 0.7 },
  esquina: { position: 'absolute', width: 34, height: 34, borderColor: color.blanco },
  arribaIzquierda: {
    left: 0,
    top: 0,
    borderTopWidth: 4,
    borderLeftWidth: 4,
    borderTopLeftRadius: 14,
  },
  arribaDerecha: {
    right: 0,
    top: 0,
    borderTopWidth: 4,
    borderRightWidth: 4,
    borderTopRightRadius: 14,
  },
  abajoIzquierda: {
    left: 0,
    bottom: 0,
    borderBottomWidth: 4,
    borderLeftWidth: 4,
    borderBottomLeftRadius: 14,
  },
  abajoDerecha: {
    right: 0,
    bottom: 0,
    borderBottomWidth: 4,
    borderRightWidth: 4,
    borderBottomRightRadius: 14,
  },
});
