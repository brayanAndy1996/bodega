// Lo que dicen las pantallas de clientes y fiados (spec 010, contrato/valores.md, «Textos»).
import { type Centimos, escribirSoles, loQueDebe, masFiados, type Saldo } from '../calculo';
import { diaDe, diaDeLima, escribirCuando, escribirHora } from '../ventas/textos';

// ---------------------------------------------------------------- debajo del nombre

/** En «Cobrar» y su hoja. */
export const yaDebe = (deuda: Saldo) =>
  loQueDebe(deuda) > 0 ? `Ya debe ${escribirSoles(loQueDebe(deuda))}` : 'Sin deuda';

/** El segundo renglón del elegido. */
export const conEstaDebera = (deuda: Saldo, total: Centimos) =>
  `Con esta deberá ${escribirSoles(loQueDebe(masFiados(deuda, [total])))}`;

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
export const cuandoFio = (deuda: Saldo, ultimaVez: number | null) =>
  loQueDebe(deuda) > 0 && ultimaVez !== null ? escribirUltimaVez(ultimaVez) : NO_DEBE_NADA;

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
