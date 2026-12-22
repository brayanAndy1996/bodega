// Apoyo común de las pruebas de la app (spec 002). No es una prueba: Jest no la ejecuta.
// Simula lo que solo existe en un celular (almacén seguro, identificadores) y el servidor.
import { act, fireEvent, renderRouter, screen, waitFor } from 'expo-router/testing-library';
import { Alert, StyleSheet } from 'react-native';
import type { TestInstance } from 'test-renderer';

import contrato from '../../../../cliente/openapi.json';

// ---------------------------------------------------------------- expo-secure-store

export const almacen = new Map<string, string>();
/** Milisegundos que tarda cada operación del almacén, como en un celular lento. */
export const demora = { ms: 0 };

const tardar = () =>
  demora.ms ? new Promise<void>((listo) => setTimeout(listo, demora.ms)) : Promise.resolve();

export const almacenSeguro = {
  isAvailableAsync: () => Promise.resolve(true),
  getItemAsync: async (clave: string) => {
    await tardar();
    return almacen.get(clave) ?? null;
  },
  setItemAsync: async (clave: string, valor: string) => {
    await tardar();
    almacen.set(clave, valor);
  },
  deleteItemAsync: async (clave: string) => {
    await tardar();
    almacen.delete(clave);
  },
  getItem: (clave: string) => almacen.get(clave) ?? null,
  setItem: (clave: string, valor: string) => void almacen.set(clave, valor),
};

// ---------------------------------------------------------------- expo-crypto

export const uuid = (n: number) => `00000000-0000-4000-8000-${String(n).padStart(12, '0')}`;
export const UUID = /^00000000-0000-4000-8000-\d{12}$/;
let creados = 0;
export const cripto = { randomUUID: () => uuid(++creados) };

// ---------------------------------------------------------------- datos inventados

export const TOKEN = '0f'.repeat(32);
export const OTRO_TOKEN = '9c'.repeat(32);
export const BODEGA = { id: uuid(900000), nombre: 'Bodega inventada' };
export const DISPOSITIVO = uuid(800000);
export const LECHE = {
  id: uuid(700000),
  nombre: 'Leche de ejemplo',
  se_vende_por: 'unidad' as const,
  precio: 450,
};

export const MENSAJE = {
  credenciales: 'El celular o el PIN no son correctos.',
  sesionCerrada: 'Vuelve a entrar con tu celular y tu PIN.',
  celularRegistrado: 'Ese celular ya tiene una cuenta. Toca «Ya tengo cuenta».',
  pinFacil: 'Ese PIN es fácil de adivinar. Elige otro.',
  celularInvalido: 'Escribe un celular de 9 números que empiece en 9.',
  noDisponible: 'El servidor no responde. Prueba de nuevo en un minuto.',
  pinDistintos: 'Los dos PIN no son iguales.',
  sinConexion: 'No hay conexión con el servidor. Revisa tu internet y prueba de nuevo.',
};

export function guardarSesion() {
  almacen.set('dispositivo', DISPOSITIVO);
  almacen.set('sesion', JSON.stringify({ token: TOKEN, bodega: BODEGA }));
}

export const sesionGuardada = (): unknown => {
  const texto = almacen.get('sesion');
  return texto === undefined ? undefined : (JSON.parse(texto) as unknown);
};

// ---------------------------------------------------------------- servidor simulado

export type Operacion = 'registrar_bodega' | 'ingresar' | 'salir' | 'listar_productos';

export type Pedido = {
  operacion: Operacion;
  metodo: string;
  url: string;
  ruta: string;
  autorizacion: string | null;
  tipo: string | null;
  cuerpo: Record<string, string> | null;
};

/** `sin_conexion`: la red falla. `colgado`: el servidor no contesta nunca. */
export type Respuesta =
  | { status: number; cuerpo?: unknown; texto?: string }
  | 'sin_conexion'
  | 'colgado';

export const error = (status: number, codigo: string, mensaje: string): Respuesta => ({
  status,
  cuerpo: { codigo, mensaje },
});

type Ruta = {
  operationId: string;
  security?: unknown[];
  requestBody?: { content: Record<string, { schema: { $ref: string } }> };
};
const rutas = contrato.paths as unknown as Record<string, Record<string, Ruta>>;
const esquemas = contrato.components.schemas as unknown as Record<string, { required?: string[] }>;

function buscarRuta(metodo: string, ruta: string): Ruta | undefined {
  for (const [plantilla, metodos] of Object.entries(rutas)) {
    const patron = new RegExp(`^${plantilla.replace(/\{[^}]+\}/g, '[^/?]+')}$`);
    const operacion = metodos[metodo.toLowerCase()];
    if (operacion && patron.test(ruta)) return operacion;
  }
  return undefined;
}

/** Lo que el pedido incumple de `cliente/openapi.json`. */
function revisar(pedido: Pedido, ruta: Ruta): string[] {
  const fallas: string[] = [];
  const nombre = `${pedido.metodo} ${pedido.ruta}`;
  const conSesion = Boolean(ruta.security?.length);
  if (conSesion && !/^Bearer [0-9a-f]{64}$/.test(pedido.autorizacion ?? '')) {
    fallas.push(`${nombre}: falta Authorization: Bearer`);
  }
  if (!conSesion && pedido.autorizacion !== null) fallas.push(`${nombre}: sobra Authorization`);
  const esquema = ruta.requestBody?.content['application/json']?.schema.$ref.split('/').pop();
  if (!esquema) {
    if (pedido.cuerpo !== null) fallas.push(`${nombre}: no lleva cuerpo`);
    return fallas;
  }
  if (!pedido.tipo?.startsWith('application/json')) fallas.push(`${nombre}: falta content-type`);
  const enviados = Object.keys(pedido.cuerpo ?? {}).sort().join(',');
  const pedidos = [...(esquemas[esquema]?.required ?? [])].sort().join(',');
  if (enviados !== pedidos) fallas.push(`${nombre}: campos «${enviados}», se esperaba «${pedidos}»`);
  return fallas;
}

export function instalarServidor() {
  const colas = new Map<Operacion, (Respuesta | Promise<Respuesta>)[]>();

  const servidor = {
    pedidos: [] as Pedido[],
    violaciones: [] as string[],
    productos: [LECHE] as unknown[],
    /** Las próximas respuestas de una operación; después vuelve a la normal. */
    responder(operacion: Operacion, ...respuestas: (Respuesta | Promise<Respuesta>)[]) {
      colas.set(operacion, [...(colas.get(operacion) ?? []), ...respuestas]);
    },
    /** La próxima respuesta no llega hasta llamar a la función devuelta. */
    retener(operacion: Operacion) {
      let soltar: (respuesta: Respuesta) => void = () => {};
      servidor.responder(
        operacion,
        new Promise<Respuesta>((resolver) => {
          soltar = resolver;
        }),
      );
      return (respuesta: Respuesta) => soltar(respuesta);
    },
    de(operacion: Operacion) {
      return servidor.pedidos.filter((p) => p.operacion === operacion);
    },
  };

  function normal(pedido: Pedido): Respuesta {
    switch (pedido.operacion) {
      case 'registrar_bodega':
        return {
          status: 201,
          cuerpo: {
            token: TOKEN,
            bodega: { id: pedido.ruta.split('/').pop(), nombre: pedido.cuerpo?.nombre },
          },
        };
      case 'ingresar':
        return { status: 201, cuerpo: { token: OTRO_TOKEN, bodega: BODEGA } };
      case 'salir':
        return { status: 204 };
      case 'listar_productos':
        return { status: 200, cuerpo: { productos: servidor.productos } };
    }
  }

  globalThis.fetch = (async (entrada: RequestInfo | URL, opciones?: RequestInit) => {
    const request = new Request(entrada, opciones);
    const texto = await request.text();
    const ruta = request.url.replace(/^[a-z]+:\/\/[^/]+/, '');
    const declarada = buscarRuta(request.method, ruta);
    if (!declarada) {
      servidor.violaciones.push(`${request.method} ${ruta}: no está en cliente/openapi.json`);
      return new Response('', { status: 404 });
    }
    const pedido: Pedido = {
      operacion: declarada.operationId as Operacion,
      metodo: request.method,
      url: request.url,
      ruta,
      autorizacion: request.headers.get('authorization'),
      tipo: request.headers.get('content-type'),
      cuerpo: texto ? (JSON.parse(texto) as Record<string, string>) : null,
    };
    servidor.pedidos.push(pedido);
    servidor.violaciones.push(...revisar(pedido, declarada));

    const respuesta = await (colas.get(pedido.operacion)?.shift() ?? normal(pedido));
    if (respuesta === 'sin_conexion') throw new TypeError('Network request failed');
    if (respuesta === 'colgado') {
      return new Promise<Response>((_, fallar) => {
        const signal = opciones?.signal ?? request.signal;
        signal?.addEventListener('abort', () => fallar(new Error('Aborted')));
      });
    }
    const cuerpo =
      respuesta.texto ??
      (respuesta.cuerpo === undefined ? null : JSON.stringify(respuesta.cuerpo));
    return new Response(cuerpo, {
      status: respuesta.status,
      headers: {
        'content-type': respuesta.texto === undefined ? 'application/json' : 'text/html',
      },
    });
  });

  return servidor;
}

/** Lo que la app escribe en el registro o muestra en una ventana de aviso. */
let espias: { mock: { calls: unknown[][] } }[] = [];

/** Deja todo como en un celular recién instalado. */
export function prepararCelular() {
  almacen.clear();
  demora.ms = 0;
  creados = 0;
  espias = (['log', 'info', 'warn', 'error', 'debug'] as const).map((metodo) =>
    jest.spyOn(console, metodo),
  );
  espias.push(jest.spyOn(Alert, 'alert'));
  return instalarServidor();
}

// ---------------------------------------------------------------- usar la app como una persona

export const abrirApp = () => renderRouter('./src/app');

export const avanzar = (ms: number) => act(() => jest.advanceTimersByTimeAsync(ms));

/** El botón o enlace con ese nombre en la pantalla a la vista. */
export const tocable = (nombre: string) =>
  waitFor(() => {
    const hallados = [
      ...screen.queryAllByRole('button', { name: nombre }),
      ...screen.queryAllByRole('link', { name: nombre }),
    ];
    if (hallados.length !== 1) {
      throw new Error(`Se ven ${hallados.length} botones o enlaces «${nombre}», no 1`);
    }
    return hallados[0]!;
  });

export async function tocar(nombre: string) {
  await fireEvent.press(await tocable(nombre));
}

/** La casilla de texto que el lector de pantalla llama así. */
export const campo = (etiqueta: string) =>
  waitFor(() => {
    const hallados = screen.queryAllByLabelText(etiqueta).filter((e) => e.type === 'TextInput');
    if (hallados.length !== 1) {
      throw new Error(`Se ven ${hallados.length} campos «${etiqueta}», no 1`);
    }
    return hallados[0]!;
  });

export async function escribir(etiqueta: string, texto: string) {
  await fireEvent.changeText(await campo(etiqueta), texto);
}

export const escrito = async (etiqueta: string) => (await campo(etiqueta)).props.value as unknown;

export type DatosRegistro = { nombre: string; celular: string; pin: string; repetido?: string };
export const REGISTRO = { nombre: 'Bodega inventada', celular: '900480317', pin: '480216' };

export async function llenarRegistro(datos: DatosRegistro = REGISTRO) {
  await escribir('Nombre de tu bodega', datos.nombre);
  await escribir('Tu celular', datos.celular);
  await escribir('Crea un PIN de 6 números', datos.pin);
  await escribir('Repite el PIN', datos.repetido ?? datos.pin);
}

export async function irARegistro() {
  await abrirApp();
  await tocar('Empezar');
  await campo('Nombre de tu bodega');
}

export async function irAIngreso() {
  await abrirApp();
  await tocar('Ya tengo cuenta');
  await campo('Tu PIN');
}

export async function llenarIngreso(celular = '900480317', pin = '480216') {
  await escribir('Tu celular', celular);
  await escribir('Tu PIN', pin);
}

// ---------------------------------------------------------------- lo que queda a la vista

type Nodo = string | { type: string; props: Record<string, unknown>; children: Nodo[] | null };

/** Todo lo que se puede leer o escuchar: textos, nombres accesibles, avisos y registros. */
function textosExpuestos(): string[] {
  const textos: string[] = [];
  const andar = (nodo: Nodo) => {
    if (typeof nodo === 'string') return void textos.push(nodo);
    const { props } = nodo;
    for (const clave of ['accessibilityLabel', 'accessibilityHint', 'aria-label', 'title']) {
      if (typeof props[clave] === 'string') textos.push(props[clave]);
    }
    textos.push(JSON.stringify(props.accessibilityValue ?? ''));
    // El valor de una casilla oculta con puntos no se ve.
    if (nodo.type === 'TextInput' && !props.secureTextEntry && typeof props.value === 'string') {
      textos.push(props.value);
    }
    // Un texto partido en trozos se lee seguido.
    const hijos = nodo.children ?? [];
    if (hijos.every((h) => typeof h === 'string')) textos.push(hijos.join(''));
    hijos.forEach(andar);
  };
  let arbol: Nodo | Nodo[] | null = null;
  try {
    arbol = screen.toJSON();
  } catch {
    // Las pruebas del cliente no dibujan ninguna pantalla.
  }
  for (const nodo of [arbol ?? []].flat()) andar(nodo);

  for (const llamada of espias.flatMap((espia) => espia.mock.calls)) {
    textos.push(llamada.map((a) => (a instanceof Error ? a.message : JSON.stringify(a))).join(' '));
  }
  return textos;
}

export function expuestoEnAlgunLado(secreto: string): string[] {
  return textosExpuestos().filter((t) => t.replace(/\s/g, '').includes(secreto));
}

// ---------------------------------------------------------------- medidas (CA-15)

type Estilo = Record<string, unknown>;
const estiloDe = (e: TestInstance): Estilo =>
  (StyleSheet.flatten(e.props.style as never) ?? {}) as Estilo;

/** Los elementos de la pantalla a la vista (las de atrás en la pila no cuentan). */
function aLaVista(): TestInstance[] {
  const todos: TestInstance[] = [];
  const andar = (e: TestInstance) => {
    if (e.type === 'RNSScreen' && e.props['aria-hidden'] === true) return;
    if (estiloDe(e).display === 'none') return;
    todos.push(e);
    for (const hijo of e.children) if (typeof hijo !== 'string') andar(hijo);
  };
  if (screen.root) andar(screen.root);
  return todos;
}

const tocables = () =>
  aLaVista().filter(
    (e) =>
      e.props.accessible !== false &&
      (e.type === 'TextInput' ||
        ['onPress', 'onClick', 'onResponderRelease'].some((p) => typeof e.props[p] === 'function')),
  );

const texto = (e: TestInstance): string =>
  e.children.map((h) => (typeof h === 'string' ? h : texto(h))).join('');

const nombreDe = (e: TestInstance): string => {
  const etiqueta = (e.props['aria-label'] ?? e.props.accessibilityLabel) as string | undefined;
  if (etiqueta) return etiqueta.trim();
  return e.type === 'TextInput' ? '' : texto(e).trim();
};

export const nombresTocables = () => tocables().map(nombreDe);

const numero = (v: unknown) => (typeof v === 'number' ? v : undefined);

function medida(e: TestInstance, lado: 'height' | 'width'): number | undefined {
  const estilo = estiloDe(e);
  const [a, b, minimo] =
    lado === 'height' ? ['top', 'bottom', 'minHeight'] : ['left', 'right', 'minWidth'];
  const propias = [numero(estilo[lado]), numero(estilo[minimo])].filter((v) => v !== undefined);
  if (propias.length) return Math.max(...propias);
  // Una casilla que cubre todo su marco mide lo que mide el marco.
  const cubre =
    estilo.position === 'absolute' &&
    (estilo.inset === 0 || (estilo[a] === 0 && estilo[b] === 0));
  return cubre && e.parent ? medida(e.parent, lado) : undefined;
}

function margenDeToque(e: TestInstance, lado: 'height' | 'width'): number {
  const slop = e.props.hitSlop as number | Record<string, number> | undefined;
  if (typeof slop === 'number') return 2 * slop;
  const [a, b] = lado === 'height' ? ['top', 'bottom'] : ['left', 'right'];
  return (slop?.[a] ?? 0) + (slop?.[b] ?? 0);
}

/** Lo que se toca y no llega a 48 × 48. Sin ancho fijo se admite solo si lleva texto. */
export function tocablesChicos(): string[] {
  const chicos: string[] = [];
  for (const e of tocables()) {
    const nombre = nombreDe(e) || e.type;
    const alto = medida(e, 'height');
    if (alto === undefined) chicos.push(`${nombre}: sin height ni minHeight`);
    else if (alto + margenDeToque(e, 'height') < 48) chicos.push(`${nombre}: alto ${alto}`);
    const ancho = medida(e, 'width');
    if (ancho !== undefined && ancho + margenDeToque(e, 'width') < 48) {
      chicos.push(`${nombre}: ancho ${ancho}`);
    }
    if (ancho === undefined && e.type !== 'TextInput' && !texto(e).trim()) {
      chicos.push(`${nombre}: solo icono y sin width ni minWidth`);
    }
  }
  return chicos;
}

/** Textos con letra de menos de 14. Sin `fontSize`, React Native usa 14. */
export function letrasChicas(): string[] {
  const chicas: string[] = [];
  for (const e of aLaVista()) {
    const escribeAlgo = e.type === 'TextInput' || e.children.some((h) => typeof h === 'string');
    if (!escribeAlgo) continue;
    let tamano: number | undefined;
    for (let n: TestInstance | null = e; n && tamano === undefined; n = n.parent) {
      tamano = numero(estiloDe(n).fontSize);
    }
    if ((tamano ?? 14) < 14) chicas.push(`${texto(e) || nombreDe(e)}: ${tamano}`);
  }
  return chicas;
}
