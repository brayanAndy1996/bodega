// Qué se ve sin desplazar en un celular bajo (spec 007, plan.md, «Pantallas»; hallazgo de la 006).
// No es una prueba. Aquí no hay quien acomode la pantalla, así que se calcula por lo bajo: cada
// alto es el mínimo que puede medir (letras angostas, sin márgenes que no estén en el estilo). Si
// ni así cabe, en el celular tampoco.
import { screen } from 'expo-router/testing-library';
import { Dimensions, StyleSheet } from 'react-native';
import type { TestInstance } from 'test-renderer';

type Estilo = Record<string, unknown>;
const estiloDe = (e: TestInstance) =>
  (StyleSheet.flatten(e.props.style as never) ?? {}) as Estilo;
const n = (v: unknown) => (typeof v === 'number' ? v : 0);

const lados = (s: Estilo, cual: 'padding' | 'margin', lado: 'Top' | 'Bottom') =>
  n(s[`${cual}${lado}`] ?? s[`${cual}Vertical`] ?? s[cual]);

const costados = (s: Estilo, cual: 'padding' | 'margin') =>
  n(s[`${cual}Left`] ?? s[`${cual}Horizontal`] ?? s[cual]) +
  n(s[`${cual}Right`] ?? s[`${cual}Horizontal`] ?? s[cual]);

/** El ancho que le queda a ese elemento tras los márgenes de lo que lo contiene. */
function anchoDe(e: TestInstance, pantalla: number): number {
  let ancho = pantalla;
  for (let x: TestInstance | null = e.parent; x && x !== screen.root; x = x.parent) {
    const s = estiloDe(x);
    ancho -= costados(s, 'padding') + costados(s, 'margin') + 2 * n(s.borderWidth);
  }
  return ancho;
}

const oculto = (e: TestInstance) =>
  estiloDe(e).display === 'none' || (e.type === 'RNSScreen' && e.props['aria-hidden'] === true);

const hijosDe = (e: TestInstance) =>
  e.children.filter((h): h is TestInstance => typeof h !== 'string' && !oculto(h));

const escrito = (e: TestInstance): string =>
  e.children.map((h) => (typeof h === 'string' ? h : escrito(h))).join('');

const ocupa = (e: TestInstance) => !['absolute', 'fixed'].includes(String(estiloDe(e).position));
const enFila = (s: Estilo) => s.flexDirection === 'row' || s.flexDirection === 'row-reverse';

/** El alto mínimo de un elemento en una pantalla de ese ancho. */
function alto(e: TestInstance, ancho: number): number {
  const s = estiloDe(e);
  if (oculto(e) || !ocupa(e)) return 0;
  const margen = lados(s, 'margin', 'Top') + lados(s, 'margin', 'Bottom');
  if (typeof s.height === 'number') return s.height + margen;
  const suyo = ancho - costados(s, 'margin') - costados(s, 'padding') - 2 * n(s.borderWidth);
  let dentro: number;
  if (e.type === 'Text') {
    const letra = n(s.fontSize) || 14;
    const porLinea = Math.max(1, Math.floor(suyo / (letra * 0.5)));
    const lineas = escrito(e)
      .split('\n')
      .reduce((suma, t) => suma + Math.max(1, Math.ceil(t.length / porLinea)), 0);
    dentro = lineas * (n(s.lineHeight) || letra * 1.2);
  } else if (e.type === 'TextInput') {
    dentro = n(s.lineHeight) || n(s.fontSize) || 14;
  } else {
    const altos = hijosDe(e).filter(ocupa).map((h) => alto(h, suyo));
    dentro = enFila(s)
      ? Math.max(0, ...altos)
      : altos.reduce((a, b) => a + b, 0) + n(s.rowGap ?? s.gap) * Math.max(0, altos.length - 1);
  }
  const propio =
    dentro + lados(s, 'padding', 'Top') + lados(s, 'padding', 'Bottom') + 2 * n(s.borderWidth);
  return Math.max(propio, n(s.minHeight)) + margen;
}

/**
 * Cuántos puntos se pasa el final de ese elemento del borde de lo que se ve sin desplazar; 0 si
 * cabe. Lo que va pegado abajo (la barra, el pie) le quita alto a lo que se desplaza.
 */
export function seEscondePor(elemento: TestInstance): number {
  const { width, height } = Dimensions.get('window');
  let fin = alto(elemento, anchoDe(elemento, width));
  let desplaza = false;
  let visible = height;
  for (let e: TestInstance = elemento; e.parent && e !== screen.root; e = e.parent) {
    const padre: TestInstance = e.parent;
    const s = estiloDe(padre);
    const hermanos = hijosDe(padre).filter(ocupa);
    const aqui = hermanos.indexOf(e);
    if (aqui < 0) continue;
    if (!enFila(s)) {
      for (const h of hermanos.slice(0, aqui)) {
        fin += alto(h, anchoDe(h, width)) + n(s.rowGap ?? s.gap);
      }
    }
    fin += lados(s, 'padding', 'Top') + lados(estiloDe(e), 'margin', 'Top');
    if (String(e.type) === 'RCTScrollView') {
      desplaza = true;
      // Lo que viene después de lo desplazable está fijo abajo.
      const debajo = hermanos.slice(aqui + 1).reduce((suma, h) => suma + alto(h, width), 0);
      visible = height - debajo;
    }
  }
  return desplaza ? Math.max(0, Math.round(fin - visible)) : 0;
}
