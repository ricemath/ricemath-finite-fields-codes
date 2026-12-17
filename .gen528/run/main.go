// Command run prints example outputs of the finite-fields-codes Go package.
package main

import (
	"fmt"

	fc "ricemath.com/finite-fields-codes"
)

func ex0() {
	f, err := fc.NewFp(7)
	fmt.Println(f.Modulus(), err)
}

func ex1() {
	f := must(fc.NewFp(7))
	fmt.Println(f.Modulus())
}

func ex2() {
	f := must(fc.NewFp(7))
	fmt.Println(f.Reduce(100))
}

func ex3() {
	f := must(fc.NewFp(7))
	fmt.Println(f.Add(5, 4))
}

func ex4() {
	f := must(fc.NewFp(7))
	fmt.Println(f.Sub(2, 5))
}

func ex5() {
	f := must(fc.NewFp(7))
	fmt.Println(f.Neg(3))
}

func ex6() {
	f := must(fc.NewFp(7))
	fmt.Println(f.Mul(4, 5))
}

func ex7() {
	f := must(fc.NewFp(7))
	fmt.Println(f.Pow(3, 5))
}

func ex8() {
	f := must(fc.NewFp(7))
	v, err := f.Inv(3)
	fmt.Println(v, err)
}

func ex9() {
	f := must(fc.NewFp(7))
	v, err := f.Div(1, 3)
	fmt.Println(v, err)
}

func ex10() {
	f := must(fc.NewFp(7))
	v, err := f.Order(2)
	fmt.Println(v, err)
}

func ex11() {
	f := must(fc.NewFp(7))
	fmt.Println(f.PrimitiveRoot())
}

func ex12() {
	fmt.Println(fc.IsPrime(97), fc.IsPrime(91))
}

func ex13() {
	fmt.Println(fc.Degree([]uint32{1, 2, 3}), fc.Degree([]uint32{0, 0}))
}

func ex14() {
	f := must(fc.NewFp(7))
	out := make([]uint32, fc.MaxLen)
	n, err := fc.Add(f, []uint32{1, 2, 3}, []uint32{6, 5}, out)
	fmt.Println(out[:n], err)
}

func ex15() {
	f := must(fc.NewFp(7))
	out := make([]uint32, fc.MaxLen)
	n, err := fc.Sub(f, []uint32{1, 2, 3}, []uint32{6, 5}, out)
	fmt.Println(out[:n], err)
}

func ex16() {
	f := must(fc.NewFp(7))
	out := make([]uint32, fc.MaxLen)
	n, err := fc.Scale(f, []uint32{1, 2, 3}, 4, out)
	fmt.Println(out[:n], err)
}

func ex17() {
	f := must(fc.NewFp(7))
	out := make([]uint32, fc.MaxLen)
	n, err := fc.Mul(f, []uint32{1, 1}, []uint32{1, 1}, out)
	fmt.Println(out[:n], err)
}

func ex18() {
	f := must(fc.NewFp(7))
	q := make([]uint32, fc.MaxLen)
	r := make([]uint32, fc.MaxLen)
	qn, rn, err := fc.DivRem(f, []uint32{1, 0, 1}, []uint32{1, 1}, q, r)
	fmt.Println(q[:qn], r[:rn], err)
}

func ex19() {
	f := must(fc.NewFp(7))
	out := make([]uint32, fc.MaxLen)
	n, err := fc.Rem(f, []uint32{1, 0, 1}, []uint32{1, 1}, out)
	fmt.Println(out[:n], err)
}

func ex20() {
	f := must(fc.NewFp(7))
	out := make([]uint32, fc.MaxLen)
	n, err := fc.Monic(f, []uint32{2, 4}, out)
	fmt.Println(out[:n], err)
}

func ex21() {
	f := must(fc.NewFp(7))
	out := make([]uint32, fc.MaxLen)
	n, err := fc.Gcd(f, []uint32{6, 0, 1}, []uint32{1, 1}, out)
	fmt.Println(out[:n], err)
}

func ex22() {
	f := must(fc.NewFp(7))
	v, err := fc.Eval(f, []uint32{1, 2, 3}, 2)
	fmt.Println(v, err)
}

func ex23() {
	f := must(fc.NewFp(7))
	out := make([]uint32, fc.MaxLen)
	n, err := fc.Derivative(f, []uint32{1, 2, 3}, out)
	fmt.Println(out[:n], err)
}

func ex24() {
	f := must(fc.NewFp(7))
	out := make([]uint32, fc.MaxLen)
	n, err := fc.MulMod(f, []uint32{1, 1}, []uint32{1, 1}, []uint32{1, 0, 1}, out)
	fmt.Println(out[:n], err)
}

func ex25() {
	f := must(fc.NewFp(7))
	out := make([]uint32, fc.MaxLen)
	n, err := fc.PowMod(f, []uint32{1, 1}, 5, []uint32{1, 0, 1}, out)
	fmt.Println(out[:n], err)
}

func ex26() {
	f := must(fc.NewFp(2))
	e, err := fc.NewExtField(f, []uint32{1, 1, 0, 1})
	fmt.Println(e.Degree(), err)
}

func ex27() {
	f := must(fc.NewFp(2))
	e := must(fc.NewExtField(f, []uint32{1, 1, 0, 1}))
	out := make([]uint32, 3)
	err := e.Add([]uint32{1, 1, 0}, []uint32{1, 0, 1}, out)
	fmt.Println(out, err)
}

func ex28() {
	f := must(fc.NewFp(2))
	e := must(fc.NewExtField(f, []uint32{1, 1, 0, 1}))
	out := make([]uint32, 3)
	err := e.Sub([]uint32{1, 1, 0}, []uint32{1, 0, 1}, out)
	fmt.Println(out, err)
}

func ex29() {
	f := must(fc.NewFp(2))
	e := must(fc.NewExtField(f, []uint32{1, 1, 0, 1}))
	out := make([]uint32, 3)
	err := e.Mul([]uint32{0, 1, 0}, []uint32{0, 0, 1}, out)
	fmt.Println(out, err)
}

func ex30() {
	f := must(fc.NewFp(2))
	e := must(fc.NewExtField(f, []uint32{1, 1, 0, 1}))
	out := make([]uint32, 3)
	err := e.Inv([]uint32{0, 1, 0}, out)
	fmt.Println(out, err)
}

func ex31() {
	f := must(fc.NewFp(2))
	e := must(fc.NewExtField(f, []uint32{1, 1, 0, 1}))
	out := make([]uint32, 3)
	err := e.Pow([]uint32{0, 1, 0}, 5, out)
	fmt.Println(out, err)
}

func ex32() {
	f := must(fc.NewFp(2))
	e := must(fc.NewExtField(f, []uint32{1, 1, 0, 1}))
	out := make([]uint32, 3)
	err := e.Frobenius([]uint32{0, 1, 0}, out)
	fmt.Println(out, err)
}

func ex33() {
	f := must(fc.NewFp(2))
	e := must(fc.NewExtField(f, []uint32{1, 1, 0, 1}))
	v, err := e.Trace([]uint32{0, 1, 0})
	fmt.Println(v, err)
}

func ex34() {
	f := must(fc.NewFp(2))
	e := must(fc.NewExtField(f, []uint32{1, 1, 0, 1}))
	v, err := e.Norm([]uint32{0, 1, 0})
	fmt.Println(v, err)
}

func ex35() {
	f := must(fc.NewFp(2))
	e := must(fc.NewExtField(f, []uint32{1, 1, 0, 1}))
	mp := make([]uint32, 4)
	n, err := e.MinPoly([]uint32{0, 1, 0}, mp)
	fmt.Println(mp[:n], err)
}

func ex36() {
	f := must(fc.NewFp(2))
	e := must(fc.NewExtField(f, []uint32{1, 1, 0, 1}))
	v, err := e.Order([]uint32{0, 1, 0})
	fmt.Println(v, err)
}

func ex37() {
	f := must(fc.NewFp(2))
	v, err := fc.IsIrreducible(f, []uint32{1, 1, 0, 1})
	fmt.Println(v, err)
}

func ex38() {
	f := must(fc.NewFp(2))
	v, err := fc.OrderOfX(f, []uint32{1, 1, 0, 1})
	fmt.Println(v, err)
}

func ex39() {
	f := must(fc.NewFp(2))
	v, err := fc.IsPrimitive(f, []uint32{1, 1, 0, 1})
	fmt.Println(v, err)
}

func ex40() {
	f := must(fc.NewFp(2))
	out := make([]uint32, 4)
	n, err := fc.FirstIrreducible(f, 3, out)
	fmt.Println(out[:n], err)
}

func ex41() {
	f := must(fc.NewFp(2))
	out := make([]uint32, 4)
	n, err := fc.FirstPrimitive(f, 3, out)
	fmt.Println(out[:n], err)
}

func ex42() {
	f := must(fc.NewFp(2))
	v, err := fc.CountIrreducible(f, 4)
	fmt.Println(v, err)
}

func ex43() {
	f := must(fc.NewFp(2))
	v, err := fc.CountPrimitive(f, 4)
	fmt.Println(v, err)
}

func ex44() {
	f := must(fc.NewFp(2))
	out := make([]fc.Factor, 8)
	n, err := fc.SquarefreeFactorization(f, []uint32{1, 0, 1}, out)
	for _, x := range out[:n] {
		fmt.Println(x.Poly(), x.Multiplicity)
	}
	fmt.Println(err)
}

func ex45() {
	f := must(fc.NewFp(2))
	out := make([]fc.Factor, 8)
	n, err := fc.DistinctDegreeFactorization(f, []uint32{1, 0, 0, 1}, out)
	for _, x := range out[:n] {
		fmt.Println(x.Poly(), x.Multiplicity)
	}
	fmt.Println(err)
}

func ex46() {
	f := must(fc.NewFp(3))
	out := make([]fc.Factor, 8)
	n, err := fc.EqualDegreeFactorization(f, []uint32{2, 0, 1}, 1, out)
	for _, x := range out[:n] {
		fmt.Println(x.Poly(), x.Multiplicity)
	}
	fmt.Println(err)
}

func ex47() {
	f := must(fc.NewFp(2))
	out := make([]fc.Factor, 8)
	n, err := fc.NewFactor(f, []uint32{1, 0, 0, 1}, out)
	for _, x := range out[:n] {
		fmt.Println(x.Poly(), x.Multiplicity)
	}
	fmt.Println(err)
}

func ex48() {
	w, err := fc.HammingEncode(3, 5)
	fmt.Println(w, err)
}

func ex49() {
	w := must(fc.HammingEncode(3, 5))
	s, err := fc.HammingSyndrome(3, w^4)
	fmt.Println(s, err)
}

func ex50() {
	w := must(fc.HammingEncode(3, 5))
	d, err := fc.HammingDecode(3, w^4)
	fmt.Printf("%+v %v\n", d, err)
}

func ex51() {
	w, err := fc.ExtendedHammingEncode(3, 5)
	fmt.Println(w, err)
}

func ex52() {
	w := must(fc.ExtendedHammingEncode(3, 5))
	d, err := fc.ExtendedHammingDecode(3, w^4)
	fmt.Printf("%+v %v\n", d, err)
}

func ex53() {
	g, err := fc.BchGenerator(3, 11, 1)
	fmt.Println(g, err)
}

func ex54() {
	k, err := fc.BchDimension(3, 11, 1)
	fmt.Println(k, err)
}

func ex55() {
	w, err := fc.BchEncode(3, 11, 1, 5)
	fmt.Println(w, err)
}

func ex56() {
	w := must(fc.BchEncode(3, 11, 1, 5))
	out := make([]uint32, 2)
	err := fc.BchSyndromes(3, 11, 1, w^2, out)
	fmt.Println(out, err)
}

func ex57() {
	w := must(fc.BchEncode(3, 11, 1, 5))
	d, err := fc.BchDecode(3, 11, 1, w^2)
	fmt.Printf("%+v %v\n", d, err)
}

func ex58() {
	a, b, err := fc.QrGenerators(7)
	fmt.Println(a, b, err)
}

func ex59() {
	a, _, qerr := fc.QrGenerators(7)
	check(qerr)
	w, err := fc.CyclicEncode(7, a, 5)
	fmt.Println(w, err)
}

func ex60() {
	f := must(fc.NewFp(7))
	out := make([]uint32, 3)
	n, err := fc.RsGenerator(f, 6, 4, 3, out)
	fmt.Println(out[:n], err)
}

func ex61() {
	f := must(fc.NewFp(7))
	out := make([]uint32, 6)
	err := fc.RsEncode(f, 6, 4, 3, []uint32{1, 2, 3, 4}, out)
	fmt.Println(out, err)
}

func ex62() {
	f := must(fc.NewFp(7))
	word := make([]uint32, 6)
	check(fc.RsEncode(f, 6, 4, 3, []uint32{1, 2, 3, 4}, word))
	word[2] = f.Add(word[2], 1)
	out := make([]uint32, 2)
	err := fc.RsSyndromes(f, 6, 4, 3, word, out)
	fmt.Println(out, err)
}

func ex63() {
	f := must(fc.NewFp(7))
	word := make([]uint32, 6)
	check(fc.RsEncode(f, 6, 4, 3, []uint32{1, 2, 3, 4}, word))
	word[2] = f.Add(word[2], 1)
	out := make([]uint32, 6)
	n, err := fc.RsDecode(f, 6, 4, 3, word, out)
	fmt.Println(out, n, err)
}

func ex64() {
	f := must(fc.NewFp(7))
	word := make([]uint32, 6)
	check(fc.RsEncode(f, 6, 4, 3, []uint32{1, 2, 3, 4}, word))
	word[1], word[2] = 0, f.Add(word[2], 1)
	out := make([]uint32, 6)
	n, err := fc.RsDecodeErasures(f, 6, 4, 3, word, []int{1}, out)
	fmt.Println(out, n, err)
}

func ex65() {
	k, err := fc.RmDimension(1, 3)
	fmt.Println(k, err)
}

func ex66() {
	rows := make([]uint64, 4)
	n, err := fc.RmGenerator(1, 3, rows)
	fmt.Println(rows[:n], err)
}

func ex67() {
	w, err := fc.RmEncode(1, 3, 5)
	fmt.Println(w, err)
}

func ex68() {
	w := must(fc.RmEncode(1, 3, 5))
	d, err := fc.RmDecode(1, 3, w^1)
	fmt.Printf("%+v %v\n", d, err)
}

func ex69() {
	w := must(fc.RmEncode(1, 3, 5))
	d, err := fc.Rm1DecodeMl(3, w^1)
	fmt.Printf("%+v %v\n", d, err)
}

func ex70() {
	d, err := fc.Rm1DecodeSoft(3, []int32{7, -5, 6, -4, 5, 6, -3, 4})
	fmt.Printf("%+v %v\n", d, err)
}

func ex71() {
	v, err := fc.SphereVolume(2, 7, 1)
	fmt.Println(v, err)
}

func ex72() {
	v, err := fc.SingletonBound(2, 7, 3)
	fmt.Println(v, err)
}

func ex73() {
	v, err := fc.HammingBound(2, 7, 3)
	fmt.Println(v, err)
}

func ex74() {
	v, err := fc.GilbertVarshamovBound(2, 7, 3)
	fmt.Println(v, err)
}

func ex75() {
	v, err := fc.PlotkinBound(7, 4)
	fmt.Println(v, err)
}

func ex76() {
	v, err := fc.GriesmerLength(2, 4, 3)
	fmt.Println(v, err)
}

func ex77() {
	f := must(fc.NewFp(2))
	out := make([]uint64, 8)
	gen := []uint32{1, 1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 1}
	err := fc.WeightDistribution(f, 7, 4, gen, out)
	fmt.Println(out, err)
}

func ex78() {
	v, err := fc.Krawtchouk(2, 7, 2, 3)
	fmt.Println(v, err)
}

func ex79() {
	out := make([]uint64, 8)
	err := fc.Macwilliams(2, 7, 4, []uint64{1, 0, 0, 7, 7, 0, 0, 1}, out)
	fmt.Println(out, err)
}

func main() {
	fmt.Println("@@0@@")
	ex0()
	fmt.Println("@@1@@")
	ex1()
	fmt.Println("@@2@@")
	ex2()
	fmt.Println("@@3@@")
	ex3()
	fmt.Println("@@4@@")
	ex4()
	fmt.Println("@@5@@")
	ex5()
	fmt.Println("@@6@@")
	ex6()
	fmt.Println("@@7@@")
	ex7()
	fmt.Println("@@8@@")
	ex8()
	fmt.Println("@@9@@")
	ex9()
	fmt.Println("@@10@@")
	ex10()
	fmt.Println("@@11@@")
	ex11()
	fmt.Println("@@12@@")
	ex12()
	fmt.Println("@@13@@")
	ex13()
	fmt.Println("@@14@@")
	ex14()
	fmt.Println("@@15@@")
	ex15()
	fmt.Println("@@16@@")
	ex16()
	fmt.Println("@@17@@")
	ex17()
	fmt.Println("@@18@@")
	ex18()
	fmt.Println("@@19@@")
	ex19()
	fmt.Println("@@20@@")
	ex20()
	fmt.Println("@@21@@")
	ex21()
	fmt.Println("@@22@@")
	ex22()
	fmt.Println("@@23@@")
	ex23()
	fmt.Println("@@24@@")
	ex24()
	fmt.Println("@@25@@")
	ex25()
	fmt.Println("@@26@@")
	ex26()
	fmt.Println("@@27@@")
	ex27()
	fmt.Println("@@28@@")
	ex28()
	fmt.Println("@@29@@")
	ex29()
	fmt.Println("@@30@@")
	ex30()
	fmt.Println("@@31@@")
	ex31()
	fmt.Println("@@32@@")
	ex32()
	fmt.Println("@@33@@")
	ex33()
	fmt.Println("@@34@@")
	ex34()
	fmt.Println("@@35@@")
	ex35()
	fmt.Println("@@36@@")
	ex36()
	fmt.Println("@@37@@")
	ex37()
	fmt.Println("@@38@@")
	ex38()
	fmt.Println("@@39@@")
	ex39()
	fmt.Println("@@40@@")
	ex40()
	fmt.Println("@@41@@")
	ex41()
	fmt.Println("@@42@@")
	ex42()
	fmt.Println("@@43@@")
	ex43()
	fmt.Println("@@44@@")
	ex44()
	fmt.Println("@@45@@")
	ex45()
	fmt.Println("@@46@@")
	ex46()
	fmt.Println("@@47@@")
	ex47()
	fmt.Println("@@48@@")
	ex48()
	fmt.Println("@@49@@")
	ex49()
	fmt.Println("@@50@@")
	ex50()
	fmt.Println("@@51@@")
	ex51()
	fmt.Println("@@52@@")
	ex52()
	fmt.Println("@@53@@")
	ex53()
	fmt.Println("@@54@@")
	ex54()
	fmt.Println("@@55@@")
	ex55()
	fmt.Println("@@56@@")
	ex56()
	fmt.Println("@@57@@")
	ex57()
	fmt.Println("@@58@@")
	ex58()
	fmt.Println("@@59@@")
	ex59()
	fmt.Println("@@60@@")
	ex60()
	fmt.Println("@@61@@")
	ex61()
	fmt.Println("@@62@@")
	ex62()
	fmt.Println("@@63@@")
	ex63()
	fmt.Println("@@64@@")
	ex64()
	fmt.Println("@@65@@")
	ex65()
	fmt.Println("@@66@@")
	ex66()
	fmt.Println("@@67@@")
	ex67()
	fmt.Println("@@68@@")
	ex68()
	fmt.Println("@@69@@")
	ex69()
	fmt.Println("@@70@@")
	ex70()
	fmt.Println("@@71@@")
	ex71()
	fmt.Println("@@72@@")
	ex72()
	fmt.Println("@@73@@")
	ex73()
	fmt.Println("@@74@@")
	ex74()
	fmt.Println("@@75@@")
	ex75()
	fmt.Println("@@76@@")
	ex76()
	fmt.Println("@@77@@")
	ex77()
	fmt.Println("@@78@@")
	ex78()
	fmt.Println("@@79@@")
	ex79()
}

func check(err error) {
	if err != nil {
		panic(err)
	}
}

func must[T any](v T, err error) T {
	check(err)
	return v
}
