// Apoyo de las pruebas del resumen (spec 015). No es una prueba. Quien lo use declara los `jest.mock`
// de `expo-secure-store` y `expo-crypto`, y usa relojes simulados (`jest.useFakeTimers()` e
// `irA(HOY)` antes de tocar el servidor).
//
// Lo que estas pruebas dan por hecho, además de los textos de contrato/valores.md:
// - «Resumen» se abre en `/resumen`. «Hoy», «7 días» y «Este mes» son botones, opciones o pestañas, y
//   la elegida lo dice al lector.
// - El dibujo de las barras lleva la etiqueta «Ventas por día: …»; dentro de él, lo único con `height`
//   en número son las siete barras, en orden.
// - La tarjeta de «Inicio» tiene, sobre el monto, un elemento que se oye «Hoy vendiste S/ 57.50».
import { fireEvent } from 'expo-router/testing-library';
import { StyleSheet } from 'react-native';
import type { TestInstance } from 'test-renderer';

import {
  aLaVista,
  avanzar,
  conEspacioComun,
  guardarSesion,
  type instalarServidor,
} from '../../acceso/tests/apoyo';
import { nombreLeido } from '../../productos/tests/stock';
import { arrancar, HOY, marcada, opcion } from '../../ventas/tests/pantallas';
import { TIENDA_POR_KILO } from '../../ventas/tests/ventas';

type Servidor = ReturnType<typeof instalarServidor>;

/** contrato/valores.md, «Textos en la app», letra por letra. */
export const TEXTO_015 = {
  sinCosto: (monto: string) =>
    `${monto} de lo que vendiste no tiene costo anotado. No está en tu ganancia.`,
  gananciaVacia:
    'No se sabe cuánto ganaste: lo que vendiste no tiene costo anotado. Escribe cuánto te cuesta cada producto y lo sabrás en tus próximas ventas.',
  barras: 'Últimos 7 días',
  productos: 'Lo que más vendiste',
  sinVentasHoy: 'Hoy todavía no hay ventas.',
  sinVentasSemana: 'En estos 7 días no hubo ventas.',
  sinVentasMes: 'Este mes todavía no hay ventas.',
  cuadrar: 'Para cuadrar tu caja',
  fiado: (monto: string) => `${monto} de lo que vendiste fue fiado.`,
  dePagos: (monto: string) => `${monto} del efectivo son pagos de fiados.`,
  devuelto: (monto: string) =>
    `Anulaste ${monto} en efectivo de ventas de antes. Si lo devolviste, réstalo de tu caja.`,
  porEnviarUna: 'Falta enviar 1 venta. No está en esta suma.',
  porEnviar: (n: number) => `Faltan enviar ${n} ventas. No están en esta suma.`,
  conCifrasSinInternet: 'Sin internet. Puede faltar lo último que se vendió.',
  sinCifrasSinInternet: 'Para ver tu resumen necesitas internet.',
  probar: 'Probar de nuevo',
  hoyVendiste: 'Hoy vendiste',
  sinContar: (n: number) => `Sin contar ${n} por enviar`,
  masVendido: 'Lo más vendido',
};

/** Con la sesión guardada, la app abre en esa ruta con esa hora, y pasa un momento. */
export async function abrirCon(
  servidor: Servidor,
  ruta = '/resumen',
  ahora = HOY,
  lista = TIENDA_POR_KILO,
) {
  guardarSesion();
  servidor.productos = lista;
  const app = await arrancar(ahora, ruta);
  await avanzar(500);
  return app;
}

/** Cuántas veces se pidió cada ruta: `[la del dueño, la de todos]`. */
export const pedidos = (servidor: Servidor): [number, number] => [
  servidor.de('ver_resumen_dueno').length,
  servidor.de('ver_resumen').length,
];

export async function periodo(cual: 'Hoy' | '7 días' | 'Este mes') {
  await fireEvent.press(await opcion(new RegExp(`^${cual}$`)));
  await avanzar(100);
}

export const elegido = async (cual: 'Hoy' | '7 días' | 'Este mes') =>
  marcada(await opcion(new RegExp(`^${cual}$`)));

/** Los elementos a la vista cuya etiqueta cumple, sin repetir el de dentro. */
export function conEtiqueta(cumple: (etiqueta: string) => boolean): TestInstance[] {
  const hallados = aLaVista().filter((e) => {
    const etiqueta: unknown = e.props['aria-label'] ?? e.props.accessibilityLabel;
    return typeof etiqueta === 'string' && cumple(conEspacioComun(etiqueta));
  });
  return hallados.filter((e) => {
    for (let n = e.parent; n; n = n.parent) if (hallados.includes(n)) return false;
    return true;
  });
}

const estiloDe = (e: TestInstance) =>
  (StyleSheet.flatten(e.props.style as never) ?? {}) as { height?: unknown; minHeight?: unknown };

/** El dibujo de las barras: cómo lo oye el lector y cuánto mide cada barra. */
export function barras(): { dicho: string; altos: number[] } {
  const dibujos = conEtiqueta((e) => e.startsWith('Ventas por día'));
  if (dibujos.length !== 1) throw new Error(`Se ven ${dibujos.length} dibujos de barras, no 1`);
  const altos: number[] = [];
  const andar = (e: TestInstance) => {
    const { height } = estiloDe(e);
    if (typeof height === 'number') altos.push(height);
    for (const hijo of e.children) if (typeof hijo !== 'string') andar(hijo);
  };
  for (const hijo of dibujos[0]!.children) if (typeof hijo !== 'string') andar(hijo);
  return { dicho: conEspacioComun(nombreLeido(dibujos[0]!)), altos };
}

/** El alto de la primera caja que envuelve a ese elemento y lo tiene puesto. */
export function altoDeSuCaja(elemento: TestInstance): number | undefined {
  for (let e: TestInstance | null = elemento; e; e = e.parent) {
    const { height, minHeight } = estiloDe(e);
    const alto = height ?? minHeight;
    if (typeof alto === 'number' && alto > 60) return alto;
  }
  return undefined;
}
