// Los gastos o las compras de un mes, por páginas (spec 016; contrato/valores.md, «Ver un mes»). Viven
// en la pantalla que los muestra: al cerrarla o al cambiar de sesión no queda nada.
import {
  type Compra,
  type ComprasDelMes,
  type Gasto,
  type GastosDelMes,
  type Resultado,
  type SesionAbierta,
  verCompras,
  verGastos,
} from '@mi-bodega/cliente';
import { useFocusEffect } from 'expo-router';
import { useCallback, useState, useSyncExternalStore } from 'react';
import { AppState } from 'react-native';

import { esDueno, SOLO_EL_DUENO } from '../acceso/rol';
import { direccionDelServidor } from '../conexion/direccion';
import { perderSesion } from '../productos/catalogo';
import { sesionDeVentas, suscribirVentas } from '../ventas/ventas';
import type { Lado } from './textos';

export type Pagina = GastosDelMes | ComprasDelMes;
export type Fila = Gasto | Compra;

type Lista = {
  lado: Lado;
  /** La última que llegó de este lado: su suma y sus meses vecinos valen. `null`: ninguna todavía. */
  pagina: Pagina | null;
  /** Las de todas las páginas de ese mes. */
  filas: Fila[];
  /** Al ir a otro mes, `pagina` sigue siendo la de antes hasta que llegue la nueva. */
  estado: 'cargando' | 'lista' | 'sin_conexion' | 'solo_dueno';
  /** Lo que se le dice a quien no es el dueño. */
  mensaje: string | null;
  masFallo: boolean;
  trayendoMas: boolean;
};

const VACIA: Lista = {
  lado: 'gastos',
  pagina: null,
  filas: [],
  estado: 'cargando',
  mensaje: null,
  masFallo: false,
  trayendoMas: false,
};

const filasDe = (pagina: Pagina): Fila[] => ('gastos' in pagina ? pagina.gastos : pagina.compras);

const pedirPagina = (
  lado: Lado,
  token: string,
  mes?: string,
  despuesDe?: string,
): Promise<Resultado<Pagina>> =>
  (lado === 'gastos' ? verGastos : verCompras)(direccionDelServidor(), token, mes, despuesDe);

function crearLista() {
  let visto = VACIA;
  /** El mes que se pide y el que se ve. `undefined`: este, el que diga el servidor. */
  let mes: string | undefined;
  let mesVisto: string | undefined;
  /** La primera página tal como llegó: si vuelve igual, no se pierden las demás. */
  let primera = '';
  // Una respuesta que ya no es la que se espera se descarta.
  let pedido = {};
  let pedidoDeMas: object | null = null;
  const suscritos = new Set<() => void>();

  function publicar(cambios: Partial<Lista>) {
    visto = { ...visto, ...cambios };
    suscritos.forEach((avisar) => avisar());
  }

  /** La sesión cerrada o cambiada: lo que llegue de la de antes no se mira. */
  const esDeOtra = (sesion: SesionAbierta) => sesion !== sesionDeVentas();

  function seCerro({ token }: SesionAbierta, resultado: Resultado<unknown>): boolean {
    if (resultado.estado !== 'rechazado' || resultado.codigo !== 'sesion_cerrada') return false;
    void perderSesion(token, resultado);
    return true;
  }

  /** A quien no es el dueño no se le deja nada a la vista. */
  function soloDueno(mensaje: string) {
    pedido = {};
    pedidoDeMas = null;
    publicar({ ...VACIA, lado: visto.lado, estado: 'solo_dueno', mensaje });
  }

  /** La primera página. Vale la última que se pidió. */
  async function refrescar(): Promise<void> {
    const sesion = sesionDeVentas();
    if (!sesion || visto.estado === 'solo_dueno') return;
    if (!esDueno(sesion)) return soloDueno(SOLO_EL_DUENO);
    if (!visto.pagina) publicar({ estado: 'cargando' });
    const mio = (pedido = {});
    const elMes = mes;
    const { lado } = visto;
    const resultado = await pedirPagina(lado, sesion.token, elMes);
    if (mio !== pedido || esDeOtra(sesion) || seCerro(sesion, resultado)) return;
    if (resultado.estado === 'rechazado' && resultado.codigo === 'solo_dueno') {
      return soloDueno(resultado.mensaje);
    }
    if (resultado.estado !== 'listo') {
      // Se queda en el mes que se ve.
      if (visto.pagina) mes = mesVisto;
      return publicar({ estado: 'sin_conexion' });
    }
    mesVisto = elMes;
    const pagina = resultado.datos;
    const nueva = JSON.stringify(pagina);
    if (nueva === primera) return publicar({ estado: 'lista' });
    primera = nueva;
    pedidoDeMas = null;
    publicar({
      pagina,
      filas: filasDe(pagina),
      estado: 'lista',
      masFallo: false,
      trayendoMas: false,
    });
  }

  /** La lista cambió: se rehace aunque la primera página llegue igual que antes. */
  function renovar() {
    primera = '';
    void refrescar();
  }

  function irA(otro: string) {
    // Este mes se pide sin decirlo: el mes que viene sigue siendo «este».
    mes = visto.pagina?.hoy.startsWith(otro) ? undefined : otro;
    publicar({ estado: 'cargando' });
    void refrescar();
  }

  /** «Gastos» o «Compras», con el mes que se ve. */
  function elegir(lado: Lado) {
    if (lado === visto.lado || visto.estado === 'solo_dueno') return;
    primera = '';
    pedidoDeMas = null;
    publicar({ ...VACIA, lado });
    void refrescar();
  }

  async function traerMas(): Promise<void> {
    const sesion = sesionDeVentas();
    const { pagina, filas, lado } = visto;
    const ultima = filas.at(-1);
    if (!sesion || !pagina?.hay_mas || !ultima || pedidoDeMas) return;
    const mio = (pedidoDeMas = {});
    publicar({ masFallo: false, trayendoMas: true });
    // El mes que se ve, aunque mientras tanto empiece otro.
    const resultado = await pedirPagina(lado, sesion.token, pagina.mes, ultima.id);
    // Si en medio cambió la lista, esta página ya no va a continuación.
    if (mio !== pedidoDeMas || esDeOtra(sesion)) return;
    pedidoDeMas = null;
    if (seCerro(sesion, resultado)) return;
    if (resultado.estado === 'rechazado' && resultado.codigo === 'solo_dueno') {
      return soloDueno(resultado.mensaje);
    }
    if (resultado.estado !== 'listo') return publicar({ masFallo: true, trayendoMas: false });
    const yaEstan = new Set(visto.filas.map((fila) => fila.id));
    publicar({
      pagina: resultado.datos,
      filas: [...visto.filas, ...filasDe(resultado.datos).filter((f) => !yaEstan.has(f.id))],
      trayendoMas: false,
      // Contestó: ya hay internet.
      estado: visto.estado === 'sin_conexion' ? 'lista' : visto.estado,
    });
  }

  return {
    ver: () => visto,
    suscribir: (avisar: () => void) => {
      suscritos.add(avisar);
      return () => {
        suscritos.delete(avisar);
      };
    },
    refrescar: () => void refrescar(),
    traerMas: () => void traerMas(),
    renovar,
    irA,
    elegir,
    soloDueno,
  };
}

/**
 * Empieza en los gastos de este mes. Pide la primera página al mostrarse y al volver a la app. La
 * pantalla usa también `useCatalogo`, que abre la sesión, y se monta de nuevo con cada sesión.
 */
export function useMes() {
  const [lista] = useState(crearLista);
  const visto = useSyncExternalStore(lista.suscribir, lista.ver);
  const sesion = useSyncExternalStore(suscribirVentas, sesionDeVentas);

  useFocusEffect(
    useCallback(() => {
      if (!sesion) return;
      lista.refrescar();
      const oyente = AppState.addEventListener('change', (estado) => {
        if (estado === 'active') lista.refrescar();
      });
      return () => oyente.remove();
    }, [lista, sesion]),
  );

  const { irA, elegir, traerMas, refrescar, renovar, soloDueno } = lista;
  return { ...visto, irA, elegir, traerMas, refrescar, renovar, soloDueno };
}
