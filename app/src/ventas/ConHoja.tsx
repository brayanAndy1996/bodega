// Una pantalla de vender con su hoja encima.
import type { Producto } from '@mi-bodega/cliente';
import { randomUUID } from 'expo-crypto';
import { type ReactNode, useCallback, useEffect, useRef, useState } from 'react';
import { Keyboard, StyleSheet, View } from 'react-native';

import { HojaOtroMonto } from './HojaOtroMonto';
import { HojaPorKilo } from './HojaPorKilo';
import type { Linea } from './lineas';
import { revisarVenta, verVentas } from './ventas';

/** La hoja que está abierta. `productoId` nulo: «Otro monto». */
export type Abierta = { clave: string; productoId: string | null; cambia?: Linea };

/** Una clave por cada vez que se abre: dos toques en el botón no hacen dos líneas. */
export function paraAgregar(productoId: string | null): Abierta {
  Keyboard.dismiss();
  return { clave: randomUUID(), productoId };
}

export function paraCambiar(linea: Linea): Abierta {
  return {
    clave: linea.clave,
    productoId: linea.modo === 'otro' ? null : linea.producto_id,
    cambia: linea,
  };
}

/** «Otro monto» no tiene producto que tocar: mira aquí lo que «agregar» mira en los demás. */
export function sePuedeAgregar(): boolean {
  revisarVenta();
  const { olvidada, lineas, permiso } = verVentas();
  return !olvidada && (lineas.length > 0 || permiso.estado === 'puede');
}

/** Cuánto no se toca lo de atrás al cerrarse la hoja: el segundo toque caería ahí. */
const REPOSO_MS = 300;

/** Al cerrar una hoja: `reposa` mientras lo de atrás no se debe poder tocar. */
export function useReposo() {
  const [reposa, setReposa] = useState(false);
  const reloj = useRef<ReturnType<typeof setTimeout>>(undefined);
  useEffect(() => () => clearTimeout(reloj.current), []);
  const reposar = useCallback(() => {
    clearTimeout(reloj.current);
    setReposa(true);
    reloj.current = setTimeout(setReposa, REPOSO_MS, false);
  }, []);
  return { reposa, reposar };
}

export function ConHoja({
  abierta,
  productos,
  alCerrar,
  alAgregar = alCerrar,
  children,
}: {
  abierta: Abierta | null;
  productos: Producto[];
  alCerrar: () => void;
  alAgregar?: (abierta: Abierta) => void;
  children: ReactNode;
}) {
  const { reposa, reposar } = useReposo();
  const cerrar = useCallback(() => {
    reposar();
    alCerrar();
  }, [reposar, alCerrar]);
  const agregado = useCallback(() => {
    Keyboard.dismiss();
    reposar();
    if (abierta) alAgregar(abierta);
  }, [abierta, alAgregar, reposar]);
  const producto = abierta && productos.find((p) => p.id === abierta.productoId);
  const hoja = !abierta ? null : abierta.productoId === null ? (
    <HojaOtroMonto
      key={abierta.clave}
      clave={abierta.clave}
      cambia={abierta.cambia}
      alCerrar={cerrar}
      alAgregar={agregado}
    />
  ) : producto ? (
    <HojaPorKilo
      key={abierta.clave}
      clave={abierta.clave}
      producto={producto}
      cambia={abierta.cambia}
      alCerrar={cerrar}
      alAgregar={agregado}
    />
  ) : null;
  return (
    <View style={estilos.todo}>
      {/* Con la hoja abierta, el lector de pantalla no anda por lo de atrás. */}
      <View
        style={estilos.todo}
        importantForAccessibility={hoja ? 'no-hide-descendants' : 'auto'}
        pointerEvents={reposa ? 'none' : 'auto'}
      >
        {children}
      </View>
      {hoja}
    </View>
  );
}

const estilos = StyleSheet.create({ todo: { flex: 1 } });
