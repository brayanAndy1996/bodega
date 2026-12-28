// @vitest-environment node
// CA-19: ESLint rechaza meter HTML y guardar en el navegador.
import { ESLint } from 'eslint';
import { describe, expect, it } from 'vitest';

const eslint = new ESLint();

/** Lo revisa como si fuera un archivo de producción. */
async function errores(codigo: string) {
  const [revision] = await eslint.lintText(`${codigo}\n`, { filePath: 'src/App.tsx' });
  return revision!.messages.filter(({ severity }) => severity === 2);
}

describe('CA-19 · las reglas del panel', { timeout: 60_000 }, () => {
  it('no rechazan lo que sí se puede', async () => {
    expect(
      await errores(
        [
          'export const Nombre = ({ nombre }: { nombre: string }) => <p>{nombre}</p>;',
          'export const poner = (e: HTMLElement, t: string) => { e.textContent = t; };',
          'export const contar = () => { document.title = "Panel"; };',
        ].join('\n'),
      ),
    ).toEqual([]);
  });

  it.each([
    [
      'dangerouslySetInnerHTML',
      'export const N = ({ t }: { t: string }) => <p dangerouslySetInnerHTML={{ __html: t }} />;',
    ],
    ['innerHTML', 'export const p = (e: HTMLElement, t: string) => { e.innerHTML = t; };'],
    ['localStorage', 'export const g = (t: string) => { localStorage.setItem("t", t); };'],
    [
      'window.localStorage',
      'export const g = (t: string) => { window.localStorage.setItem("t", t); };',
    ],
    ['sessionStorage', 'export const g = (t: string) => { sessionStorage.setItem("t", t); };'],
    [
      'window.sessionStorage',
      'export const g = (t: string) => { window.sessionStorage.setItem("t", t); };',
    ],
    ['document.cookie', 'export const g = (t: string) => { document.cookie = t; };'],
  ])('rechazan %s', async (_, codigo) => {
    const hallados = await errores(codigo);
    expect(hallados).toHaveLength(1);
    expect(hallados[0]!.fatal).not.toBe(true);
  });
});
