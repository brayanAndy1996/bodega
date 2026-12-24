// Lo que dicen las pantallas de clientes, fiados y pagos (specs 010 y 011, contrato/valores.md,
// «Textos»).
import type { MedioDeCobro, MovimientoDeCuenta } from '@mi-bodega/cliente';

import {
  aFavor,
  type Centimos,
  escribirSoles,
  loQueDebe,
  loQueVuelve,
  masFiados,
  type Saldo,
  vueltoDePago,
} from '../calculo';
import { diaDe, diaDeLima, escribirCuando, escribirHora } from '../ventas/textos';

// ---------------------------------------------------------------- debajo del nombre

export const TIENE_A_FAVOR = 'Tiene a favor';

/** En «Cobrar» y su hoja. */
export function yaDebe(deuda: Saldo): string {
  if (loQueDebe(deuda) > 0) return `Ya debe ${escribirSoles(loQueDebe(deuda))}`;
  return aFavor(deuda) > 0 ? `${TIENE_A_FAVOR} ${escribirSoles(aFavor(deuda))}` : 'Sin deuda';
}

/** El segundo renglón del elegido. */
export function conEstaDebera(deuda: Saldo, total: Centimos): string {
  const queda = masFiados(deuda, [total]);
  if (loQueDebe(queda) > 0) return `Con esta deberá ${escribirSoles(loQueDebe(queda))}`;
  return aFavor(queda) > 0
    ? `Le quedarán ${escribirSoles(aFavor(queda))} a favor`
    : 'Con esta queda en cero';
}

export const NO_DEBE_NADA = 'No debe nada';

/** «Última vez: hoy», «Hace 5 días», «Última vez: 20 de octubre». */
export function escribirUltimaVez(instante: number): string {
  const hace = diaDeLima(Date.now()) - diaDeLima(instante);
  // Con el reloj del celular atrasado puede salir en el futuro: es de recién.
  if (hace <= 0) return 'Última vez: hoy';
  if (hace === 1) return 'Última vez: ayer';
  return hace <= 30 ? `Hace ${hace} días` : `Última vez: ${diaDe(instante)}`;
}

/** En «Fiados». */
export function cuandoFio(deuda: Saldo, ultimaVez: number | null): string {
  if (aFavor(deuda) > 0) return TIENE_A_FAVOR;
  return loQueDebe(deuda) > 0 && ultimaVez !== null ? escribirUltimaVez(ultimaVez) : NO_DEBE_NADA;
}

/** Lo que suma ese renglón si otro tiene el mismo nombre (`conElMismoNombre`). */
export const paraDistinguir = (celular: string | null) =>
  celular ? ` · cel. termina en ${celular.slice(-3)}` : ' · sin celular';

/** «987 654 321». */
export const escribirCelular = (celular: string) => celular.replace(/(\d{3})(?=\d)/g, '$1 ');

// ---------------------------------------------------------------- al fiar

export const A_QUIEN = '¿A quién le fías?';
export const ELIGE_A_QUIEN = 'Elige a quién le fías';
export const fiarA = (total: Centimos, nombre: string) =>
  `Fiar ${escribirSoles(total)} a ${nombre}`;
export const BUSCAR_OTRO = 'Buscar otro cliente';
export const BUSCAR_CLIENTE = 'Buscar cliente';
export const CLIENTE_NUEVO = 'Cliente nuevo';
export const SIN_CLIENTES_AL_FIAR = 'Todavía no tienes clientes. Agrega al primero.';
/** `lista`: de cuándo es, si se sabe. */
export const deudasDe = (lista: number | null) =>
  lista === null ? 'Sin internet.' : `Sin internet. Deudas de ${escribirCuando(lista)}`;
export const NECESITA_INTERNET = 'Necesita internet';
export const PRIMERO_CON_INTERNET =
  'Para agregar a tu primer cliente necesitas internet. Hoy cobra de otra forma.';
export const TRAYENDO_CLIENTES = 'Trayendo a tus clientes…';
export const noEncuentro = (texto: string) => `No encuentro a «${texto.trim()}».`;
export const AGREGAR_NUEVO = 'Agregar cliente nuevo';

/** «Venta lista». */
export const leFiasteA = (nombre: string) => `Le fiaste a ${nombre}`;
export const AHORA_DEBE = 'Ahora debe';
export const YA_NO_TE_DEBE = 'Ya no te debe nada';

/** Después de fiar, de pagar o de anular. En una fila, `AHORA_DEBE` va aparte de su monto. */
export function comoQuedo(deuda: Saldo): string {
  if (loQueDebe(deuda) > 0) return `${AHORA_DEBE} ${escribirSoles(loQueDebe(deuda))}`;
  return aFavor(deuda) > 0 ? `Tiene ${escribirSoles(aFavor(deuda))} a favor` : YA_NO_TE_DEBE;
}

/** «Venta» y «Ventas por enviar»; sin el nombre, si no se sabe. */
export const fiadoA = (nombre: string | undefined) => (nombre ? `Fiado a ${nombre}` : 'Fiado');
/** «Venta», sobre el total. */
export const FIASTE = 'Fiaste';

// ---------------------------------------------------------------- guardar un cliente

export const AVISO_DE_CLIENTE = {
  nombreVacio: 'Escribe el nombre del cliente.',
  /** El del servidor. */
  nombreInvalido: 'Escribe el nombre del cliente con letras o números, 40 como máximo.',
  celular: 'Escribe un celular de 9 números que empiece en 9, o déjalo vacío.',
  sinRespuesta:
    'No hay conexión con el servidor. Toca «Guardar cliente» otra vez: no se crea dos veces.',
  sinRespuestaAlCorregir:
    'No hay conexión con el servidor. Toca «Guardar cambios» otra vez.',
  sinInternet: 'Necesitas internet para guardar un cliente.',
};

export const CORREGIR_CLIENTE = 'Corregir cliente';
export const COMO_SE_LLAMA = '¿Cómo se llama?';
export const AYUDA_NOMBRE = 'Como tú le dices: Sra. Carmen, Don Julio del 302.';
export const CELULAR_OPCIONAL = 'Celular (opcional)';
export const AYUDA_CELULAR = 'Solo si te lo dio.';
export const GUARDAR_CLIENTE = 'Guardar cliente';
export const GUARDAR_CAMBIOS = 'Guardar cambios';
export const GUARDANDO = 'Guardando…';

/** Otro ya tiene ese nombre o ese celular (`parecidoA`). */
export const yaLoTiene = (por: 'nombre' | 'celular', nombre: string) =>
  por === 'nombre'
    ? `Ya tienes a «${nombre}». Si es otra persona, escribe algo que la distinga, como «${nombre} del 302».`
    : `Ese celular ya es de «${nombre}». Si es otra persona, déjalo vacío.`;

/** El botón de ese aviso: desde «Cobrar», o desde otro lado. */
export const elegirA = (nombre: string) => `Elegir a ${nombre}`;
export const VER_SU_CUENTA = 'Ver su cuenta';

// ---------------------------------------------------------------- «Fiados» y «Cuenta»

export const FIADOS = 'Fiados';
export const CLIENTES = 'Clientes';
export const AL_DIA = 'Al día';
export const AGREGAR_CLIENTE = 'Agregar cliente';
export const CUENTA = 'Cuenta';
export const MOVIMIENTOS = 'Movimientos';
export const corregirA = (nombre: string) => `Corregir a ${nombre}`;
export const VER_MIS_FIADOS = 'Ver mis fiados';
export const NO_MAS = 'No se pudieron traer más. Toca para probar otra vez.';
export const TE_DEBEN = 'Te deben en total';
export const cuantosTeDeben = (n: number) =>
  n === 0 ? 'Nadie te debe.' : n === 1 ? '1 cliente te debe' : `${n} clientes te deben`;

export const fiadosPorEnviar = (n: number, suma: Centimos) =>
  n === 1
    ? `Falta enviar 1 fiado de ${escribirSoles(suma)}. Ya está en esta suma.`
    : `Faltan enviar ${n} fiados, ${escribirSoles(suma)}. Ya están en esta suma.`;

export const SIN_CLIENTES =
  'Todavía no tienes clientes. Cuando le fíes a alguien, lo verás aquí.';
export const SIN_LISTA = 'Para ver tus fiados necesitas internet la primera vez.';

export const TE_DEBE = 'Te debe';
export const NO_TE_DEBE = 'No te debe nada.';
export const SE_LLEVO_FIADO = 'Se llevó fiado';
export const POR_ENVIAR = 'Por enviar';
/** «Hoy, 10:42 a. m.». */
export const cuandoFue = (instante: number) => `${diaDe(instante)}, ${escribirHora(instante)}`;
export const CUENTA_SIN_INTERNET = 'Para ver sus movimientos necesitas internet.';
export const SIN_MOVIMIENTOS = 'Todavía no le has fiado.';
export const NO_EXISTE = 'Ese cliente no está en tu bodega.';

/** Debajo de `TIENE_A_FAVOR` y su monto. */
export const SE_DESCUENTA_SOLO = 'Se descuenta solo en su próximo fiado.';
export const sinConfirmar = (monto: Centimos) =>
  `No sabemos si se anotó el pago de ${escribirSoles(monto)}. Toca para terminar.`;

/** El monto de un pago lleva delante el signo de `escribirRedondeo`. */
export const pagoCon = (medio: MedioDeCobro) =>
  ({
    efectivo: 'Pagó en efectivo',
    yape_plin: 'Pagó con Yape\u00a0o\u00a0Plin',
    tarjeta: 'Pagó con tarjeta',
  })[medio];
export const masRedondeo = (redondeo: Centimos) =>
  `más ${escribirSoles(redondeo)} de redondeo`;
/** En lugar de la hora. */
export const ANULADO = 'Anulado';
/** Para el lector de pantalla. */
export const anuladoDe = (tipo: MovimientoDeCuenta['tipo'], monto: Centimos) =>
  `${tipo === 'pago' ? 'Pago' : 'Fiado'} anulado, ${escribirSoles(monto)}`;

// ---------------------------------------------------------------- «Registrar pago»

export const REGISTRAR_PAGO = 'Registrar pago';
export const COMO_TE_PAGA = '¿Cómo te paga?';
export const CUANTO_TE_PAGA = '¿Cuánto te paga?';
/** `monto`: el de `paraQuedarEnCero`. */
export const todo = (monto: Centimos) => `Todo: ${escribirSoles(monto)}`;
export const O_UNA_PARTE = 'o escribe una parte';
export const REDONDEO = 'Redondeo';
/** Con el monto al lado. Los dos cuentan lo que falta enviar. */
export const QUEDARA_DEBIENDO = 'Quedará debiendo';
export const QUEDARA_EN_CERO = 'Quedará en cero';

/** El botón. */
export const ELIGE_CUANTO = 'Elige cuánto te paga';
export const anotarPagoDe = (monto: Centimos) => `Anotar pago de ${escribirSoles(monto)}`;
export const ANOTANDO = 'Anotando…';

/** Los que llevan la deuda usan la guardada: contra ella se paga. */
export const AVISO_DE_PAGO = {
  /** El de `pago_invalido`. */
  centimosSueltos:
    'Escribe cuánto te pagó. En efectivo, sin céntimos sueltos: S/\u00a08.50, no S/\u00a08.57.',
  /** Escribió más de lo que debe, en efectivo. */
  deMasEnEfectivo: (deuda: Saldo, entrega: Centimos) =>
    `Debe ${escribirSoles(loQueDebe(deuda))}. Si te dio ${escribirSoles(entrega)}, dale ${escribirSoles(vueltoDePago(deuda, entrega))} de vuelto y toca «Todo».`,
  deMas: (deuda: Saldo) =>
    `Debe ${escribirSoles(loQueDebe(deuda))}. No puedes anotar más que eso.`,
  /** Debe menos de 10 céntimos. */
  noHayMonedas: (deuda: Saldo) =>
    `En efectivo no se puede cobrar ${escribirSoles(loQueDebe(deuda))}. Usa Yape / Plin o tarjeta, o súmalo a su próximo fiado.`,
  /** `falta`: la suma de sus fiados por enviar. */
  faltaEnviar: (falta: Centimos, deuda: Saldo) =>
    `Falta enviar ${escribirSoles(falta)} que se llevó. Por ahora puedes anotar hasta ${escribirSoles(loQueDebe(deuda))}.`,
  faltaEnviarTodo:
    'Lo que se llevó todavía no llegó a internet. Podrás anotar su pago cuando llegue.',
  sinRespuesta:
    'No hay conexión con el servidor. Toca el botón otra vez: no se anota dos veces.',
  /** Al abrir, mientras salen sus fiados por enviar. */
  enviando: 'Enviando lo que se llevó…',
  sinInternet: 'Necesitas internet para anotar un pago.',
  /** Se repitió, y mientras tanto lo anularon. */
  yaAnulado: 'Este pago ya se había anotado, y después se anuló.',
};

/** Al terminar. El nombre va en negrita y el monto, en grande. */
export const PAGO_ANOTADO = 'Pago anotado';
export const TE_PAGO = 'te pagó';
/** También en la hoja, con cuándo: «En efectivo · ayer, 6:15 p. m.». */
export const enMedio = (medio: MedioDeCobro) =>
  ({ efectivo: 'En efectivo', yape_plin: 'Con Yape o Plin', tarjeta: 'Con tarjeta' })[medio];

// ---------------------------------------------------------------- la hoja «Pago»

export const PAGO = 'Pago';
export const ANULAR_PAGO = 'Anular pago';
export const ANULAR_ESTE_PAGO = '¿Anular este pago?';
export const vuelven = (pago: MovimientoDeCuenta) =>
  `Vuelven ${escribirSoles(loQueVuelve(pago))} a su deuda.`;
export const SOLO_SI_SE_ANOTO_MAL = 'Hazlo solo si se anotó mal. No se puede deshacer.';
export const anuladoCuando = (instante: number) => `Anulado ${escribirCuando(instante)}`;
/** El aviso verde de «Cuenta». */
export const pagoAnulado = (deuda: Saldo) => `Pago anulado. ${comoQuedo(deuda)}.`;

export const AVISO_AL_ANULAR_PAGO = {
  sinRespuesta:
    'No hay conexión con el servidor. Toca «Sí, anular» otra vez: no se anula dos veces.',
  sinInternet: 'Necesitas internet para anular.',
  /** El mensaje de `solo_dueno` habla de ver, no de anular. */
  soloDueno: 'Solo el dueño puede anular un pago.',
};
