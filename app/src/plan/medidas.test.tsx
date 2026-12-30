// CA-22 (spec 022): que entre en un celular. A 360 × 640 la tarjeta se ve con sus botones sin desplazar, y siguen
// los límites de siempre: tocables de 48, letra de 14 o más, contraste y nada tapado (docs/diseno 02m, 03h, 47 y
// 11h). Las alturas se calculan por lo bajo (`ventas/tests/alturas.ts`).
import { fireEvent } from 'expo-router/testing-library';
import { StyleSheet } from 'react-native';
import type { TestInstance } from 'test-renderer';

import { avanzar, error, MENSAJE, prepararCelular } from '../acceso/tests/apoyo';
import { AL_DIA, EN_GRACIA, EN_PRUEBA, RECIEN_BASICO, VENCIDA } from '../acceso/tests/plan';
import { elMartes } from '../acceso/tests/resumen';
import { cumpleLosLimites, tapados } from '../clientes/tests/pantallas-pagos';
import { medidasDeSiempre, medirDe } from '../clientes/tests/pantallas';
import { color, conAlfa, radio } from '../diseno';
import { cerrarApp } from '../productos/tests/catalogo';
import { seEscondeBajoLaBarra } from '../ventas/tests/alturas';
import { boton, HOY, HUEVO, pulsar, seLee } from '../ventas/tests/pantallas';
import { irA, LECHE, TIENDA_POR_KILO } from '../ventas/tests/ventas';
import { abrir, abrirVencida, enterarse, T, UN_AVISO } from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(HOY);
  servidor = prepararCelular();
  servidor.resumen = elMartes();
});
afterEach(async () => {
  medidasDeSiempre();
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const LISTA = [...TIENDA_POR_KILO, HUEVO];
const MEDIDAS = [
  [360, 640],
  [390, 844],
] as const;

describe.each(MEDIDAS)('la tarjeta a %i × %i', (ancho, alto) => {
  beforeEach(() => medirDe(ancho, alto));

  it.each(['/inicio', '/escanear'])('en %s, sus dos botones se ven sin desplazar', async (ruta) => {
    await abrirVencida(servidor, ruta, LISTA);
    await seLee(T.titulo, T.dueno);
    expect(seEscondeBajoLaBarra(await boton(T.verMiPlan))).toBe(0);
    expect(seEscondeBajoLaBarra(await boton(T.probar))).toBe(0);
    cumpleLosLimites();
  });

  it('también con el caso más alto: «Todavía no está activo.», y sin internet', async () => {
    await abrirVencida(servidor, '/inicio', LISTA);
    await pulsar(T.probar);
    await seLee(T.todaviaNo);
    expect(seEscondeBajoLaBarra(await boton(T.probar))).toBe(0);
    servidor.cortado = true;
    await enterarse();
    await seLee(T.conectate);
    expect(seEscondeBajoLaBarra(await boton(T.probar))).toBe(0);
    cumpleLosLimites();
  });

  it('a quien no es el dueño', async () => {
    servidor.esVendedor = true;
    await abrirVencida(servidor, '/inicio', LISTA);
    await seLee(T.noEsDueno);
    expect(seEscondeBajoLaBarra(await boton(T.probar))).toBe(0);
    cumpleLosLimites();
  });

  it.each([
    ['la prueba', EN_PRUEBA],
    ['la gracia', EN_GRACIA],
    ['el plan recién cambiado', RECIEN_BASICO],
  ])('el aviso de %s: se toca con el dedo, y la cuadrícula empieza a la vista', async (_, suscripcion) => {
    servidor.suscripcion = suscripcion;
    await abrir(servidor, '/inicio', LISTA);
    expect(seEscondeBajoLaBarra(await boton(UN_AVISO))).toBe(0);
    expect(seEscondeBajoLaBarra(await boton(/^Agregar Huevo/))).toBe(0);
    cumpleLosLimites();
  });

  it.each([
    ['en prueba', EN_PRUEBA],
    ['en «Solo ver»', VENCIDA],
    ['Básico', RECIEN_BASICO],
  ])('«Mi plan» %s: nada tapado ni chico', async (_, suscripcion) => {
    servidor.suscripcion = suscripcion;
    await abrir(servidor, '/mi-plan', LISTA);
    await seLee(T.incluye);
    expect(tapados(await boton(T.escribir))).toEqual([]);
    cumpleLosLimites();
  });

  it('«Mi plan» sin internet, y a quien no es el dueño', async () => {
    servidor.responder('ver_suscripcion', 'sin_conexion', error(403, 'solo_dueno', MENSAJE.soloDueno));
    await abrir(servidor, '/mi-plan', LISTA);
    await seLee(T.paraVer);
    cumpleLosLimites();
    await pulsar(T.probar);
    await seLee(MENSAJE.soloDueno);
    cumpleLosLimites();
  });

  it.each(['/productos', `/producto/${LECHE.id}`, '/producto/nuevo', '/fiados', '/gastos'])(
    'con lo de anotar apagado, %s',
    async (ruta) => {
      await abrirVencida(servidor, ruta, LISTA);
      await seLee(T.noSeAnota);
      cumpleLosLimites();
    },
  );
});

// 022, resultados.md, «Problemas», 4: el pie de 11h. Su `#fffdfb` no está en los tokens; la app pinta los pies de
// ese mismo dibujo (barra, 34 y 35) con `blanco`. No lleva línea de borde: son esquinas redondas y sombra.
describe.each([
  ['Producto nuevo', '/producto/nuevo'],
  ['Editar producto', `/editar/${LECHE.id}`],
])('11h · el pie de «%s» a 360 × 640', (titulo, ruta) => {
  beforeEach(() => medirDe(360, 640));

  const estiloDe = (e: TestInstance) =>
    (StyleSheet.flatten(e.props.style as never) ?? {}) as Record<string, unknown>;
  const contiene = (e: TestInstance, texto: string): boolean =>
    e.children.some((h) => (typeof h === 'string' ? h === texto : contiene(h, texto)));
  /** Lo que envuelve al botón sin llegar a los campos: el pie, sea una caja o varias. */
  async function elPie() {
    const cajas: TestInstance[] = [];
    let e = (await boton('Guardar producto')).parent;
    for (; e && !contiene(e, titulo); e = e.parent) cajas.push(e);
    return cajas;
  }
  const conFondo = (cajas: TestInstance[]) =>
    cajas.filter((e) => {
      const { backgroundColor, boxShadow, borderTopLeftRadius } = estiloDe(e);
      return backgroundColor ?? boxShadow ?? borderTopLeftRadius;
    });

  it('en «Solo ver» lleva el fondo, las esquinas y la sombra del dibujo, con la línea dentro', async () => {
    await abrirVencida(servidor, ruta, LISTA);
    await seLee(T.noSeAnota);
    const cajas = conFondo(await elPie());
    expect(cajas).toHaveLength(1);
    expect(contiene(cajas[0]!, T.noSeAnota)).toBe(true);
    expect(estiloDe(cajas[0]!)).toMatchObject({
      backgroundColor: color.blanco,
      borderTopLeftRadius: radio.boton,
      borderTopRightRadius: radio.boton,
      boxShadow: `0px -8px 24px ${conAlfa(color.tinta, 0.09)}`,
    });
    cumpleLosLimites();
  });

  it('con el plan al día no cambia; al vencer se pone y al activar se quita', async () => {
    const DE_SIEMPRE = { paddingTop: 8, paddingHorizontal: 20, paddingBottom: 20, gap: 12 };
    const alDia = async () => {
      const cajas = await elPie();
      expect(conFondo(cajas)).toEqual([]);
      expect(cajas.map(estiloDe)).toContainEqual(DE_SIEMPRE);
    };
    await abrir(servidor, ruta, LISTA);
    await alDia();
    servidor.vence(VENCIDA);
    await enterarse();
    expect(conFondo(await elPie())).toHaveLength(1);
    servidor.activan(AL_DIA);
    await enterarse();
    await alDia();
  });
});

it('dos toques seguidos en «Probar de nuevo» piden una vez', async () => {
  await abrirVencida(servidor, '/inicio', LISTA);
  await seLee(T.titulo);
  const antes = servidor.desdes().length;
  const soltar = servidor.retener('listar_productos');
  const probar = await boton(T.probar);
  await fireEvent.press(probar);
  await fireEvent.press(probar);
  soltar('normal');
  await avanzar(500);
  expect(servidor.desdes().length).toBe(antes + 1);
});
