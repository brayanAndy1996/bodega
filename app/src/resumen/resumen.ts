// El resumen (spec 015; contrato/valores.md, «En el celular»). Lo comparten «Inicio» y «Resumen».
// Vive solo en memoria: lleva la ganancia, y se olvida con la sesión. Nada de aquí lanza.
import {
  type Resultado,
  type Resumen,
  type ResumenDueno,
  type SesionAbierta,
  verResumen,
  verResumenDueno,
} from '@mi-bodega/cliente';

import { esDueno } from '../acceso/rol';
import { direccionDelServidor } from '../conexion/direccion';
import { perderSesion } from '../productos/catalogo';
import { suscribirAnuladas } from '../ventas/hechas';
import { diaDeLima } from '../ventas/textos';
import {
  abrirVentas,
  envioEnCurso,
  sesionDeVentas,
  suscribirEntradas,
  suscribirVentas,
  verVentas,
} from '../ventas/ventas';

/** `ganancias` en `null`: no es el dueño. */
export type Cifras = {
  resumen: Resumen;
  ganancias: Omit<ResumenDueno, 'resumen'> | null;
};

export type ResumenVisto = {
  cifras: Cifras | null;
  /** Con `sin_conexion` pueden quedar las cifras de antes. */
  estado: 'cargando' | 'listo' | 'sin_conexion';
  /** Hay un pedido en camino. */
  pidiendo: boolean;
  /** Algo cambió desde el último pedido, o las cifras son de otro día: no se espera el minuto. */
  porPedir: boolean;
};

/** El de una sesión. Al cerrarla o cambiarla se olvida todo. */
type Abierto = {
  sesion: SesionAbierta;
  visto: ResumenVisto;
  /** Cuándo se pidió la última vez. */
  pedida: number | null;
  /** El día de Lima, según el celular, del último pedido: de ese son las cifras que se ven. */
  dia: number | null;
  enCurso: Promise<void> | null;
  /** Desde el último pedido entró una venta, un pago o una anulación. */
  cambio: boolean;
  /** El último pedido falló por falta de señal. */
  sinSenal: boolean;
  /** Lo dice su sesión, o el servidor con `solo_dueno`. */
  esVendedor: boolean;
  /** Las que ya se sabían anuladas: abrirlas otra vez no es un cambio. */
  anuladas: Set<string>;
};

const CADA_MS = 60_000;
const VACIO: ResumenVisto = { cifras: null, estado: 'cargando', pidiendo: false, porPedir: false };
const DE_OTRO_DIA: ResumenVisto = { ...VACIO, porPedir: true };

// Todo lo que llega tarde compara el suyo con este: si ya es otro, se descarta.
let abierto: Abierto | null = null;
const suscritos = new Set<() => void>();

const deOtroDia = ({ dia }: Abierto) => dia !== null && dia !== diaDeLima(Date.now());

export function verElResumen(): ResumenVisto {
  // Puede preguntarse antes de que llegue el aviso de que la sesión cambió.
  if (!abierto || abierto.sesion !== sesionDeVentas()) return VACIO;
  return abierto.visto.cifras && deOtroDia(abierto) ? DE_OTRO_DIA : abierto.visto;
}

export function suscribirResumen(avisar: () => void): () => void {
  suscritos.add(avisar);
  return () => {
    suscritos.delete(avisar);
  };
}

const avisarATodos = () => suscritos.forEach((avisar) => avisar());

function publicar(mio: Abierto, cambios: Partial<ResumenVisto> = {}) {
  if (mio !== abierto) return;
  const visto = { ...mio.visto, ...cambios, pidiendo: mio.enCurso !== null };
  visto.porPedir = mio.cambio && !visto.pidiendo;
  mio.visto = visto;
  avisarATodos();
}

suscribirVentas(() => {
  if (!abierto || abierto.sesion === sesionDeVentas()) return;
  abierto = null;
  avisarATodos();
});

function elDeAhora(): Abierto | null {
  const sesion = sesionDeVentas();
  if (!sesion) return null;
  if (abierto?.sesion !== sesion) {
    abierto = {
      sesion,
      visto: VACIO,
      pedida: null,
      dia: null,
      enCurso: null,
      cambio: false,
      sinSenal: false,
      esVendedor: !esDueno(sesion),
      anuladas: new Set(),
    };
  }
  return abierto;
}

/**
 * Al mostrar una pantalla que lo usa, al volver a la app y al volver la señal: una vez por minuto
 * como máximo, salvo que algo haya cambiado o que las cifras sean de otro día.
 */
export function mostrarResumen(): void {
  const mio = elDeAhora();
  if (!mio || mio.enCurso) return;
  const { pedida, cambio } = mio;
  // En valor absoluto: el reloj del celular puede retroceder.
  const reciente = pedida !== null && Math.abs(Date.now() - pedida) < CADA_MS;
  if (reciente && !cambio && !deOtroDia(mio)) return;
  pedir(mio);
}

/** Siempre pide, o deja el pedido que ya está en camino. */
export function refrescarResumen(): void {
  const mio = elDeAhora();
  if (mio && !mio.enCurso) pedir(mio);
}

/** Volvió la señal: si el último falló por eso, no se espera. */
export function volvioLaSenal(): void {
  if (abierto?.sinSenal) refrescarResumen();
  else mostrarResumen();
}

/** Lo llama quien cambia las cuentas sin avisar: los pagos. El pedido siguiente no espera. */
export function algoCambio(): void {
  const mio = elDeAhora();
  if (!mio) return;
  mio.cambio = true;
  publicar(mio);
}

suscribirEntradas(algoCambio);
suscribirAnuladas((id) => {
  const mio = elDeAhora();
  if (!mio || mio.anuladas.has(id)) return;
  mio.anuladas.add(id);
  algoCambio();
});

/** Antes de cada pedido. Las cifras de otro día se olvidan: no se muestran como de hoy. */
function anotarPedido(mio: Abierto) {
  if (deOtroDia(mio)) publicar(mio, { cifras: null, estado: 'cargando' });
  mio.pedida = Date.now();
  mio.dia = diaDeLima(mio.pedida);
}

function pedir(mio: Abierto): void {
  mio.enCurso = traer(mio).finally(() => {
    mio.enCurso = null;
    publicar(mio);
  });
  publicar(mio, mio.visto.cifras ? {} : { estado: 'cargando' });
}

async function traer(mio: Abierto): Promise<void> {
  anotarPedido(mio);
  // Si se está enviando, se espera a que termine: cincuenta ventas, un pedido.
  await abrirVentas(mio.sesion);
  if (mio !== abierto) return;
  if (verVentas().porEnviar.some((venta) => !venta.trabada)) await envioEnCurso();

  while (mio === abierto) {
    anotarPedido(mio);
    // Lo que cambie desde aquí puede no venir en esta respuesta.
    mio.cambio = false;
    const resultado = await pedirCifras(mio);
    if (mio !== abierto || !resultado) return;
    // Si el día cambió mientras llegaba, se pide otra vez.
    if (!deOtroDia(mio)) return recibir(mio, resultado);
  }
}

/** La ruta del dueño y, a quien no lo es, la de todos. `null`: la sesión ya es otra. */
async function pedirCifras(mio: Abierto): Promise<Resultado<Cifras> | null> {
  const url = direccionDelServidor();
  const { token } = mio.sesion;
  if (!mio.esVendedor) {
    const suyo = await verResumenDueno(url, token);
    if (mio !== abierto) return null;
    if (suyo.estado === 'listo') {
      const { resumen, ...ganancias } = suyo.datos;
      return { estado: 'listo', datos: { resumen, ganancias } };
    }
    if (suyo.estado !== 'rechazado' || suyo.codigo !== 'solo_dueno') return suyo;
    mio.esVendedor = true;
    // Ya no es el dueño: la ganancia se quita ahora, aunque falle el otro pedido.
    const { cifras } = mio.visto;
    if (cifras) publicar(mio, { cifras: { ...cifras, ganancias: null } });
  }
  const deTodos = await verResumen(url, token);
  return deTodos.estado === 'listo'
    ? { estado: 'listo', datos: { resumen: deTodos.datos, ganancias: null } }
    : deTodos;
}

function recibir(mio: Abierto, resultado: Resultado<Cifras>) {
  mio.sinSenal = resultado.estado === 'sin_conexion';
  if (resultado.estado === 'listo') {
    return publicar(mio, { cifras: resultado.datos, estado: 'listo' });
  }
  if (resultado.estado === 'rechazado' && resultado.codigo === 'sesion_cerrada') {
    publicar(mio, { cifras: null });
    void perderSesion(mio.sesion.token, resultado);
    return;
  }
  publicar(mio, { estado: 'sin_conexion' });
}
