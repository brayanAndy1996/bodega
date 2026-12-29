// Lo único de `src/` que mira lo guardado en el navegador, para comprobar que el panel no guarda nada.
import { expect, vi } from 'vitest';

/** Un objeto, con lo que lleva dentro: `String` solo diría «[object Object]». */
function enTexto(dato: unknown): string {
  if (typeof dato === 'string') return dato;
  if (dato instanceof Error) return `${dato.message} ${dato.stack}`;
  try {
    return JSON.stringify(dato) ?? '';
  } catch {
    // Uno que se contiene a sí mismo: lo de su primer nivel.
    return Object.values(dato as object).filter((v) => typeof v === 'string').join(' ');
  }
}

/** Todo lo que queda, o quedó, fuera de la memoria de la página. */
export function vigilarHuellas() {
  const direcciones: string[] = [];
  const estados: unknown[] = [];
  for (const metodo of ['pushState', 'replaceState'] as const) {
    const directo = window.history[metodo].bind(window.history);
    vi.spyOn(window.history, metodo).mockImplementation((estado, titulo, direccion) => {
      directo(estado, titulo, direccion);
      estados.push(estado);
      direcciones.push(window.location.href);
    });
  }
  const registros = (['log', 'info', 'warn', 'error', 'debug'] as const).map((nivel) =>
    vi.spyOn(console, nivel),
  );

  return {
    comprobar(secretos: string[]) {
      const lugares = {
        localStorage: { ...window.localStorage },
        sessionStorage: { ...window.sessionStorage },
        cookies: document.cookie,
        direccion: [...direcciones, window.location.href],
        historial: [...estados, window.history.state as unknown],
        titulo: document.title,
        registros: registros.flatMap((registro) => registro.mock.calls.map((c) => c.map(enTexto))),
      };
      for (const [lugar, contenido] of Object.entries(lugares)) {
        const escrito = [JSON.stringify(contenido) ?? ''];
        // En la dirección, un nombre va codificado.
        if (lugar === 'direccion') {
          escrito.push(...direcciones.map((d) => decodeURIComponent(d).replaceAll('+', ' ')));
        }
        for (const secreto of secretos) {
          const enJson = JSON.stringify(secreto).slice(1, -1);
          expect(
            escrito.some((e) => e.includes(secreto) || e.includes(enJson)),
            `«${secreto}» quedó en ${lugar}`,
          ).toBe(false);
        }
      }
      // Ni con otro nombre: el panel no guarda nada en el navegador.
      expect(lugares).toMatchObject({ localStorage: {}, sessionStorage: {}, cookies: '' });
      expect(Object.keys(lugares.localStorage)).toEqual([]);
      expect(Object.keys(lugares.sessionStorage)).toEqual([]);
    },
  };
}
