// 04c Otro monto: cobrar algo que no está en la lista (spec 008, RF-095).
import { useState } from 'react';

import { leerSoles } from '../calculo';
import { enCasilla } from '../productos/textos';
import { avisoDeMonto, CampoMonto, HojaDeVenta } from './HojaDeVenta';
import type { Linea } from './lineas';
import { AVISO_DE_TOPE } from './textos';
import { guardarOtroMonto } from './ventas';

export function HojaOtroMonto({
  clave,
  cambia,
  alCerrar,
  alAgregar,
}: {
  clave: string;
  /** La línea que se cambia, como estaba al abrir. */
  cambia?: Linea;
  alCerrar: () => void;
  alAgregar: () => void;
}) {
  const [{ monto, aviso }, setEstado] = useState(() => ({
    monto: cambia?.modo === 'otro' ? enCasilla(cambia.monto) : '',
    aviso: null as string | null,
  }));
  const avisar = (texto: string) => setEstado((antes) => ({ ...antes, aviso: texto }));

  function guardar() {
    const leido = leerSoles(monto);
    if (typeof leido !== 'number') {
      return avisar(avisoDeMonto(leido, 'Escribe cuánto vas a cobrar.'));
    }
    const resultado = guardarOtroMonto(clave, leido);
    if (resultado === 'listo') return alAgregar();
    if (resultado === 'olvidada' || resultado === 'sin_permiso') return alCerrar();
    avisar(AVISO_DE_TOPE[resultado]);
  }

  return (
    <HojaDeVenta
      dibujo={null}
      titulo="Otro monto"
      detalle="Para cobrar algo que no está en tu lista. No cambia el stock."
      boton={cambia ? 'Guardar cambio' : 'Agregar a la venta'}
      aviso={aviso}
      alTocar={guardar}
      alCerrar={alCerrar}
    >
      <CampoMonto
        pregunta="¿Cuánto vas a cobrar?"
        valor={monto}
        alCambiar={(texto) => setEstado({ monto: texto, aviso: null })}
      />
    </HojaDeVenta>
  );
}
