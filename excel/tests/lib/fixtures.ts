import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

export function bits(value: number): bigint {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0);
}
export function numbers(text: string): number[] {
  if (text === "-") return [];
  return text.split(",").map((hex): number => {
    const view = new DataView(new ArrayBuffer(8));
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}
export function records(
  text: string,
): { id: number; case: string; args: number[]; out: bigint[]; status: number }[] {
  const lines = text.trim().split("\n");
  const end = lines.pop();
  const result = lines.map((line) => {
    const [tag, id, label, args, out, status] = line.split("\t");
    assert.ok(tag === "R" && id && label && args && out && status);
    return {
      id: Number(id),
      case: label,
      args: numbers(args),
      out: out === "-" ? [] : out.split(",").map((hex): bigint => BigInt(`0x${hex}`)),
      status: Number(status),
    };
  });
  assert.equal(end, `END ${String(result.length)}`);
  return result;
}
export async function fixtures(
  names: readonly string[],
): Promise<{ name: string; case: string; args: Record<string, string> }[]> {
  const paths = [
    "fixtures/values",
    "data/ext_minpoly",
    "data/poly_counts",
    "data/qr_codes",
    "data/rm1_ml",
    "data/rs_erasures",
  ];
  const files = await Promise.all(
    paths.map((path): Promise<string> =>
      readFile(new URL(`../../../tests/${path}.tsv`, import.meta.url), "utf8"),
    ),
  );
  return files.flatMap((text) =>
    text
      .split("\n")
      .filter((line): boolean => !!line && !line.startsWith("#") && !line.startsWith("function\t"))
      .flatMap((line) => {
        const [full, label, args, error] = line.split("\t");
        assert.ok(full && label && args && error);
        const name = full.startsWith("poly::") ? full.replace("::", "_") : full.split("::").pop();
        assert.ok(name);
        return !names.includes(name) || error.startsWith("BufferTooSmall")
          ? []
          : [
              {
                name,
                case: label,
                args: Object.fromEntries(
                  args.split(";").map((pair): [string, string] => {
                    const [key, value] = pair.split("=");
                    assert.ok(key && value);
                    return [key, value];
                  }),
                ) as Record<string, string>,
              },
            ];
      }),
  );
}
