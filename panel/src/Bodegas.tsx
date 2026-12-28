// Pantallas 40.
import {
  buscarBodegas,
  type BodegaDelPanel,
  type BuscarBodegas,
  type Filtro,
} from '@mi-bodega/cliente/panel';
import { useEffect, useRef, useState } from 'react';

import tienda from '../../docs/diseno/iconos/tienda.webp';
import { escribirMomento } from './fechas';
import { abrirBodega } from './historial';
import { Cargando, celularYPlan, enfocar, Estado, Icono, NoSePudo } from './piezas';
import { conSesion, salir, type Fallo } from './sesion';

/** Se busca cuando deja de escribir, o con «Enter». */
const PAUSA_MS = 400;

const FILTROS: [Filtro, nombre: string, sinNinguna: string][] = [
  ['por_vencer', 'Por vencer', 'Ninguna bodega vence en estos días.'],
  ['solo_ver', 'Solo ver', 'Ninguna bodega está en «Solo ver».'],
  ['todas', 'Todas', 'Todavía no hay bodegas.'],
];

export type Busqueda = { filtro: Filtro; escrito: string };

/** Cada uno es un objeto nuevo: así se reconoce lo que llega de una búsqueda anterior. */
type Pedido = { filtro: Filtro; texto: string };

type Lista = { de: Pedido } & (
  | { bodegas: BodegaDelPanel[]; siguiente: string | null }
  | { fallo: Fallo }
);

const cuerpo = ({ filtro, texto }: Pedido): BuscarBodegas =>
  texto ? { filtro, texto } : { filtro };

const buscar = (busqueda: BuscarBodegas) =>
  conSesion((url, token) => buscarBodegas(url, token, busqueda));

export function Bodegas({
  anterior,
  busqueda,
  alCambiar,
}: {
  anterior?: number | null;
  busqueda: Busqueda;
  alCambiar: (nueva: Busqueda) => void;
}) {
  const [pedido, setPedido] = useState<Pedido>(() => ({
    filtro: busqueda.filtro,
    texto: busqueda.escrito.trim(),
  }));
  const [lista, setLista] = useState<Lista | null>(null);
  /** La página que sigue: pidiéndose, o con su fallo. */
  const [mas, setMas] = useState<{ de: Pedido; fallo?: Fallo } | null>(null);
  const pausa = useRef<ReturnType<typeof setTimeout>>(undefined);

  useEffect(() => () => clearTimeout(pausa.current), []);

  useEffect(() => {
    let vigente = true;
    void buscar(cuerpo(pedido)).then((r) => {
      if (!vigente || !r) return;
      setLista(
        r.estado === 'listo'
          ? {
              de: pedido,
              bodegas: r.datos.bodegas,
              siguiente: r.datos.siguiente ?? null,
            }
          : { de: pedido, fallo: r },
      );
    });
    return () => {
      vigente = false;
    };
  }, [pedido]);

  /** Con `otraVez`, pide aunque no cambie nada. */
  function pedir({ filtro, escrito }: Busqueda, otraVez = false) {
    clearTimeout(pausa.current);
    const texto = escrito.trim();
    setPedido((antes) =>
      !otraVez && antes.filtro === filtro && antes.texto === texto ? antes : { filtro, texto },
    );
  }

  function escribir(escrito: string) {
    const nueva = { ...busqueda, escrito };
    alCambiar(nueva);
    clearTimeout(pausa.current);
    pausa.current = setTimeout(() => pedir(nueva), PAUSA_MS);
  }

  function filtrar(filtro: Filtro) {
    const nueva = { ...busqueda, filtro };
    alCambiar(nueva);
    pedir(nueva);
  }

  async function verMas(de: Pedido, desde: string) {
    setMas({ de });
    const r = await buscar({ ...cuerpo(de), siguiente: desde });
    if (!r) return;
    if (r.estado !== 'listo') return setMas({ de, fallo: r });
    setMas(null);
    setLista((antes) =>
      // Solo se suma a la lista que la pidió, y una vez.
      antes && antes.de === de && 'bodegas' in antes && antes.siguiente === desde
        ? {
            de,
            bodegas: [...antes.bodegas, ...r.datos.bodegas],
            siguiente: r.datos.siguiente ?? null,
          }
        : antes,
    );
  }

  const actual = lista?.de === pedido ? lista : null;
  const hallada = actual && 'bodegas' in actual ? actual : null;
  const delMas = mas?.de === pedido ? mas : null;
  const sinNinguna = pedido.texto
    ? `No encontramos ninguna con «${pedido.texto}».`
    : FILTROS.find(([filtro]) => filtro === pedido.filtro)![2];

  return (
    <main className="pagina bodegas">
      <header className="cabeza">
        <h1 ref={enfocar} tabIndex={-1}>
          Bodegas
        </h1>
        <button type="button" className="boton claro" onClick={salir}>
          <Icono nombre="exit" />
          Salir
        </button>
      </header>
      {anterior != null && (
        <p className="nota">
          Tu ingreso anterior: {escribirMomento(anterior)}. Si no fuiste tú, crea otra contraseña
          desde el servidor.
        </p>
      )}
      <form
        className="buscador"
        role="search"
        onSubmit={(evento) => {
          evento.preventDefault();
          pedir(busqueda);
        }}
      >
        <Icono nombre="search" />
        <input
          type="search"
          autoComplete="off"
          spellCheck={false}
          enterKeyHint="search"
          aria-label="Busca por nombre o celular"
          placeholder="Busca por nombre o celular"
          value={busqueda.escrito}
          onChange={(e) => escribir(e.target.value)}
        />
      </form>
      <div className="filtros" role="group" aria-label="Cuáles se ven">
        {FILTROS.map(([filtro, nombre]) => (
          <button
            key={filtro}
            type="button"
            className="filtro"
            aria-pressed={busqueda.filtro === filtro}
            onClick={() => filtrar(filtro)}
          >
            {nombre}
          </button>
        ))}
      </div>

      {!actual && <Cargando />}
      {actual && 'fallo' in actual && (
        <NoSePudo fallo={actual.fallo} alProbar={() => pedir(busqueda, true)} />
      )}
      <div className="vacio" role="status">
        {hallada?.bodegas.length === 0 && (
          <>
            <img src={tienda} alt="" width="150" height="150" />
            <p>{sinNinguna}</p>
          </>
        )}
      </div>
      {hallada && hallada.bodegas.length > 0 && (
        <ul className="lista">
          {hallada.bodegas.map((bodega) => (
            <li key={bodega.id}>
              <button type="button" className="tarjeta fila" onClick={() => abrirBodega(bodega.id)}>
                <span className="datos">
                  <strong className="nombre">{bodega.nombre}</strong>{' '}
                  <span className="suave">{celularYPlan(bodega)}</span> <Estado bodega={bodega} />
                </span>
                <Icono nombre="next" />
              </button>
            </li>
          ))}
        </ul>
      )}
      {hallada?.siguiente != null &&
        (delMas?.fallo ? (
          <NoSePudo fallo={delMas.fallo} alProbar={() => void verMas(pedido, hallada.siguiente!)} />
        ) : (
          <button
            type="button"
            className="boton claro ancho"
            disabled={delMas !== null}
            onClick={() => void verMas(pedido, hallada.siguiente!)}
          >
            {delMas ? 'Cargando…' : 'Ver más'}
          </button>
        ))}
    </main>
  );
}
