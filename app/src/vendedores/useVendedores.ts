// La lista de vendedores (spec 023). Vive en la pantalla: se pide al abrirla, al volver a ella y cuando
// vuelve internet, y no se guarda en el celular. A un vendedor no se le pide nada.
import { type ListaVendedores, type SesionAbierta, verVendedores } from '@mi-bodega/cliente';
import { useFocusEffect } from 'expo-router';
import { useCallback, useRef, useState } from 'react';

import { esDueno } from '../acceso/rol';
import { direccionDelServidor } from '../conexion/direccion';
import { perderSesion } from '../productos/catalogo';
import { useSinInternet } from '../productos/useSinInternet';

type Fallo = { tipo: 'sin_conexion' } | { tipo: 'rechazado'; mensaje: string };

type Visto = {
  /** El token de la sesión a la que pertenece. */
  de: string;
  lista: ListaVendedores | null;
  fallo: Fallo | null;
};

export function useVendedores(sesion: SesionAbierta | null) {
  const sinInternet = useSinInternet();
  const token = sesion && esDueno(sesion) ? sesion.token : null;
  const [visto, setVisto] = useState<Visto>({ de: '', lista: null, fallo: null });
  /** Una respuesta de un pedido que ya no es el último se descarta. */
  const ultimo = useRef(0);

  const pedir = useCallback(async (de: string) => {
    const mio = ++ultimo.current;
    const resultado = await verVendedores(direccionDelServidor(), de);
    if (mio !== ultimo.current) return;
    if (resultado.estado === 'listo') {
      return setVisto({ de, lista: resultado.datos, fallo: null });
    }
    if (resultado.estado === 'rechazado' && resultado.codigo === 'sesion_cerrada') {
      return void perderSesion(de, resultado);
    }
    const fallo: Fallo =
      resultado.estado === 'rechazado'
        ? { tipo: 'rechazado', mensaje: resultado.mensaje }
        : { tipo: 'sin_conexion' };
    setVisto((antes) => ({ de, lista: antes.de === de ? antes.lista : null, fallo }));
  }, []);

  useFocusEffect(
    useCallback(() => {
      // `sinInternet` está para que se pida otra vez cuando cambie la señal.
      void sinInternet;
      if (token) void pedir(token);
    }, [token, sinInternet, pedir]),
  );

  const reintentar = useCallback(() => {
    if (!token) return;
    setVisto((antes) => ({ ...antes, fallo: null }));
    void pedir(token);
  }, [token, pedir]);

  const suyo = visto.de === token;
  return {
    lista: suyo ? visto.lista : null,
    fallo: suyo ? visto.fallo : null,
    sinInternet,
    reintentar,
  };
}
