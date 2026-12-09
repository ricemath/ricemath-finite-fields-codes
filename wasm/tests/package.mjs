// npm package test: build with wasm/build-npm.sh, `npm pack` wasm/js, install the tarball offline into a
// temporary folder, import @ricemath/finite-fields-codes from there and call load() with no argument.
// One fixture row of the recorded results (the fixture_results example) must give equal bits.
// Usage: node --test wasm/tests/package.mjs
// RICEMATH_FINITE_FIELDS_CODES_RESULTS may name a recorded fixture_results.tsv; else the example makes it.
import { test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const wasmDir = join(here, "..");
const jsDir = join(wasmDir, "js");
const root = join(wasmDir, "..");
const NAME = "@ricemath/finite-fields-codes";
const run = (cmd, args, cwd) => execFileSync(cmd, args, { cwd, encoding: "utf8", maxBuffer: 1 << 30, stdio: ["ignore", "pipe", "inherit"] });

/** First `R` row with status 0 of the recorded fixture results. */
function recordedRow() {
  let tsv = process.env.RICEMATH_FINITE_FIELDS_CODES_RESULTS;
  const text =
    tsv && existsSync(tsv)
      ? readFileSync(tsv, "utf8")
      : run("cargo", ["run", "--quiet", "-p", "ricemath-finite-fields-codes-wasm", "--example", "fixture_results"], root);
  for (const line of text.split("\n")) {
    const [type, fn, kase, args, results, status] = line.split("\t");
    if (type === "R" && status === "0" && results !== "-") return { fn: Number(fn), kase, args, results };
  }
  throw new Error(`no R row with status 0 in ${tsv ?? "the fixture_results example output"}`);
}

const hexList = (s) => (s === "-" ? [] : s.split(",").map((h) => BigInt(`0x${h}`)));

/** Replay one row through the numbered ABI of a loaded module; returns the result bits as hex text. */
function replayRow(m, row) {
  const x = m.exports;
  const P = "rm_finitefieldscodes_wasm_";
  const bits = hexList(row.args);
  const ptr = x[`${P}args`](bits.length);
  let view = new DataView(x.memory.buffer);
  bits.forEach((b, i) => view.setBigUint64(ptr + 8 * i, b, true));
  const status = x[`${P}call`](row.fn);
  assert.equal(status, 0, `function ${row.fn} [${row.kase}] status`);
  view = new DataView(x.memory.buffer);
  const rp = x[`${P}result_ptr`]();
  const out = [];
  for (let i = 0; i < x[`${P}result_len`](); i += 1) out.push(view.getBigUint64(rp + 8 * i, true));
  return out.map((b) => b.toString(16).padStart(16, "0")).join(",");
}

test("npm pack tarball installs and load() with no argument loads the packaged module", { timeout: 60_000 }, async () => {
  run("bash", [join(wasmDir, "build-npm.sh")], root);
  const pkg = JSON.parse(readFileSync(join(jsDir, "package.json"), "utf8"));
  for (const f of pkg.files) assert.ok(existsSync(join(jsDir, f)), `build-npm.sh output ${f} is missing`);
  assert.equal(pkg.private, undefined, "package.json has no private key");
  const cargoVersion = /^version\s*=\s*"([^"]+)"/m.exec(readFileSync(join(root, "Cargo.toml"), "utf8"))?.[1];
  assert.equal(pkg.version, cargoVersion, "package.json version equals the root Cargo.toml version");
  const cargoRepo = /^repository\s*=\s*"([^"]+)"/m.exec(readFileSync(join(root, "Cargo.toml"), "utf8"))?.[1];
  assert.ok(cargoRepo, "root Cargo.toml has a repository field");
  assert.equal(pkg.repository?.url, `git+${cargoRepo}.git`, "package.json repository.url is git+ root Cargo.toml repository + .git");
  assert.equal(pkg.repository?.directory, "wasm/js", "package.json repository.directory is wasm/js");
  assert.ok(typeof pkg.homepage === "string" && pkg.homepage.startsWith(cargoRepo), "package.json homepage starts with the root Cargo.toml repository");
  assert.ok(typeof pkg.bugs?.url === "string" && pkg.bugs.url.startsWith(cargoRepo), "package.json bugs.url starts with the root Cargo.toml repository");
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, "package.json keywords is a non-empty list");

  const tmp = mkdtempSync(join(tmpdir(), "ffcodes-npm-"));
  try {
    const packed = JSON.parse(run("npm", ["pack", "--json", "--pack-destination", tmp], jsDir));
    const listed = packed[0].files.map((f) => f.path).sort();
    assert.deepEqual(listed, [...pkg.files, "package.json"].sort(), "the tarball holds exactly the files list");
    assert.ok(listed.includes("finite-fields-codes.wasm"), "the tarball lists the .wasm file");
    const unpacked = join(tmp, "unpacked");
    mkdirSync(unpacked);
    run("tar", ["-xzf", join(tmp, packed[0].filename), "-C", unpacked], tmp);
    for (const f of listed) {
      const text = readFileSync(join(unpacked, "package", f), "latin1");
      assert.ok(!text.includes("ricemath-finite-fields-codes-rust"), `tarball file ${f} names ricemath-finite-fields-codes-rust`);
    }

    const app = join(tmp, "app");
    mkdirSync(app);
    writeFileSync(join(app, "package.json"), JSON.stringify({ name: "app", private: true, type: "module" }));
    run(
      "npm",
      ["install", "--offline", "--no-audit", "--no-fund", "--no-package-lock", join(tmp, packed[0].filename)],
      app,
    );
    const entry = join(app, "node_modules", ...NAME.split("/"), "finite-fields-codes.js");
    assert.ok(existsSync(entry), "the package is installed");
    const { load } = await import(pathToFileURL(entry).href);

    const row = recordedRow();
    const m = await load();
    assert.ok(m.functionNames.length > 0);
    assert.equal(replayRow(m, row), row.results, `load(): function ${row.fn} [${row.kase}]`);

    // load(bytes) keeps working: same row from the bytes of the packaged file.
    const bytes = readFileSync(join(dirname(entry), "finite-fields-codes.wasm"));
    const m2 = await load(bytes);
    assert.equal(replayRow(m2, row), row.results, `load(bytes): function ${row.fn} [${row.kase}]`);
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
});
