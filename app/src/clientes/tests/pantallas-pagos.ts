// Apoyo de las pruebas de las pantallas de pagar, de anular un fiado y del saldo a favor (spec 011).
// No es una prueba. Quien lo use declara los `jest.mock` de `expo-secure-store` y `expo-crypto`, y
// usa relojes simulados. Todos los nombres y montos son inventados.
//
// Nombres para el lector de pantalla que estas pruebas dan por hechos, además de los textos de
// `valores.md`:
// - La casilla del monto se llama «o escribe una parte». «Todo: S/ 29.50» se dice elegido
//   (`selected` o `checked`), igual que cada medio.
// - Un pago de «Cuenta» se oye «Pagó en efectivo, cuándo, cuánto»; lo anulado, «Pago anulado, S/ 10.00»
//   y «Fiado anulado, S/ 17.00», como en docs/diseno 15c.
// - La «X» de la hoja «Pago» es «Cerrar», como en las otras.
// - La nota del pago sin confirmar es un botón o enlace y se oye como se lee.
import type { Cliente } from '@mi-bodega/cliente';
import { screen, waitFor } from 'expo-router/testing-library';
import { ScrollView } from 'react-native';
import type { TestInstance } from 'test-renderer';

import {
  aLaVista,
  avanzar,
  conEspacioComun,
  escribir,
  type instalarServidor,
  letrasChicas,
  montosQueSeCortan,
  nombresTocables,
  tocablesChicos,
} from '../../acceso/tests/apoyo';
import { contrasteBajo } from '../../productos/tests/pantallas';
import { nombreLeido, textos, tocablesDeEncima } from '../../productos/tests/stock';
import { cabenJuntos, desdeAbajo, seEscondePor, tapadoPor } from '../../ventas/tests/alturas';
import { boton, HOY, leido, pulsar, seLee } from '../../ventas/tests/pantallas';
import { CARMEN, JULIO } from './clientes';
import { abrirEn, horasQueSeCortan } from './pantallas';

type Servidor = ReturnType<typeof instalarServidor>;

/** contrato/valores.md, «Textos», letra por letra. */
export const TEXTO_011 = {
  // «Registrar pago»
  elige: 'Elige cuánto te paga',
  parte: 'o escribe una parte',
  enCero: 'Quedará en cero',
  noAlcanza:
    'En efectivo no se puede cobrar S/ 0.07. Usa Yape / Plin o tarjeta, o súmalo a su próximo fiado.',
  faltaParte: 'Falta enviar S/ 17.00 que se llevó. Por ahora puedes anotar hasta S/ 12.50.',
  faltaTodo: 'Lo que se llevó todavía no llegó a internet. Podrás anotar su pago cuando llegue.',
  anotando: 'Anotando…',
  sinRespuesta: 'No hay conexión con el servidor. Toca el botón otra vez: no se anota dos veces.',
  paraAnotar: 'Necesitas internet para anotar un pago.',
  yaAnulado: 'Este pago ya se había anotado, y después se anuló.',
  yaNoDebe: 'Ya no te debe nada',
  // «Cuenta» y la hoja «Pago»
  aFavor: 'Se descuenta solo en su próximo fiado.',
  enDuda: 'No sabemos si se anotó el pago de S/ 10.00. Toca para terminar.',
  pregunta: '¿Anular este pago?',
  soloSi: 'Hazlo solo si se anotó mal. No se puede deshacer.',
  sinRespuestaAlAnular:
    'No hay conexión con el servidor. Toca «Sí, anular» otra vez: no se anula dos veces.',
  paraAnular: 'Necesitas internet para anular.',
  soloDueno: 'Solo el dueño puede anular un pago.',
  // Al anular una venta fiada
  noDevuelvas: 'No le devuelvas dinero.',
  yaPagoParte: 'Ya te pagó una parte: le quedará a favor para su próximo fiado.',
  yaEstabaAnulada: 'Esta venta ya estaba anulada. Era un fiado: no devuelvas dinero.',
  enLaCola: 'Este fiado todavía no llegó a internet. Lo podrás anular cuando llegue.',
  noAceptado: 'Este fiado no entró a tus cuentas ni a su deuda. Táchalo de tu cuaderno.',
};

/** Las 6:15 p. m. del 21 de diciembre en Lima. */
export const AYER_6_15 = Date.parse('2026-12-21T23:15:00Z');
/** Las 9:30 a. m. del 18. */
export const EL_18 = Date.parse('2026-12-18T14:30:00Z');

// ---------------------------------------------------------------- «Registrar pago»

export const rutaPagar = ({ id }: { id: string }) => `/pagar/${id}`;
export const TODO = /^Todo: S\//;
export const ANOTAR = /^Anotar pago de S\//;
export const anotarDe = (soles: string) => `Anotar pago de S/ ${soles}`;
/** El botón de abajo, diga lo que diga. */
export const botonDePago = () => boton(/^(Elige cuánto te paga|Anotar pago de S\/.*|Anotando…)$/);

/** Con esa deuda en el servidor, en «Registrar pago» y sin nada elegido. */
export async function pagando(servidor: Servidor, deuda: number, cliente: Cliente = CARMEN) {
  servidor.clientes = [{ ...cliente, deuda }, ...(cliente === JULIO ? [] : [JULIO])];
  const app = await abrirEn(servidor, rutaPagar(cliente));
  await seLee('¿Cuánto te paga?');
  await botonDePago();
  return app;
}

export async function escribirMonto(texto: string) {
  await escribir(TEXTO_011.parte, texto);
  await avanzar(100);
}

/** Los pagos que valen o valieron, como quedaron en el servidor. */
export const pagosEn = (servidor: Servidor, { id }: { id: string }) =>
  servidor.cuentas(id).filter((m) => m.tipo === 'pago').map((m) => [m.medio, m.cambio]);

// ---------------------------------------------------------------- «Cuenta»

/**
 * Don Julio debía 8.57: pagó 8.50 en efectivo ayer, con 0.07 de redondeo, y no debe nada. Devuelve el
 * pago.
 */
export function julioPagoTodo(servidor: Servidor): string {
  servidor.clientes = [{ ...JULIO, deuda: 0, ultima_vez: null }];
  servidor.otroCelularFia(JULIO.id, 857, EL_18);
  return servidor.otroCelularPaga(JULIO.id, 850, 'efectivo', AYER_6_15);
}

/** A Carmen le fiaron 22.50 el 18, pagó 10.00 ayer y se llevó 17.00 hoy: debe 29.50. */
export function carmenPagoUnaParte(servidor: Servidor) {
  servidor.clientes = [{ ...CARMEN, deuda: 0, ultima_vez: null }];
  servidor.otroCelularFia(CARMEN.id, 2250, EL_18);
  const pago = servidor.otroCelularPaga(CARMEN.id, 1000, 'efectivo', AYER_6_15);
  const venta = servidor.otroCelularFia(CARMEN.id, 1700, HOY);
  return { pago, venta };
}

/** En su cuenta, con la hoja del pago abierta. */
export async function enElPago(servidor: Servidor, cliente: Cliente = JULIO) {
  const app = await abrirEn(servidor, `/cuenta/${cliente.id}`);
  await pulsar(/^Pagó en efectivo/);
  await boton('Cerrar');
  return app;
}

// ---------------------------------------------------------------- un fiado no se devuelve en dinero

const NOMBRES_DE = ['accessibilityLabel', 'accessibilityHint', 'aria-label'];

/** Lo que se lee o se oye en la pantalla y pide devolver dinero. «No le devuelvas dinero» no. */
export const pideDevolver = (): string[] =>
  [
    leido(),
    ...aLaVista().flatMap((e) =>
      NOMBRES_DE.map((clave) => e.props[clave] as unknown).filter((v) => typeof v === 'string'),
    ),
  ].filter((texto) => /devuelve|devolver|devolviste|si devuelves|anula el cobro/i.test(texto));

// ---------------------------------------------------------------- medidas

/** Lo que se toca y lo que se lee en la pantalla de encima y no se llega a ver, y cuánto le falta. */
export function tapados(...elementos: TestInstance[]): string[] {
  return (elementos.length ? elementos : tocablesDeEncima())
    .map((e) => `${conEspacioComun(nombreLeido(e))}: ${tapadoPor(e)}`)
    .filter((sobra) => !sobra.endsWith(': 0'));
}

/** «8.57» suelto o «S/» lejos de su cifra: un monto que se partiría en dos renglones. */
const cortados = () => textos().filter((texto) => /S\/ ?$/.test(texto) && texto.length > 3);

/** Los límites de siempre: 48, letra 14, contraste 4.5, nombres, montos y horas enteros, y nada tapado. */
export function cumpleLosLimites() {
  const nombres = nombresTocables();
  expect(nombres.length).toBeGreaterThan(0);
  expect({
    sinNombre: nombres.filter((nombre) => !nombre),
    chicos: tocablesChicos(),
    letras: letrasChicas(),
    contraste: contrasteBajo(),
    montos: [...montosQueSeCortan(), ...cortados()],
    horas: horasQueSeCortan(),
    tapados: tapados(),
  }).toEqual({
    sinNombre: [], chicos: [], letras: [], contraste: [], montos: [], horas: [], tapados: [],
  });
}

/** Lo que está bajo el dedo a esa distancia del borde de abajo. */
export const enEsePunto = (altura: number) =>
  tocablesDeEncima().filter((e) => {
    const { desde, hasta } = desdeAbajo(e);
    return e.props.accessible !== false && nombreLeido(e) && desde <= altura && altura <= hasta;
  });
export const elMedioDe = (elemento: TestInstance) => {
  const { desde, hasta } = desdeAbajo(elemento);
  return (desde + hasta) / 2;
};

/** Anota si la pantalla se desplazó sola. Se llama antes de abrir la app. */
export function seDesplazo() {
  const espias = (['scrollToEnd', 'scrollTo'] as const).map((como) =>
    jest.spyOn(ScrollView.prototype, como).mockImplementation(() => {}),
  );
  return () => espias.some((espia) => espia.mock.calls.length > 0);
}

/**
 * Con el teclado abierto: o se ven sin desplazar, o la pantalla baja sola y caben a la vez. Devuelve
 * lo que no se ve.
 */
export function noSeVenJuntos(bajo: () => boolean, ...elementos: TestInstance[]): string[] {
  const escondidos = elementos.filter((e) => seEscondePor(e) > 0);
  if (escondidos.length === 0) return tapados(...elementos);
  if (!bajo()) return [`No bajó sola, y no se ve: ${escondidos.map(nombreLeido).join(', ')}`];
  const { ocupan, seVen } = cabenJuntos(elementos[0]!, elementos.at(-1)!);
  return ocupan <= seVen ? [] : [`Ocupan ${ocupan} y se ven ${seVen}`];
}

/** Espera a que ese texto esté, y lo entrega para medirlo. */
export const elTexto = (texto: string | RegExp) => waitFor(() => screen.getByText(texto));
