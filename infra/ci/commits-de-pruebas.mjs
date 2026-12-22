#!/usr/bin/env node
// Revisa que todo commit que toca pruebas tenga título «test(NNN): …».
// Mira los commits de HEAD que no están en origin/main (todos, si no existe origin/main).
// En la rama main no revisa nada. Sale con 1 si encuentra alguno incumplido.
import { execFileSync } from 'node:child_process';
import { esPrueba } from '../../.claude/hooks/reglas.mjs';

// Commits con excepción documentada. Su SHA completo → motivo. No se reescribe historial.
const EXCEPCIONES = new Map([
  [
    'a6ceda3f95d2a00731e5dd235c139a46fa97727b',
    'spec 001: el backend escribió sus propias pruebas (excepción de tasks.md) y el orquestador no separó los commits',
  ],
]);

const git = (...args) => execFileSync('git', args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
const hayRef = (ref) => {
  try {
    git('rev-parse', '--verify', '-q', ref);
    return true;
  } catch {
    return false;
  }
};

if (git('rev-parse', '--abbrev-ref', 'HEAD').trim() === 'main') {
  console.log('Rama main: no se revisan títulos de commits.');
  process.exit(0);
}

const rango = hayRef('origin/main') ? ['origin/main..HEAD'] : ['HEAD'];
const commits = git('rev-list', '--no-merges', ...rango).split('\n').filter(Boolean);

const incumplidos = [];
for (const sha of commits) {
  if (EXCEPCIONES.has(sha)) {
    console.log(`Excepción: ${sha} ${EXCEPCIONES.get(sha)}`);
    continue;
  }
  const archivos = git('diff-tree', '--root', '--no-commit-id', '--name-only', '-r', sha)
    .split('\n').filter(Boolean);
  if (!archivos.some(esPrueba)) continue;
  const titulo = git('log', '-1', '--format=%s', sha).trim();
  if (!/^test\(\d{3}\): /.test(titulo)) incumplidos.push({ sha: sha.slice(0, 10), titulo });
}

if (incumplidos.length) {
  console.error('Commits que tocan pruebas sin título «test(NNN): …»:');
  for (const { sha, titulo } of incumplidos) console.error(`  ${sha} ${titulo}`);
  console.error('Sepáralos y titúlalos «test(NNN): …».');
  process.exit(1);
}
console.log(`Commits revisados: ${commits.length}. Todos los que tocan pruebas cumplen.`);
