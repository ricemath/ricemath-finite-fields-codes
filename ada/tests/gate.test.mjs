// Exercise the Ada gate with isolated tools and optional project paths.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

const source = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
const start = source.indexOf('export RICEMATH_ADA_OBJ=');
const end = source.indexOf('step "Kotlin package tests"', start);
assert.ok(start >= 0 && end > start);
const fragment = source.slice(start, end);

function run({ projectPath, missingTools = false, failedTests = false }) {
  const root = mkdtempSync(join(tmpdir(), 'ada-gate-'));
  const bin = join(root, 'bin');
  mkdirSync(bin);
  mkdirSync(join(root, 'ada'));
  // The isolated PATH provides only the commands used by the gate fragment.
  for (const tool of ['mkdir', 'tee', 'grep']) {
    writeFileSync(join(bin, tool), `#!/bin/bash\nexec /usr/bin/${tool} "$@"\n`);
    chmodSync(join(bin, tool), 0o755);
  }
  if (!missingTools) {
    for (const tool of ['gprbuild', 'gnatformat', 'gnatcheck', 'gnatprove']) {
      writeFileSync(join(bin, tool), tool === 'gnatprove'
        ? `#!/bin/bash\nprintf 'prover arguments: %s\\n' "$*"\n`
        : '#!/bin/bash\nexit 0\n');
      chmodSync(join(bin, tool), 0o755);
    }
  }
  const env = { HOME: root, PATH: bin, ADA_SYSTEM_GPR_DIR: join(root, 'no-system-gpr') };
  if (projectPath !== undefined) {
    const aunit = join(root, 'aunit');
    mkdirSync(aunit);
    writeFileSync(join(aunit, 'aunit.gpr'), '');
    env.GPR_PROJECT_PATH = `${root}/absent:${aunit}`;
    const tests = join(root, 'target/ada/tests_bin');
    mkdirSync(tests, { recursive: true });
    const runner = join(tests, 'test_runner');
    writeFileSync(runner, `#!/bin/bash\nprintf 'Failed Assertions: ${failedTests ? 1 : 0}\\nUnexpected Errors: 0\\n'\n`);
    chmodSync(runner, 0o755);
  }
  return spawnSync('/bin/bash', ['-euo', 'pipefail', '-c', fragment], {
    cwd: root, env, encoding: 'utf8', timeout: 2000,
  });
}

// Given gprbuild is found and AUnit is not, the gate is red and names AUnit.
test('Ada gate stops when gprbuild is found and AUnit is missing', () => {
  const result = run({});
  assert.ifError(result.error);
  assert.notEqual(result.status, 0);
  assert.match(result.stdout, /AUnit/);
  assert.doesNotMatch(result.stdout, /SKIPPED/);
});

// Given a PATH without gprbuild, the Ada part of the gate exits with an error and names gprbuild.
test('Ada gate fails when gprbuild is missing', () => {
  const result = run({ missingTools: true });
  assert.ifError(result.error);
  assert.notEqual(result.status, 0);
  assert.match(result.stdout, /gprbuild/);
  assert.match(result.stdout, /package gprbuild/);
  assert.doesNotMatch(result.stdout, /SKIPPED: gprbuild/);
});

test('Ada gate skips the other unavailable Ada tools with a skip line', () => {
  const root = mkdtempSync(join(tmpdir(), 'ada-gate-only-'));
  const bin = join(root, 'bin');
  mkdirSync(bin);
  for (const tool of ['mkdir', 'tee', 'grep']) {
    writeFileSync(join(bin, tool), `#!/bin/bash\nexec /usr/bin/${tool} "$@"\n`);
    chmodSync(join(bin, tool), 0o755);
  }
  writeFileSync(join(bin, 'gprbuild'), '#!/bin/bash\nexit 0\n');
  chmodSync(join(bin, 'gprbuild'), 0o755);
  mkdirSync(join(root, 'ada'));
  const result = spawnSync('/bin/bash', ['-euo', 'pipefail', '-c', fragment], {
    cwd: root, encoding: 'utf8', timeout: 2000,
    env: { HOME: root, PATH: bin, ADA_SYSTEM_GPR_DIR: join(root, 'no-system-gpr') },
  });
  assert.ifError(result.error);
  assert.notEqual(result.status, 0);
  assert.match(result.stdout, /AUnit/);
  assert.match(result.stdout, /SKIPPED: gnatformat/);
  assert.doesNotMatch(result.stdout, /SKIPPED: gprbuild/);
});

test('Ada gate finds AUnit in a colon-separated project path', () => {
  const result = run({ projectPath: true });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stderr, '');
  assert.match(result.stdout, /Failed Assertions: 0/);
  // Given a large host, cap proof concurrency while preserving level and mode.
  assert.match(result.stdout, /prover arguments: .*--level=2 --mode=silver -j8 -q/);
  assert.doesNotMatch(result.stdout, /SKIPPED/);
});

test('Ada gate rejects AUnit assertion failures', () => {
  const result = run({ projectPath: true, failedTests: true });
  assert.ifError(result.error);
  assert.notEqual(result.status, 0);
});

// Given no object-directory override, both projects keep output under target/ada.
test('Ada projects default build output to target/ada', () => {
  for (const [path, relative] of [
    ['../ricemath_finite_fields_codes.gpr', '../target/ada'],
    ['./ricemath_tests.gpr', '../../target/ada'],
  ]) {
    const project = readFileSync(new URL(path, import.meta.url), 'utf8');
    assert.ok(project.includes(`Project'Project_Dir & "${relative}"`));
  }
});
