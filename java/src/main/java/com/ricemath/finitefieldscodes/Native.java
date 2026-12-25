package com.ricemath.finitefieldscodes;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.concurrent.ConcurrentHashMap;
import static java.lang.foreign.ValueLayout.*;

/** Internal FFM machinery; only library symbols survive a call. */
final class Native {
    private static final Linker LINKER = Linker.nativeLinker();
    private static final SymbolLookup LIBRARY = load();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    private Native() { }

    // FFM loading is the native boundary; the library stays open for the JVM lifetime.
    @SuppressWarnings("restricted")
    private static SymbolLookup load() {
        if (ADDRESS.byteSize() != 8) {
            throw new UnsatisfiedLinkError("The Java binding requires a 64-bit C ABI");
        }
        String filename = System.mapLibraryName("ricemath_finite_fields_codes_capi");
        String configured = System.getProperty("ricemath.finite-fields-codes.lib");
        if (configured == null) configured = System.getenv("RICEMATH_FINITE_FIELDS_CODES_LIB");
        try {
            if (configured != null) return SymbolLookup.libraryLookup(Path.of(configured), Arena.global());
            try (InputStream resource = Native.class.getResourceAsStream("/native/" + platform() + "/" + filename)) {
                if (resource != null) {
                    Path folder = Files.createTempDirectory("ricemath-");
                    Path extracted = folder.resolve(filename);
                    // Exit hooks run in reverse order: the file goes first, then its private folder.
                    folder.toFile().deleteOnExit();
                    extracted.toFile().deleteOnExit();
                    Files.copy(resource, extracted);
                    return SymbolLookup.libraryLookup(extracted, Arena.global());
                }
            }
            String paths = System.getProperty("java.library.path", "");
            for (String directory : paths.split(java.io.File.pathSeparator)) {
                Path candidate = Path.of(directory, filename);
                if (Files.isRegularFile(candidate)) return SymbolLookup.libraryLookup(candidate, Arena.global());
            }
            return SymbolLookup.libraryLookup(filename, Arena.global());
        } catch (IllegalArgumentException | IOException | UnsatisfiedLinkError error) {
            UnsatisfiedLinkError failure = new UnsatisfiedLinkError(
                "Cannot load " + filename + " for platform " + platform()
                + " (the jar holds no /native/" + platform() + "/" + filename + " that loads); set ricemath.finite-fields-codes.lib "
                + "or RICEMATH_FINITE_FIELDS_CODES_LIB to its full path: " + error.getMessage());
            failure.initCause(error);
            throw failure;
        }
    }

    /** Platform folder name inside the jar: os-arch, for example linux-x86_64. */
    private static String platform() {
        String os = System.getProperty("os.name", "").toLowerCase(java.util.Locale.ROOT);
        String arch = System.getProperty("os.arch", "").toLowerCase(java.util.Locale.ROOT);
        String osName = os.startsWith("linux") ? "linux" : os.startsWith("mac") || os.startsWith("darwin") ? "macos"
            : os.startsWith("windows") ? "windows" : os.replaceAll("[^a-z0-9]", "");
        String archName = arch.equals("amd64") || arch.equals("x86_64") ? "x86_64"
            : arch.equals("aarch64") || arch.equals("arm64") ? "aarch64" : arch.replaceAll("[^a-z0-9_]", "");
        return osName + "-" + archName;
    }

    // Descriptors come directly from the fixed C header signatures.
    @SuppressWarnings("restricted")
    static Object invoke(String name, FunctionDescriptor descriptor, Object... args) {
        MethodHandle handle = HANDLES.computeIfAbsent(name, key -> LINKER.downcallHandle(
            LIBRARY.find("rm_finitefieldscodes_" + key).orElseThrow(), descriptor));
        try {
            return handle.invokeWithArguments(args);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException("C call failed: " + name, error);
        }
    }

    static void check(Object result, MemorySegment detail) {
        int code = (Integer) result;
        if (code != 0) throw new FiniteFieldsCodesException(code, detail);
    }

    static MemorySegment ints(Arena arena, int[] values) {
        MemorySegment buffer = arena.allocate(Math.max(1L, values.length) * 4, 4);
        MemorySegment.copy(values, 0, buffer, JAVA_INT, 0, values.length);
        return buffer;
    }

    static MemorySegment longs(Arena arena, long[] values) {
        MemorySegment buffer = arena.allocate(Math.max(1L, values.length) * 8, 8);
        MemorySegment.copy(values, 0, buffer, JAVA_LONG, 0, values.length);
        return buffer;
    }

    /** A symbol must fit the C type uint16_t; a wrap would hide a bad input. */
    static short symbol(int value) {
        if (value < 0 || value > 0xFFFF) throw new IllegalArgumentException("symbol outside 0..65535: " + value);
        return (short) value;
    }

    static MemorySegment symbols(Arena arena, int[] values) {
        MemorySegment buffer = arena.allocate(Math.max(1L, values.length) * 2, 2);
        for (int i = 0; i < values.length; i++) buffer.setAtIndex(JAVA_SHORT, i, symbol(values[i]));
        return buffer;
    }

    static int[] readSymbols(MemorySegment buffer, long count) {
        int[] result = new int[(int) count];
        for (int i = 0; i < result.length; i++) result[i] = buffer.getAtIndex(JAVA_SHORT, i) & 0xFFFF;
        return result;
    }

    static MemorySegment bytes(Arena arena, byte[] values) {
        MemorySegment buffer = arena.allocate(Math.max(1L, values.length), 1);
        MemorySegment.copy(values, 0, buffer, JAVA_BYTE, 0, values.length);
        return buffer;
    }

    /** Capacity for a buffer of n symbols; a size the C library must refuse stays small. */
    static long cap(long n) {
        return Math.max(0L, Math.min(n, 65536L));
    }
}
