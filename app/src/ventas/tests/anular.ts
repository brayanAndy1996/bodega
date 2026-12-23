// Apoyo de las pruebas de las pantallas de la lista y la anulación (spec 009). No es una prueba.
// Quien lo use declara los `jest.mock` de `expo-secure-store` y `expo-crypto`, y usa relojes
// simulados (`jest.useFakeTimers` e `irA(HOY)` antes de dejar ventas en el servidor).
//
// Nombres que estas pruebas dan por hechos, además de los textos de la spec:
// - Las ventas de «Ventas» van en una `FlatList` con `onEndReached`.
// - «Ventas» se abre en `/ventas` y «Venta», en `/ventas/{id}`.
// - La tarjeta «Última venta» de «Inicio» es un botón o enlace cuyo nombre empieza en «Última venta».
import { fireEvent, screen } from 'expo-router/testing-library';
import { StyleSheet } from 'react-native';
import type { TestInstance } from 'test-renderer';

import {
  aLaVista,
  avanzar,
  conEspacioComun,
  guardarSesion,
  type instalarServidor,
  nombresTocables,
} from '../../acceso/tests/apoyo';
import { laPantalla } from '../../productos/tests/stock';
import { arrancar, botones, HOY, leido } from './pantallas';

type Servidor = ReturnType<typeof instalarServidor>;

/** valores.md, «Mensajes». */
export const TEXTO_009 = {
  titulo: '¿Anular esta venta?',
  vuelven: 'Los productos vuelven al stock.',
  noSeDeshace: 'No se puede deshacer. Si te equivocas, tendrás que vender otra vez.',
  sinRespuesta:
    'No hay conexión con el servidor. Toca «Sí, anular» otra vez: no se anula dos veces.',
  ventasSinInternet: 'Para ver tus ventas necesitas internet.',
  puedeHaberMas: 'Sin internet. Puede haber ventas más nuevas.',
  anularSinInternet: 'Necesitas internet para anular.',
  enCola:
    'Esta venta todavía no llegó a internet. La podrás anular cuando llegue. Si ya devolviste el dinero, acuérdate de anularla: la verás en «Ventas».',
  noAceptada:
    'Esta venta no entró a tus cuentas y no hace falta anularla. Si devuelves el dinero, táchala de tu cuaderno.',
  diaVacio: 'Ese día no hubo ventas.',
  hoyVacio: 'Hoy todavía no hay ventas.',
  noMas: 'No se pudieron traer más. Toca para probar otra vez.',
};

/**
 * Con la sesión guardada, la app abre en esa ruta. La tienda la pone la prueba antes: aquí no se
 * toca, para no deshacer lo que ya contó o cambió otro celular.
 */
export async function abrirRuta(servidor: Servidor, ruta: string, ahora = HOY) {
  guardarSesion();
  const app = await arrancar(ahora, ruta);
  expect(servidor.productos.length).toBeGreaterThan(0);
  await avanzar(500);
  return app;
}

/** Lo que se lee, sin ningún espacio: una frase puede ir partida en varios textos. */
export const junto = (texto = leido()) => texto.replace(/\s+/g, '');

/** Esas frases se leen, se partan como se partan. */
export function dice(...frases: string[]) {
  const todo = junto();
  for (const frase of frases) expect(todo).toContain(junto(frase));
}

export function noDice(...frases: string[]) {
  const todo = junto();
  for (const frase of frases) expect(todo).not.toContain(junto(frase));
}

/** Se leen y en ese orden. */
export function diceEnOrden(...frases: string[]) {
  const todo = junto();
  let desde = 0;
  for (const frase of frases) {
    const donde = todo.indexOf(junto(frase), desde);
    expect({ frase, esta: donde >= 0 }).toEqual({ frase, esta: true });
    desde = donde + junto(frase).length;
  }
}

/** Avanza de 10 en 10 ms hasta que se cumpla, sin pasarse: para medir los 600 ms. */
export async function hasta(cumple: () => boolean, tope = 3000) {
  for (let pasados = 0; pasados < tope; pasados += 10) {
    if (cumple()) return;
    await avanzar(10);
  }
  throw new Error(`No llegó a pasar. Se lee: ${leido()}`);
}

export const hayBoton = (nombre: string) => botones(nombre).length > 0;

/** Toca sin esperar nada, como el segundo de dos toques rápidos. */
export async function toqueSeco(elemento: TestInstance) {
  await fireEvent.press(elemento);
}

/** La lista llega a su final. */
export async function alFondo() {
  const pantalla = laPantalla();
  const listas = aLaVista().filter((e) => {
    if (typeof e.props.onEndReached !== 'function') return false;
    for (let n: TestInstance | null = e; n; n = n.parent) if (n === pantalla) return true;
    return false;
  });
  if (listas.length !== 1) throw new Error(`Se ven ${listas.length} listas con final, no 1`);
  await fireEvent(listas[0]!, 'endReached');
  await avanzar(300);
}

const contenido = (e: TestInstance): string =>
  e.children.map((h) => (typeof h === 'string' ? h : contenido(h))).join('');

/** Por cada texto de la pantalla de encima que dice justo eso, si va tachado. */
export function tachados(texto: string): boolean[] {
  const hallados: boolean[] = [];
  const andar = (e: TestInstance, raya: boolean) => {
    const estilo = (StyleSheet.flatten(e.props.style as never) ?? {}) as Record<string, unknown>;
    if (estilo.display === 'none') return;
    const linea = estilo.textDecorationLine as string | undefined;
    const suya = raya || Boolean(linea?.includes('line-through'));
    if (e.type === 'Text' && conEspacioComun(contenido(e)).trim() === texto) {
      return void hallados.push(suya);
    }
    for (const hijo of e.children) if (typeof hijo !== 'string') andar(hijo, suya);
  };
  andar(laPantalla(), false);
  return hallados;
}

export const girando = () =>
  aLaVista().filter((e) => String(e.type).includes('ActivityIndicator')).length > 0;

/** Los nombres de lo que se toca, en el orden en que está. */
export const nombresEnOrden = () => nombresTocables().map((n) => conEspacioComun(n));

export const tituloALaVista = (titulo: string) =>
  screen.queryAllByRole('header', { name: titulo }).length > 0;
