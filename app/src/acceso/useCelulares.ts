// Los celulares abiertos de la bodega (spec 013; plan.md, «Contratos»). La lista vive en la pantalla:
// se pide al abrirla, al volver a ella y cuando vuelve internet, y no se guarda en el celular.
import {
  cerrarCelular,
  type CelularesAbiertos,
  type Resultado,
  type SesionAbierta,
  SIN_CONEXION,
  verCelulares,
} from '@mi-bodega/cliente';
import { useFocusEffect } from 'expo-router';
import { useCallback, useEffect, useRef, useState } from 'react';

import { direccionDelServidor } from '../conexion/direccion';
import { perderSesion } from '../productos/catalogo';
import { useSinInternet } from '../productos/useSinInternet';
import { CERRAR_SIN_RESPUESTA } from './celulares';
import { esDueno, SOLO_EL_DUENO } from './rol';

type AlCerrar =
  | { estado: 'cerrado' }
  | { estado: 'no_existe' | 'fallo'; mensaje: string }
  /** La sesión ya no sirve: la app va sola al ingreso. */
  | { estado: 'cerrada' };

type Visto = {
  /** El token de la sesión a la que pertenece. */
  de: string;
  lista: CelularesAbiertos | null;
  fallo: string | null;
};

export function useCelulares(sesion: SesionAbierta | null) {
  const sinInternet = useSinInternet();
  const token = sesion?.token;
  /** A un vendedor se le dice que no es suyo, sin pedir nada. */
  const ajeno = sesion !== null && !esDueno(sesion);
  const [visto, setVisto] = useState<Visto>({ de: '', lista: null, fallo: null });
  // Una respuesta de otra sesión, o de una lista que ya no es la que se espera, se descarta.
  const actual = useRef(token);
  const ultimo = useRef(0);
  const enCurso = useRef(new Map<string, Promise<AlCerrar>>());

  useEffect(() => {
    actual.current = token;
  }, [token]);

  const poner = useCallback((de: string, cambios: Partial<Visto>) => {
    setVisto((v) => ({ ...(v.de === de ? v : { de, lista: null, fallo: null }), ...cambios }));
  }, []);

  /** Si el servidor cerró esta sesión, se borra lo suyo y la app va al ingreso. */
  const seCerro = useCallback((de: string, resultado: Resultado<unknown>) => {
    if (resultado.estado !== 'rechazado' || resultado.codigo !== 'sesion_cerrada') return false;
    void perderSesion(de, resultado);
    return true;
  }, []);

  const pedir = useCallback(
    async (de: string) => {
      const mio = ++ultimo.current;
      const resultado = await verCelulares(direccionDelServidor(), de);
      if (actual.current !== de || seCerro(de, resultado) || mio !== ultimo.current) return;
      if (resultado.estado === 'listo') return poner(de, { lista: resultado.datos, fallo: null });
      poner(de, {
        fallo: resultado.estado === 'rechazado' ? resultado.mensaje : SIN_CONEXION,
      });
    },
    [poner, seCerro],
  );

  useFocusEffect(
    useCallback(() => {
      // `sinInternet` está para que se pida otra vez cuando cambie la señal.
      void sinInternet;
      if (!token || ajeno) return;
      actual.current = token;
      void pedir(token);
    }, [token, ajeno, sinInternet, pedir]),
  );

  const reintentar = useCallback(() => {
    if (!token || ajeno) return;
    poner(token, { fallo: null });
    void pedir(token);
  }, [token, ajeno, poner, pedir]);

  const enviarCierre = useCallback(
    async (de: string, id: string): Promise<AlCerrar> => {
      const resultado = await cerrarCelular(direccionDelServidor(), de, id);
      if (actual.current !== de || seCerro(de, resultado)) return { estado: 'cerrada' };
      if (resultado.estado === 'sin_conexion') {
        return { estado: 'fallo', mensaje: CERRAR_SIN_RESPUESTA };
      }
      if (resultado.estado === 'listo') {
        // Vale la lista de esta respuesta: una pedida antes ya es vieja.
        ultimo.current += 1;
        poner(de, { lista: resultado.datos, fallo: null });
        return { estado: 'cerrado' };
      }
      const { codigo, mensaje } = resultado;
      if (codigo !== 'celular_no_existe') return { estado: 'fallo', mensaje };
      void pedir(de);
      return { estado: 'no_existe', mensaje };
    },
    [poner, pedir, seCerro],
  );

  /** Dos toques hacen un solo pedido. */
  const cerrar = useCallback(
    (id: string): Promise<AlCerrar> => {
      if (!token) return Promise.resolve({ estado: 'fallo', mensaje: SIN_CONEXION });
      const clave = `${token} ${id}`;
      let envio = enCurso.current.get(clave);
      if (!envio) {
        envio = enviarCierre(token, id).finally(() => enCurso.current.delete(clave));
        enCurso.current.set(clave, envio);
      }
      return envio;
    },
    [token, enviarCierre],
  );

  const suyo = visto.de === token;
  return {
    lista: suyo ? visto.lista : null,
    fallo: ajeno ? SOLO_EL_DUENO : suyo ? visto.fallo : null,
    reintentar,
    cerrar,
  };
}
