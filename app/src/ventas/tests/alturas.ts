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

/** Los de `contentContainerStyle`, que aquí se quedan en lo que se desplaza y no en su contenido. */
const rellenoDelContenido = (e: TestInstance, lado: 'Top' | 'Bottom') =>
  seDesplaza(e)
    ? lados(
        (StyleSheet.flatten(e.props.contentContainerStyle as never) ?? {}) as Estilo,
        'padding',
        lado,
      )
    : 0;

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
const seDesplaza = (e: TestInstance) => String(e.type) === 'RCTScrollView';
const enFila = (s: Estilo) => s.flexDirection === 'row' || s.flexDirection === 'row-reverse';

let aumento = 1;
/**
 * La letra del celular, tantas veces más grande (spec 013, CA-27): crecen las letras y su renglón. Con
 * 1 vuelve a la de siempre.
 */
export const conLetraGrande = (cuanto: number) => {
  aumento = cuanto;
};
/** Cuánto crece la letra de ese texto: puede tener un tope, o no crecer. */
const crece = ({ props }: TestInstance) =>
  props.allowFontScaling === false
    ? 1
    : Math.min(aumento, n(props.maxFontSizeMultiplier) || Infinity);

/**
 * El alto mínimo de un elemento en una pantalla de ese ancho. Con `encogible`, lo que se desplaza no
 * cuenta: cede su lugar a lo demás.
 */
function alto(e: TestInstance, ancho: number, encogible = false): number {
  const s = estiloDe(e);
  if (oculto(e) || !ocupa(e)) return 0;
  if (encogible && seDesplaza(e)) return 0;
  const margen = lados(s, 'margin', 'Top') + lados(s, 'margin', 'Bottom');
  if (typeof s.height === 'number') return s.height + margen;
  const suyo = ancho - costados(s, 'margin') - costados(s, 'padding') - 2 * n(s.borderWidth);
  let dentro: number;
  if (e.type === 'Text') {
    const letra = (n(s.fontSize) || 14) * crece(e);
    const porLinea = Math.max(1, Math.floor(suyo / (letra * 0.5)));
    const lineas = escrito(e)
      .split('\n')
      .reduce((suma, t) => suma + Math.max(1, Math.ceil(t.length / porLinea)), 0);
    dentro = lineas * (n(s.lineHeight) * crece(e) || letra * 1.2);
  } else if (e.type === 'TextInput') {
    dentro = (n(s.lineHeight) || n(s.fontSize) || 14) * crece(e);
  } else {
    const altos = hijosDe(e).filter(ocupa).map((h) => alto(h, suyo, encogible));
    // Lo de dentro de una fila que se desliza de lado va en fila, aunque aquí su caja no lo diga.
    const deLado = e.parent !== null && seDesplaza(e.parent) && e.parent.props.horizontal === true;
    dentro = enFila(s) || deLado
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
export const seEscondePor = (elemento: TestInstance) => faltaParaVerse(elemento, false);
/** Lo mismo, contando también los 28 puntos que la barra se monta sobre lo desplazable. */
export const seEscondeBajoLaBarra = (elemento: TestInstance) => faltaParaVerse(elemento, true);

function faltaParaVerse(elemento: TestInstance, contarLoMontado: boolean): number {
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
    fin += rellenoDelContenido(padre, 'Top');
    if (seDesplaza(e)) {
      desplaza = true;
      // Lo que viene después de lo desplazable está fijo abajo.
      const debajo = hermanos.slice(aqui + 1).reduce(
        (suma, h) => suma + alto(h, width) + (contarLoMontado ? seMonta(h) : 0),
        0,
      );
      visible = height - debajo;
    }
  }
  return desplaza ? Math.max(0, Math.round(fin - visible)) : 0;
}

/** Lo que un elemento sube sobre el anterior: la barra se monta 28 puntos sobre lo desplazable. */
const seMonta = (e: TestInstance) => Math.max(0, -lados(estiloDe(e), 'margin', 'Top'));

/**
 * Cuántos puntos de ese elemento no se ven de ninguna manera, ni desplazando hasta el final: los
 * tapa lo que va pegado abajo (el pie, la barra) o se salen de la pantalla (spec 011, por un hallazgo
 * de la 010). Sirve también sin nada que se desplace y para lo que está en el propio pie.
 */
export function tapadoPor(elemento: TestInstance): number {
  const { width, height } = Dimensions.get('window');
  let fin = alto(elemento, anchoDe(elemento, width));
  /** Lo que hay debajo de él, y lo que de eso se monta sobre lo que tiene arriba. */
  let debajo = 0;
  let montado = 0;
  /** Lo que lo separa del final de lo desplazable. */
  let holgura: number | null = null;
  for (let e: TestInstance = elemento; e.parent && e !== screen.root; e = e.parent) {
    // Una ventana aparte tiene la pantalla entera.
    if (String(e.type) === 'Modal') break;
    const padre: TestInstance = e.parent;
    const s = estiloDe(padre);
    const hermanos = hijosDe(padre).filter(ocupa);
    const aqui = hermanos.indexOf(e);
    if (aqui < 0) continue;
    if (seDesplaza(e)) {
      holgura = debajo;
      debajo = 0;
    }
    if (!enFila(s)) {
      const hueco = n(s.rowGap ?? s.gap);
      const suman = (lista: TestInstance[]) =>
        lista.reduce((suma, h) => suma + alto(h, anchoDe(h, width), true) + hueco, 0);
      fin += suman(hermanos.slice(0, aqui));
      debajo += suman(hermanos.slice(aqui + 1));
      montado += hermanos.slice(aqui + 1).reduce((suma, h) => suma + seMonta(h), 0);
    }
    fin += lados(s, 'padding', 'Top') + lados(estiloDe(e), 'margin', 'Top');
    fin += rellenoDelContenido(padre, 'Top');
    debajo += lados(s, 'padding', 'Bottom') + lados(estiloDe(e), 'margin', 'Bottom');
    debajo += rellenoDelContenido(padre, 'Bottom');
  }
  const sobra = fin + debajo + montado - height;
  if (holgura === null) return Math.max(0, Math.round(sobra));
  // Lo que se desplaza se puede subir: solo queda tapado por lo que se monta sobre su final.
  return sobra <= 0 ? 0 : Math.max(0, Math.round(montado - holgura));
}

/**
 * Los puntos, contados desde el borde de abajo, que ocupa algo del pie o de una hoja: de dónde a
 * dónde. Sirve para saber qué hay bajo el dedo si se toca dos veces en el mismo sitio.
 */
export function desdeAbajo(elemento: TestInstance): { desde: number; hasta: number } {
  const { width } = Dimensions.get('window');
  const margenes = estiloDe(elemento);
  const suyo =
    alto(elemento, anchoDe(elemento, width)) -
    lados(margenes, 'margin', 'Top') -
    lados(margenes, 'margin', 'Bottom');
  let desde = lados(margenes, 'margin', 'Bottom');
  for (let e: TestInstance = elemento; e.parent && e !== screen.root; e = e.parent) {
    if (e.type === 'Modal') break;
    const s = estiloDe(e.parent);
    const hermanos = hijosDe(e.parent).filter(ocupa);
    const aqui = hermanos.indexOf(e);
    if (aqui < 0) continue;
    if (!enFila(s)) {
      for (const h of hermanos.slice(aqui + 1)) {
        desde += alto(h, anchoDe(h, width), true) + n(s.rowGap ?? s.gap);
      }
    }
    desde += lados(s, 'padding', 'Bottom');
    if (e !== elemento) desde += lados(estiloDe(e), 'margin', 'Bottom');
  }
  return { desde, hasta: desde + suyo };
}

/** Si ese elemento se mueve al desplazar la pantalla. */
export function vaEnLoQueSeDesplaza(elemento: TestInstance): boolean {
  for (let e: TestInstance | null = elemento; e; e = e.parent) if (seDesplaza(e)) return true;
  return false;
}

/**
 * Si algo que no se desplaza queda pegado abajo por más corto que sea lo de arriba, y no a media
 * pantalla (spec 013, CA-27): está a lo más a 40 puntos del borde (o de lo que tiene debajo, que llega
 * hasta `sobre`), y algo lo empuja hasta ahí (lo de
 * antes ocupa lo que sobra, o su caja se alinea al final).
 */
export function quedaPegadoAbajo(elemento: TestInstance, sobre = 0): boolean {
  if (vaEnLoQueSeDesplaza(elemento) || desdeAbajo(elemento).desde > sobre + 40) return false;
  // Lo que se desplaza llena lo que sobra, salvo que diga que no crece.
  const llena = (e: TestInstance) => {
    const { flex, flexGrow } = estiloDe(e);
    return n(flex) > 0 || n(flexGrow) > 0 || (seDesplaza(e) && flexGrow !== 0);
  };
  for (let e: TestInstance = elemento; e.parent && e !== screen.root; e = e.parent) {
    const suyo = estiloDe(e);
    const caja = estiloDe(e.parent);
    if (!ocupa(e)) {
      // Una capa que cubre todo no empuja nada: lo de adentro se tenía que alinear solo.
      return typeof suyo.bottom === 'number' && suyo.top === undefined;
    }
    if (enFila(caja)) continue;
    if (caja.justifyContent === 'flex-end' || suyo.marginTop === 'auto') return true;
    const hermanos = hijosDe(e.parent).filter(ocupa);
    if (hermanos.slice(0, hermanos.indexOf(e)).some(llena)) return true;
  }
  return false;
}

/**
 * Lo que ocupa desde el borde de arriba de `primero` hasta el de abajo de `ultimo`, si van en la misma
 * columna que se desplaza, y lo que se ve de ella: así se sabe si caben a la vez con el teclado.
 */
export function cabenJuntos(primero: TestInstance, ultimo: TestInstance) {
  const { width, height } = Dimensions.get('window');
  const hasta = (elemento: TestInstance) => {
    let fin = alto(elemento, anchoDe(elemento, width));
    let fijo = 0;
    for (let e: TestInstance = elemento; e.parent && e !== screen.root; e = e.parent) {
      const s = estiloDe(e.parent);
      const hermanos = hijosDe(e.parent).filter(ocupa);
      const aqui = hermanos.indexOf(e);
      if (aqui < 0) continue;
      if (seDesplaza(e)) {
        const otros = hermanos.filter((h) => h !== e);
        fijo = otros.reduce((suma, h) => suma + alto(h, width) + seMonta(h), 0);
        break;
      }
      if (!enFila(s)) {
        for (const h of hermanos.slice(0, aqui)) {
          fin += alto(h, anchoDe(h, width)) + n(s.rowGap ?? s.gap);
        }
      }
      fin += lados(s, 'padding', 'Top') + lados(estiloDe(e), 'margin', 'Top');
    }
    return { fin, fijo };
  };
  const [a, b] = [hasta(primero), hasta(ultimo)];
  const ocupan = b.fin - a.fin + alto(primero, anchoDe(primero, width));
  return { ocupan: Math.round(ocupan), seVen: Math.round(height - b.fijo) };
}
