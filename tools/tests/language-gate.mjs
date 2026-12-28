// Exercise the language gate tail with absent, successful and failing package gates.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

const source = readFileSync(new URL('../gate.sh', import.meta.url), 'utf8');
const start = source.indexOf('step "Kotlin package tests"');
assert.ok(start >= 0);
const fragment = 'step() { printf "\\n== %s\\n" "$*"; }\n' + source.slice(start);
const languages = [
  ['kotlin', 'Kotlin'], ['php', 'PHP'], ['swift', 'Swift'], ['vb', 'Visual Basic'],
];

function run(packages = false, failure = '') {
  const root = mkdtempSync(join(tmpdir(), 'language-gate-'));
  const bin = join(root, 'bin');
  mkdirSync(bin);
  writeFileSync(join(bin, 'bash'), '#!/bin/bash\nexec /bin/bash "$@"\n');
  chmodSync(join(bin, 'bash'), 0o755);
  if (packages) {
    for (const [folder] of languages) {
      mkdirSync(join(root, folder));
      const status = folder === failure ? 9 : 0;
      writeFileSync(join(root, folder, 'gate.sh'), `printf '${folder} ran\\n'\nexit ${status}\n`);
    }
  }
  return spawnSync('/bin/bash', ['-euo', 'pipefail', '-c', fragment], {
    cwd: root, env: { HOME: root, PATH: bin }, encoding: 'utf8', timeout: 2000,
  });
}

test('missing language gates report preparation and continue to GATE GREEN', () => {
  const result = run();
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stderr, '');
  for (const [folder, name] of languages) {
    assert.ok(result.stdout.includes(`${name}: no ${folder}/gate.sh, the package is in preparation`));
  }
  assert.equal(result.stdout.trim().split('\n').at(-1), 'GATE GREEN');
});

test('present language gates all run before GATE GREEN', () => {
  const result = run(true);
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  for (const [folder] of languages) assert.ok(result.stdout.includes(`${folder} ran`));
  assert.doesNotMatch(result.stdout, /in preparation/);
  assert.equal(result.stdout.trim().split('\n').at(-1), 'GATE GREEN');
});

test('a failing language gate stops the gate', () => {
  for (const [folder] of languages) {
    const result = run(true, folder);
    assert.ifError(result.error);
    assert.equal(result.status, 9, result.stderr);
    assert.doesNotMatch(result.stdout, /GATE GREEN/);
    for (const [later] of languages.slice(languages.findIndex(([name]) => name === folder) + 1)) {
      assert.ok(!result.stdout.includes(`${later} ran`));
    }
  }
});
