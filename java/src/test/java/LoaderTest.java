import com.ricemath.finitefieldscodes.FiniteFieldsCodes;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.TimeUnit;
import java.util.jar.JarEntry;
import java.util.jar.JarOutputStream;

/** Loader precedence and missing-library diagnostics, each in a fresh JVM. */
public final class LoaderTest {
    private LoaderTest() { }

    private static void run(String classPath, String property, String environment,
                            String libraryPath, boolean success) throws Exception {
        List<String> command = new ArrayList<>(List.of(
            Path.of(System.getProperty("java.home"), "bin", "java").toString(),
            "--enable-native-access=ALL-UNNAMED", "-Djava.library.path=" + libraryPath));
        if (property != null) command.add("-Dricemath.finite-fields-codes.lib=" + property);
        command.addAll(List.of("-cp", classPath, "LoaderTest", "probe"));
        ProcessBuilder builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_FINITE_FIELDS_CODES_LIB");
        if (environment != null) builder.environment().put("RICEMATH_FINITE_FIELDS_CODES_LIB", environment);
        Process child = builder.start();
        if (!child.waitFor(10, TimeUnit.SECONDS)) {
            child.destroyForcibly();
            throw new AssertionError("Loader subprocess timeout");
        }
        String output = new String(child.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        if ((child.exitValue() == 0) != success) throw new AssertionError(command + ": " + output);
        if (!success && (!output.contains("ricemath.finite-fields-codes.lib")
            || !output.contains(System.mapLibraryName("ricemath_finite_fields_codes_capi")))) {
            throw new AssertionError("Missing loader guidance: " + output);
        }
    }

    private static String platform() {
        String os = System.getProperty("os.name").toLowerCase(java.util.Locale.ROOT);
        String arch = System.getProperty("os.arch").toLowerCase(java.util.Locale.ROOT);
        return (os.startsWith("linux") ? "linux" : os.startsWith("mac") ? "macos" : "windows")
            + "-" + (arch.equals("amd64") || arch.equals("x86_64") ? "x86_64" : "aarch64");
    }

    /** A jar with a library under another platform name must fail and name platform and property. */
    private static void otherPlatform(Path jar) throws Exception {
        List<String> command = List.of(Path.of(System.getProperty("java.home"), "bin", "java").toString(),
            "--enable-native-access=ALL-UNNAMED", "-Dos.arch=riscv64", "-Djava.library.path=",
            "-cp", jar.toString(), "LoaderTest", "probe");
        ProcessBuilder builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_FINITE_FIELDS_CODES_LIB");
        Process child = builder.start();
        if (!child.waitFor(10, TimeUnit.SECONDS)) {
            child.destroyForcibly();
            throw new AssertionError("Loader subprocess timeout");
        }
        String output = new String(child.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        if (child.exitValue() == 0 || !output.contains("-riscv64")
            || !output.contains("ricemath.finite-fields-codes.lib")) {
            throw new AssertionError("Unsupported platform error is wrong: " + output);
        }
    }

    private static Path bundle(Path classes, Path library) throws IOException {
        Path jar = Path.of("target/java/loader-test.jar");
        try (JarOutputStream out = new JarOutputStream(Files.newOutputStream(jar));
             var files = Files.walk(classes)) {
            for (Path file : files.filter(p -> p.toString().endsWith(".class")).toList()) {
                out.putNextEntry(new JarEntry(classes.relativize(file).toString().replace('\\', '/')));
                Files.copy(file, out);
                out.closeEntry();
            }
            out.putNextEntry(new JarEntry("native/" + platform() + "/" + library.getFileName()));
            Files.copy(library, out);
            out.closeEntry();
        }
        return jar;
    }

    /** Run loader cases. @param args probe marker or no arguments @throws Exception on failure */
    public static void main(String[] args) throws Exception {
        if (args.length != 0) {
            System.out.println(FiniteFieldsCodes.version());
            return;
        }
        String classes = System.getProperty("java.class.path");
        Path library = Path.of(System.getProperty("ricemath.finite-fields-codes.lib")).toAbsolutePath();
        String missing = Path.of("target/java/missing-library").toAbsolutePath().toString();
        run(classes, library.toString(), missing, missing, true);
        run(classes, null, library.toString(), missing, true);
        run(classes, missing, library.toString(), library.getParent().toString(), false);
        run(classes, null, null, library.getParent().toString(), true);
        run(classes, null, missing, library.getParent().toString(), false);
        run(bundle(Path.of(classes), library).toString(), null, null, missing, true);
        run(classes, null, null, missing, false);
        otherPlatform(Path.of("target/java/loader-test.jar"));
        System.out.println("Java loader: property, environment, jar, path and missing-library checks passed");
    }
}
