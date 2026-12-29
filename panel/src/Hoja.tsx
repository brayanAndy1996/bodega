// La hoja de abajo, con una pregunta y su «No»: deshacer un pago (41) y liberar un número (46).
import { useLayoutEffect, useRef, type ReactNode, type RefObject } from 'react';

export function Hoja({
  ref,
  titulo,
  enviando,
  enDuda,
  alCerrar,
  children,
}: {
  /** Con ella cerrada, lo que llegue tarde ya no es de esta pregunta. */
  ref: RefObject<HTMLDialogElement | null>;
  titulo: string;
  enviando: boolean;
  enDuda: boolean;
  /** `enDuda`: no se sabe si se hizo. */
  alCerrar: (enDuda: boolean) => void;
  /** Lo que explica lleva `id="que-pasa"`. */
  children: ReactNode;
}) {
  const no = useRef<HTMLButtonElement>(null);

  useLayoutEffect(() => {
    const dialogo = ref.current!;
    dialogo.showModal();
    // Lo que no cambia nada queda a mano.
    no.current?.focus();
    return () => dialogo.close();
  }, [ref]);

  return (
    <dialog
      ref={ref}
      className="hoja"
      role="alertdialog"
      aria-labelledby="pregunta"
      aria-describedby="que-pasa"
      onCancel={(evento) => {
        evento.preventDefault();
        if (!enviando) alCerrar(enDuda);
      }}
      // Algunos navegadores la cierran aunque se pida que no.
      onClose={(evento) => {
        if (!evento.currentTarget.open) alCerrar(enDuda || enviando);
      }}
    >
      <h2 id="pregunta">{titulo}</h2>
      {children}
      <button
        ref={no}
        type="button"
        className="boton principal centrado"
        disabled={enviando}
        onClick={() => alCerrar(enDuda)}
      >
        No
      </button>
    </dialog>
  );
}
