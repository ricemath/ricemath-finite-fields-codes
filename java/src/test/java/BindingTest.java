import com.ricemath.finitefieldscodes.FiniteFieldsCodes;
import com.ricemath.finitefieldscodes.FiniteFieldsCodesException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.HashSet;
import java.util.Set;
import java.util.concurrent.Callable;
import java.util.concurrent.Executors;
import java.util.regex.Pattern;

/** Coverage, diagnostic, result-lifetime and concurrent-call regression tests. */
public final class BindingTest {
    private BindingTest() { }

    private static String camel(String name) {
        StringBuilder result = new StringBuilder();
        boolean upper = false;
        for (char c : name.toCharArray()) {
            if (c == '_') upper = true;
            else { result.append(upper ? Character.toUpperCase(c) : c); upper = false; }
        }
        return result.toString();
    }

    private static void coverage() throws Exception {
        Set<String> methods = new HashSet<>();
        Arrays.stream(FiniteFieldsCodes.class.getDeclaredMethods())
            .filter(m -> java.lang.reflect.Modifier.isPublic(m.getModifiers()))
            .forEach(m -> methods.add(m.getName()));
        String readme = Files.readString(Path.of("java/README.md"));
        var matcher = Pattern.compile("rm_finitefieldscodes_([a-z0-9_]+)\\(")
            .matcher(Files.readString(Path.of("capi/include/ricemath_finitefieldscodes.h")));
        int count = 0;
        int unsupported = 0;
        while (matcher.find()) {
            String name = matcher.group(1);
            if (!methods.contains(camel(name))) {
                if (!readme.contains("Unsupported C function: `" + name + "` — ")) {
                    throw new AssertionError("No binding or documented reason: " + name);
                }
                unsupported++;
            }
            if (!readme.contains("### " + camel(name) + "\n")) throw new AssertionError("Missing function documentation: " + name);
            count++;
        }
        if (count - unsupported != methods.size()) throw new AssertionError("Header/API surface mismatch");
        System.out.println("Java coverage: " + count + " C functions");
    }

    private static void errors() {
        try {
            FiniteFieldsCodes.hammingEncode(7, 1);
            throw new AssertionError("Invalid argument accepted");
        } catch (FiniteFieldsCodesException error) {
            if (error.kind != FiniteFieldsCodesException.Kind.INVALID_INPUT || !error.field.equals("r")
                || error.reason.isEmpty() || error.code == 0 || !error.getMessage().contains("INVALID_INPUT")
                || error.expected != 0 || error.found != 0 || error.index != 0 || error.set != 0
                || error.expectedValue != 0 || error.foundValue != 0) {
                throw new AssertionError("Error details", error);
            }
            if (FiniteFieldsCodes.errorKind(error.code) != error.kind
                || !FiniteFieldsCodes.errorKindName(error.code).equals("invalid_input")) {
                throw new AssertionError("Error classification");
            }
        }
        if (!FiniteFieldsCodes.errorKindName(0).equals("ok") || FiniteFieldsCodes.version().isBlank()) {
            throw new AssertionError("Diagnostic exports");
        }
    }

    private static void concurrent() throws Exception {
        try (var executor = Executors.newFixedThreadPool(4)) {
            Callable<Void> work = () -> {
                for (int i = 0; i < 128; i++) {
                    long message = i % 16;
                    long word = FiniteFieldsCodes.hammingEncode(3, message);
                    var decoded = FiniteFieldsCodes.hammingDecode(3, word ^ (1L << (i % 7)));
                    if (decoded.message() != message || decoded.errors() != 1 || decoded.codeword() != word) {
                        throw new AssertionError("Concurrent result");
                    }
                    errors();
                }
                return null;
            };
            for (var result : executor.invokeAll(Arrays.asList(work, work, work, work))) result.get();
        }
        int[] kept = FiniteFieldsCodes.polyAdd(5, new int[] {1, 2}, new int[] {3});
        FiniteFieldsCodes.polyMul(5, new int[] {2}, new int[] {2});
        if (!Arrays.equals(kept, new int[] {4, 2})) throw new AssertionError("Result lifetime");
        System.out.println("Java errors and four-thread calls: passed");
    }

    /** Run all checks. @param args unused @throws Exception on failure */
    public static void main(String[] args) throws Exception {
        coverage(); errors(); concurrent();
    }
}
