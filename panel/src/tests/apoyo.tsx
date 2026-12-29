// Abre el panel en una página simulada, con su servidor, y lo toca como una persona: por su texto o
// su rol. El reloj es falso y se adelanta con `pasar`.
import { act, cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { StrictMode } from 'react';
import { afterEach, beforeEach, expect, vi } from 'vitest';

import { CLAVE, NOMBRE_LARGO, TODAS, USUARIO } from './datos';
import { vigilarHuellas } from './huellas';
import { crearServidor, type Servidor } from './servidor';

export const SEGUNDO = 1000;
export const MINUTO = 60 * SEGUNDO;

const FUERA = '/otra-pagina';
const esperarDeVerdad = globalThis.setTimeout;
let secretos: string[] = [];
let huellas: ReturnType<typeof vigilarHuellas>;
let codigo = 0;

/** El servidor de la prueba en curso. */
export let servidor: Servidor;

/** Cambia las bodegas que hay. Antes de `abrir`. */
export function conBodegas(...bodegas: Parameters<typeof crearServidor>) {
  servidor = crearServidor(...bodegas);
  servidor.instalar();
  for (const { nombre, celular } of bodegas[0] ?? []) {
    secretos.push(nombre, ...(celular ? [celular] : []));
  }
}

/** Los códigos de PIN que ya dio el servidor, juntos y como se muestran (021). */
export const codigosDePin = () =>
  servidor.codigos.flatMap((codigo) => [codigo, codigo.replace(/(....)(....)/, '$1 $2 ')]);

/** Lo que tampoco puede quedar en el navegador, además de tokens, nombres y celulares. */
export const esSecreto = (...textos: string[]) => void secretos.push(...textos);

export const TAMANOS = [
  { ancho: 360, alto: 640 },
  { ancho: 1280, alto: 800 },
];

export function medir({ ancho, alto }: { ancho: number; alto: number }) {
  vi.stubGlobal('innerWidth', ancho);
  vi.stubGlobal('innerHeight', alto);
  vi.stubGlobal('matchMedia', (media: string) => ({
    media,
    matches:
      ancho >= Number(/min-width: *(\d+)/.exec(media)?.[1] ?? 0) &&
      ancho <= Number(/max-width: *(\d+)/.exec(media)?.[1] ?? Infinity),
    addEventListener: () => {},
    removeEventListener: () => {},
  }));
}

/** Se llama una vez por archivo. */
export function prepararPanel() {
  beforeEach(() => {
    vi.useFakeTimers({
      now: Date.UTC(2026, 11, 28, 15),
      toFake: ['setTimeout', 'clearTimeout', 'setInterval', 'clearInterval', 'Date', 'performance'],
    });
    // La computadora puede estar en cualquier parte: las horas se muestran en la de Lima.
    vi.stubEnv('TZ', 'Asia/Tokyo');
    vi.stubGlobal('scrollTo', () => {});
    medir({ ancho: 390, alto: 844 });
    // jsdom no sabe abrir un `<dialog>`.
    const dialogo = HTMLDialogElement.prototype;
    for (const [metodo, open] of [['showModal', true], ['close', false]] as const) {
      if (metodo in dialogo) continue;
      Object.assign(dialogo, {
        [metodo](this: HTMLDialogElement) {
          this.open = open;
        },
      });
    }
    // Lo que había en el navegador antes de abrir el panel.
    window.history.pushState(null, '', FUERA);
    window.history.pushState(null, '', '/');
    document.title = 'Mi Bodega · Panel';
    secretos = [
      CLAVE,
      NOMBRE_LARGO,
      ...TODAS.flatMap(({ nombre, celular }) => [
        nombre,
        celular!,
        celular!.replace(/(...)(...)(...)/, '$1 $2 $3'),
      ]),
    ];
    huellas = vigilarHuellas();
    servidor = crearServidor();
    servidor.instalar();
  });

  afterEach(() => {
    cleanup();
    const todos = [...secretos, ...servidor.tokens, ...codigosDePin()];
    huellas.comprobar(todos);
    const direcciones = servidor.pedidos.map(({ direccion }) => decodeURIComponent(direccion));
    for (const secreto of todos) {
      expect(direcciones.filter((d) => d.includes(secreto))).toEqual([]);
    }
    expect(servidor.violaciones).toEqual([]);
    vi.useRealTimers();
    vi.unstubAllGlobals();
    vi.unstubAllEnvs();
    vi.restoreAllMocks();
  });
}

/** Adelanta el reloj, y deja que lleguen las respuestas y se dibuje lo que cambió. */
export async function pasar(ms = 0) {
  await act(async () => {
    await vi.advanceTimersByTimeAsync(ms);
    for (let vuelta = 0; vuelta < 6; vuelta += 1) {
      await new Promise((listo) => esperarDeVerdad(listo, 1));
      // El historial de jsdom también anda con el reloj falso.
      await vi.advanceTimersByTimeAsync(1);
    }
  });
}

/** Abre la página. Otra vez es recargarla: de la memoria no queda nada. */
export async function abrir() {
  cleanup();
  vi.resetModules();
  const { App } = await import('../App');
  render(
    <StrictMode>
      <App />
    </StrictMode>,
  );
  await pasar();
}

export async function atras() {
  window.history.back();
  await pasar(100);
}

/** En un navegador, «Atrás» de más se va a la página de antes. */
export const sigueEnElPanel = () => expect(window.location.pathname).not.toBe(FUERA);

export async function adelante() {
  window.history.forward();
  await pasar(100);
}

// ---- Leer

const junto = (texto: string | null) => (texto ?? '').replace(/\s+/g, ' ').trim();

/** Todo lo que dice la página, con cualquier espacio como uno solo. */
export const pagina = () => junto(document.body.textContent);

/** Ningún código de PIN está en la página: ni a la vista, ni en una casilla, ni en un atributo. */
export function sinCodigoALaVista() {
  const valores = [...document.querySelectorAll('input, textarea')].map(
    (e) => (e as HTMLInputElement).value,
  );
  const todo = [document.documentElement.outerHTML, document.title, ...valores]
    .join(' ')
    .replace(/&nbsp;|\s/g, '');
  for (const codigo of servidor.codigos) expect(todo).not.toContain(codigo);
}

export const seLee = (...textos: string[]) => {
  for (const texto of textos) expect(pagina()).toContain(texto);
};

export const noSeLee = (...textos: string[]) => {
  for (const texto of textos) expect(pagina()).not.toContain(texto);
};

/** Se lee, y también lo dice un lector de pantalla cuando aparece. */
export function avisa(texto: string) {
  seLee(texto);
  const avisos = document.querySelectorAll('[role=alert],[role=status],[aria-live],output');
  expect([...avisos].map((a) => junto(a.textContent)).filter((a) => a.includes(texto))).not.toEqual(
    [],
  );
}

/** El teclado quedó en ese aviso, y no en la página entera. */
export function tecladoEn(texto: string) {
  const enfocado = document.activeElement;
  expect(enfocado?.closest('[role=alert],[role=status],[aria-live],output')).toBeTruthy();
  expect(junto(enfocado!.textContent)).toContain(texto);
}

export const boton = (nombre: string) => screen.getByRole('button', { name: nombre });
export const hayBoton = (nombre: string) =>
  screen.queryByRole('button', { name: nombre }) !== null;
/** El botón está, y no se puede tocar. */
export const seApago = (nombre: string) => expect(apagado(boton(nombre)), nombre).toBe(true);
export const casilla = (nombre: string) => screen.getByLabelText<HTMLInputElement>(nombre);
export const opcion = (nombre: string | RegExp) => screen.getByRole('radio', { name: nombre });

export const marcada = (cual: HTMLElement) =>
  cual instanceof HTMLInputElement ? cual.checked : cual.getAttribute('aria-checked') === 'true';

export const apagado = (cual: HTMLElement) =>
  cual.matches(':disabled') || cual.closest('[aria-disabled=true]') !== null;

/** Lo que se toca de una bodega de la lista: toda su fila. */
export function fila(nombre: string): HTMLElement {
  const filas = [...document.querySelectorAll<HTMLElement>('a[href], button')];
  const suya = filas.find((f) => junto(f.textContent).includes(nombre));
  if (!suya) throw new Error(`No hay una fila para tocar con «${nombre}» en: ${pagina()}`);
  return suya;
}

/** Un pago de «Pagos anotados», por su lugar. */
export const pagos = () => screen.queryAllByRole('listitem');
export const dice = (elemento: HTMLElement) => junto(elemento.textContent);
export const dentro = within;

/** Estamos en «Ingreso», sin nada de ninguna bodega a la vista. */
export function estaEnIngreso() {
  seLee('Panel de Mi Bodega');
  expect(casilla('Contraseña').value).toBe('');
  expect(casilla('Código de 6 números').value).toBe('');
  const conCasillas = `${document.body.innerHTML} ${[...document.querySelectorAll('input')].map((i) => i.value).join(' ')}`;
  for (const secreto of [...secretos, ...codigosDePin()]) expect(conCasillas).not.toContain(secreto);
}

export function estaEnBodegas() {
  expect(screen.getByRole('heading', { name: 'Bodegas' })).toBeTruthy();
  expect(hayBoton('Salir')).toBe(true);
}

/** Todo se usa con teclado: lo que se toca es un botón, un enlace o una casilla de verdad. */
export function seUsaConTeclado() {
  for (const rol of ['button', 'link', 'radio', 'checkbox', 'textbox'] as const) {
    for (const cual of screen.queryAllByRole(rol)) {
      expect(['BUTTON', 'A', 'INPUT']).toContain(cual.tagName);
      if (rol !== 'radio') expect(cual.tabIndex).toBeGreaterThanOrEqual(0);
    }
  }
}

// ---- Tocar

export async function tocar(cual: HTMLElement) {
  // Un navegador no le avisa a lo apagado que lo tocaron; jsdom, a veces sí.
  if (!cual.matches(':disabled')) {
    fireEvent.pointerDown(cual);
    fireEvent.mouseDown(cual);
    cual.focus();
    fireEvent.click(cual);
  }
  await pasar();
}

/** Dos toques seguidos, antes de que la página alcance a dibujar nada. */
export async function tocarDosVeces(cual: HTMLElement) {
  fireEvent.click(cual);
  if (cual.isConnected) fireEvent.click(cual);
  await pasar();
}

export const escribir = (cual: HTMLInputElement, texto: string) => {
  cual.focus();
  fireEvent.keyDown(cual);
  fireEvent.change(cual, { target: { value: texto } });
};

/** Escribe y da «Enter», por si la búsqueda lo espera; y un segundo, por si se busca al escribir. */
export async function buscar(texto: string) {
  const caja = casilla('Busca por nombre o celular');
  escribir(caja, texto);
  fireEvent.keyDown(caja, { key: 'Enter' });
  if (caja.form) fireEvent.submit(caja.form);
  await pasar(SEGUNDO);
}

/** Un código de 6 cifras que no se usó antes. */
export const otroCodigo = () => String(480_000 + (codigo += 1));

export function llenarIngreso(clave = CLAVE, conCodigo = otroCodigo()) {
  escribir(casilla('Usuario'), USUARIO);
  escribir(casilla('Contraseña'), clave);
  escribir(casilla('Código de 6 números'), conCodigo);
}

export async function entrar() {
  llenarIngreso();
  await tocar(boton('Entrar'));
}

/** Entra y abre una bodega desde «Todas». */
export async function verBodega(nombre: string) {
  await tocar(boton('Todas'));
  await tocar(fila(nombre));
}

export async function llenarActivacion(plan: 'Básico' | 'Negocio', meses: number, monto: string) {
  await tocar(opcion(new RegExp(`^${plan}`)));
  await tocar(opcion(String(meses)));
  escribir(casilla('¿Cuánto te pagó?'), monto);
  await pasar();
}

/** Entra, abre «Bodega Rosita» y su formulario. */
export async function abrirFormulario(nombre = 'Bodega Rosita') {
  await abrir();
  await entrar();
  await verBodega(nombre);
  await tocar(boton('Activar o ampliar'));
}
