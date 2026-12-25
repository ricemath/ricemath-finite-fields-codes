import com.ricemath.finitefieldscodes.FiniteFieldsCodes;
import com.ricemath.finitefieldscodes.FiniteFieldsCodesException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;

/** Replay tests/data/rs_gf2m.tsv in place over the GF(2^m) and Reed-Solomon functions; exact equality. */
public final class Gf2mReplayTest {
    private Gf2mReplayTest() { }

    private static int[] list(String text) {
        if (text.equals("-")) return new int[0];
        return Arrays.stream(text.split(",")).mapToInt(Integer::parseInt).toArray();
    }

    private static long[] places(String text) {
        return Arrays.stream(list(text)).asLongStream().toArray();
    }

    private static byte[] bytes(int[] symbols) {
        byte[] result = new byte[symbols.length];
        for (int i = 0; i < result.length; i++) result[i] = (byte) symbols[i];
        return result;
    }

    private static int[] unsigned(byte[] values) {
        int[] result = new int[values.length];
        for (int i = 0; i < result.length; i++) result[i] = values[i] & 0xFF;
        return result;
    }

    private static void same(Object got, Object want, String row) {
        if (!got.equals(want)) throw new AssertionError(row + ": got " + got + " want " + want);
    }

    private static String text(int[] values) {
        return values.length == 0 ? "-" : String.join(",", Arrays.stream(values).mapToObj(Integer::toString).toList());
    }

    private static void fail(String row, Runnable call) {
        try {
            call.run();
        } catch (FiniteFieldsCodesException expected) {
            if (expected.code == 0 || expected.reason.isEmpty()) throw new AssertionError("error detail: " + row);
            return;
        }
        throw new AssertionError("invalid input accepted: " + row);
    }

    public static void main(String[] args) throws Exception {
        int rows = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/rs_gf2m.tsv"))) {
            if (line.startsWith("#") || line.startsWith("kind")) continue;
            String[] c = line.split("\t");
            String kind = c[0];
            long m = Long.parseLong(c[1]);
            int poly = Integer.parseInt(c[2]);
            long fr = Long.parseLong(c[3]);
            long n = Long.parseLong(c[4]);
            long k = Long.parseLong(c[5]);
            switch (kind) {
                case "mul" -> {
                    same(Integer.toString(FiniteFieldsCodes.gf2mMul(m, poly, Integer.parseInt(c[6]), Integer.parseInt(c[7]))), c[8], line);
                    same(Integer.toString(FiniteFieldsCodes.gf2mAdd(m, poly, Integer.parseInt(c[6]), Integer.parseInt(c[7]))),
                        Integer.toString(Integer.parseInt(c[6]) ^ Integer.parseInt(c[7])), line);
                    int[][] t = FiniteFieldsCodes.gf2mFillTables(m, poly);
                    same(Integer.toString(FiniteFieldsCodes.gf2mMulTables(m, poly, t[0], t[1], Integer.parseInt(c[6]), Integer.parseInt(c[7]))), c[8], line);
                }
                case "inv" -> same(Integer.toString(FiniteFieldsCodes.gf2mInv(m, poly, Integer.parseInt(c[6]))), c[8], line);
                case "pow" -> same(Integer.toString(FiniteFieldsCodes.gf2mPow(m, poly, Integer.parseInt(c[6]), Long.parseLong(c[7]))), c[8], line);
                case "gen" -> same(text(FiniteFieldsCodes.rs2mGenerator(m, poly, n - k, fr)), c[8], line);
                case "enc" -> {
                    same(text(FiniteFieldsCodes.rs2mEncode(m, poly, n, k, fr, list(c[6]))), c[8], line);
                    if (m == 8) same(text(unsigned(FiniteFieldsCodes.rs2mEncodeBytes(m, poly, n, k, fr, bytes(list(c[6]))))), c[8], line);
                }
                case "syn" -> {
                    same(text(FiniteFieldsCodes.rs2mSyndromes(m, poly, n, k, fr, list(c[6]))), c[8], line);
                    if (m == 8) same(text(FiniteFieldsCodes.rs2mSyndromesBytes(m, poly, n, k, fr, bytes(list(c[6])))), c[8], line);
                }
                case "dec" -> {
                    if (c[8].equals("FAIL")) {
                        fail(line, () -> FiniteFieldsCodes.rs2mDecode(m, poly, n, k, fr, list(c[6]), places(c[7])));
                    } else {
                        var got = FiniteFieldsCodes.rs2mDecode(m, poly, n, k, fr, list(c[6]), places(c[7]));
                        same(text(got.symbols()), c[8], line);
                        if (m == 8) same(text(unsigned(FiniteFieldsCodes.rs2mDecodeBytes(m, poly, n, k, fr, bytes(list(c[6])), places(c[7])).bytes())), c[8], line);
                    }
                }
                case "prim" -> {
                    if (c[8].equals("0")) fail(line, () -> FiniteFieldsCodes.gf2mMul(m, poly, 1, 1));
                    else same(Integer.toString(FiniteFieldsCodes.gf2mMul(m, poly, 1, 1)), "1", line);
                }
                default -> throw new AssertionError("unknown kind " + kind);
            }
            rows++;
        }
        if (rows < 1000) throw new AssertionError("too few rows: " + rows);
        // Invalid inputs: the caller gets FiniteFieldsCodesException, as for the other functions.
        fail("inv(0)", () -> FiniteFieldsCodes.gf2mInv(4, 0x13, 0));
        fail("m=0", () -> FiniteFieldsCodes.gf2mAdd(0, 0x13, 1, 1));
        fail("fill m=17", () -> FiniteFieldsCodes.gf2mFillTables(17, 0x13));
        fail("generator parity too big", () -> FiniteFieldsCodes.rs2mGenerator(4, 0x13, 15, 0));
        fail("encode short message", () -> FiniteFieldsCodes.rs2mEncode(4, 0x13, 15, 11, 0, new int[3]));
        fail("syndromes k>n", () -> FiniteFieldsCodes.rs2mSyndromes(4, 0x13, 11, 15, 0, new int[11]));
        fail("decode erasure out of range", () -> FiniteFieldsCodes.rs2mDecode(4, 0x13, 15, 11, 0, new int[15], new long[] {99}));
        fail("bytes m=4", () -> FiniteFieldsCodes.rs2mEncodeBytes(4, 0x13, 15, 11, 0, new byte[11]));
        fail("mul_tables short", () -> FiniteFieldsCodes.gf2mMulTables(4, 0x13, new int[2], new int[2], 1, 1));
        try {
            FiniteFieldsCodes.gf2mAdd(4, 0x13, 70000, 1);
            throw new AssertionError("wide symbol accepted");
        } catch (IllegalArgumentException expected) {
            // A symbol that does not fit uint16_t is refused before the call.
        }
        System.out.println("GF(2^m) Java replay: " + rows + " rows");
    }
}
