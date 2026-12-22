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
            try (InputStream resource = Native.class.getResourceAsStream("/native/" + filename)) {
                if (resource != null) {
                    Path extracted = Files.createTempFile("ricemath-", "-" + filename);
                    extracted.toFile().deleteOnExit();
                    Files.copy(resource, extracted, java.nio.file.StandardCopyOption.REPLACE_EXISTING);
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
                "Cannot load " + filename + "; set ricemath.finite-fields-codes.lib "
                + "or RICEMATH_FINITE_FIELDS_CODES_LIB to its full path: " + error.getMessage());
            failure.initCause(error);
            throw failure;
        }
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
}
