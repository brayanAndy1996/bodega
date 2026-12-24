// Los clientes de la bodega con la deuda que se ve (spec 010, contrato/valores.md).
import type { Cliente } from '@mi-bodega/cliente';
import { useMemo, useSyncExternalStore } from 'react';

import { type Centimos, loQueTeDeben, masFiados, saldo, type Saldo } from '../calculo';
import { suscribirCatalogo, verCatalogo } from '../productos/catalogo';
import { type PorEnviar, suscribirVentas, verVentas } from '../ventas/ventas';

/** `deuda` y `ultimaVez` ya cuentan lo que falta enviar. */
export type ClienteQueSeVe = {
  id: string;
  nombre: string;
  celular: string | null;
  deuda: Saldo;
  /** La que sabe el servidor: contra ella se paga. */
  deudaGuardada: Saldo;
  ultimaVez: number | null;
  edicion: number;
  /** Sus fiados que faltan enviar, del más antiguo al más nuevo. */
  porEnviar: PorEnviar[];
};

// El mismo objeto mientras no cambie: con miles de clientes, buscar y ordenar no parten de cero.
const vistos = new WeakMap<Cliente, ClienteQueSeVe>();

function comoSeVe(cliente: Cliente): ClienteQueSeVe {
  let visto = vistos.get(cliente);
  if (!visto) {
    const { id, nombre, celular, deuda, ultima_vez, edicion } = cliente;
    visto = {
      id,
      nombre,
      celular: celular ?? null,
      deuda: saldo(deuda),
      deudaGuardada: saldo(deuda),
      ultimaVez: ultima_vez ?? null,
      edicion,
      porEnviar: [],
    };
    vistos.set(cliente, visto);
  }
  return visto;
}

/** Suma a cada uno sus fiados por enviar. Los no aceptados no están en `porEnviar`. */
function conLoFiado(clientes: Cliente[], porEnviar: PorEnviar[]): ClienteQueSeVe[] {
  const fiados = new Map<string, PorEnviar[]>();
  for (const venta of porEnviar) {
    if (venta.pago.medio !== 'fiado') continue;
    const { cliente_id: id } = venta.pago;
    fiados.set(id, [...(fiados.get(id) ?? []), venta]);
  }
  return clientes.map((cliente) => {
    const visto = comoSeVe(cliente);
    const suyos = fiados.get(cliente.id);
    if (!suyos) return visto;
    return {
      ...visto,
      deuda: masFiados(
        visto.deuda,
        suyos.map(({ total }) => total),
      ),
      ultimaVez: Math.max(visto.ultimaVez ?? 0, ...suyos.map(({ hora }) => hora)),
      porEnviar: suyos,
    };
  });
}

const verPorEnviar = () => verVentas().porEnviar;

/** La pantalla usa también `useCatalogo`, que abre la sesión y baja la lista. */
export function useClientes(): {
  /** Sin ningún orden: lo ponen `paraCobrar` y `paraFiados`. */
  clientes: ClienteQueSeVe[];
  /** `sin_lista`: nunca bajó entera, y el último intento falló. */
  estado: 'cargando' | 'lista' | 'sin_lista';
  teDeben: Centimos;
  sinInternet: boolean;
  de: (id: string) => ClienteQueSeVe | undefined;
} {
  const catalogo = useSyncExternalStore(suscribirCatalogo, verCatalogo);
  const porEnviar = useSyncExternalStore(suscribirVentas, verPorEnviar);
  const { clientes: delServidor, clientesCompletos, fallo } = catalogo;
  // Aparte: cada intento de bajada cambia lo demás, y la lista casi nunca.
  const lista = useMemo(() => {
    const clientes = conLoFiado(delServidor, porEnviar);
    const porId = new Map(clientes.map((cliente) => [cliente.id, cliente]));
    return {
      clientes,
      teDeben: loQueTeDeben(clientes.map(({ deuda }) => deuda)),
      de: (id: string) => porId.get(id),
    };
  }, [delServidor, porEnviar]);
  return {
    ...lista,
    estado: clientesCompletos ? 'lista' : fallo ? 'sin_lista' : 'cargando',
    sinInternet: fallo?.estado === 'sin_conexion',
  };
}
