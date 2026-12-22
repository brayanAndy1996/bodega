// Reglas del hook de límites por rol (anexo D de la spec 001).
// Funciones puras: no escriben nada. Solo Node, sin dependencias.
import { existsSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';

export const ROLES = ['arquitecto', 'backend', 'frontend', 'tester', 'adversario', 'devops'];

export const MOTIVO = {
  prueba: 'las pruebas las escribe el tester',
  generado: 'es un archivo generado: usa su comando',
  contratos: 'los tipos de la API los cambia el arquitecto',
  fuera: 'está fuera de las carpetas de tu rol',
  holdout: 'los escenarios ocultos no se leen ni se nombran',
  comando: 'este comando puede tocar cualquier archivo: escribe las rutas',
};

const CARPETAS_CON_PRUEBAS = ['api', 'app', 'panel', 'cliente'];
const GENERADOS = ['cliente/openapi.json', 'cliente/src/esquema.d.ts'];
const GENERADOS_EN_CARPETA = ['vectores', 'api/.sqlx'];

const ESCRITURA = new Set([
  'sed', 'perl', 'tee', 'touch', 'truncate', 'rm', 'rmdir', 'unlink', 'mv',
  'cp', 'ln', 'install', 'rsync', 'dd',
]);
const SUBCOMANDOS_GIT_ESCRITURA = new Set([
  'rm', 'mv', 'restore', 'checkout', 'stash', 'apply', 'clean', 'reset',
]);
const PREFIJOS = new Set(['sudo', 'env', 'time']);
const PALABRAS_DE_CONTROL = new Set([
  'if', 'then', 'elif', 'else', 'while', 'until', 'do', '!', '{', '(',
]);
const ASIGNACION = /^[A-Za-z_][A-Za-z0-9_]*=/;

const normal = (ruta) => ruta.replace(/\\/g, '/');
const dentro = (ruta, carpeta) => ruta === carpeta || ruta.startsWith(`${carpeta}/`);

// Una ruta es de prueba si está en api/, app/, panel/ o cliente/ y tiene una
// carpeta tests (la carpeta sola también cuenta) o termina en .test.ts/.test.tsx.
export function esPrueba(ruta) {
  const partes = normal(ruta).split('/');
  if (!CARPETAS_CON_PRUEBAS.includes(partes[0])) return false;
  return partes.includes('tests') || /\.test\.tsx?$/.test(partes.at(-1));
}

function esGenerado(r) {
  return GENERADOS.includes(r) || GENERADOS_EN_CARPETA.some((c) => dentro(r, c));
}

// Devuelve null si el rol puede escribir la ruta (relativa al repositorio), o el motivo.
export function puedeEscribir(rol, ruta) {
  const r = normal(ruta);
  if (esGenerado(r)) return MOTIVO.generado;
  if (esPrueba(r)) {
    if (rol === 'tester') return null;
    if (rol === 'adversario' && path.posix.basename(r).startsWith('adversarial')) return null;
    return MOTIVO.prueba;
  }
  switch (rol) {
    case 'arquitecto':
      return ['docs', '.claude', 'api'].some((c) => dentro(r, c)) || r === 'CLAUDE.md'
        ? null : MOTIVO.fuera;
    case 'backend':
      if (dentro(r, 'api/crates/contratos')) return MOTIVO.contratos;
      return dentro(r, 'api') ? null : MOTIVO.fuera;
    case 'frontend':
      return ['app', 'panel', 'cliente'].some((c) => dentro(r, c))
        || ['package.json', 'package-lock.json'].includes(r) ? null : MOTIVO.fuera;
    case 'tester':
      return /^docs\/specs\/[^/]+\/resultados\.md$/.test(r)
        || /^docs\/specs\/[^/]+\/holdout(\/|$)/.test(r) ? null : MOTIVO.fuera;
    case 'devops':
      return ['infra', '.github', 'docs/specs', '.claude/hooks'].some((c) => dentro(r, c))
        || ['.claude/settings.json', 'README.md', '.gitignore', '.env.ejemplo'].includes(r)
        ? null : MOTIVO.fuera;
    default:
      return MOTIVO.fuera;
  }
}

// Convierte una ruta absoluta en ruta relativa a la raíz del repositorio. Dentro de
// .claude/worktrees/<nombre>/ la raíz es esa carpeta. Fuera del repositorio, null.
export function ubicar(absoluta, raiz) {
  const p = absoluta.split(path.sep).join('/');
  const marca = '/.claude/worktrees/';
  const i = p.indexOf(marca);
  if (i >= 0) {
    const resto = p.slice(i + marca.length);
    const j = resto.indexOf('/');
    if (j >= 0) {
      return { base: p.slice(0, i + marca.length + j), rel: resto.slice(j + 1) };
    }
  }
  const rel = path.relative(raiz, absoluta).split(path.sep).join('/');
  if (rel === '..' || rel.startsWith('../') || path.isAbsolute(rel)) return null;
  return { base: raiz, rel };
}

// Quita el contenido de los heredocs y conserva la línea que los abre.
export function quitarHeredocs(texto) {
  const salida = [];
  const pendientes = [];
  for (const linea of texto.split('\n')) {
    if (pendientes.length) {
      const { sangria, delimitador } = pendientes[0];
      const comparada = sangria ? linea.replace(/^\t+/, '') : linea;
      if (comparada === delimitador) pendientes.shift();
      continue;
    }
    salida.push(linea);
    for (const m of linea.matchAll(/(?<!<)<<(-?)[ \t]*(["']?)([A-Za-z_][A-Za-z0-9_]*)\2/g)) {
      pendientes.push({ sangria: m[1] === '-', delimitador: m[3] });
    }
  }
  return salida.join('\n');
}

// Parte el texto en segmentos (separados por ; && || | y saltos de línea). Cada segmento
// trae sus palabras y los destinos de sus redirecciones (>, >>, >|, &>, 2>).
export function partirComando(texto) {
  const segmentos = [];
  const nuevo = () => ({ palabras: [], redirs: [] });
  let seg = nuevo();
  let palabra = null;
  let destino = null; // 'salida' | 'entrada' | null: la palabra siguiente es destino de una redirección
  let sinDescriptor = false; // venía de >&: la palabra puede ser un descriptor (1, -)
  let i = 0;
  const n = texto.length;

  function cerrarPalabra() {
    if (palabra === null) return;
    if (destino === 'salida') {
      if (!(sinDescriptor && /^(\d+|-)$/.test(palabra))) seg.redirs.push(palabra);
    } else if (destino === null) {
      seg.palabras.push(palabra);
    }
    palabra = null;
    destino = null;
    sinDescriptor = false;
  }

  function cerrarSegmento() {
    cerrarPalabra();
    if (seg.palabras.length || seg.redirs.length) segmentos.push(seg);
    seg = nuevo();
    destino = null;
    sinDescriptor = false;
  }

  while (i < n) {
    const c = texto[i];
    if (c === "'") {
      const fin = texto.indexOf("'", i + 1);
      const cierre = fin < 0 ? n : fin;
      palabra = (palabra ?? '') + texto.slice(i + 1, cierre);
      i = cierre + 1;
    } else if (c === '"') {
      i++;
      let s = '';
      while (i < n && texto[i] !== '"') {
        if (texto[i] === '\\' && i + 1 < n && '"\\$`\n'.includes(texto[i + 1])) {
          s += texto[i + 1];
          i += 2;
        } else {
          s += texto[i];
          i++;
        }
      }
      i++;
      palabra = (palabra ?? '') + s;
    } else if (c === '\\' && i + 1 < n) {
      palabra = (palabra ?? '') + texto[i + 1];
      i += 2;
    } else if (c === ' ' || c === '\t' || c === '\r') {
      cerrarPalabra();
      i++;
    } else if (c === '\n' || c === ';' || c === '(' || c === ')') {
      cerrarSegmento();
      i++;
    } else if (c === '|') {
      cerrarSegmento();
      i += texto[i + 1] === '|' ? 2 : 1;
    } else if (c === '&') {
      if (texto[i + 1] === '>') {
        cerrarPalabra();
        i++; // el > lo trata el bloque siguiente
      } else {
        cerrarSegmento();
        i += texto[i + 1] === '&' ? 2 : 1;
      }
    } else if (c === '>') {
      if (palabra !== null && /^\d+$/.test(palabra)) palabra = null; // 2>: el descriptor no cuenta
      else cerrarPalabra();
      i++;
      if (texto[i] === '>' || texto[i] === '|') i++;
      destino = 'salida';
      if (texto[i] === '&') {
        sinDescriptor = true;
        i++;
      }
    } else if (c === '<') {
      cerrarPalabra();
      while (texto[i] === '<') i++;
      if (texto[i] === '-') i++;
      destino = 'entrada';
    } else if (c === '#' && palabra === null) {
      while (i < n && texto[i] !== '\n') i++;
    } else {
      palabra = (palabra ?? '') + c;
      i++;
    }
  }
  cerrarSegmento();
  return segmentos;
}

// Lista de {ruta, destruye} que un comando de Bash escribe. Las entradas con
// `bloqueo` son comandos que no se pueden revisar; `sinResolver` marca rutas con $ o acento grave.
export function rutasEscritas(comando, cwd) {
  const salida = [];
  analizar(quitarHeredocs(comando), { dir: cwd }, salida);
  return salida;
}

function analizar(texto, estado, salida) {
  for (const seg of partirComando(texto)) {
    for (const r of seg.redirs) {
      if (r === '/dev/null' || /^&?\d+$/.test(r)) continue;
      salida.push(entrada(r, estado));
    }
    const w = seg.palabras;
    let k = 0;
    while (k < w.length && (ASIGNACION.test(w[k]) || PREFIJOS.has(w[k]) || PALABRAS_DE_CONTROL.has(w[k]))) {
      const p = w[k++];
      if (PREFIJOS.has(p)) while (k < w.length && w[k].startsWith('-')) k++;
    }
    if (k >= w.length) continue;
    ejecutar(path.posix.basename(w[k]), w.slice(k + 1), estado, salida);
  }
}

function entrada(valor, estado, destruye = false) {
  if (/[$`]/.test(valor)) return { ruta: valor, destruye, sinResolver: true };
  return { ruta: path.resolve(estado.dir, valor), destruye };
}

const bloqueo = (texto) => ({ ruta: texto, destruye: false, bloqueo: MOTIVO.comando });
const posicionales = (lista) => lista.filter((a) => !a.startsWith('-'));
const enSitio = (a) => a === '--in-place' || a.startsWith('--in-place=') || /^-[A-Za-z]*i/.test(a);

function escribe(lista) {
  if (!lista.length) return false;
  const c = path.posix.basename(lista[0]);
  if (c === 'git') {
    return SUBCOMANDOS_GIT_ESCRITURA.has(lista.slice(1).find((a) => !a.startsWith('-')));
  }
  return ESCRITURA.has(c);
}

function ejecutar(cmd, args, estado, salida) {
  switch (cmd) {
    case 'cd':
      if (args[0] !== '-') estado.dir = path.resolve(estado.dir, args[0] ?? os.homedir());
      return;
    case 'git':
      return git(args, estado, salida);
    case 'sed':
    case 'perl':
      if (args.some(enSitio)) for (const f of archivosDeScript(args)) salida.push(entrada(f, estado));
      return;
    case 'tee':
    case 'touch':
    case 'unlink':
      for (const p of posicionales(args)) salida.push(entrada(p, estado));
      return;
    case 'rm':
    case 'rmdir':
    case 'mv':
      for (const p of posicionales(args)) salida.push(entrada(p, estado, true));
      return;
    case 'truncate':
      for (const p of truncado(args)) salida.push(entrada(p, estado));
      return;
    case 'cp':
    case 'ln':
    case 'install':
    case 'rsync':
      for (const p of destinoDeCopia(args)) salida.push(entrada(p, estado));
      return;
    case 'dd':
      for (const a of args) if (a.startsWith('of=')) salida.push(entrada(a.slice(3), estado));
      return;
    case 'xargs':
      if (args.some((_, k) => escribe(args.slice(k)))) salida.push(bloqueo('xargs'));
      return;
    case 'find':
      if (args.includes('-delete')) salida.push(bloqueo('find -delete'));
      if (args.includes('-exec') && escribe(args.slice(args.indexOf('-exec') + 1))) {
        salida.push(bloqueo('find -exec'));
      }
      return;
    case 'bash':
    case 'sh': {
      const k = args.findIndex((a) => /^-[a-z]*c$/.test(a));
      if (k >= 0 && args[k + 1] !== undefined) analizar(args[k + 1], { dir: estado.dir }, salida);
      return;
    }
    default:
      return;
  }
}

function git(args, estado, salida) {
  let k = 0;
  while (k < args.length) {
    const a = args[k];
    if (a === '-C') {
      estado.dir = path.resolve(estado.dir, args[k + 1] ?? '.');
      k += 2;
    } else if (a === '-c') {
      k += 2;
    } else if (a.startsWith('-')) {
      k++;
    } else {
      break;
    }
  }
  const sub = args[k];
  const resto = args.slice(k + 1);
  const pos = posicionales(resto);
  const guion = resto.indexOf('--');
  const tras = guion >= 0 ? resto.slice(guion + 1) : null;
  const rutasTras = () => (tras && tras.length ? tras : ['.']);
  switch (sub) {
    case 'rm':
    case 'mv':
      for (const p of pos) salida.push(entrada(p, estado, true));
      return;
    case 'restore':
      for (const p of tras ?? (pos.length ? pos : ['.'])) salida.push(entrada(p, estado, true));
      return;
    case 'checkout':
      if (tras) {
        for (const p of rutasTras()) salida.push(entrada(p, estado, true));
      } else if (pos.length && existsSync(path.resolve(estado.dir, pos[0]))) {
        salida.push(entrada(pos[0], estado, true));
      }
      return;
    case 'stash':
    case 'apply':
    case 'clean':
      salida.push(bloqueo(`git ${sub}`));
      return;
    case 'reset':
      if (resto.includes('--hard')) salida.push(bloqueo('git reset --hard'));
      return;
    default:
      return;
  }
}

function truncado(args) {
  const out = [];
  for (let k = 0; k < args.length; k++) {
    const a = args[k];
    if (a === '-s' || a === '--size') {
      k++;
      continue;
    }
    if (!a.startsWith('-')) out.push(a);
  }
  return out;
}

function destinoDeCopia(args) {
  let t = null;
  const pos = [];
  for (let k = 0; k < args.length; k++) {
    const a = args[k];
    if (a === '-t' || a === '--target-directory') {
      t = args[k + 1] ?? '.';
      k++;
    } else if (a.startsWith('--target-directory=')) {
      t = a.slice('--target-directory='.length);
    } else if (!a.startsWith('-')) {
      pos.push(a);
    }
  }
  if (t !== null) return [t];
  return pos.length ? [pos[pos.length - 1]] : [];
}

// sed y perl: el primer argumento sin guion es la expresión, salvo que haya -e, -f o -pe.
function archivosDeScript(args) {
  const conScript = args.some((a) => ['-e', '-f', '-pe'].includes(a) || a.startsWith('--expression'));
  const archivos = [];
  let expresion = false;
  for (let k = 0; k < args.length; k++) {
    const a = args[k];
    if (['-e', '-f', '-pe'].includes(a)) {
      k++;
      continue;
    }
    if (a.startsWith('-')) continue;
    if (!conScript && !expresion) {
      expresion = true;
      continue;
    }
    archivos.push(a);
  }
  return archivos;
}
