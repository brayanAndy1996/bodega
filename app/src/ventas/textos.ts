// Lo que dicen las pantallas de vender (spec 006: plan.md, «Pantallas», y valores.md).
import type { Motivo, Producto, VentaDetalle, VentaMarcada } from '@mi-bodega/cliente';

import {
  centimos,
  escribirCantidad,
  escribirSoles,
  loQueDebe,
  MONTO_MAXIMO,
  uno,
  type Centimos,
  type Saldo,
} from '../calculo';
import type { Entrega } from './entrega';
import type { Ventas } from './ventas';

/** Por qué no entró a la venta. */
export const AVISO_DE_TOPE = {
  tope_cantidad: 'Lo más que puedes vender de un producto es 9999.',
  tope_lineas: 'Esta venta ya está llena. Cóbrala y empieza otra.',
  tope_total: `Una venta llega hasta ${escribirSoles(MONTO_MAXIMO)}. Cóbrala y empieza otra.`,
  tope_peso: 'Con ese monto serían demasiados kilos. Revísalo.',
  en_cero: `Con ese peso saldría ${escribirSoles(centimos(0))}. Pesa un poco más, o véndelo por monto.`,
};

/** Bajo la línea de un producto que ahora se vende de la otra forma. */
export const cambioAForma = (forma: Producto['se_vende_por']) =>
  `Ahora se vende por ${forma}. Quítalo y agrégalo otra vez para cobrar.`;
/** Junto a «Cobrar»: el aviso de arriba puede no estar a la vista. */
export const quitaPorForma = ({ nombre, se_vende_por: forma }: Producto) =>
  `Para cobrar, quita ${nombre}: ahora se vende por ${forma}.`;

export const NADA_EN_LA_VENTA = 'Escanea o busca lo que se lleva tu cliente.';

export const cuantosProductos = (n: number) => `${n} ${n === 1 ? 'producto' : 'productos'}`;

// ---------------------------------------------------------------- lo que falta enviar (spec 007)

export const ILEGIBLE = 'Tu celular no pudo leer algunas ventas que faltaba enviar.';
export const TODAVIA_NO = 'Todavía no hay conexión. Prende los datos o acércate a un wifi.';

export const cuantasVentas = (n: number) => `${n} ${n === 1 ? 'venta' : 'ventas'}`;
export const faltanEnviar = (n: number) =>
  `${n === 1 ? 'Falta' : 'Faltan'} enviar ${cuantasVentas(n)}`;
/** Bajo `faltanEnviar`, en «Ventas por enviar». `salen`: las que no esperan a que alguien entre. */
export function dondeEstan(faltan: number, salen: number): string {
  const guardadas = 'Están guardadas en tu celular.';
  const solas = 'cuando hay internet y la app está abierta.';
  const alEntrar = 'cuando vuelvas a entrar.';
  if (salen === faltan) return `${guardadas} Se envían solas ${solas}`;
  if (salen === 0) {
    return faltan === 1
      ? `Está guardada en tu celular. Se enviará ${alEntrar}`
      : `${guardadas} Se enviarán ${alEntrar}`;
  }
  const otras = faltan - salen;
  const lasOtras = otras === 1 ? 'La otra se enviará' : `Las otras ${otras} se enviarán`;
  return `${guardadas} ${salen} ${salen === 1 ? 'se envía sola' : 'se envían solas'} ${solas} ${lasOtras} ${alEntrar}`;
}
export const noEntraron = (n: number, suma: Centimos) =>
  n === 1
    ? `1 venta de ${escribirSoles(suma)} no entró a tus cuentas`
    : `${n} ventas, ${escribirSoles(suma)}, no entraron a tus cuentas`;

export const tocaParaVer = (n: number) => `Toca para ${n === 1 ? 'verla' : 'verlas'}.`;

/** El aviso de stock de todo lo que se lleva, o `null`. Con el stock que se ve (RF-025). */
export function avisoDeStock(
  { stock, contado, se_vende_por: forma }: Pick<Producto, 'stock' | 'contado' | 'se_vende_por'>,
  lleva: number,
): string | null {
  if (!contado || lleva <= stock) return null;
  const falta = -stock;
  const dice =
    stock > 0
      ? `La app dice que ${stock === uno(forma) ? 'queda' : 'quedan'} ${escribirCantidad(stock, forma)}.`
      : stock === 0
        ? `La app dice que no queda ${forma === 'kilo' ? 'nada' : 'ninguno'}.`
        : `Ya ${falta === uno(forma) ? 'falta' : 'faltan'} registrar ${escribirCantidad(falta, forma)}.`;
  return `${dice} Puedes venderlo igual.`;
}

/** Un billete: «S/ 0.50», «S/ 20». */
export const escribirBillete = (monto: Centimos) => escribirSoles(monto).replace(/\.00$/, '');

/** El redondeo, que resta. */
export const escribirRedondeo = (monto: Centimos) => `−\u00a0${escribirSoles(monto)}`;

export const CERO_EN_EFECTIVO = `En efectivo quedaría en ${escribirSoles(centimos(0))}. Cobra con Yape o Plin, o agrega algo más.`;

// ---------------------------------------------------------------- la hora, en Lima (UTC − 5)

const DIA_MS = 24 * 60 * 60 * 1000;
export const MESES = [
  'enero', 'febrero', 'marzo', 'abril', 'mayo', 'junio', 'julio', 'agosto', 'septiembre',
  'octubre', 'noviembre', 'diciembre',
];

const enLima = (instante: number) => new Date(instante - 5 * 60 * 60 * 1000);
export const diaDeLima = (instante: number) =>
  Math.floor(enLima(instante).getTime() / DIA_MS);

/** «10:42 a. m.». */
export function escribirHora(instante: number): string {
  const fecha = enLima(instante);
  const h = fecha.getUTCHours();
  const minutos = String(fecha.getUTCMinutes()).padStart(2, '0');
  return `${h % 12 || 12}:${minutos}\u00a0${h < 12 ? 'a.\u00a0m.' : 'p.\u00a0m.'}`;
}

/** «6 de febrero». */
export const diaYMes = (fecha: Date) => `${fecha.getUTCDate()} de ${MESES[fecha.getUTCMonth()]}`;

/** «hoy, 10:42 a. m.», «ayer, …», «mañana, …» o «20 de diciembre, …». */
export function escribirCuando(instante: number): string {
  const dias = diaDeLima(instante) - diaDeLima(Date.now());
  const dia =
    dias === 0
      ? 'hoy'
      : dias === -1
        ? 'ayer'
        : dias === 1
          ? 'mañana'
          : diaYMes(enLima(instante));
  return `${dia}, ${escribirHora(instante)}`;
}

/** Dentro de una frase: «el 20 de diciembre, …»; «hoy, …» y «ayer, …» van igual. */
export const conArticulo = (cuando: string) => (/^\d/.test(cuando) ? `el ${cuando}` : cuando);

/** «24 de diciembre de 2026, 4:15 p. m.». */
export function escribirFechaEntera(instante: number): string {
  const fecha = enLima(instante);
  return `${diaYMes(fecha)} de ${fecha.getUTCFullYear()}, ${escribirHora(instante)}`;
}

export function saludo(instante: number): string {
  const h = enLima(instante).getUTCHours();
  if (h >= 5 && h < 12) return 'Buenos días';
  return h >= 12 && h < 19 ? 'Buenas tardes' : 'Buenas noches';
}

/** La pregunta por una venta a medias de hace rato. */
export function preguntaPor({ desde, productos, total }: NonNullable<Ventas['olvidada']>): string {
  const hace = diaDeLima(Date.now()) - diaDeLima(desde);
  const fecha = enLima(desde);
  const dia =
    hace === 0
      ? 'de hoy'
      : hace === 1
        ? 'de ayer'
        : `del ${diaYMes(fecha)}`;
  return `Quedó una venta a medias ${dia}, ${escribirHora(desde)}: ${cuantosProductos(productos)}, ${escribirSoles(total)}.`;
}

// ---------------------------------------------------------------- las ventas hechas (spec 009)

export const MEDIOS = {
  efectivo: 'Efectivo',
  yape_plin: 'Yape / Plin',
  tarjeta: 'Tarjeta',
  fiado: 'Fiado',
};

export const GUARDADA =
  'Guardada en tu celular. Se enviará sola cuando haya internet y la app esté abierta.';
export const RECHAZADA = 'El servidor no aceptó esta venta. Anótala aparte.';

export const SIGUE_EN_LA_COLA =
  'Esta venta todavía no llegó a internet. La podrás anular cuando llegue. Si ya devolviste el dinero, acuérdate de anularla: la verás en «Ventas».';
export const NO_HACE_FALTA_ANULARLA =
  'Esta venta no entró a tus cuentas y no hace falta anularla. Si devuelves el dinero, táchala de tu cuaderno.';

/** Los mismos, con un fiado: ahí nunca hay dinero que devolver (spec 011). */
export const FIADO_SIGUE_EN_LA_COLA =
  'Este fiado todavía no llegó a internet. Lo podrás anular cuando llegue.';
export const FIADO_NO_ENTRO =
  'Este fiado no entró a tus cuentas ni a su deuda. Táchalo de tu cuaderno.';
/** En lugar del mensaje de `venta_ya_anulada`. */
export const FIADO_YA_ANULADO =
  'Esta venta ya estaba anulada. Era un fiado: no devuelvas dinero.';

/**
 * «Hoy», «Ayer», «20 de diciembre» o, si es de otro año, «20 de diciembre de 2025». Los dos días van
 * como los escribe el servidor: «2026-12-22».
 */
export function nombreDelDia(dia: string, hoy: string): string {
  const fecha = new Date(dia);
  const hace = (Date.parse(hoy) - fecha.getTime()) / DIA_MS;
  if (hace === 0) return 'Hoy';
  if (hace === 1) return 'Ayer';
  const deEsteAnio = dia.slice(0, 4) === hoy.slice(0, 4);
  return deEsteAnio ? diaYMes(fecha) : `${diaYMes(fecha)} de ${fecha.getUTCFullYear()}`;
}

const comoIso = (instante: number) => enLima(instante).toISOString().slice(0, 10);

/** `nombreDelDia` de un instante, con el reloj del celular. */
export const diaDe = (instante: number) => nombreDelDia(comoIso(instante), comoIso(Date.now()));

type Cobrada = Pick<VentaDetalle, 'pago' | 'total'>;

/**
 * Qué hacer con el dinero al anular. Siempre es lo que se cobró, no el monto exacto. En un fiado no
 * se devuelve nada: dice cuánto baja la deuda, y de quién si se sabe.
 */
export function devuelve({ pago, total }: Cobrada, nombre?: string): string {
  const monto = escribirSoles(centimos(total));
  switch (pago.medio) {
    case 'efectivo':
      return `Devuelve ${monto} en efectivo.`;
    case 'yape_plin':
      return `Devuelve ${monto} con tu Yape o Plin. La app no lo hace sola.`;
    case 'tarjeta':
      return `Anula el cobro de ${monto} en tu máquina de tarjetas. La app no lo hace sola.`;
    case 'fiado':
      return `Se restan ${monto} ${nombre ? `de lo que debe ${nombre}` : 'de su deuda'}.`;
  }
}

/** Lo mismo, al abrir después una anulada. */
export function habiaQueDevolver({ pago, total }: Cobrada): string {
  const monto = escribirSoles(centimos(total));
  switch (pago.medio) {
    case 'efectivo':
      return `Había que devolver ${monto} en efectivo.`;
    case 'yape_plin':
      return `Había que devolver ${monto} con Yape o Plin.`;
    case 'tarjeta':
      return `Había que anular el cobro de ${monto} en la máquina de tarjetas.`;
    case 'fiado':
      return seRestaron(centimos(total));
  }
}

/** Un fiado ya anulado. Con el nombre, recién hecho. */
export const seRestaron = (total: Centimos, nombre?: string) =>
  `Se restaron ${escribirSoles(total)} ${nombre ? `de lo que debía ${nombre}` : 'de su deuda'}.`;

/** Debajo de `devuelve` y de `seRestaron`, siempre. */
export const NO_LE_DEVUELVAS = 'No le devuelvas dinero.';
export const YA_PAGO_UNA_PARTE =
  'Ya te pagó una parte: le quedará a favor para su próximo fiado.';

/** Lo que dice la pregunta de un fiado antes de `avisosAlPreguntar`. `deuda`: la que se ve. */
export const avisosDeUnFiado = (total: Centimos, deuda: Saldo | undefined): string[] => [
  NO_LE_DEVUELVAS,
  ...(deuda !== undefined && loQueDebe(deuda) < total ? [YA_PAGO_UNA_PARTE] : []),
];

const NOMBRES_A_LA_VISTA = 3;

/** Los productos a los que les pasa eso: cada nombre una vez, hasta tres, y cuántos más. */
function aQuienes({ lineas }: VentaDetalle, pasa: 'vuelve_y_se_conto' | 'no_vuelve') {
  const nombres = new Set(
    lineas.flatMap((l) => (l.modo !== 'otro' && l.al_anular === pasa ? [l.nombre] : [])),
  );
  const vistos = [...nombres].slice(0, NOMBRES_A_LA_VISTA);
  const faltan = nombres.size - vistos.length;
  const ultimo = faltan > 0 ? `${faltan} más` : vistos.pop();
  return {
    cuantos: nombres.size,
    nombres: vistos.length > 0 ? `${vistos.join(', ')} y ${ultimo}` : ultimo,
  };
}

function noVuelven(venta: VentaDetalle): string[] {
  const { cuantos, nombres } = aQuienes(venta, 'no_vuelve');
  if (cuantos === 0) return [];
  return [
    cuantos === 1
      ? `${nombres} no vuelve solo al stock. Cuéntalo después.`
      : `${nombres} no vuelven solos al stock. Cuéntalos después.`,
  ];
}

/** Lo que dice la pregunta después del dinero, en orden. */
export function avisosAlPreguntar(venta: VentaDetalle): string[] {
  const contados = aQuienes(venta, 'vuelve_y_se_conto');
  const vuelve = venta.lineas.some((l) => l.modo !== 'otro' && l.al_anular !== 'no_vuelve');
  // El detalle no trae el `hoy` del servidor: este aviso sale del reloj del celular.
  const dia = diaDe(venta.hora);
  return [
    ...(vuelve ? ['Los productos vuelven al stock.'] : []),
    ...(contados.cuantos > 0
      ? [
          `Se ${contados.cuantos === 1 ? 'contó' : 'contaron'} ${contados.nombres} después de esta venta. Cuando anules, revisa cuánto queda.`,
        ]
      : []),
    ...noVuelven(venta),
    ...(dia === 'Hoy'
      ? []
      : [`Se restará de lo que vendiste ${dia === 'Ayer' ? 'ayer' : `el ${dia}`}.`]),
    'No se puede deshacer. Si te equivocas, tendrás que vender otra vez.',
  ];
}

/** Lo que queda por revisar en una recién anulada. */
export function avisosAlTerminar(venta: VentaDetalle): string[] {
  const contados = aQuienes(venta, 'vuelve_y_se_conto');
  return [
    ...(contados.cuantos > 0
      ? [
          `Revisa cuánto queda de ${contados.nombres}: se ${contados.cuantos === 1 ? 'contó' : 'contaron'} después de esta venta.`,
        ]
      : []),
    ...noVuelven(venta),
  ];
}

// ---------------------------------------------------------------- las ventas por revisar (spec 014)

export const POR_REVISAR = 'Ventas por revisar';
/** En «Inicio», con alguna nueva. */
export const avisoPorRevisar = (nuevas: number) =>
  `${cuantasVentas(nuevas)} por revisar. ${tocaParaVer(nuevas)}`;
export const NUEVAS = 'Nuevas';
export const YA_LAS_REVISASTE = 'Ya las revisaste';
/** En «Ventas», bajo `POR_REVISAR`. */
export const cuantasNuevas = (nuevas: number) =>
  nuevas === 0 ? YA_LAS_REVISASTE : `${nuevas} ${nuevas === 1 ? 'nueva' : 'nuevas'}`;

/** El botón. Son todas las nuevas, no solo las que se ven. */
export const yaRevise = (nuevas: number) =>
  nuevas === 1 ? 'Ya la revisé' : `Ya revisé las ${nuevas}`;
export const GUARDANDO = 'Guardando…';
export const revisarSinRespuesta = (nuevas: number) =>
  `No hay conexión con el servidor. Toca «${yaRevise(nuevas)}» otra vez.`;

export const NINGUNA_POR_REVISAR = 'No hay ventas por revisar.';
export const SI_LLEGA_UNA = 'Si una llega tarde o con algo raro, la verás aquí.';
export const PARA_VER_MARCADAS = 'Para ver estas ventas necesitas internet.';
export const PUEDE_HABER_MAS =
  'Sin internet. Puede haber más ventas por revisar. Para marcarlas necesitas internet.';

type Venta = VentaMarcada['venta'];
const soles = (monto: number) => escribirSoles(centimos(monto));
const seCobro = ({ medio }: Venta) => (medio === 'fiado' ? 'Se fió' : 'Se cobró');
/** «1 producto más», si hay más de los que trae el motivo. */
const losDemas = (mas: number) => (mas > 0 ? [`${cuantosProductos(mas)} más`] : []);

/** «a», «a y b» o «a, b y c». */
const enumerar = (partes: string[]) =>
  partes.length < 2
    ? partes.join('')
    : `${partes.slice(0, -1).join(', ')} y ${partes.slice(-1).join('')}`;

/** Por qué hay que mirarla: un texto por motivo, en su orden. */
export const porQue = ({ venta, motivos }: VentaMarcada): string[] =>
  motivos.map((motivo) => explicar(motivo, venta));

function explicar(motivo: Motivo, venta: Venta): string {
  const { anulada } = venta;
  switch (motivo.motivo) {
    case 'tras_un_cierre': {
      const cierre = conArticulo(escribirCuando(motivo.cierre));
      const que = motivo.despues
        ? `Se hizo después de cerrarse la sesión de ese celular, que fue ${cierre}`
        : `Llegó de un celular al que le quitaste el acceso ${cierre} Según ese celular, se hizo antes.`;
      return anulada ? que : `${que} Si no la conoces, anúlala.`;
    }
    case 'hora_corregida':
      return `La hora de ese celular estaba mal: decía ${escribirFechaEntera(motivo.hora_celular)} La app puso ${conArticulo(escribirCuando(venta.hora))}`;
    case 'total_distinto': {
      const vale = soles(venta.total);
      const alAnular =
        venta.medio === 'fiado'
          ? ` Al anularla, se restaron ${vale} de su deuda.`
          : ` Al anularla, la app dijo devolver ${vale}.`;
      return `El celular dijo ${soles(motivo.declarado)} y la cuenta da ${vale}. En tus cuentas vale ${vale}.${anulada ? alAnular : ''}`;
    }
    case 'precio_distinto':
      return [
        ...motivo.productos.map(
          ({ nombre, se_vende_por: forma, cobrado, catalogo }) =>
            `${seCobro(venta)} ${nombre} a ${soles(cobrado)}${forma === 'kilo' ? ' el kilo' : ''} y en tu lista estaba a ${soles(catalogo)}.`,
        ),
        ...losDemas(motivo.mas).map((mas) => `Y ${mas}.`),
      ].join(' ');
    case 'forma_cambiada': {
      const uno = motivo.productos.length === 1 && motivo.mas === 0;
      return [
        ...motivo.productos.map(
          ({ nombre, se_vendio_por: forma }) =>
            `${nombre} se vendió por ${forma} cuando ya se vendía por ${forma === 'kilo' ? 'unidad' : 'kilo'}.`,
        ),
        ...losDemas(motivo.mas).map((mas) => `Y ${mas}.`),
        `${seCobro(venta)}, pero no se restó del stock. ${uno ? 'Cuéntalo' : 'Cuéntalos'}.`,
      ].join(' ');
    }
    case 'llego_tras_contar': {
      const cuanto = enumerar([
        ...motivo.productos.map(
          ({ nombre, se_vende_por: forma, cantidad }) =>
            `${escribirCantidad(cantidad, forma)} de ${nombre}`,
        ),
        ...losDemas(motivo.mas),
      ]);
      const queHacer = anulada
        ? 'Ya está anulada.'
        : 'Si al contar ya no estaban, corrige el stock.';
      return `Se hizo antes de que contaras y llegó después: restó ${cuanto}. ${queHacer}`;
    }
    case 'en_solo_ver':
      return `Se hizo cuando tu bodega ya estaba en «Solo ver».${anulada ? '' : ' Está en tus cuentas.'}`;
    default:
      return 'Revísala: la app no sabe decir por qué. Actualiza la app.';
  }
}

// ---------------------------------------------------------------- «Ingreso» y la bienvenida, con ventas en el celular

/** Lo que dice la tarjeta. Las no aceptadas van aparte, con el aviso de «Inicio». */
export function textoDeEntrega({ estado, faltan, alEntrar, entregadas }: Entrega): string {
  const salen = faltan - alEntrar;
  const solas = `${salen === 1 ? 'se enviará sola' : 'se enviarán solas'} cuando haya internet`;
  switch (estado) {
    case 'enviando': {
      const lasOtras =
        alEntrar === 1 ? 'Otra se enviará' : `Otras ${alEntrar} se enviarán`;
      return `Enviando ${cuantasVentas(salen)}… Deja la app abierta.${alEntrar > 0 ? ` ${lasOtras} cuando vuelvas a entrar.` : ''}`;
    }
    case 'listo':
      return entregadas === 1
        ? 'Listo. Se envió la venta que faltaba.'
        : `Listo. Se enviaron las ${entregadas} ventas que faltaban.`;
    case 'esperando':
      return alEntrar > 0
        ? `${faltanEnviar(faltan)}: ${salen} ${solas} y ${alEntrar}, cuando vuelvas a entrar. No borres la app.`
        : `${faltanEnviar(faltan)}. S${solas.slice(1)}. No borres la app.`;
    case 'al_entrar':
      return `${faltanEnviar(faltan)}. ${faltan === 1 ? 'Se enviará' : 'Se enviarán'} cuando vuelvas a entrar. No borres la app.`;
  }
}

// ---------------------------------------------------------------- una que ya estaba en las cuentas

/** En «Inicio», «Ajustes», «Ingreso» y la bienvenida, con `tocaParaVer`. */
export const yaEstabanEnCuentas = (n: number) =>
  `${cuantasVentas(n)} ya ${n === 1 ? 'estaba' : 'estaban'} en tus cuentas`;
export const YA_ESTABA =
  'Esta venta ya estaba en tus cuentas, con otros datos. Vale la de «Ventas»: mírala antes de anotar nada.';
export const YA_ESTABA_SIN_SESION =
  'Esta venta ya estaba en tus cuentas, con otros datos. No la anotes otra vez.';
export const VER_LA_QUE_VALE = 'Ver la que vale';
export const YA_LA_VI = 'Ya la vi';

// ---------------------------------------------------------------- las de otra bodega, con una sesión

export const VENTAS_DE_OTRA = 'Ventas de otra bodega';
export const porEnviarDeOtra = (n: number) => `${cuantasVentas(n)} por enviar`;
export const faltanDeOtra = (n: number) =>
  `En este celular ${n === 1 ? 'falta' : 'faltan'} enviar ${cuantasVentas(n)} de otra bodega. ${n === 1 ? 'Se enviará' : 'Se enviarán'} cuando alguien entre a ella. No borres la app.`;
