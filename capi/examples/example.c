#include "ricemath_finitefieldscodes.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    const uint32_t polynomial[] = {1, 2, 3};
    uint32_t value = 0;
    uint64_t word = 0;
    RmFinitefieldscodesErrorDetail detail = {0};
    int32_t code = 0;

    if (rm_finitefieldscodes_is_prime(17, &value, NULL) != 0) {
        return EXIT_FAILURE;
    }
    (void)printf("is_prime(17) = %.15g\n", (double)value);
    if (rm_finitefieldscodes_poly_eval(5, polynomial, 3, 2, &value, NULL) != 0) {
        return EXIT_FAILURE;
    }
    (void)printf("poly_eval([1,2,3], 2, GF(5)) = %.15g\n", (double)value);
    if (rm_finitefieldscodes_hamming_encode(3, 5, &word, NULL) != 0) {
        return EXIT_FAILURE;
    }
    (void)printf("hamming_encode(3, 5) = %.15g\n", (double)word);
    if (rm_finitefieldscodes_rm_dimension(1, 3, &value, NULL) != 0) {
        return EXIT_FAILURE;
    }
    (void)printf("rm_dimension(1, 3) = %.15g\n", (double)value);
    if (rm_finitefieldscodes_griesmer_length(2, 3, 4, &word, NULL) != 0) {
        return EXIT_FAILURE;
    }
    (void)printf("griesmer_length(2, 3, 4) = %.15g\n", (double)word);
    code = rm_finitefieldscodes_hamming_encode(1, 0, &word, &detail);
    if (code == 0) {
        return EXIT_FAILURE;
    }
    (void)printf("error: code=%" PRId32 " kind=%" PRId32 " name=%s position=%" PRId32
                 " field=%s reason=%s\n", code, rm_finitefieldscodes_error_kind(code),
                 rm_finitefieldscodes_error_kind_name(code), code / 256 - 1,
                 detail.field, detail.reason);
    return EXIT_SUCCESS;
}
