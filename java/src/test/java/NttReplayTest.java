import com.ricemath.finitefieldscodes.FiniteFieldsCodes;
import com.ricemath.finitefieldscodes.FiniteFieldsCodesException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.HashMap;
import java.util.Map;
import java.util.stream.Collectors;

/** Replay tests/data/ntt.tsv: each row gives the fixture result or an error of the fixture kind. */
public final class NttReplayTest {
    private NttReplayTest() { }

    private static int[] list(String text) {
        String inner = text.substring(1, text.length() - 1);
        return inner.isEmpty() ? new int[0] : Arrays.stream(inner.split(",")).mapToInt(Integer::parseUnsignedInt).toArray();
    }

    private static String squash(String text) {
        return text.toLowerCase(java.util.Locale.ROOT).replaceAll("[^a-z]", "");
    }

    /** Run every fixture row. @param args the path of ntt.tsv @throws Exception on failure */
    public static void main(String[] args) throws Exception {
        int count = 0;
        for (String line : Files.readAllLines(Path.of(args[0]))) {
            if (line.isEmpty() || line.startsWith("#") || line.startsWith("function\t")) continue;
            String[] cells = line.split("\t", -1);
            String name = cells[0].substring("ntt::".length());
            Map<String, String> values = new HashMap<>();
            for (String part : cells[2].split(";")) {
                String[] pair = part.split("=", 2);
                values.put(pair[0], pair[1]);
            }
            int p = Integer.parseUnsignedInt(values.get("p"));
            try {
                int[] got = switch (name) {
                    case "ntt" -> FiniteFieldsCodes.ntt(p, list(values.get("data")), Integer.parseUnsignedInt(values.get("root")));
                    case "intt" -> FiniteFieldsCodes.intt(p, list(values.get("data")), Integer.parseUnsignedInt(values.get("root")));
                    case "convolve_mod" -> FiniteFieldsCodes.convolveMod(p, list(values.get("a")), list(values.get("b")));
                    default -> throw new AssertionError("Unknown function " + name);
                };
                String text = "out=[" + Arrays.stream(got).mapToObj(Integer::toUnsignedString).collect(Collectors.joining(",")) + "]";
                if (!cells[3].equals("-") || !text.equals(cells[4])) {
                    throw new AssertionError(name + " [" + cells[1] + "]: expected " + cells[3] + " " + cells[4] + ", got " + text);
                }
            } catch (FiniteFieldsCodesException error) {
                if (cells[3].equals("-") || !squash(error.kind.name()).equals(squash(cells[3].split(":")[0]))) {
                    throw new AssertionError(name + " [" + cells[1] + "]: unexpected " + error, error);
                }
            }
            count++;
        }
        if (count == 0) throw new AssertionError("No rows");
        // Given p = 17, when nttRoot and convolveCyclicMod run, then the root has order 4 and the product wraps.
        long root = Integer.toUnsignedLong(FiniteFieldsCodes.nttRoot(17, 4));
        long square = root * root % 17;
        if (square * square % 17 != 1 || square == 1) throw new AssertionError("nttRoot order");
        try {
            FiniteFieldsCodes.nttRoot(17, 3);
            throw new AssertionError("nttRoot accepted 3");
        } catch (FiniteFieldsCodesException expected) {
            // the error is the expected outcome
        }
        int[] cyc = FiniteFieldsCodes.convolveCyclicMod(17, new int[] {1, 2, 3, 4}, new int[] {5, 6, 7, 8});
        long[] want = new long[4];
        int[] x = {1, 2, 3, 4};
        int[] y = {5, 6, 7, 8};
        for (int i = 0; i < 4; i++) for (int j = 0; j < 4; j++) want[(i + j) % 4] += (long) x[i] * y[j];
        for (int i = 0; i < 4; i++) if (cyc[i] != want[i] % 17) throw new AssertionError("cyclic convolution differs");
        System.out.println("Java ntt replay: " + count + " rows");
    }
}
