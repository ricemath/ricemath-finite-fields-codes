/* Results of the C library for the functions that the repository fixtures do not hold. */
#include "ricemath_finitefieldscodes.h"
#include <string.h>

void ffc_test_reference(uint64_t *v);

void ffc_test_reference(uint64_t *v) {
    const uint32_t word[] = {0, 3, 0, 0, 0, 0};
    const size_t erasures[] = {1};
    const int32_t soft[] = {5, -3, 7, 2, -6, 4, 1, -8};
    uint32_t out[6] = {0};
    size_t errors = 0;
    RmFinitefieldscodesQrGenerators qr = {0, 0};
    RmFinitefieldscodesU128 count = {0, 0};
    RmFinitefieldscodesBinaryDecoded d = {0, 0, 0};
    int i;

    memset(v, 0, 20 * sizeof *v);
    v[0] = (uint64_t)rm_finitefieldscodes_rs_decode_erasures(7, 6, 2, 3, word, 6, erasures, 1, out, 6, &errors, NULL);
    for (i = 0; i < 6; i++) v[1 + i] = out[i];
    v[7] = errors;
    v[0] += (uint64_t)rm_finitefieldscodes_qr_generators(7, &qr, NULL);
    v[8] = qr.g1;
    v[9] = qr.g2;
    v[0] += (uint64_t)rm_finitefieldscodes_cyclic_encode(7, 11, 5, &v[10], NULL);
    v[0] += (uint64_t)rm_finitefieldscodes_count_irreducible(2, 8, &count, NULL);
    v[11] = count.lo;
    v[0] += (uint64_t)rm_finitefieldscodes_count_primitive(2, 8, &v[12], NULL);
    v[0] += (uint64_t)rm_finitefieldscodes_rm1_decode_ml(3, 0x5b, &d, NULL);
    v[13] = d.codeword;
    v[14] = d.message;
    v[15] = d.errors;
    v[0] += (uint64_t)rm_finitefieldscodes_rm1_decode_soft(3, soft, 8, &d, NULL);
    v[16] = d.codeword;
    v[17] = d.message;
    v[18] = d.errors;
}
