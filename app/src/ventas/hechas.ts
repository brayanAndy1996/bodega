// Abrir y anular una venta ya hecha (spec 009; contrato/valores.md, «Al anular» y «En el
// celular»). Nada de lo que se trae se guarda. Ninguna de las dos funciones lanza.
import {
  anularVenta,
  type Cliente,
  type SesionAbierta,
  type VentaDetalle,
  verVenta,
} from '@mi-bodega/cliente';

import { direccionDelServidor } from '../conexion/direccion';
import { guardarClientes, guardarEnCatalogo, perderSesion } from '../productos/catalogo';
import {
  FIADO_NO_ENTRO,
  FIADO_SIGUE_EN_LA_COLA,
  NO_HACE_FALTA_ANULARLA,
  SIGUE_EN_LA_COLA,
} from './textos';
import {
  abrirVentas,
  enviarEsta,
  marcarAnulada,
  type NoAceptada,
  type PorEnviar,
  sesionDeVentas,
  verVentas,
} from './ventas';

/** `cerrada`: ya no hay sesión, o es otra. La pantalla a la vista va al ingreso. */
export type Abierta =
  | { estado: 'guardada'; venta: VentaDetalle }
  | { estado: 'por_enviar'; venta: PorEnviar }
  | { estado: 'no_aceptada'; venta: NoAceptada }
  | { estado: 'no_existe'; mensaje: string }
  | { estado: 'sin_conexion' }
  | { estado: 'cerrada' };

export type Anulada =
  /** `cliente`, solo en un fiado: como quedó su deuda. */
  | { estado: 'anulada'; venta: VentaDetalle; cliente?: Cliente }
  | { estado: 'ya_anulada' | 'fallo'; mensaje: string }
  | { estado: 'sin_conexion' }
  | { estado: 'cerrada' };

const IDENTIFICADOR = /^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$/;
/** La pantalla también la reconoce cuando `anular` la recibe del servidor. */
export const NO_EXISTE = 'Esa venta no está en tus cuentas.';

const suscritos = new Set<(id: string) => void>();

/** Avisa de cada venta que se sabe anulada, para que la lista no la siga mostrando como si valiera. */
export function suscribirAnuladas(avisar: (id: string) => void): () => void {
  suscritos.add(avisar);
  return () => {
    suscritos.delete(avisar);
  };
}

function yaNoVale(id: string) {
  marcarAnulada(id);
  suscritos.forEach((avisar) => avisar(id));
}

/** La que no ha entrado a las cuentas, si es una de esas. */
function enElCelular(
  id: string,
): Extract<Abierta, { estado: 'por_enviar' | 'no_aceptada' }> | null {
  const { porEnviar, noAceptadas } = verVentas();
  const rechazada = noAceptadas.find((venta) => venta.id === id);
  // Con ese identificador ya hay una en las cuentas: se ve y se anula la del servidor.
  if (rechazada?.enCuentas) return null;
  if (rechazada) return { estado: 'no_aceptada', venta: rechazada };
  const falta = porEnviar.find((venta) => venta.id === id);
  return falta ? { estado: 'por_enviar', venta: falta } : null;
}

/**
 * Si está en la cola, primero la envía: 3 segundos como máximo. Se llama con la sesión ya abierta.
 * `pedida` puede venir de un enlace: aquí solo se mira, nunca se anula.
 */
export async function abrirVenta(pedida: string): Promise<Abierta> {
  const id = pedida.toLowerCase();
  if (!IDENTIFICADOR.test(id)) return { estado: 'no_existe', mensaje: NO_EXISTE };
  const sesion = sesionDeVentas();
  if (!sesion) return { estado: 'cerrada' };
  // Recién abierta la app, todavía no se sabe qué hay en la cola.
  await abrirVentas(sesion);
  if (enElCelular(id)?.estado === 'por_enviar') await enviarEsta(id);
  if (sesionDeVentas() !== sesion) return { estado: 'cerrada' };
  const suya = enElCelular(id);
  if (suya) return suya;

  const resultado = await verVenta(direccionDelServidor(), sesion.token, id);
  if (sesionDeVentas() !== sesion) return { estado: 'cerrada' };
  if (resultado.estado === 'listo') {
    if (resultado.datos.anulada != null) yaNoVale(id);
    return { estado: 'guardada', venta: resultado.datos };
  }
  if (resultado.estado === 'rechazado' && resultado.codigo === 'sesion_cerrada') {
    void perderSesion(sesion.token, resultado);
    return { estado: 'cerrada' };
  }
  return resultado.estado === 'rechazado' && resultado.codigo === 'venta_no_existe'
    ? { estado: 'no_existe', mensaje: resultado.mensaje }
    : { estado: 'sin_conexion' };
}

/** Las que se están anulando, por sesión y venta: dos toques hacen un solo pedido. */
const enCurso = new Map<string, Promise<Anulada>>();

/**
 * Pide anularla, y al saberlo pone al día el stock, la deuda y «Última venta». Sin respuesta,
 * repetirla no la anula dos veces.
 */
export function anular(pedida: string): Promise<Anulada> {
  const id = pedida.toLowerCase();
  const sesion = sesionDeVentas();
  if (!sesion) return Promise.resolve({ estado: 'cerrada' });
  const cual = `${sesion.token} ${id}`;
  const anterior = enCurso.get(cual);
  if (anterior) return anterior;
  const anulando = pedirAnular(sesion, id).finally(() => enCurso.delete(cual));
  enCurso.set(cual, anulando);
  return anulando;
}

async function pedirAnular(sesion: SesionAbierta, id: string): Promise<Anulada> {
  // La pantalla no lo ofrece: el servidor todavía no la tiene.
  const suya = enElCelular(id);
  if (suya) {
    const [enLaCola, noAceptada] =
      suya.venta.pago.medio === 'fiado'
        ? [FIADO_SIGUE_EN_LA_COLA, FIADO_NO_ENTRO]
        : [SIGUE_EN_LA_COLA, NO_HACE_FALTA_ANULARLA];
    return { estado: 'fallo', mensaje: suya.estado === 'por_enviar' ? enLaCola : noAceptada };
  }
  const { token } = sesion;
  const resultado = await anularVenta(direccionDelServidor(), token, id, Date.now());
  if (sesionDeVentas() !== sesion) return { estado: 'cerrada' };
  if (resultado.estado === 'listo') {
    const { venta, productos, cliente } = resultado.datos;
    void guardarEnCatalogo(token, ...productos);
    // No espera a sus fiados por enviar: con uno trabado, se le cobraría lo que ya no debe.
    if (cliente) void guardarClientes(token, cliente);
    yaNoVale(id);
    return { estado: 'anulada', venta, ...(cliente ? { cliente } : {}) };
  }
  if (resultado.estado === 'sin_conexion') return resultado;
  const { codigo, mensaje } = resultado;
  if (codigo === 'sesion_cerrada') {
    void perderSesion(token, resultado);
    return { estado: 'cerrada' };
  }
  return { estado: codigo === 'venta_ya_anulada' ? 'ya_anulada' : 'fallo', mensaje };
}
