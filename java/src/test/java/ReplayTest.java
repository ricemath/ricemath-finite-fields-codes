import com.ricemath.finitefieldscodes.FiniteFieldsCodes;
import com.ricemath.finitefieldscodes.FiniteFieldsCodesException;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.Parameter;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;

/** Replay the repository's native fixture transport without rounding word patterns. */
public final class ReplayTest {
    private ReplayTest() { }
    private static final String LAYOUTS = """
is_prime:n
rs_generator:field n k alpha
rs_encode:field n k alpha message...
rs_syndromes:field n k alpha word...
rs_decode:field n k alpha word...
rs_decode_erasures:field n k alpha #word word... erasures...
squarefree_factorization:field f...
distinct_degree_factorization:field f...
equal_degree_factorization:field d f...
factor:field f...
weight_distribution:field n k generator...
krawtchouk:q n j x
macwilliams:q n k a...q
poly_degree:a...
poly_add:field #a a... b...
poly_sub:field #a a... b...
poly_mul:field #a a... b...
poly_rem:field #a a... b...
poly_gcd:field #a a... b...
poly_monic:field a...
poly_derivative:field a...
poly_scale:field c a...
poly_div_rem:field #a a... b...
poly_eval:field x a...
poly_mul_mod:field #a #b a... b... m...
poly_pow_mod:field #a e:q a... m...
bch_generator:m prim t
bch_dimension:m prim t
bch_encode:m prim t message:q
bch_syndromes:m prim t word:q
qr_generators:n
cyclic_encode:n g:q message:q
bch_decode:m prim t word:q
sphere_volume:q n r
singleton_bound:q n d
hamming_bound:q n d
gilbert_varshamov_bound:q n d
plotkin_bound:n d
griesmer_length:q k d:q
hamming_encode:r message:q
hamming_syndrome:r word:q
hamming_decode:r word:q
extended_hamming_encode:r message:q
extended_hamming_decode:r word:q
is_irreducible:field f...
order_of_x:field f...
is_primitive:field f...
first_irreducible:field m
first_primitive:field m
count_irreducible:field m
count_primitive:field m
rm_dimension:r m
rm_generator:r m
rm_encode:r m message:q
rm_decode:r m word:q
rm1_decode_ml:m word:q
rm1_decode_soft:m soft...s
""";
    private static final Set<String> RAW = Set.of("bch_generator", "bch_encode", "cyclic_encode",
        "hamming_encode", "extended_hamming_encode", "order_of_x", "griesmer_length",
        "count_primitive", "rm_encode");

    private static long[] slots(String text) {
        return text.equals("-") ? new long[0] : Arrays.stream(text.split(","))
            .mapToLong(s -> Long.parseUnsignedLong(s, 16)).toArray();
    }

    private static long numeric(long bits) {
        double value = Double.longBitsToDouble(bits);
        long integer = (long) value;
        if (integer != value) throw new AssertionError("Noninteger transport");
        return integer;
    }

    private static Map<String, Object> arguments(String layout, long[] slots) {
        Map<String, Object> values = new HashMap<>();
        Map<String, Integer> lengths = new HashMap<>();
        int offset = 0;
        for (String token : layout.split(" ")) {
            if (token.startsWith("#")) {
                lengths.put(token.substring(1), Math.toIntExact(numeric(slots[offset++])));
            } else if (token.contains("...")) {
                String[] parts = token.split(java.util.regex.Pattern.quote("..."), -1);
                String name = parts[0];
                int count = lengths.getOrDefault(name, slots.length - offset);
                long[] array = Arrays.copyOfRange(slots, offset, offset + count);
                if (!parts[1].equals("q")) for (int i = 0; i < array.length; i++) array[i] = numeric(array[i]);
                values.put(name, array);
                offset += count;
            } else {
                String[] parts = token.split(":");
                values.put(parts[0], parts.length == 2 ? slots[offset++] : numeric(slots[offset++]));
            }
        }
        if (offset != slots.length) throw new AssertionError("Argument slots");
        return values;
    }

    private static String camel(String name) {
        StringBuilder result = new StringBuilder();
        boolean upper = false;
        for (char c : name.toCharArray()) {
            if (c == '_') upper = true;
            else { result.append(upper ? Character.toUpperCase(c) : c); upper = false; }
        }
        return result.toString();
    }

    private static Object invoke(String name, Map<String, Object> values) throws ReflectiveOperationException {
        Method method = Arrays.stream(FiniteFieldsCodes.class.getMethods())
            .filter(m -> m.getName().equals(camel(name))).findFirst().orElseThrow();
        Parameter[] parameters = method.getParameters();
        Object[] args = new Object[parameters.length];
        for (int i = 0; i < parameters.length; i++) {
            Parameter p = parameters[i];
            Object v = values.get(p.getName());
            if (p.getType() == int[].class) {
                long[] array = (long[]) v;
                int[] ints = new int[array.length];
                for (int j = 0; j < array.length; j++) ints[j] = (int) array[j];
                args[i] = ints;
            } else if (p.getType() == int.class) args[i] = ((Long) v).intValue();
            else args[i] = v;
        }
        return method.invoke(null, args);
    }

    private static void numbers(List<Long> out, int[] values) {
        for (int v : values) out.add(Integer.toUnsignedLong(v));
    }

    private static long[] encode(String name, Object result) {
        List<Long> values = new ArrayList<>();
        int raw = 0;
        if (result instanceof FiniteFieldsCodes.DivRem r) {
            values.add((long) r.quotient().length); numbers(values, r.quotient()); numbers(values, r.remainder());
        } else if (result instanceof FiniteFieldsCodes.Degree r) {
            values.add(r.value()); values.add(r.found() ? 1L : 0L);
        } else if (result instanceof FiniteFieldsCodes.DecodedSymbols r) {
            values.add(r.errors()); numbers(values, r.symbols());
        } else if (result instanceof FiniteFieldsCodes.BinaryDecoded r) {
            values.add(r.codeword()); values.add(r.message()); values.add(Integer.toUnsignedLong(r.errors())); raw = 2;
        } else if (result instanceof FiniteFieldsCodes.QrGenerators r) {
            values.add(r.g1()); values.add(r.g2()); raw = 2;
        } else if (result instanceof FiniteFieldsCodes.U128 r) {
            values.add(r.hi()); values.add(r.lo()); raw = 2;
        } else if (result instanceof FiniteFieldsCodes.I128 r) {
            values.add(r.hi()); values.add(r.lo()); raw = 2;
        } else if (result instanceof FiniteFieldsCodes.Factor[] factors) {
            for (FiniteFieldsCodes.Factor f : factors) {
                values.add(Integer.toUnsignedLong(f.multiplicity())); values.add((long) f.coeffs().length); numbers(values, f.coeffs());
            }
        } else if (result instanceof int[] array) numbers(values, array);
        else if (result instanceof long[] array) { for (long v : array) values.add(v); raw = array.length; }
        else if (result instanceof Integer value) values.add(Integer.toUnsignedLong(value));
        else if (result instanceof Long value) { values.add(value); raw = RAW.contains(name) ? 1 : 0; }
        else throw new AssertionError("Unexpected result " + result);
        long[] bits = new long[values.size()];
        for (int i = 0; i < bits.length; i++) bits[i] = i < raw ? values.get(i) : Double.doubleToRawLongBits(values.get(i).doubleValue());
        return bits;
    }

    /** Run every native replay row. @param args native results path @throws Exception on failure */
    public static void main(String[] args) throws Exception {
        String[] layouts = LAYOUTS.strip().split("\n");
        Set<Integer> seen = new HashSet<>();
        int count = 0;
        List<String> rows = Files.readAllLines(Path.of(args[0]));
        boolean ended = false;
        for (String line : rows) {
            if (ended) throw new AssertionError("Rows after END");
            if (line.startsWith("END ")) {
                if (Integer.parseInt(line.substring(4)) != count) throw new AssertionError("END count");
                ended = true;
                continue;
            }
            String[] cells = line.split("\t", -1);
            int number = Integer.parseInt(cells[1]);
            if (number < 0 || number >= layouts.length) {
                throw new AssertionError("Unsupported replay function number " + number
                    + "; layout count " + layouts.length
                    + "; generate the table with --before " + layouts.length);
            }
            String[] declaration = layouts[number].split(":", 2);
            String name = declaration[0];
            int status = Integer.parseInt(cells[5]);
            try {
                Object result = invoke(name, arguments(declaration[1], slots(cells[3])));
                if (status != 0 || !Arrays.equals(encode(name, result), slots(cells[4]))) {
                    throw new AssertionError(name + " [" + cells[2] + "]: expected " + cells[4] + ", got " + Arrays.toString(encode(name, result)));
                }
            } catch (InvocationTargetException e) {
                if (!(e.getCause() instanceof FiniteFieldsCodesException error)) throw e;
                if (error.code != status || !error.field.equals(cells[6].equals("-") ? "" : cells[6])) {
                    throw new AssertionError(name + " error mismatch: " + error, error);
                }
            }
            seen.add(number); count++;
        }
        if (!ended) throw new AssertionError("Missing END marker");
        if (seen.size() != layouts.length) throw new AssertionError("Missing replay functions");
        System.out.println("Java replay: " + count + " rows, " + seen.size() + " functions, exact bits");
    }
}
