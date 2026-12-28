// A missing prerequisite must fail the real gate before any build.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';

const gate = fileURLToPath(new URL('../../tools/gate.sh', import.meta.url));
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];
const tools = [
  'c++', 'cargo', 'cc', 'clang-tidy', 'cobc', 'cppcheck', 'dotnet', 'fpm', 'g++', 'gcc', 'gfortran', 'go', 'gofumpt', 'goimports',
  'golangci-lint', 'java', 'javac', 'javadoc', 'mh_lint', 'mh_metric', 'mh_style', 'mkoctfile', 'nm', 'node', 'octave', 'perl',
  'perlcritic', 'perltidy', 'prove', 'python3', 'R', 'Rscript', 'ruff', 'rustup', 'staticcheck', 'tsc', 'wine',
  'x86_64-w64-mingw32-gcc',
];

function run({ missingTarget, missingTool, rustupFailure = false, checkToolchainDirectory = false }) {
  const root = mkdtempSync(join(tmpdir(), 'gate-prereq-'));
  try {
    const bin = join(root, 'bin');
    mkdirSync(bin);
    for (const tool of tools) {
      if (tool === missingTool) continue;
      const path = join(bin, tool);
      let body = 'exit 0';
      if (tool === 'rustup') {
        body = rustupFailure ? 'exit 9' : `printf '%s\\n' ${targets.filter((name) => name !== missingTarget).join(' ')}`;
      }
      if (tool === 'rustup' && checkToolchainDirectory) {
        body = `[ "$PWD" = "$GATE_ROOT" ] || exit 9\n${body}`;
      }
      if (tool === 'cobc') body = "echo 'cobc (GnuCOBOL) 3.2.0'";
      if (tool === 'cargo') body = 'echo "unexpected cargo invocation" >&2; exit 73';
      writeFileSync(path, `#!/bin/bash\n${body}\n`);
      chmodSync(path, 0o755);
    }
    return spawnSync('/bin/bash', [gate], {
      cwd: root,
      env: { HOME: root, PATH: bin, GATE_ROOT: dirname(dirname(gate)) },
      encoding: 'utf8',
      timeout: 2000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function check(result, message) {
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  assert.equal(result.status, 1);
  const output = `${result.stdout}${result.stderr}`;
  assert.ok(output.includes(message), output);
  assert.equal(output.includes('SKIPPED'), false, output);
  assert.equal(output.includes('GATE GREEN'), false, output);
  assert.equal(output.includes('unexpected cargo invocation'), false, output);
}

for (const tool of tools) {
  test(`missing tool ${tool} fails before a build`, () => {
    check(run({ missingTool: tool }), `required tool ${tool} is not installed`);
  });
}

for (const target of targets) {
  test(`missing Rust target ${target} fails before a build`, () => {
    check(run({ missingTarget: target }), `required Rust target ${target} is not installed`);
  });
}

test('Rust target discovery failure is diagnosed', () => {
  check(run({ rustupFailure: true }), 'cannot list installed Rust targets');
});

test('Rust targets are checked using the checkout toolchain from another directory', () => {
  check(run({ missingTarget: targets[2], checkToolchainDirectory: true }),
    `required Rust target ${targets[2]} is not installed`);
});

const allowedSkipped = [
  'SKIPPED: no C files',
  'SKIPPED: no JavaScript files',
  'SKIPPED: excel/tools/addin.mjs is not present',
  'SKIPPED: excel/manifest.xml is not present',
  'SKIPPED: setuptools or wheel is not installed',
  'echo "SKIPPED: $1"',
  'echo "SKIPPED: aunit"',
];

test('remaining SKIPPED lines name a repository file guard', () => {
  const lines = readFileSync(gate, 'utf8').split('\n').filter((line) => line.includes('SKIPPED'));
  assert.ok(lines.length > 0);
  for (const line of lines) {
    assert.ok(allowedSkipped.some((allowed) => line.includes(allowed)), line);
  }
  const text = readFileSync(gate, 'utf8');
  assert.equal(text.includes('have_go'), false);
  assert.equal(text.includes('xll_ready'), false);
  assert.equal(text.includes('have()'), false);
});

function pinFragment() {
  const source = readFileSync(gate, 'utf8');
  const start = source.indexOf('step "workflow actions are pinned by full commit hash"');
  assert.ok(start >= 0, 'pin step is missing');
  const end = source.indexOf('\nstep "', start + 1);
  assert.ok(end > start, 'pin step has no end');
  return source.slice(start, end);
}

function runPin(root) {
  const script = `fail() { printf 'gate: ERROR: %s\\n' "$*" >&2; exit 1; }
step() { :; }
${pinFragment()}
`;
  return spawnSync('/bin/bash', ['-euo', 'pipefail', '-c', script], {
    cwd: root,
    encoding: 'utf8',
    timeout: 2000,
  });
}

test('pin check passes when the workflows folder has no workflow', () => {
  const root = mkdtempSync(join(tmpdir(), 'gate-pin-'));
  try {
    mkdirSync(join(root, '.github/workflows'), { recursive: true });
    const result = runPin(root);
    assert.ifError(result.error);
    assert.equal(result.status, 0, `${result.stdout}${result.stderr}`);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test('an unpinned uses line fails the pin check', () => {
  const root = mkdtempSync(join(tmpdir(), 'gate-pin-'));
  try {
    const dir = join(root, '.github/workflows');
    mkdirSync(dir, { recursive: true });
    writeFileSync(join(dir, 'ci.yml'), '- uses: actions/checkout@v4\n');
    const result = runPin(root);
    assert.ifError(result.error);
    assert.equal(result.status, 1, `${result.stdout}${result.stderr}`);
    assert.equal(`${result.stdout}${result.stderr}`.includes('GATE GREEN'), false);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

for (const hash of ['0123456789abcdef0123456789abcdef01234567', '0123456789ABCDEF0123456789ABCDEF01234567']) {
  test(`a pinned uses line passes the pin check (${hash})`, () => {
    const root = mkdtempSync(join(tmpdir(), 'gate-pin-'));
    try {
      const dir = join(root, '.github/workflows');
      mkdirSync(dir, { recursive: true });
      writeFileSync(join(dir, 'ci.yml'), `- uses: actions/checkout@${hash} # v4\n`);
      const result = runPin(root);
      assert.ifError(result.error);
      assert.equal(result.status, 0, `${result.stdout}${result.stderr}`);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });
}

test('Go lint waits for another runner and propagates lint failures', () => {
  const source = readFileSync(gate, 'utf8');
  const start = source.indexOf('step "Go: staticcheck and golangci-lint"');
  const end = source.indexOf('\nstep "', start + 1);
  assert.ok(start >= 0 && end > start);
  const fragment = source.slice(start, end);
  const root = mkdtempSync(join(tmpdir(), 'gate-go-lint-'));
  try {
    mkdirSync(join(root, 'go'));
    for (const status of [0, 7]) {
      const result = spawnSync('/bin/bash', ['-euo', 'pipefail', '-c', `
step() { :; }
staticcheck() { :; }
golangci-lint() {
  case " $* " in
    *" --allow-serial-runners "*) return ${status} ;;
    *) echo 'parallel golangci-lint is running' >&2; return 3 ;;
  esac
}
${fragment}
`], { cwd: root, encoding: 'utf8', timeout: 2000 });
      assert.ifError(result.error);
      assert.equal(result.status, status, `${result.stdout}${result.stderr}`);
    }
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test('XLL cross builds link the GCC runtime statically and propagate compiler failures', () => {
  const source = readFileSync(gate, 'utf8');
  const start = source.indexOf('step "XLL: cross build with -Werror"');
  const end = source.indexOf('\nstep "', start + 1);
  assert.ok(start >= 0 && end > start);
  const root = mkdtempSync(join(tmpdir(), 'gate-xll-link-'));
  try {
    for (const status of [0, 7]) {
      const result = spawnSync('/bin/bash', ['-euo', 'pipefail', '-c', `
step() { :; }
cargo() { echo 'native-static-libs: -lkernel32'; }
compile() {
  case " $* " in
    *" -static-libgcc "*) return ${status} ;;
    *) echo 'XLL requires a dynamic GCC runtime' >&2; return 91 ;;
  esac
}
XLL_CC=compile
XLL_FLAGS=
XLL_TARGET=x86_64-pc-windows-gnu
J=
${source.slice(start, end)}
`], { cwd: root, encoding: 'utf8', timeout: 2000 });
      assert.ifError(result.error);
      assert.equal(result.status, status, `${result.stdout}${result.stderr}`);
    }
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

function runRelease(root) {
  const source = readFileSync(gate, 'utf8');
  const start = source.indexOf('step "release files: CITATION.cff and .zenodo.json"');
  assert.ok(start >= 0, 'release-file step is missing');
  const end = source.indexOf('\nstep "', start + 1);
  assert.ok(end > start, 'release-file step has no end');
  return spawnSync('/bin/bash', ['-euo', 'pipefail', '-c',
    `step() { :; }\n${source.slice(start, end)}`], {
    cwd: root, encoding: 'utf8', timeout: 2000,
  });
}

test('real release files pass with empty owner fields', () => {
  const result = runRelease(dirname(dirname(gate)));
  assert.ifError(result.error);
  assert.equal(result.status, 0, `${result.stdout}${result.stderr}`);
});

for (const file of ['CITATION.cff', '.zenodo.json']) {
  test(`a filled doi in ${file} fails release validation`, () => {
    const root = mkdtempSync(join(tmpdir(), 'gate-release-'));
    try {
      for (const name of ['CITATION.cff', '.zenodo.json']) {
        let text = readFileSync(join(dirname(dirname(gate)), name), 'utf8');
        if (name === file) {
          if (name === 'CITATION.cff') text += '\ndoi: "10.invalid/example"\n';
          else {
            const value = JSON.parse(text);
            value.doi = '10.invalid/example';
            text = JSON.stringify(value);
          }
        }
        writeFileSync(join(root, name), text);
      }
      const result = runRelease(root);
      assert.ifError(result.error);
      assert.equal(result.status, 1, `${result.stdout}${result.stderr}`);
      assert.match(`${result.stdout}${result.stderr}`, /doi/);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });
}

test('CI runs the gate in the shared image with a full checkout', () => {
  const root = dirname(dirname(gate));
  const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /^  gate:\n    runs-on: ubuntu-24\.04\n    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:ad930e5e98f76171649eafdd00cad7a1fdb547d96f7a3e5f65a85d20c2404bc9\n/m);
  assert.match(workflow, /uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n        with:\n          fetch-depth: 0\n/);
  assert.doesNotMatch(workflow, /dtolnay|setup-node|setup-go|rustup|apt-get|RUSTUP_TOOLCHAIN|node-version|go-version/);
  const commands = [
    'git config --global --add safe.directory "$GITHUB_WORKSPACE"',
    'bash .github/workflows/gate-setup.sh',
    'node --test .github/workflows/gate-prerequisites.mjs',
    'nice -n 10 tools/gate.sh',
  ];
  let previous = -1;
  for (const command of commands) {
    const offset = workflow.indexOf(`- run: ${command}`);
    assert.ok(offset > previous, `${command} is missing or out of order`);
    previous = offset;
  }
  const result = runPin(root);
  assert.ifError(result.error);
  assert.equal(result.status, 0, `${result.stdout}${result.stderr}`);
});

for (const [file, key, value] of [
  ['CITATION.cff', 'orcid', 'filled'],
  ['CITATION.cff', 'date-released', '2026-12-04'],
  ['.zenodo.json', 'publication_date', '2026-12-04'],
  ['.zenodo.json', 'orcid', 'filled'],
  ['.zenodo.json', 'title', 'different title'],
  ['.zenodo.json', 'license', 'different license'],
]) {
  test(`invalid ${file} ${key} fails release validation`, () => {
    const root = mkdtempSync(join(tmpdir(), 'gate-release-'));
    try {
      for (const name of ['CITATION.cff', '.zenodo.json']) {
        let text = readFileSync(join(dirname(dirname(gate)), name), 'utf8');
        if (name === file) {
          if (name === 'CITATION.cff') text += `\n${key}: "${value}"\n`;
          else {
            const metadata = JSON.parse(text);
            if (key === 'orcid') metadata.creators.push({ name: 'Example', orcid: value });
            else metadata[key] = value;
            text = JSON.stringify(metadata);
          }
        }
        writeFileSync(join(root, name), text);
      }
      const result = runRelease(root);
      assert.ifError(result.error);
      assert.equal(result.status, 1, `${result.stdout}${result.stderr}`);
      assert.match(`${result.stdout}${result.stderr}`, new RegExp(key));
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });
}

test('gate-setup.sh fetches the crates of each tracked Cargo.lock and calls no other tool', () => {
  const root = dirname(dirname(gate));
  const bin = mkdtempSync(join(tmpdir(), 'gate-setup-'));
  const log = join(bin, 'calls.log');
  try {
    for (const name of ['cargo', 'sudo', 'apt-get', 'npm', 'pip', 'python3', 'go', 'cpan', 'rustup', 'curl']) {
      const body = name === 'cargo' ? `echo "cargo $*" >> "${log}"` : `echo "${name} $*" >> "${log}"; exit 7`;
      writeFileSync(join(bin, name), `#!/bin/bash\n${body}\n`);
      chmodSync(join(bin, name), 0o755);
    }
    const result = spawnSync('/bin/bash', [join(root, '.github/workflows/gate-setup.sh')], {
      cwd: root, encoding: 'utf8', timeout: 20000,
      env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
    });
    assert.ifError(result.error);
    assert.equal(result.status, 0, `${result.stdout}${result.stderr}`);
    const calls = readFileSync(log, 'utf8').split('\n').filter((line) => line !== '');
    const locks = spawnSync('git', ['ls-files', '*Cargo.lock'], { cwd: root, encoding: 'utf8' })
      .stdout.split('\n').filter((line) => line !== '');
    assert.ok(locks.length > 0);
    assert.deepEqual(calls, locks.map((lock) => `cargo fetch --locked --manifest-path ${dirname(lock)}/Cargo.toml`));
  } finally {
    rmSync(bin, { recursive: true, force: true });
  }
});

function runPackage(cwd, cargoBody) {
  const source = readFileSync(gate, 'utf8');
  const start = source.indexOf('step "crates.io package: file list and size"');
  assert.ok(start >= 0, 'crates.io package step is missing');
  const end = source.indexOf('\nstep "', start + 1);
  assert.ok(end > start, 'crates.io package step has no end');
  const bin = mkdtempSync(join(tmpdir(), 'gate-package-'));
  try {
    writeFileSync(join(bin, 'cargo'), `#!/bin/sh\n${cargoBody}\n`);
    chmodSync(join(bin, 'cargo'), 0o755);
    return spawnSync('/bin/bash', ['-euo', 'pipefail', '-c',
      `step() { :; }\n${source.slice(start, end)}`], {
      cwd, encoding: 'utf8', timeout: 10000,
      env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
    });
  } finally {
    rmSync(bin, { recursive: true, force: true });
  }
}

function repositoryList() {
  const root = dirname(dirname(gate));
  const home = process.env.HOME ?? '';
  const result = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
    cwd: root, encoding: 'utf8', timeout: 30000,
    env: { ...process.env, PATH: `${process.env.PATH}:${home}/.cargo/bin` },
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  return result.stdout.split('\n').filter((line) => line.trim() !== '');
}

function printList(lines) {
  return `cat <<'LIST'\n${lines.join('\n')}\nLIST`;
}

test('crates.io package step passes the list of this repository', () => {
  const result = runPackage(dirname(dirname(gate)), printList(repositoryList()));
  assert.ifError(result.error);
  assert.equal(result.status, 0, `${result.stdout}${result.stderr}`);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});

test('crates.io package step fails on a path that is not allowed', () => {
  const result = runPackage(tmpdir(), printList([...repositoryList(), 'tools/gate.sh']));
  assert.ifError(result.error);
  assert.equal(result.status, 1, `${result.stdout}${result.stderr}`);
  assert.match(`${result.stdout}${result.stderr}`, /not allowed.*tools\/gate\.sh/);
});

test('crates.io package step fails without LICENSE-MIT', () => {
  const lines = repositoryList().filter((line) => line !== 'LICENSE-MIT');
  const result = runPackage(tmpdir(), printList(lines));
  assert.ifError(result.error);
  assert.equal(result.status, 1, `${result.stdout}${result.stderr}`);
  assert.match(`${result.stdout}${result.stderr}`, /missing.*LICENSE-MIT/);
});

test('crates.io package step fails when cargo fails', () => {
  const result = runPackage(tmpdir(), 'exit 1');
  assert.ifError(result.error);
  assert.equal(result.status, 1, `${result.stdout}${result.stderr}`);
  assert.match(`${result.stdout}${result.stderr}`, /cargo package --list failed/);
});

// Trusted publishing: no stored secret, id-token only in publish-crate, and the
// short-lived token from the auth step is the only CARGO_REGISTRY_TOKEN source.
function checkReleaseToken(workflow) {
  const split = workflow.indexOf('\n  publish-crate:');
  assert.ok(split > 0, 'publish-crate job is missing');
  const check = workflow.slice(0, split);
  const publish = workflow.slice(split);
  assert.doesNotMatch(workflow, /secrets\./);
  assert.equal(workflow.match(/CARGO_REGISTRY_TOKEN/g)?.length, 1);
  assert.equal(workflow.match(/id-token: write/g)?.length, 1);
  assert.doesNotMatch(check, /id-token|CARGO_REGISTRY_TOKEN/);
  assert.match(publish, /id-token: write/);
  assert.match(publish, /run: cargo publish --locked\n\s+if: steps\.exists\.outputs\.found == 'false'\n {8}env:\n {10}CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\s*$/);
}

// The check job tests and packages the crate; it does not run the full gate and needs no token.
function checkReleaseWorkflow(workflow) {
  checkReleaseToken(workflow);
  const check = workflow.slice(workflow.indexOf('\n  check:'), workflow.indexOf('\n  publish-crate:'));
  const publish = workflow.slice(workflow.indexOf('\n  publish-crate:'));
  assert.ok(check.length > 0 && publish.length > 0, 'jobs check and publish-crate are needed');
  assert.doesNotMatch(check, /gate\.sh|gate-setup|cargo publish|environment:/);
  for (const command of ['cargo fetch --locked', 'cargo test --workspace --locked --release',
    'cargo package --locked', 'test "${GITHUB_REF_NAME}" = "v${v}"']) {
    assert.ok(check.includes(command), `check misses ${command}`);
  }
  assert.match(publish, /needs: check/);
  assert.match(publish, /if: startsWith\(github\.ref, 'refs\/tags\/v'\)/);
  assert.match(publish, /environment: crates-io/);
  assert.match(publish, /id: exists/);
  assert.match(workflow, /LIB_CRATE_INDEX_PATH: ri\/ce\/ricemath-finite-fields-codes/);
  assert.match(publish, /index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}/);
  const uses = workflow.match(/uses: .*/g) ?? [];
  assert.ok(uses.length >= 4);
  for (const line of uses) assert.match(line, /^uses: [\w./-]+@[0-9a-f]{40} # \S+$/);
}

test('release workflow publishes from a v tag with trusted publishing only', () => {
  const root = dirname(dirname(gate));
  const workflow = readFileSync(join(root, '.github/workflows/release.yml'), 'utf8');
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n {2}push:\n {4}tags: \["v\*"\]\n {2}workflow_dispatch:\n\npermissions:\n {2}contents: read$/m);
  assert.doesNotMatch(workflow, /pull_request|branches:|schedule:/);
  checkReleaseWorkflow(workflow);
  assert.match(workflow, /crates-io-auth-action@3268eb413133e2960fa4ae0e963ca76380c54cd9 # v1\.0\.6/);
});

test('release workflow mutations fail the release check', () => {
  const root = dirname(dirname(gate));
  const workflow = readFileSync(join(root, '.github/workflows/release.yml'), 'utf8');
  assert.doesNotThrow(() => checkReleaseWorkflow(workflow));
  const token = 'CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}';
  const mutants = [
    workflow.replace(token, 'CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}'),
    workflow.replace('    environment: crates-io\n', ''),
    workflow.replace('    permissions:\n      contents: read\n      id-token: write\n', '    permissions:\n      contents: read\n')
      .replace('  check:\n    runs-on: ubuntu-24.04\n', '  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n'),
    workflow.replace('      - run: cargo package --locked\n', '      - run: cargo package --locked\n      - run: nice -n 10 tools/gate.sh\n'),
    workflow.replace('      - run: cargo fetch --locked\n', '      - run: cargo fetch --locked\n      - run: bash .github/workflows/gate-setup.sh\n'),
  ];
  for (const mutant of mutants) {
    assert.notEqual(mutant, workflow);
    assert.throws(() => checkReleaseWorkflow(mutant));
  }
  const secondStep = `${workflow.trimEnd()}\n      - run: echo\n        env:\n          CARGO_REGISTRY_TOKEN: \${{ secrets.CARGO_REGISTRY_TOKEN }}\n`;
  assert.throws(() => checkReleaseWorkflow(secondStep));
});

const setupPath = new URL('./gate-setup.sh', import.meta.url);
test('gate-setup.sh installs no tool', () => {
  const code = readFileSync(setupPath, 'utf8').split('\n').filter((line) => !line.trimStart().startsWith('#')).join('\n');
  assert.doesNotMatch(code, /apt-get|\bapt\b|\bsudo\b|\bnpm\b|\bpip\b|python3 -m|go install|cpan|rustup|\bcurl\b|\bwget\b|maturin|typescript/);
  assert.match(code, /cargo fetch --locked --manifest-path/);
});

test('Given Perl formatting, when the gate runs, then it names the pinned version', () => {
  assert.match(readFileSync(gate, 'utf8'), /step "Perl: perltidy 20260826 -st shows no change"/);
});

test('Given another Perl::Tidy version, when formatting starts, then the gate fails clearly', () => {
  const source = readFileSync(gate, 'utf8');
  const start = source.indexOf('perl -MPerl::Tidy -e');
  assert.ok(start >= 0, 'formatter version check is missing');
  const end = source.indexOf('\n', start);
  for (const status of [0, 7]) {
    const result = spawnSync('/bin/bash', ['-euo', 'pipefail', '-c', `
fail() { printf '%s\\n' "$*" >&2; exit 1; }
perl() { return ${status}; }
${source.slice(start, end)}
`], { encoding: 'utf8', timeout: 2000 });
    assert.ifError(result.error);
    assert.equal(result.status, status === 0 ? 0 : 1);
    if (status !== 0) assert.match(result.stderr, /required Perl::Tidy version is 20260826/);
  }
});

// Given working-tree Go sources, the standalone check must copy them without Git.
test('standalone Go gate checks current sources without a Git archive', () => {
  const source = readFileSync(gate, 'utf8');
  const start = source.indexOf('step "Go: the module alone');
  const end = source.indexOf('\nstep "', start + 1);
  assert.ok(start >= 0 && end > start);
  const root = mkdtempSync(join(tmpdir(), 'gate-go-alone-'));
  try {
    mkdirSync(join(root, 'go'));
    writeFileSync(join(root, 'go/current-source'), 'working tree\n');
    const result = spawnSync('/bin/bash', ['-euo', 'pipefail', '-c', `
step() { :; }
git() { echo 'Git archive is unavailable' >&2; return 97; }
go() {
  test "$PWD" != "$ORIGINAL_ROOT/go" || return 91
  test "$(cat current-source)" = 'working tree' || return 92
  test -z "\${RICEMATH_REPO_TESTS+x}" || return 93
  test "$CGO_ENABLED" = 0 || return 94
  if [ "$1" = list ]; then echo ricemath.com/finite-fields-codes; fi
}
${source.slice(start, end)}
`], {
      cwd: root, encoding: 'utf8', timeout: 2000,
      env: { ...process.env, ORIGINAL_ROOT: root, RICEMATH_REPO_TESTS: '1' },
    });
    assert.ifError(result.error);
    assert.equal(result.status, 0, `${result.stdout}${result.stderr}`);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
