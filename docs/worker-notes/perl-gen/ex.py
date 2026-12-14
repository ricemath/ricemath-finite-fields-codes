# name -> (call, example body). Used once to build docs/perl.md.
EX = {}


def e(name, call, body):
    EX[name] = (call, body)


F7 = 'my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);\n'
F2 = 'my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(2);\n'
PQ = 'Math::RiceMath::FiniteFieldsCodes::'

e('Fp::new', '`Math::RiceMath::FiniteFieldsCodes::Fp->new($p)`', F7 + 'print ref($f), q{ }, $f->modulus, "\\n";')
e('Fp::modulus', '`$field->modulus()`', F7 + 'print $f->modulus, "\\n";')
e('is_prime', '`is_prime($n)`', 'print is_prime(97), q{ }, is_prime(91), "\\n";')
e('poly::degree', '`degree(\\@a)`', 'print degree( [ 1, 2, 3 ] ), "\\n";\nprint defined degree( [ 0, 0 ] ) ? q{defined} : q{undef}, "\\n";')


def pol(n, call, a):
    e(n, call, F7 + 'my @out = (0) x 8;\nmy $len = %s;\nprint "length $len: ", join( q{,}, @out[ 0 .. $len - 1 ] ), "\\n";' % a)


pol('poly::add', '`add($field, \\@a, \\@b, \\@out)`', 'add( $f, [ 1, 2, 3 ], [ 5, 1 ], \\@out )')
pol('poly::sub', '`Math::RiceMath::FiniteFieldsCodes::Poly::sub($field, \\@a, \\@b, \\@out)`', PQ + 'Poly::sub( $f, [ 1, 2, 3 ], [ 5, 1 ], \\@out )')
pol('poly::scale', '`scale($field, \\@a, $c, \\@out)`', 'scale( $f, [ 1, 2, 3 ], 3, \\@out )')
pol('poly::mul', '`mul($field, \\@a, \\@b, \\@out)`', 'mul( $f, [ 1, 2, 3 ], [ 5, 1 ], \\@out )')
e('poly::div_rem', '`div_rem($field, \\@a, \\@b, \\@quotient, \\@remainder)`', F7 + 'my @q = (0) x 4;\nmy @r = (0) x 4;\nmy ( $ql, $rl ) = div_rem( $f, [ 1, 2, 3 ], [ 5, 1 ], \\@q, \\@r );\nprint "q: ", join( q{,}, @q[ 0 .. $ql - 1 ] ), "\\n";\nprint "r: ", join( q{,}, @r[ 0 .. $rl - 1 ] ), "\\n";')
pol('poly::rem', '`rem($field, \\@a, \\@b, \\@out)`', 'rem( $f, [ 1, 2, 3 ], [ 5, 1 ], \\@out )')
pol('poly::monic', '`monic($field, \\@a, \\@out)`', 'monic( $f, [ 1, 2, 3 ], \\@out )')
pol('poly::gcd', '`gcd($field, \\@a, \\@b, \\@out)`', 'gcd( $f, [ 5, 6, 1 ], [ 5, 1 ], \\@out )')
e('poly::eval', '`Math::RiceMath::FiniteFieldsCodes::Poly::eval($field, \\@a, $x)`', F7 + 'print ' + PQ + 'Poly::eval( $f, [ 1, 2, 3 ], 2 ), "\\n";')
pol('poly::derivative', '`derivative($field, \\@a, \\@out)`', 'derivative( $f, [ 1, 2, 3 ], \\@out )')
pol('poly::mul_mod', '`mul_mod($field, \\@a, \\@b, \\@m, \\@out)`', 'mul_mod( $f, [ 1, 2, 3 ], [ 5, 1 ], [ 1, 0, 1 ], \\@out )')
pol('poly::pow_mod', '`pow_mod($field, \\@a, $e, \\@m, \\@out)`', 'pow_mod( $f, [ 1, 1 ], 5, [ 1, 0, 1 ], \\@out )')

EXT = ('my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(3);\n'
       'my $x = Math::RiceMath::FiniteFieldsCodes::ExtField->new( $f, [ 1, 0, 1 ] );\n')


def ext(n, call, tail, out=True):
    e(n, call, EXT + ('my @out = (0) x 2;\n' if out else '') + tail)


ext('ExtField::new', '`Math::RiceMath::FiniteFieldsCodes::ExtField->new($field, \\@modulus)`', 'print ref($x), q{ degree }, $x->degree, "\\n";', False)
SIGS = {'add': ('\\@a, \\@b, ', '[ 1, 2 ], [ 2, 2 ], '), 'sub': ('\\@a, \\@b, ', '[ 1, 2 ], [ 2, 2 ], '),
        'mul': ('\\@a, \\@b, ', '[ 1, 2 ], [ 2, 2 ], '), 'inv': ('\\@a, ', '[ 1, 2 ], '),
        'pow': ('\\@a, $e, ', '[ 1, 2 ], 5, '), 'frobenius': ('\\@a, ', '[ 1, 2 ], ')}
for nm, (sig, a) in SIGS.items():
    ext('ExtField::' + nm, '`$ext->%s(%s\\@out)`' % (nm, sig), '$x->%s( %s\\@out );\nprint join( q{,}, @out ), "\\n";' % (nm, a))
ext('ExtField::trace', '`$ext->trace(\\@a)`', 'print $x->trace( [ 1, 2 ] ), "\\n";', False)
ext('ExtField::norm', '`$ext->norm(\\@a)`', 'print $x->norm( [ 1, 2 ] ), "\\n";', False)
ext('ExtField::min_poly', '`$ext->min_poly(\\@a, \\@out)`', 'my @poly = (0) x 3;\nmy $len = $x->min_poly( [ 1, 2 ], \\@poly );\nprint "length $len: ", join( q{,}, @poly[ 0 .. $len - 1 ] ), "\\n";', False)
ext('ExtField::order', '`$ext->order(\\@a)`', 'print $x->order( [ 1, 2 ] ), "\\n";', False)

e('is_irreducible', '`is_irreducible($field, \\@f)`', F7 + 'print is_irreducible( $f, [ 1, 0, 1 ] ), q{ }, is_irreducible( $f, [ 6, 0, 1 ] ), "\\n";')
e('order_of_x', '`order_of_x($field, \\@f)`', F7 + 'print order_of_x( $f, [ 1, 0, 1 ] ), "\\n";')
e('is_primitive', '`is_primitive($field, \\@f)`', F7 + 'print is_primitive( $f, [ 1, 0, 1 ] ), q{ }, is_primitive( $f, [ 3, 1, 1 ] ), "\\n";')
for n in ('irreducible', 'primitive'):
    e('first_' + n, '`first_%s($field, $m, \\@out)`' % n, F2 + 'my @out = (0) x 4;\nmy $len = first_%s( $f, 3, \\@out );\nprint "length $len: ", join( q{,}, @out[ 0 .. $len - 1 ] ), "\\n";' % n)

FAC = F7 + 'my @out = map { {} } 1 .. 64;\n'


def fac(n, call, poly):
    e(n, call, FAC + 'my $count = %s;\nfor my $i ( 0 .. $count - 1 ) {\n    print $out[$i]{multiplicity}, q{ x }, join( q{,}, @{ $out[$i]{poly} } ), "\\n";\n}' % poly)


fac('squarefree_factorization', '`squarefree_factorization($field, \\@f, \\@out)`', 'squarefree_factorization( $f, [ 1, 0, 6, 0, 0, 1 ], \\@out )')
fac('distinct_degree_factorization', '`distinct_degree_factorization($field, \\@f, \\@out)`', 'distinct_degree_factorization( $f, [ 6, 0, 0, 1 ], \\@out )')
fac('equal_degree_factorization', '`equal_degree_factorization($field, \\@f, $d, \\@out)`', 'equal_degree_factorization( $f, [ 6, 0, 0, 1 ], 1, \\@out )')
fac('factor', '`factor($field, \\@f, \\@out)`', 'factor( $f, [ 6, 0, 0, 1 ], \\@out )')


def dec(res):
    return 'my $d = %s;\nprint join( q{ }, $d->codeword, $d->message, $d->errors ), "\\n";' % res


e('hamming_encode', '`hamming_encode($r, $message)`', 'print hamming_encode( 3, 5 ), "\\n";')
e('hamming_syndrome', '`hamming_syndrome($r, $word)`', 'print hamming_syndrome( 3, 45 ), q{ }, hamming_syndrome( 3, 41 ), "\\n";')
e('hamming_decode', '`hamming_decode($r, $word)`', dec('hamming_decode( 3, 41 )'))
e('extended_hamming_encode', '`extended_hamming_encode($r, $message)`', 'print extended_hamming_encode( 3, 5 ), "\\n";')
e('extended_hamming_decode', '`extended_hamming_decode($r, $word)`', dec('extended_hamming_decode( 3, extended_hamming_encode( 3, 5 ) ^ 4 )'))
e('bch_generator', '`bch_generator($m, $prim, $t)`', 'print bch_generator( 3, 11, 1 ), "\\n";')
e('bch_dimension', '`bch_dimension($m, $prim, $t)`', 'print bch_dimension( 3, 11, 1 ), "\\n";')
e('bch_encode', '`bch_encode($m, $prim, $t, $message)`', 'print bch_encode( 3, 11, 1, 5 ), "\\n";')
e('bch_syndromes', '`bch_syndromes($m, $prim, $t, $word, \\@out)`', 'my @out = (0) x 2;\nbch_syndromes( 3, 11, 1, bch_encode( 3, 11, 1, 5 ) ^ 4, \\@out );\nprint join( q{,}, @out ), "\\n";')
e('bch_decode', '`bch_decode($m, $prim, $t, $word)`', dec('bch_decode( 3, 11, 1, bch_encode( 3, 11, 1, 5 ) ^ 4 )'))
RS = F7 + 'my @cw = (0) x 6;\nrs_encode( $f, 6, 4, 3, [ 1, 2, 3, 4 ], \\@cw );\n'
e('rs_generator', '`rs_generator($field, $n, $k, $alpha, \\@out)`', F7 + 'my @out = (0) x 3;\nmy $len = rs_generator( $f, 6, 4, 3, \\@out );\nprint "length $len: ", join( q{,}, @out ), "\\n";')
e('rs_encode', '`rs_encode($field, $n, $k, $alpha, \\@message, \\@out)`', RS + 'print join( q{,}, @cw ), "\\n";')
e('rs_syndromes', '`rs_syndromes($field, $n, $k, $alpha, \\@word, \\@out)`', RS + 'my @syn = (0) x 2;\nrs_syndromes( $f, 6, 4, 3, \\@cw, \\@syn );\nprint join( q{,}, @syn ), "\\n";\n$cw[0] = ( $cw[0] + 1 ) % 7;\nrs_syndromes( $f, 6, 4, 3, \\@cw, \\@syn );\nprint join( q{,}, @syn ), "\\n";')
e('rs_decode', '`rs_decode($field, $n, $k, $alpha, \\@word, \\@out)`', RS + '$cw[0] = ( $cw[0] + 1 ) % 7;\nmy @fixed = (0) x 6;\nmy $changed = rs_decode( $f, 6, 4, 3, \\@cw, \\@fixed );\nprint "changed $changed: ", join( q{,}, @fixed ), "\\n";')
e('rs_decode_erasures', '`rs_decode_erasures($field, $n, $k, $alpha, \\@word, \\@erasures, \\@out)`', RS + '$cw[0] = 0;\nmy @fixed = (0) x 6;\nmy $changed = rs_decode_erasures( $f, 6, 4, 3, \\@cw, [0], \\@fixed );\nprint "changed $changed: ", join( q{,}, @fixed ), "\\n";')
e('rm_dimension', '`rm_dimension($r, $m)`', 'print rm_dimension( 1, 3 ), "\\n";')
e('rm_generator', '`rm_generator($r, $m, \\@rows)`', 'my @rows = (0) x 4;\nmy $k = rm_generator( 1, 3, \\@rows );\nprint "$k rows: ", join( q{,}, @rows ), "\\n";')
e('rm_encode', '`rm_encode($r, $m, $message)`', 'print rm_encode( 1, 3, 5 ), "\\n";')
e('rm_decode', '`rm_decode($r, $m, $word)`', dec('rm_decode( 1, 3, rm_encode( 1, 3, 5 ) ^ 4 )'))
e('rm1_decode_ml', '`rm1_decode_ml($m, $word)`', dec('rm1_decode_ml( 3, rm_encode( 1, 3, 5 ) ^ 4 )'))
e('rm1_decode_soft', '`rm1_decode_soft($m, \\@soft)`', dec('rm1_decode_soft( 3, [ -5, -4, -1, 5, -4, -5, 5, 4 ] )'))
e('sphere_volume', '`sphere_volume($q, $n, $r)`', 'print sphere_volume( 2, 7, 1 ), "\\n";')
for n, a, s in (('singleton_bound', '2, 7, 3', 'q, $n, $d'), ('hamming_bound', '2, 7, 3', 'q, $n, $d'), ('gilbert_varshamov_bound', '2, 7, 3', 'q, $n, $d'), ('plotkin_bound', '8, 5', 'n, $d'), ('griesmer_length', '2, 4, 3', 'q, $k, $d')):
    e(n, '`%s($%s)`' % (n, s), 'print %s( %s ), "\\n";' % (n, a))
e('weight_distribution', '`weight_distribution($field, $n, $k, \\@generator, \\@out)`', F2 + 'my @out = (0) x 4;\nweight_distribution( $f, 3, 2, [ 1, 0, 1, 0, 1, 1 ], \\@out );\nprint join( q{,}, @out ), "\\n";')
e('krawtchouk', '`krawtchouk($q, $n, $j, $x)`', 'print krawtchouk( 2, 3, 1, 1 ), "\\n";')
e('macwilliams', '`macwilliams($q, $n, $k, \\@a, \\@out)`', 'my @out = (0) x 4;\nmacwilliams( 2, 3, 2, [ 1, 0, 3, 0 ], \\@out );\nprint join( q{,}, @out ), "\\n";')
e('qr_generators', '`qr_generators($n)`', 'print join( q{,}, qr_generators(7) ), "\\n";')
e('cyclic_encode', '`cyclic_encode($n, $g, $message)`', 'print cyclic_encode( 7, 11, 5 ), "\\n";')
for n in ('irreducible', 'primitive'):
    e('count_' + n, '`count_%s($field, $m)`' % n, F7 + 'print count_%s( $f, 2 ), "\\n";' % n)
