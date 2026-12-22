import { consultarSalud, mensajes, type Conexion } from '@mi-bodega/cliente';
import { useCallback, useEffect, useState } from 'react';

const signos = { conectado: '✓', sin_base: '!', sin_conexion: '✕' } as const;

export function App() {
  // `null` mientras se consulta.
  const [conexion, setConexion] = useState<Conexion | null>(null);

  const consultar = useCallback(() => {
    void consultarSalud(window.location.origin).then(setConexion);
  }, []);

  useEffect(consultar, [consultar]);

  const probar = () => {
    setConexion(null);
    consultar();
  };

  return (
    <main>
      <h1>
        <span>Tu bodega,</span> panel
      </h1>
      <div className="tarjeta" role="status">
        <span className={`marca ${conexion?.estado ?? 'cargando'}`} aria-hidden="true">
          {conexion && signos[conexion.estado]}
        </span>
        <p>{conexion ? mensajes[conexion.estado] : 'Conectando con el servidor…'}</p>
      </div>
      <p className="detalle">
        Versión {conexion && 'version' in conexion ? conexion.version : '—'}
        <br />
        {window.location.origin}
      </p>
      <button type="button" onClick={probar} disabled={!conexion}>
        Probar de nuevo
        <span aria-hidden="true">
          <svg viewBox="0 0 24 24" width="20" height="20">
            <path d="M5 12h14M13 6l6 6-6 6" />
          </svg>
        </span>
      </button>
    </main>
  );
}
