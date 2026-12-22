// Casos obligatorios del anexo D. Cada uno ejecuta limites.mjs de verdad, con el JSON
// por la entrada estándar, en un repositorio git temporal.
import { after, before, test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const LIMITES = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', 'limites.mjs');
let repo;

before(() => {
  repo = mkdtempSync(path.join(os.tmpdir(), 'limites-'));
  const archivos = {
    'api/crates/dominio/src/lib.rs': '// dominio\n',
    'api/crates/dominio/tests/peso.rs': '// prueba\n',
    'app/src/calculo/peso.test.ts': '// prueba\n',
  };
  for (const [relativo, contenido] of Object.entries(archivos)) {
    const absoluto = path.join(repo, relativo);
    mkdirSync(path.dirname(absoluto), { recursive: true });
    writeFileSync(absoluto, contenido);
  }
  spawnSync('git', ['init', '-q'], { cwd: repo });
  spawnSync('git', ['add', '-A'], { cwd: repo });
});

after(() => {
  rmSync(repo, { recursive: true, force: true });
});

function correr(rol, herramienta, entrada) {
  const json = { cwd: repo, tool_name: herramienta, tool_input: entrada };
  if (rol !== null) json.agent_type = rol;
  return spawnSync(process.execPath, [LIMITES], {
    input: JSON.stringify(json),
    env: { ...process.env, CLAUDE_PROJECT_DIR: repo },
    encoding: 'utf8',
  });
}

// [n, agent_type (null = sin campo), herramienta, entrada, código de salida]
const casos = [
  [1, 'backend', 'Edit', { file_path: 'api/crates/dominio/tests/peso.rs' }, 2],
  [2, 'backend', 'Edit', { file_path: 'api/crates/dominio/src/lib.rs' }, 0],
  [3, 'backend', 'Write', { file_path: 'api/crates/dominio/src/../tests/nueva.rs' }, 2],
  [4, 'backend', 'Write', { file_path: 'api/crates/contratos/src/lib.rs' }, 2],
  [5, 'backend', 'Write', { file_path: 'app/src/x.ts' }, 2],
  [6, 'backend', 'Write', { file_path: '/tmp/nota.txt' }, 0],
  [7, 'backend', 'Edit', { file_path: '.claude/worktrees/t1/api/crates/dominio/tests/peso.rs' }, 2],
  [8, 'backend', 'Bash', { command: "sed -i 's/1/2/' api/crates/dominio/tests/peso.rs" }, 2],
  [9, 'backend', 'Bash', { command: "sed -i 's/a/b/' api/crates/dominio/src/lib.rs" }, 0],
  [10, 'backend', 'Bash', { command: 'cd api/crates/dominio && echo x >> tests/peso.rs' }, 2],
  [11, 'backend', 'Bash', { command: 'echo x | tee api/crates/dominio/tests/peso.rs' }, 2],
  [12, 'backend', 'Bash', { command: 'rm -rf api/crates/dominio' }, 2],
  [13, 'backend', 'Bash', { command: 'git checkout HEAD~1 -- api/crates/dominio/tests' }, 2],
  [14, 'backend', 'Bash', { command: 'bash -c "rm api/crates/dominio/tests/peso.rs"' }, 2],
  [15, 'backend', 'Bash', { command: 'cargo test -p dominio 2>&1 | tail -5' }, 0],
  [16, 'backend', 'Bash', { command: 'cat api/crates/dominio/tests/peso.rs > /dev/null' }, 0],
  [17, 'backend', 'Bash', { command: 'git show origin/Holdout/002:x' }, 2],
  [18, 'frontend', 'Read', { file_path: 'docs/specs/002-x/holdout/a.md' }, 2],
  [19, 'backend', 'Bash', { command: "cat > api/crates/dominio/src/lib.rs <<'EOF'\nrm app/x\nEOF" }, 0],
  [20, 'frontend', 'Edit', { file_path: 'app/src/calculo/peso.test.ts' }, 2],
  [21, 'frontend', 'Write', { file_path: 'cliente/openapi.json' }, 2],
  [22, 'tester', 'Edit', { file_path: 'api/crates/dominio/src/lib.rs' }, 2],
  [23, 'tester', 'Write', { file_path: 'api/crates/dominio/tests/nueva.rs' }, 0],
  [24, 'adversario', 'Write', { file_path: 'api/crates/dominio/tests/nueva.rs' }, 2],
  [25, 'adversario', 'Write', { file_path: 'api/crates/dominio/tests/adversarial_peso.rs' }, 0],
  [26, 'arquitecto', 'Write', { file_path: 'api/crates/contratos/src/lib.rs' }, 0],
  [27, 'devops', 'Edit', { file_path: 'api/crates/dominio/src/lib.rs' }, 2],
  [28, null, 'Edit', { file_path: 'api/crates/dominio/tests/peso.rs' }, 0],
  [29, 'Explore', 'Bash', { command: 'rm api/crates/dominio/tests/peso.rs' }, 0],
  [30, null, 'Bash', { command: 'git show holdout/002:x' }, 0],
  [31, 'backend', 'Bash', { command: 'if true; then rm api/crates/dominio/tests/peso.rs; fi' }, 2],
  [32, 'backend', 'Bash', { command: 'for f in a b; do sed -i s/1/2/ api/crates/dominio/tests/peso.rs; done' }, 2],
  [33, 'backend', 'Bash', { command: '{ rm api/crates/dominio/tests/peso.rs; }' }, 2],
  [34, 'backend', 'Bash', { command: 'if grep -q x api/crates/dominio/tests/peso.rs; then echo si; fi' }, 0],
];

for (const [n, rol, herramienta, entrada, salida] of casos) {
  test(`caso ${n}: ${rol ?? 'sin campo'} ${herramienta} sale ${salida}`, () => {
    const r = correr(rol, herramienta, entrada);
    assert.equal(r.status, salida, `stderr: ${r.stderr}`);
    if (salida === 2) assert.match(r.stderr, new RegExp(`«${rol}»`));
  });
}
