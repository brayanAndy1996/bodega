// Cuánto ancho le toca a un texto dentro de su fila (spec 019, por hallazgos de la 017 y la 018). No es
// una prueba. Jest no mide letras ni acomoda la pantalla: aquí se reparte cada fila como lo hace el
// celular (`flexBasis`, `flexGrow`, `flexShrink`, `flexWrap`, espacios y bordes) con los anchos de los
// textos ya medidos, que los da la prueba.
import { screen } from 'expo-router/testing-library';
import { Dimensions, StyleSheet } from 'react-native';
import type { TestInstance } from 'test-renderer';

import { conEspacioComun } from '../../acceso/tests/apoyo';

type Estilo = Record<string, unknown>;
const aplanar = (estilo: unknown) => (StyleSheet.flatten(estilo as never) ?? {}) as Estilo;
const estiloDe = (e: TestInstance) => aplanar(e.props.style);
const n = (v: unknown) => (typeof v === 'number' ? v : 0);
const costados = (s: Estilo, cual: 'padding' | 'margin') =>
  n(s[`${cual}Left`] ?? s[`${cual}Horizontal`] ?? s[cual]) +
  n(s[`${cual}Right`] ?? s[`${cual}Horizontal`] ?? s[cual]);
/** Lo que un elemento gasta a los lados antes de su contenido. */
const relleno = (e: TestInstance) => {
  const s = estiloDe(e);
  return costados(s, 'padding') + 2 * n(s.borderWidth) + costados(aplanar(e.props.contentContainerStyle), 'padding');
};
const enFila = (e: TestInstance) => estiloDe(e).flexDirection === 'row';
const escrito = (e: TestInstance): string =>
  e.children.map((h) => (typeof h === 'string' ? h : escrito(h))).join('');
const hijosDe = (e: TestInstance) =>
  e.children.filter(
    (h): h is TestInstance =>
      typeof h !== 'string' && !['absolute', 'fixed'].includes(String(estiloDe(h).position)),
  );

/** Ancho en puntos de cada texto con su letra, medido con el archivo de Poppins. */
export type Medidos = Record<string, number>;

export function reparto(medidos: Medidos) {
  /** Lo que mide en un solo renglón. */
  function entero(e: TestInstance): number {
    const s = estiloDe(e);
    if (typeof s.width === 'number') return s.width;
    if (e.type === 'Text') {
      const texto = conEspacioComun(escrito(e));
      const mide = medidos[texto];
      if (mide === undefined) throw new Error(`Falta cuánto mide «${texto}»`);
      return mide;
    }
    const dentro = hijosDe(e).map((h) => entero(h) + costados(estiloDe(h), 'margin'));
    const suma = enFila(e)
      ? dentro.reduce((a, b) => a + b, 0) + n(s.columnGap ?? s.gap) * Math.max(0, dentro.length - 1)
      : Math.max(0, ...dentro);
    return Math.max(suma + relleno(e), n(s.minWidth));
  }

  function base(e: TestInstance): number {
    const s = estiloDe(e);
    const suya =
      typeof s.flexBasis === 'number' ? s.flexBasis : n(s.flex) > 0 ? 0 : entero(e);
    return Math.max(suya, n(s.minWidth)) + costados(s, 'margin');
  }

  /** En qué renglón de su fila queda cada hijo. */
  function renglones(fila: TestInstance): TestInstance[][] {
    const s = estiloDe(fila);
    const cabe = ancho(fila) - relleno(fila);
    const hueco = n(s.columnGap ?? s.gap);
    const lineas: TestInstance[][] = [[]];
    let usado = 0;
    for (const hijo of hijosDe(fila)) {
      const linea = lineas.at(-1)!;
      const pide = base(hijo) + (linea.length ? hueco : 0);
      if (linea.length && s.flexWrap === 'wrap' && usado + pide > cabe) {
        lineas.push([hijo]);
        usado = base(hijo);
      } else {
        linea.push(hijo);
        usado += pide;
      }
    }
    return lineas;
  }

  /** El ancho que le queda a ese elemento, con su relleno y sin pasar de su `maxWidth`. */
  function ancho(e: TestInstance): number {
    const { maxWidth } = estiloDe(e);
    return typeof maxWidth === 'number' ? Math.min(maxWidth, loQueLeToca(e)) : loQueLeToca(e);
  }

  function loQueLeToca(e: TestInstance): number {
    const { width: pantalla } = Dimensions.get('window');
    const padre = e.parent;
    if (!padre || e === screen.root) return pantalla;
    const s = estiloDe(e);
    if (typeof s.width === 'number') return s.width;
    const cabe = ancho(padre) - relleno(padre);
    if (!enFila(padre)) return cabe - costados(s, 'margin');
    const linea = renglones(padre).find((l) => l.includes(e))!;
    const p = estiloDe(padre);
    const libre =
      cabe - linea.reduce((suma, h) => suma + base(h), 0) - n(p.columnGap ?? p.gap) * (linea.length - 1);
    const crece = (h: TestInstance) => n(estiloDe(h).flexGrow ?? estiloDe(h).flex);
    const cede = (h: TestInstance) =>
      n(estiloDe(h).flexShrink ?? (n(estiloDe(h).flex) > 0 ? 1 : 0)) * base(h);
    const parte = libre > 0 ? crece : cede;
    const total = linea.reduce((suma, h) => suma + parte(h), 0);
    const suyo = base(e) + (total > 0 ? (libre * parte(e)) / total : 0);
    return suyo - costados(s, 'margin');
  }

  return {
    /** El ancho que tiene ese texto para escribirse. */
    ancho: (texto: TestInstance) => Math.round((ancho(texto) - relleno(texto)) * 10) / 10,
    /** Si los dos quedan en el mismo renglón de la fila que los junta. */
    juntos: (uno: TestInstance, otro: TestInstance): boolean => {
      const deUno: TestInstance[] = [];
      for (let e: TestInstance | null = uno; e; e = e.parent) deUno.push(e);
      for (let e = otro; e.parent; e = e.parent) {
        const padre = e.parent;
        const i = deUno.indexOf(padre);
        if (i < 0) continue;
        return enFila(padre) && renglones(padre).some((l) => l.includes(e) && l.includes(deUno[i - 1]!));
      }
      throw new Error('No están en la misma pantalla');
    },
  };
}
