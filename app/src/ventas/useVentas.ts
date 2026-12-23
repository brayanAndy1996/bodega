// Lo que usan las pantallas de vender de la venta que ya hace `ventas.ts`.
import type { Producto, SesionAbierta } from '@mi-bodega/cliente';
import { useFocusEffect } from 'expo-router';
import { useCallback, useEffect, useState, useSyncExternalStore } from 'react';
import { Vibration } from 'react-native';

import { cuentaDe, type Centimos } from '../calculo';
import type { Linea } from './lineas';
import {
  abrirVentas,
  agregar,
  enviarPendientes,
  importesDe,
  revisarVenta,
  suscribirVentas,
  verVentas,
} from './ventas';

/** Las ventas. Al mostrar la pantalla mira si la venta a medias ya es de hace rato. */
export function useVentas() {
  const ventas = useSyncExternalStore(suscribirVentas, verVentas);
  useFocusEffect(useCallback(() => revisarVenta(), []));
  return ventas;
}

/** Ya se leyó lo guardado: antes de eso no se puede saber que no hay venta. */
export function useVentasLeidas(sesion: SesionAbierta | null): boolean {
  const [leidas, setLeidas] = useState(false);
  useEffect(() => {
    if (sesion) void abrirVentas(sesion).then(() => setLeidas(true));
  }, [sesion]);
  return leidas;
}

/** Lo que suma la venta, sin redondear. */
export const montoExactoDe = (lineas: Linea[]) =>
  cuentaDe(importesDe(lineas), 'tarjeta').montoExacto;

/** Lo que suman esas ventas, que ya están cobradas. */
export const sumaDe = (ventas: { total: Centimos }[]) =>
  cuentaDe(
    ventas.map(({ total }) => total),
    'tarjeta',
  ).montoExacto;

/** Se nota sin sonido: una vibración si entró y dos si no. */
export function vibrar(entro: boolean) {
  Vibration.vibrate(entro ? 60 : [0, 60, 80, 60]);
}

export function agregarYVibrar(producto: Producto): ReturnType<typeof agregar> {
  const resultado = agregar(producto);
  // Con «por_kilo» la pantalla abre la hoja: todavía no entró ni falló.
  if (resultado !== 'por_kilo') vibrar(resultado === 'listo');
  return resultado;
}

/** Envía lo que falta y espera a lo más ese plazo. */
export function enviarConPlazo(ms = 3000): Promise<unknown> {
  let plazo: ReturnType<typeof setTimeout> | undefined;
  return Promise.race([
    enviarPendientes(),
    new Promise((listo) => {
      plazo = setTimeout(listo, ms);
    }),
  ]).finally(() => clearTimeout(plazo));
}
