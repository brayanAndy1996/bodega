// La cuenta de un cliente, por páginas (contrato/valores.md: spec 010, «Leer», y 011, «La cuenta»).
// Los movimientos viven en la pantalla que los muestra: al cerrarla o al salir de la cuenta no queda
// nada.
import {
  type MovimientoDeCuenta,
  type Resultado,
  type SesionAbierta,
  verCuenta,
} from '@mi-bodega/cliente';
import { useFocusEffect } from 'expo-router';
import { useCallback, useMemo, useSyncExternalStore } from 'react';
import { AppState } from 'react-native';

import { direccionDelServidor } from '../conexion/direccion';
import {
  perderSesion,
  suscribirCatalogo,
  verCatalogo,
} from '../productos/catalogo';
import { type PorEnviar, sesionDeVentas, suscribirVentas, verVentas } from '../ventas/ventas';
import { recibirCliente } from './clientes';
import { olvidarSiAparece } from './pagos';
import { type ClienteQueSeVe, useClientes } from './useClientes';

type Cuenta = {
  /** Los de todas las páginas, del más nuevo al más antiguo. */
  movimientos: MovimientoDeCuenta[];
  /** Con movimientos ya a la vista, un intento que falla no la saca de `lista`. */
  estado: 'cargando' | 'lista' | 'sin_conexion' | 'no_existe';
  hayMas: boolean;
  /** Se está trayendo la página siguiente. */
  trayendoMas: boolean;
  /** No se pudo traer la página siguiente. */
  masFallo: boolean;
  /** Fiados que ya se enviaron y todavía no llegan en `movimientos`. */
  enviados: PorEnviar[];
};

const VACIA: Cuenta = {
  movimientos: [],
  estado: 'cargando',
  hayMas: false,
  trayendoMas: false,
  masFallo: false,
  enviados: [],
};
const NO_EXISTE: Cuenta = { ...VACIA, estado: 'no_existe' };

const IDENTIFICADOR = /^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$/;

const suyos = (id: string) =>
  verVentas().porEnviar.filter(({ pago }) => pago.medio === 'fiado' && pago.cliente_id === id);

function crearCuenta(id: string) {
  /** Lo que se ve y de qué sesión es. */
  let visto: { de: SesionAbierta | null; cuenta: Cuenta } = { de: null, cuenta: VACIA };
  // Una respuesta que ya no es la que se espera se descarta.
  let pedido = {};
  let pedidoDeMas: object | null = null;
  /** La primera página tal como llegó: si vuelve igual, no se pierden las demás. */
  let primera = '';
  /** La `version` del cliente al llegar esa página: si cambió, algo de las demás pudo anularse. */
  let versionDePrimera = 0;
  /** La copia del cliente con que se pidió la última vez: una más nueva trae movimientos. */
  let version = 0;
  /** El último intento falló: se prueba otra vez en la próxima bajada. */
  let quedoPendiente = false;
  let faltaban: PorEnviar[] = [];
  let bajando = false;
  let agendado = false;
  const suscritos = new Set<() => void>();

  function publicar(cambios: Partial<Cuenta>) {
    visto = { ...visto, cuenta: { ...visto.cuenta, ...cambios } };
    suscritos.forEach((avisar) => avisar());
  }

  /** Con la sesión cerrada, la pantalla a la vista va al ingreso. */
  function seCerro({ token }: SesionAbierta, resultado: Resultado<unknown>): boolean {
    if (resultado.estado !== 'rechazado' || resultado.codigo !== 'sesion_cerrada') return false;
    void perderSesion(token, resultado);
    return true;
  }

  const versionGuardada = () => verCatalogo().clientes.find((c) => c.id === id)?.version ?? 0;

  /** La primera página. Vale la última que se pidió. */
  async function refrescar(): Promise<void> {
    const sesion = sesionDeVentas();
    if (!sesion) return;
    if (visto.de !== sesion) {
      visto = { de: sesion, cuenta: VACIA };
      pedidoDeMas = null;
      primera = '';
      faltaban = suyos(id);
      publicar({});
    }
    const mio = (pedido = {});
    version = versionGuardada();
    const yaEnviados = visto.cuenta.enviados;
    const resultado = await verCuenta(direccionDelServidor(), sesion.token, id);
    if (mio !== pedido || sesion !== sesionDeVentas() || seCerro(sesion, resultado)) return;
    const noExiste = resultado.estado === 'rechazado' && resultado.codigo === 'cliente_no_existe';
    quedoPendiente = resultado.estado !== 'listo' && !noExiste;
    if (noExiste) return publicar(NO_EXISTE);
    if (resultado.estado !== 'listo') {
      if (visto.cuenta.estado !== 'lista') publicar({ estado: 'sin_conexion' });
      return;
    }
    const { cliente, movimientos, hay_mas } = resultado.datos;
    const nueva = JSON.stringify([movimientos, hay_mas]);
    // Uno que entró y no está ni aquí ni en lo ya traído es más antiguo que esta página: la lista
    // vuelve a empezar desde ella, y sale al seguir bajando.
    const llegaron = new Set(visto.cuenta.movimientos.map(({ venta_id }) => venta_id));
    const cambio = nueva !== primera || cliente.version !== versionDePrimera;
    olvidarSiAparece(id, movimientos);
    if (cambio || yaEnviados.some((venta) => !llegaron.has(venta.id))) {
      primera = nueva;
      versionDePrimera = cliente.version;
      pedidoDeMas = null;
      publicar({ movimientos, hayMas: hay_mas, trayendoMas: false, masFallo: false });
    }
    // Los que se enviaron mientras tanto pueden no venir en esta.
    const enviados = visto.cuenta.enviados.filter((venta) => !yaEnviados.includes(venta));
    publicar({ estado: 'lista', enviados });
    version = Math.max(version, cliente.version);
    recibirCliente(sesion, cliente);
  }

  async function traerMas(): Promise<void> {
    const { de: sesion, cuenta } = visto;
    const ultimo = cuenta.movimientos.at(-1);
    if (!sesion || !cuenta.hayMas || !ultimo || pedidoDeMas) return;
    const mio = (pedidoDeMas = {});
    publicar({ masFallo: false, trayendoMas: true });
    const resultado = await verCuenta(direccionDelServidor(), sesion.token, id, ultimo.id);
    // Si en medio cambió la primera página, esta ya no va a continuación.
    if (mio !== pedidoDeMas || sesion !== sesionDeVentas()) return;
    pedidoDeMas = null;
    if (seCerro(sesion, resultado)) return;
    if (resultado.estado !== 'listo') return publicar({ masFallo: true, trayendoMas: false });
    const { movimientos, hay_mas } = resultado.datos;
    olvidarSiAparece(id, movimientos);
    publicar({
      movimientos: [...visto.cuenta.movimientos, ...movimientos],
      hayMas: hay_mas,
      trayendoMas: false,
    });
  }

  /** Varios avisos seguidos hacen un solo pedido. */
  function agendar() {
    if (agendado) return;
    agendado = true;
    void Promise.resolve().then(() => {
      agendado = false;
      void refrescar();
    });
  }

  /** Los que salieron de la cola porque entraron: siguen a la vista hasta que lleguen. */
  function alCambiarLasVentas() {
    if (visto.de !== sesionDeVentas()) return;
    const ahora = suyos(id);
    const siguen = new Set([...ahora, ...verVentas().noAceptadas].map((venta) => venta.id));
    const entraron = faltaban.filter((venta) => !siguen.has(venta.id));
    faltaban = ahora;
    if (entraron.length === 0) return;
    publicar({ enviados: [...visto.cuenta.enviados, ...entraron] });
    agendar();
  }

  function alCambiarElCatalogo() {
    const antes = bajando;
    bajando = verCatalogo().bajando;
    const probarOtraVez = quedoPendiente && bajando && !antes;
    if (probarOtraVez || versionGuardada() > version) agendar();
  }

  return {
    ver: () => visto,
    suscribir: (avisar: () => void) => {
      suscritos.add(avisar);
      return () => {
        suscritos.delete(avisar);
      };
    },
    traerMas: () => void traerMas(),
    refrescar: () => void refrescar(),
    /** Se pone al día mientras se muestra. */
    mirar() {
      alCambiarLasVentas();
      bajando = verCatalogo().bajando;
      void refrescar();
      const dejar = [suscribirVentas(alCambiarLasVentas), suscribirCatalogo(alCambiarElCatalogo)];
      const oyente = AppState.addEventListener('change', (estado) => {
        if (estado === 'active') void refrescar();
      });
      return () => {
        dejar.forEach((hacer) => hacer());
        oyente.remove();
      };
    },
  };
}

/**
 * `pedido` puede venir de un enlace: si no es un identificador, no se pide nada. La pantalla usa
 * también `useCatalogo`, que abre la sesión.
 */
export function useCuenta(pedido: string): {
  cliente: ClienteQueSeVe | null;
  /** Primero lo que falta enviar; un fiado que está en los dos lados sale una vez. */
  movimientos: (MovimientoDeCuenta | { porEnviar: PorEnviar })[];
  estado: Cuenta['estado'];
  hayMas: boolean;
  trayendoMas: boolean;
  masFallo: boolean;
  traerMas: () => void;
  /** Pide otra vez la primera página, después de anotar o anular. */
  refrescar: () => void;
} {
  const id = pedido.toLowerCase();
  const valido = IDENTIFICADOR.test(id);
  const cuenta = useMemo(() => crearCuenta(id), [id]);
  const visto = useSyncExternalStore(cuenta.suscribir, cuenta.ver);
  const sesion = useSyncExternalStore(suscribirVentas, sesionDeVentas);
  const { de } = useClientes();

  useFocusEffect(
    useCallback(() => (sesion && valido ? cuenta.mirar() : undefined), [cuenta, sesion, valido]),
  );

  const suya = !valido ? NO_EXISTE : sesion && visto.de === sesion ? visto.cuenta : VACIA;
  const { movimientos, enviados, ...demas } = suya;
  const cliente = suya.estado === 'no_existe' ? null : (de(id) ?? null);
  const porEnviar = cliente?.porEnviar;
  const todos = useMemo(() => {
    const llegaron = new Set(movimientos.map(({ venta_id }) => venta_id));
    const faltan = [...enviados, ...(porEnviar ?? [])]
      .filter((venta) => !llegaron.has(venta.id))
      .sort((a, b) => b.hora - a.hora);
    return [...faltan.map((venta) => ({ porEnviar: venta })), ...movimientos];
  }, [movimientos, enviados, porEnviar]);
  const { traerMas, refrescar } = cuenta;
  return { ...demas, cliente, movimientos: todos, traerMas, refrescar };
}
