/**
 * Una fila para lo que toca un archivo de SQLite, de a una tarea: `withTransactionAsync` no aparta
 * lo que otra escritura haga a la vez. Nunca lanza: dice si la tarea salió bien.
 */
export function crearFila() {
  let fila: Promise<unknown> = Promise.resolve();
  return (tarea: () => Promise<void>): Promise<boolean> => {
    const turno = fila.then(tarea).then(
      () => true,
      () => false,
    );
    fila = turno;
    return turno;
  };
}
