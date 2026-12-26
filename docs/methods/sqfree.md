# Methods: sqfree.rs

Both functions fill `out` with `Factor` entries (monic polynomials, degree at least 1), ascending by `multiplicity`, and return the count; the rest of `out` is set to `Factor::EMPTY`. `f` must be nonzero with coefficients below p and degree at most `MAX_DEGREE` (`InvalidInput`, name `f`); `out` too short gives `BufferTooSmall`.

## squarefree_factorization
Calculates: the parts g_i with f = lead(f) * prod g_i^i, each square-free and pairwise coprime, with multiplicity = i.
Steps: with F = f / lead(f) and scale k = 1: while deg F >= 1, D = F'; C = gcd(F, D); W = F / C; i = 1; while deg W >= 1: Y = gcd(W, C), Z = W / Y; when deg Z >= 1 multiply the part of label i * k by Z; i = i + 1, W = Y, C = C / Y. When C is not constant it is a p-th power: take the coefficients at 0, p, 2p, ... as the new F, set k = k * p and repeat.
Errors: `InvalidInput`, `Overflow` (more than 11 distinct labels or a label overflow), `BufferTooSmall`.
Source: the gcd-with-derivative scheme (von zur Gathen and Gerhard); the book was not read, so the function is a gap.

## distinct_degree_factorization
Calculates: for a square-free f, the product h_d of all monic irreducible factors of degree d, with multiplicity = d.
Steps: reject a non-constant f with gcd(f, f') of degree above 0 (`InvalidInput`). With F monic and h = x mod F: while deg F >= 2 (d + 1): d = d + 1; h = h^p mod F (`pow_mod_buf`); g = gcd(h - x, F); when deg g >= 1 record (g, d), F = F / g, h = h mod F. At the end a non-constant F is one irreducible part of degree deg F.
Errors: `InvalidInput`, `Overflow`, `BufferTooSmall`.
Source: the distinct-degree scheme (von zur Gathen and Gerhard); the book was not read, so the function is a gap.
