// Lo que repiten las pantallas. Las medidas son las de los dibujos 39 a 42.
import { SIN_CONEXION } from '@mi-bodega/cliente';
import type { BodegaDelPanel, EstadoDeBodega, Plan } from '@mi-bodega/cliente/panel';
import type { ButtonHTMLAttributes, InputHTMLAttributes, ReactNode } from 'react';

import { escribirDia } from './fechas';
import type { Fallo } from './sesion';

const trazos = {
  arrow: 'M5 12h14M13 6l6 6-6 6',
  back: 'M15 5l-7 7 7 7',
  next: 'M9 5l7 7-7 7',
  check: 'M4.5 12.5 10 18 20 6.5',
  chat: 'M4 20l1.3-4A8 8 0 1 1 8.2 19L4 20Z',
  search: 'M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14ZM20.5 20.5 16 16',
  exit: 'M10 4H6a1.5 1.5 0 0 0-1.5 1.5v13A1.5 1.5 0 0 0 6 20h4M15 8l4 4-4 4M19 12H9.5',
  offline:
    'M4 13a11 11 0 0 1 4-2.6M20 13a11 11 0 0 0-7-3M7.5 16.5a6.5 6.5 0 0 1 9 0M12 20h.01M4 4l16 16',
};

export function Icono({ nombre }: { nombre: keyof typeof trazos }) {
  return (
    <svg className={`icono ${nombre}`} viewBox="0 0 24 24" aria-hidden="true">
      <path d={trazos[nombre]} />
    </svg>
  );
}

/** El botón verde con la flecha. */
export function Principal({ children, ...otros }: ButtonHTMLAttributes<HTMLButtonElement>) {
  return (
    <button type="button" {...otros} className="boton principal">
      <span>{children}</span>
      <span className="flecha">
        <Icono nombre="arrow" />
      </span>
    </button>
  );
}

/** «15 minutos»; desde 2 horas, en horas. Siempre hacia arriba. */
function cuanto(ms: number): string {
  // En segundos enteros: el reloj de la pantalla va hasta un cuarto de segundo atrás.
  const segundos = Math.floor(ms / 1000);
  if (segundos >= 7200) return `${Math.ceil(segundos / 3600)} horas`;
  const minutos = Math.max(1, Math.ceil(segundos / 60));
  return minutos === 1 ? '1 minuto' : `${minutos} minutos`;
}

/** Lo que salió mal y, con `espera` en milisegundos, cuándo probar otra vez. */
export function AvisoMal({ mensaje, espera }: { mensaje: string; espera?: number }) {
  return (
    <div className="aviso mal" role="alert">
      <p>{mensaje}</p>
      {espera !== undefined && <p className="espera">Prueba otra vez en {cuanto(espera)}.</p>}
    </div>
  );
}

export function SinConexion({ alProbar }: { alProbar: () => void }) {
  return (
    <div className="tarjeta sin-conexion" role="alert">
      <span className="redondel">
        <Icono nombre="offline" />
      </span>
      <p>{SIN_CONEXION}</p>
      <Principal onClick={alProbar}>Probar de nuevo</Principal>
    </div>
  );
}

/** Lo que no se pudo traer, y la forma de pedirlo otra vez. */
export function NoSePudo({ fallo, alProbar }: { fallo: Fallo; alProbar: () => void }) {
  if (fallo.estado === 'sin_conexion') return <SinConexion alProbar={alProbar} />;
  return (
    <>
      <p className="aviso mal" role="alert">
        {fallo.mensaje}
      </p>
      <Principal onClick={alProbar}>Probar de nuevo</Principal>
    </>
  );
}

export function Cargando() {
  return (
    <div className="cargando" role="status">
      <span className="rueda" aria-hidden="true" />
      <p>Cargando…</p>
    </div>
  );
}

/** Lleva el lector de pantalla y el teclado al título de la pantalla que se acaba de abrir. */
export function enfocar(titulo: HTMLElement | null) {
  if (!titulo) return;
  window.scrollTo(0, 0);
  titulo.focus({ preventScroll: true });
}

export const PLANES: Record<Plan, string> = {
  basico: 'Básico',
  negocio: 'Negocio',
};

const ESTADOS: Record<EstadoDeBodega, [etiqueta: string, frase: string]> = {
  prueba: ['En prueba', 'Prueba hasta el'],
  activa: ['Activa', 'Pagado hasta el'],
  gracia: ['En gracia', 'Venció el'],
  solo_ver: ['Solo ver', 'Venció el'],
};

/** «900 000 001». */
export const escribirCelular = (celular: string): string =>
  /^\d{9}$/.test(celular) ? celular.replace(/\d{3}(?=\d)/g, '$& ') : celular;

/** «900 000 001 · Negocio», o «Sin celular · Negocio» si su número se liberó. */
export function celularYPlan({ celular, plan }: BodegaDelPanel): string {
  return `${celular ? escribirCelular(celular) : 'Sin celular'} · ${PLANES[plan]}`;
}

/** Lo que hay que marcar antes de tocar lo que no se deshace. */
export function Marcar({
  children,
  ...otros
}: InputHTMLAttributes<HTMLInputElement> & { children: ReactNode }) {
  return (
    <label className="tarjeta marcar">
      <input type="checkbox" {...otros} />
      <span>{children}</span>
    </label>
  );
}

/** La etiqueta y su frase. Va debajo del nombre: uno largo no la aplasta. */
export function Estado({ bodega }: { bodega: BodegaDelPanel }) {
  const [etiqueta, frase] = ESTADOS[bodega.estado];
  return (
    <span className="estado">
      <span className={`etiqueta ${bodega.estado}`}>{etiqueta}</span>{' '}
      <span className="frase">
        {frase} {escribirDia(bodega.ultimo_dia)}
      </span>
    </span>
  );
}
