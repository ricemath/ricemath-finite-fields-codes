      *> Structs of ricemath_finitefieldscodes.h (64-bit little-endian layout).
      *> uint32_t is BINARY-LONG UNSIGNED, uint64_t and size_t are
      *> BINARY-DOUBLE UNSIGNED, double is COMP-2. Pass a group BY REFERENCE.
       01 RM-ERROR-DETAIL.
          05 RMD-CODE           BINARY-LONG.
          05 RMD-SET            BINARY-LONG UNSIGNED.
          05 RMD-EXPECTED       BINARY-DOUBLE UNSIGNED.
          05 RMD-FOUND          BINARY-DOUBLE UNSIGNED.
          05 RMD-INDEX          BINARY-DOUBLE UNSIGNED.
          05 RMD-EXPECTED-VALUE COMP-2.
          05 RMD-FOUND-VALUE    COMP-2.
          05 RMD-FIELD          PIC X(32).
          05 RMD-REASON         PIC X(128).
       01 RM-U128.
          05 RMU-LO             BINARY-DOUBLE UNSIGNED.
          05 RMU-HI             BINARY-DOUBLE UNSIGNED.
       01 RM-I128.
          05 RMI-LO             BINARY-DOUBLE UNSIGNED.
          05 RMI-HI             BINARY-DOUBLE.
       01 RM-QR-GENERATORS.
          05 RMQ-G1             BINARY-DOUBLE UNSIGNED.
          05 RMQ-G2             BINARY-DOUBLE UNSIGNED.
       01 RM-BINARY-DECODED.
          05 RMB-CODEWORD       BINARY-DOUBLE UNSIGNED.
          05 RMB-MESSAGE        BINARY-DOUBLE UNSIGNED.
          05 RMB-ERRORS         BINARY-LONG UNSIGNED.
          05 FILLER             BINARY-LONG UNSIGNED.
       01 RM-FACTOR.
          05 RMF-MULTIPLICITY   BINARY-LONG UNSIGNED.
          05 FILLER             BINARY-LONG UNSIGNED.
          05 RMF-LEN            BINARY-DOUBLE UNSIGNED.
          05 RMF-COEFFS         BINARY-LONG UNSIGNED OCCURS 65 TIMES.
          05 FILLER             BINARY-LONG UNSIGNED.
