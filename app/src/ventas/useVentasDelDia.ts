// Las ventas de un día, por páginas (spec 009; contrato/valores.md, «La lista» y «En el celular»).
// Viven en la pantalla que las muestra: al cerrarla o al salir de la cuenta no queda nada.
import {
  type Resultado,
  type SesionAbierta,
  type VentaDeLista,
  type VentasDelDia,
  ventasDelDia,
} from '@mi-bodega/cliente';
import { useFocusEffect } from 'expo-router';
import { useCallback, useEffect, useState, useSyncExternalStore } from 'react';
import { AppState } from 'react-native';

import { direccionDelServidor } from '../conexion/direccion';
import { perderSesion } from '../productos/catalogo';
import { suscribirAnuladas } from './hechas';
import { sesionDeVentas, suscribirVentas, verVentas } from './ventas';

type Lista = {
  /** La última que llegó: su suma y sus días vecinos son los que valen. `null`: ninguna todavía. */
  pagina: VentasDelDia | null;
  /** Las de todas las páginas de ese día. */
  ventas: VentaDeLista[];
  /** Al ir a otro día, `pagina` sigue siendo la de antes hasta que llegue la nueva. */
  estado: 'cargando' | 'lista' | 'sin_conexion';
  /** No se pudo traer la página siguiente. */
  masFallo: boolean;
  /** Se está trayendo la página siguiente. */
  trayendoMas: boolean;
};

const VACIA: Lista = {
  pagina: null,
  ventas: [],
  estado: 'cargando',
  masFallo: false,
  trayendoMas: false,
};

function crearLista() {
  /** Lo que se ve y de qué sesión es. */
  let visto: { de: SesionAbierta | null; lista: Lista } = { de: null, lista: VACIA };
  /** El día que se pide y el que se ve. `undefined`: hoy, el que diga el servidor. */
  let dia: string | undefined;
  let diaVisto: string | undefined;
  /** La primera página tal como llegó: si vuelve igual, no se pierden las demás. */
  let primera = '';
  // Una respuesta que ya no es la que se espera se descarta.
  let pedido = {};
  let pedidoDeMas: object | null = null;
  /** Una página pedida antes de anular puede llegar después. */
  const anuladas = new Set<string>();
  const suscritos = new Set<() => void>();

  function publicar(cambios: Partial<Lista>) {
    visto = { ...visto, lista: { ...visto.lista, ...cambios } };
    suscritos.forEach((avisar) => avisar());
  }

  const alDia = (ventas: VentaDeLista[]) =>
    ventas.map((v) => (anuladas.has(v.id) ? { ...v, anulada: true } : v));

  /** Con la sesión cerrada, la pantalla a la vista va al ingreso. */
  function seCerro({ token }: SesionAbierta, resultado: Resultado<unknown>): boolean {
    if (resultado.estado !== 'rechazado' || resultado.codigo !== 'sesion_cerrada') return false;
    void perderSesion(token, resultado);
    return true;
  }

  /** La primera página de `dia`. Vale la última que se pidió. */
  async function refrescar(): Promise<void> {
    const sesion = sesionDeVentas();
    if (!sesion) return;
    if (visto.de !== sesion) {
      visto = { de: sesion, lista: VACIA };
      dia = diaVisto = undefined;
      primera = '';
      pedidoDeMas = null;
      anuladas.clear();
    }
    if (!visto.lista.pagina) publicar({ estado: 'cargando' });
    const mio = (pedido = {});
    const elDia = dia;
    const resultado = await ventasDelDia(direccionDelServidor(), sesion.token, { dia: elDia });
    if (mio !== pedido || sesion !== sesionDeVentas() || seCerro(sesion, resultado)) return;
    if (resultado.estado !== 'listo') {
      // Se queda en el día que se ve.
      if (visto.lista.pagina) dia = diaVisto;
      return publicar({ estado: 'sin_conexion' });
    }
    diaVisto = elDia;
    const pagina = resultado.datos;
    const nueva = JSON.stringify(pagina);
    if (nueva === primera) return publicar({ estado: 'lista' });
    primera = nueva;
    pedidoDeMas = null;
    publicar({
      pagina,
      ventas: alDia(pagina.ventas),
      estado: 'lista',
      masFallo: false,
      trayendoMas: false,
    });
  }

  function irA(otro: string) {
    dia = otro;
    publicar({ estado: 'cargando' });
    void refrescar();
  }

  async function traerMas(): Promise<void> {
    const { de: sesion, lista } = visto;
    const ultima = lista.ventas.at(-1);
    if (!sesion || !lista.pagina?.hay_mas || !ultima || pedidoDeMas) return;
    const mio = (pedidoDeMas = {});
    publicar({ masFallo: false, trayendoMas: true });
    const resultado = await ventasDelDia(direccionDelServidor(), sesion.token, {
      // El que se ve, aunque mientras tanto sea medianoche.
      dia: lista.pagina.dia,
      despuesDe: ultima.id,
    });
    // Si en medio cambió la lista, esta página ya no va a continuación.
    if (mio !== pedidoDeMas || sesion !== sesionDeVentas()) return;
    pedidoDeMas = null;
    if (seCerro(sesion, resultado)) return;
    if (resultado.estado !== 'listo') return publicar({ masFallo: true, trayendoMas: false });
    const { ventas, estado } = visto.lista;
    const yaEstan = new Set(ventas.map((v) => v.id));
    const nuevas = resultado.datos.ventas.filter((v) => !yaEstan.has(v.id));
    publicar({
      pagina: resultado.datos,
      ventas: [...ventas, ...alDia(nuevas)],
      trayendoMas: false,
      // Contestó: ya hay internet.
      estado: estado === 'sin_conexion' ? 'lista' : estado,
    });
  }

  /** Se ve anulada en este momento, y la suma baja cuando contesta el servidor. */
  function marcar(id: string) {
    if (visto.lista.ventas.find((v) => v.id === id)?.anulada) return;
    anuladas.add(id);
    publicar({ ventas: alDia(visto.lista.ventas) });
    void refrescar();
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
    irA,
    marcar,
  };
}

/** Avisa cada vez que una venta de este celular entra a las cuentas. */
function alEnviarseUna(avisar: () => void): () => void {
  let faltaban = verVentas().porEnviar;
  return suscribirVentas(() => {
    const { porEnviar, noAceptadas } = verVentas();
    if (porEnviar === faltaban) return;
    const siguen = new Set([...porEnviar, ...noAceptadas].map((venta) => venta.id));
    const entro = faltaban.some((venta) => !siguen.has(venta.id));
    faltaban = porEnviar;
    if (entro) avisar();
  });
}

/**
 * Empieza en hoy. La pantalla usa también `useCatalogo`, que abre la sesión. Pide otra vez la
 * primera página al mostrarse, al volver a la app, al anular y al enviarse una venta.
 */
export function useVentasDelDia() {
  const [lista] = useState(crearLista);
  const visto = useSyncExternalStore(lista.suscribir, lista.ver);
  const sesion = useSyncExternalStore(suscribirVentas, sesionDeVentas);
  // También con otra pantalla encima: al volver ya se ve anulada.
  useEffect(() => suscribirAnuladas(lista.marcar), [lista]);

  useFocusEffect(
    useCallback(() => {
      if (!sesion) return;
      lista.refrescar();
      const oyente = AppState.addEventListener('change', (estado) => {
        if (estado === 'active') lista.refrescar();
      });
      const dejar = alEnviarseUna(lista.refrescar);
      return () => {
        oyente.remove();
        dejar();
      };
    }, [lista, sesion]),
  );

  const { irA, traerMas, refrescar } = lista;
  return { ...(sesion && visto.de === sesion ? visto.lista : VACIA), irA, traerMas, refrescar };
}
