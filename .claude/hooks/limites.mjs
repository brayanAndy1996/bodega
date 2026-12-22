#!/usr/bin/env node
// Hook PreToolUse de la fábrica (anexo D de la spec 001). Lee el JSON de la entrada
// estándar y decide: sale con 0 para permitir, con 2 para bloquear (mensaje en la
// salida de error), con 1 si ni siquiera se pudo leer el JSON.
import { execFileSync } from 'node:child_process';
import { readFileSync, writeSync } from 'node:fs';
import path from 'node:path';
import { MOTIVO, ROLES, puedeEscribir, rutasEscritas, ubicar } from './reglas.mjs';

const CAMPOS = ['file_path', 'notebook_path', 'path', 'pattern', 'glob', 'command'];
const ROLES_SIN_HOLDOUT = ['backend', 'frontend'];
const QUE_HACER = {
  [MOTIVO.prueba]: 'si la prueba parece mal, repórtalo al orquestador y detente',
  [MOTIVO.generado]: 'usa el comando que lo genera; no lo edites a mano',
  [MOTIVO.contratos]: 'repórtalo al orquestador: el arquitecto cambia los tipos',
  [MOTIVO.fuera]: 'trabaja solo en las carpetas de tu rol',
  [MOTIVO.comando]: 'escribe las rutas explícitas en el comando',
  [MOTIVO.holdout]: 'sigue con tu tarea sin esa ruta',
};

const escribir = (fd, texto) => writeSync(fd, texto);

// Archivos que git conoce bajo una ruta (carpetas y * incluidos).
function archivosDe(rel, base) {
  try {
    return execFileSync('git', ['ls-files', '--', rel || '.'], {
      cwd: base,
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'ignore'],
    }).split('\n').filter(Boolean);
  } catch {
    return [];
  }
}

function revisarRuta(rol, absoluta, raiz) {
  const u = ubicar(absoluta, raiz);
  if (!u) return null; // fuera del repositorio: carpeta temporal
  const motivo = puedeEscribir(rol, u.rel);
  return motivo ? { ruta: u.rel, motivo } : null;
}

function decidir(rol, herramienta, entrada, raiz, cwd) {
  const datos = entrada.tool_input ?? {};

  if (ROLES_SIN_HOLDOUT.includes(rol)) {
    for (const campo of CAMPOS) {
      const valor = datos[campo];
      if (valor !== undefined && String(valor).toLowerCase().includes('holdout')) {
        return { ruta: String(valor), motivo: MOTIVO.holdout };
      }
    }
  }

  if (['Read', 'Grep', 'Glob'].includes(herramienta)) return null;

  if (['Edit', 'Write', 'NotebookEdit'].includes(herramienta)) {
    const p = datos.file_path ?? datos.notebook_path;
    return p === undefined ? null : revisarRuta(rol, path.resolve(cwd, String(p)), raiz);
  }

  if (herramienta === 'Bash') {
    for (const e of rutasEscritas(String(datos.command ?? ''), cwd)) {
      if (e.bloqueo) return { ruta: e.ruta, motivo: e.bloqueo };
      if (e.sinResolver) {
        if (/(^|\/)tests(\/|$)|\.test\.tsx?$/.test(e.ruta) && rol !== 'tester') {
          return { ruta: e.ruta, motivo: MOTIVO.prueba };
        }
        continue;
      }
      const directa = revisarRuta(rol, e.ruta, raiz);
      if (directa) return directa;
      if (e.destruye) {
        const u = ubicar(e.ruta, raiz);
        if (u) {
          for (const archivo of archivosDe(u.rel, u.base)) {
            const motivo = puedeEscribir(rol, archivo);
            if (motivo) return { ruta: archivo, motivo };
          }
        }
      }
    }
  }
  return null;
}

function mensaje(rol, { ruta, motivo }) {
  if (motivo === MOTIVO.holdout) {
    return `Bloqueado: el rol «${rol}» no puede usar rutas con «holdout» («${ruta}»).\n`
      + `Motivo: ${motivo}.\nQué hacer: ${QUE_HACER[motivo]}.\n`;
  }
  return `Bloqueado: el rol «${rol}» no puede escribir «${ruta}».\n`
    + `Motivo: ${motivo}.\nQué hacer: ${QUE_HACER[motivo]}.\n`;
}

function principal() {
  let entrada;
  try {
    entrada = JSON.parse(readFileSync(0, 'utf8'));
  } catch {
    escribir(2, 'limites: no se pudo leer la entrada del hook.\n');
    process.exit(1);
  }

  const rol = entrada?.agent_type;
  if (!ROLES.includes(rol)) process.exit(0);

  const raiz = process.env.CLAUDE_PROJECT_DIR || entrada.cwd || process.cwd();
  const cwd = entrada.cwd || raiz;

  try {
    const bloqueo = decidir(rol, entrada.tool_name, entrada, raiz, cwd);
    if (bloqueo) {
      escribir(2, mensaje(rol, bloqueo));
      process.exit(2);
    }
    process.exit(0);
  } catch (error) {
    escribir(2, `Bloqueado: el hook no pudo revisar la acción del rol «${rol}» (${error.message}).\n`
      + 'Qué hacer: repórtalo al orquestador y detente.\n');
    process.exit(2);
  }
}

principal();
