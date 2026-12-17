      *> Status codes and constants of ricemath_finitefieldscodes.h.
      *> A function returns 0 for success. Otherwise the low byte is the kind
      *> and (code / 256) is the 1-based position of the argument at fault.
       78 RM-OK                  VALUE 0.
       78 RM-INVALID-INPUT       VALUE 1.
       78 RM-BUFFER-TOO-SMALL    VALUE 2.
       78 RM-NO-INVERSE          VALUE 3.
       78 RM-NO-VALUE            VALUE 4.
       78 RM-OVERFLOW            VALUE 5.
       78 RM-DECODING-FAILURE    VALUE 6.
       78 RM-NULL-POINTER        VALUE 7.
       78 RM-PANIC               VALUE 8.
       78 RM-UNKNOWN-ERROR       VALUE 9.
      *> Bits of the "set" field of the error detail.
       78 RM-DETAIL-EXPECTED       VALUE 1.
       78 RM-DETAIL-FOUND          VALUE 2.
       78 RM-DETAIL-INDEX          VALUE 4.
       78 RM-DETAIL-EXPECTED-VALUE VALUE 8.
       78 RM-DETAIL-FOUND-VALUE    VALUE 16.
      *> Largest coefficient count of one factor.
       78 RM-FACTOR-COEFFS       VALUE 65.
