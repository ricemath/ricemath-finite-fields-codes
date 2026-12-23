package com.ricemath.finitefieldscodes;

import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.*;

/** An unsuccessful C call, with the complete caller-owned diagnostic copied to Java. */
public final class FiniteFieldsCodesException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The low-byte C error kind, in ABI order. */
    public enum Kind {
        /** Successful status, used only by errorKind. */ OK,
        /** Invalid argument. */ INVALID_INPUT,
        /** Insufficient output capacity. */ BUFFER_TOO_SMALL,
        /** No multiplicative inverse. */ NO_INVERSE,
        /** No result exists. */ NO_VALUE,
        /** Integer overflow. */ OVERFLOW,
        /** Word cannot be decoded. */ DECODING_FAILURE,
        /** Required pointer is null. */ NULL_POINTER,
        /** Panic inside the C boundary. */ PANIC,
        /** Unrecognized failure. */ UNKNOWN_ERROR;

        static Kind from(int code) {
            int kind = code & 255;
            return kind < values().length ? values()[kind] : UNKNOWN_ERROR;
        }
    }

    /** Original C status; diagnostics only, never a method return value. */
    public final int code;
    /** Presence bits: expected=1, found=2, index=4, expectedValue=8, foundValue=16. */
    public final int set;
    /** Required unsigned integer, as a raw 64-bit pattern. */
    public final long expected;
    /** Observed unsigned integer, as a raw 64-bit pattern. */
    public final long found;
    /** Offending unsigned index, as a raw 64-bit pattern. */
    public final long index;
    /** Expected floating value when present. */
    public final double expectedValue;
    /** Observed floating value when present. */
    public final double foundValue;
    /** Name of the argument. */
    public final String field;
    /** Explanation of the failure. */
    public final String reason;
    /** Classified error. */
    public final Kind kind;

    FiniteFieldsCodesException(int status, MemorySegment detail) {
        super(Kind.from(status) + ": " + detail.getString(48) + ": " + detail.getString(80));
        code = detail.get(JAVA_INT, 0);
        set = detail.get(JAVA_INT, 4);
        expected = detail.get(JAVA_LONG, 8);
        found = detail.get(JAVA_LONG, 16);
        index = detail.get(JAVA_LONG, 24);
        expectedValue = detail.get(JAVA_DOUBLE, 32);
        foundValue = detail.get(JAVA_DOUBLE, 40);
        field = detail.getString(48);
        reason = detail.getString(80);
        kind = Kind.from(status);
    }
}
