import com.ricemath.finitefieldscodes.kotlin.*
import com.ricemath.finitefieldscodes.FiniteFieldsCodesException
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Modifier
import java.nio.file.Files
import java.nio.file.Path

private val api = FiniteFieldsCodes::class.java
private val layouts = """
is_prime:n
rs_generator:field n k alpha
rs_encode:field n k alpha message...
rs_syndromes:field n k alpha word...
rs_decode:field n k alpha word...
rs_decode_erasures:field n k alpha #word word... erasures...
squarefree_factorization:field f...
distinct_degree_factorization:field f...
equal_degree_factorization:field d f...
factor:field f...
weight_distribution:field n k generator...
krawtchouk:q n j x
macwilliams:q n k a...q
poly_degree:a...
poly_add:field #a a... b...
poly_sub:field #a a... b...
poly_mul:field #a a... b...
poly_rem:field #a a... b...
poly_gcd:field #a a... b...
poly_monic:field a...
poly_derivative:field a...
poly_scale:field c a...
poly_div_rem:field #a a... b...
poly_eval:field x a...
poly_mul_mod:field #a #b a... b... m...
poly_pow_mod:field #a e:q a... m...
bch_generator:m prim t
bch_dimension:m prim t
bch_encode:m prim t message:q
bch_syndromes:m prim t word:q
qr_generators:n
cyclic_encode:n g:q message:q
bch_decode:m prim t word:q
sphere_volume:q n r
singleton_bound:q n d
hamming_bound:q n d
gilbert_varshamov_bound:q n d
plotkin_bound:n d
griesmer_length:q k d:q
hamming_encode:r message:q
hamming_syndrome:r word:q
hamming_decode:r word:q
extended_hamming_encode:r message:q
extended_hamming_decode:r word:q
is_irreducible:field f...
order_of_x:field f...
is_primitive:field f...
first_irreducible:field m
first_primitive:field m
count_irreducible:field m
count_primitive:field m
rm_dimension:r m
rm_generator:r m
rm_encode:r m message:q
rm_decode:r m word:q
rm1_decode_ml:m word:q
rm1_decode_soft:m soft...s
""".trimIndent().lines()
private val rawResults = setOf("bch_generator", "bch_encode", "cyclic_encode", "hamming_encode",
    "extended_hamming_encode", "order_of_x", "griesmer_length", "count_primitive", "rm_encode")
private val replayed = mutableSetOf<String>()

private fun camel(name: String): String = name.split('_').mapIndexed { i, part ->
    if (i == 0) part else part.replaceFirstChar { it.uppercase() }
}.joinToString("")

private fun cNames(header: String): Set<String> =
    Regex("\\brm_finitefieldscodes_([a-z0-9_]+)\\s*\\(").findAll(header).map { it.groupValues[1] }.toSet()

private fun coverageCheck(header: String, methods: Set<String>, omitted: Map<String, String>) {
    val names = cNames(header)
    check(names.isNotEmpty()) { "No C functions found" }
    for (name in names) check(camel(name) in methods || !omitted[name].isNullOrBlank()) {
        "No Kotlin call or omission reason: $name"
    }
}

// Given the live C headers, when coverage runs, then each name has a wrapper or a reason.
private fun coverage() {
    val header = Files.readString(Path.of("capi/include/ricemath_finitefieldscodes.h"))
    val methods = api.declaredMethods.filter { Modifier.isPublic(it.modifiers) && Modifier.isStatic(it.modifiers) && !it.isSynthetic }
        .map { it.name }.toSet()
    val omitted = Files.readAllLines(Path.of("kotlin/not-in-this-package.tsv"))
        .filter { it.isNotBlank() && !it.startsWith('#') }.associate {
            val cells = it.split('\t')
            check(cells.size == 2 && cells[1].isNotBlank()) { "Malformed omission: $it" }
            cells[0].removePrefix("rm_finitefieldscodes_") to cells[1]
        }
    coverageCheck(header, methods, omitted)
    check(omitted.keys.all { it in cNames(header) }) { "Stale omission" }
    // The injected name proves that coverage does not silently ignore a new C export.
    val missing = "coverage_probe_bulk_batch"
    try {
        coverageCheck(header + "\nint rm_finitefieldscodes_${missing}(void);", methods, omitted)
        error("Coverage accepted an unwrapped export")
    } catch (expected: IllegalStateException) {
        check(expected.message.orEmpty().contains(missing)) { "Coverage failed for another reason: $expected" }
    }
    try {
        coverageCheck("", methods, omitted)
        error("Coverage accepted an empty header")
    } catch (expected: IllegalStateException) {
        check(expected.message == "No C functions found")
    }
    val page = Files.readString(Path.of("kotlin/README.md"))
    for (name in cNames(header)) check(page.contains("### ${camel(name)}\n")) { "Missing page entry: $name" }
    println("Kotlin coverage: ${cNames(header).size} C functions; missing bulk/batch export rejected")
}

private fun slots(text: String): LongArray = if (text == "-") longArrayOf()
    else text.split(',').map { java.lang.Long.parseUnsignedLong(it, 16) }.toLongArray()

private fun numeric(bits: Long): Long {
    val value = Double.fromBits(bits)
    val integer = value.toLong()
    check(integer.toDouble() == value) { "Noninteger transport" }
    return integer
}

private fun arguments(layout: String, slots: LongArray): Map<String, Any> {
    val values = mutableMapOf<String, Any>()
    val lengths = mutableMapOf<String, Int>()
    var offset = 0
    for (token in layout.split(' ')) {
        if (token.startsWith('#')) {
            lengths[token.substring(1)] = Math.toIntExact(numeric(slots[offset++]))
        } else if (token.contains("...")) {
            val parts = token.split("...")
            val count = lengths[parts[0]] ?: (slots.size - offset)
            val array = slots.copyOfRange(offset, offset + count)
            values[parts[0]] = if (parts[1] == "q") array else array.map(::numeric).toLongArray()
            offset += count
        } else {
            val parts = token.split(':')
            values[parts[0]] = if (parts.size == 2) slots[offset++] else numeric(slots[offset++])
        }
    }
    check(offset == slots.size) { "Argument slots" }
    return values
}

private fun invoke(name: String, values: Map<String, Any>): Any {
    val method = api.declaredMethods.single { it.name == camel(name) && Modifier.isStatic(it.modifiers) }
    val args = method.parameters.map { parameter ->
        val value = values.getValue(parameter.name)
        when (parameter.type) {
            IntArray::class.java -> (value as LongArray).map { it.toInt() }.toIntArray()
            Int::class.javaPrimitiveType -> (value as Long).toInt()
            else -> value
        }
    }.toTypedArray()
    return method.invoke(null, *args)
}

private fun encode(name: String, result: Any): LongArray {
    val values = mutableListOf<Long>()
    var raw = 0
    fun numbers(array: IntArray) { values.addAll(array.map { Integer.toUnsignedLong(it) }) }
    when (result) {
        is DivRem -> { values.add(result.quotient.size.toLong()); numbers(result.quotient); numbers(result.remainder) }
        is Degree -> { values.add(result.value); values.add(if (result.found) 1 else 0) }
        is DecodedSymbols -> { values.add(result.errors); numbers(result.symbols) }
        is BinaryDecoded -> { values.addAll(listOf(result.codeword, result.message, Integer.toUnsignedLong(result.errors))); raw = 2 }
        is QrGenerators -> { values.addAll(listOf(result.g1, result.g2)); raw = 2 }
        is U128 -> { values.addAll(listOf(result.hi, result.lo)); raw = 2 }
        is I128 -> { values.addAll(listOf(result.hi, result.lo)); raw = 2 }
        is Array<*> -> for (item in result) {
            val factor = item as Factor
            values.add(Integer.toUnsignedLong(factor.multiplicity)); values.add(factor.coeffs.size.toLong()); numbers(factor.coeffs)
        }
        is IntArray -> numbers(result)
        is LongArray -> { values.addAll(result.toList()); raw = result.size }
        is Int -> values.add(Integer.toUnsignedLong(result))
        is Long -> { values.add(result); raw = if (name in rawResults) 1 else 0 }
        else -> error("Unexpected result: $result")
    }
    return values.mapIndexed { index, value -> if (index < raw) value else value.toDouble().toRawBits() }.toLongArray()
}

// Given the Java transport, when Kotlin replays it, then values and diagnostic fields match exactly.
private fun replayTransport() {
    val seen = mutableSetOf<Int>()
    var count = 0
    var ended = false
    for (line in Files.readAllLines(Path.of("target/kotlin/fixture_results.tsv"))) {
        check(!ended) { "Rows after END" }
        if (line.startsWith("END ")) {
            check(line.substring(4).toInt() == count) { "END count" }
            ended = true
            continue
        }
        val c = line.split('\t')
        val number = c[1].toInt()
        val declaration = layouts[number].split(':', limit = 2)
        val name = declaration[0]
        val status = c[5].toInt()
        try {
            val got = invoke(name, arguments(declaration[1], slots(c[3])))
            check(status == 0 && encode(name, got).contentEquals(slots(c[4]))) { "$name [${c[2]}]: result mismatch" }
        } catch (failure: InvocationTargetException) {
            val error = failure.cause as? FiniteFieldsCodesException ?: throw failure
            check(error.code == status && error.field == (if (c[6] == "-") "" else c[6])) { "$name: error mismatch: $error" }
        }
        replayed.add(camel(name)); seen.add(number); count++
    }
    check(ended && seen.size == layouts.size) { "Missing END marker or replay functions" }
    println("Kotlin transport replay: $count rows, ${seen.size} functions, exact bits")
}

private fun ints(text: String): IntArray = if (text == "-" || text.isEmpty()) intArrayOf()
    else text.split(',').map { Integer.parseUnsignedInt(it) }.toIntArray()
private fun text(values: IntArray): String = if (values.isEmpty()) "-" else values.joinToString(",")
private fun same(got: String, expected: String, row: String) { check(got == expected) { "$row: got $got want $expected" } }
private fun fail(row: String, call: () -> Unit) {
    try { call() } catch (expected: FiniteFieldsCodesException) {
        check(expected.code != 0 && expected.reason.isNotEmpty()) { "Missing error detail: $row" }
        return
    }
    error("Invalid input accepted: $row")
}

// Given the GF(2^m) data used by Java, when Kotlin replays it, then symbols agree exactly.
private fun replayGf2m() {
    var rows = 0
    for (line in Files.readAllLines(Path.of("tests/data/rs_gf2m.tsv"))) {
        if (line.startsWith('#') || line.startsWith("kind") || line.isBlank()) continue
        val c = line.split('\t')
        val m = c[1].toLong(); val poly = c[2].toInt(); val fr = c[3].toLong()
        val n = c[4].toLong(); val k = c[5].toLong()
        when (c[0]) {
            "mul" -> {
                same(FiniteFieldsCodes.gf2mMul(m, poly, c[6].toInt(), c[7].toInt()).toString(), c[8], line)
                same(FiniteFieldsCodes.gf2mAdd(m, poly, c[6].toInt(), c[7].toInt()).toString(), (c[6].toInt() xor c[7].toInt()).toString(), line)
                val tables = FiniteFieldsCodes.gf2mFillTables(m, poly)
                same(FiniteFieldsCodes.gf2mMulTables(m, poly, tables.exp, tables.log, c[6].toInt(), c[7].toInt()).toString(), c[8], line)
            }
            "inv" -> same(FiniteFieldsCodes.gf2mInv(m, poly, c[6].toInt()).toString(), c[8], line)
            "pow" -> same(FiniteFieldsCodes.gf2mPow(m, poly, c[6].toInt(), c[7].toLong()).toString(), c[8], line)
            "gen" -> same(text(FiniteFieldsCodes.rs2mGenerator(m, poly, n - k, fr)), c[8], line)
            "enc" -> {
                same(text(FiniteFieldsCodes.rs2mEncode(m, poly, n, k, fr, ints(c[6]))), c[8], line)
                if (m == 8L) same(text(FiniteFieldsCodes.rs2mEncodeBytes(m, poly, n, k, fr, ints(c[6]).map { it.toByte() }.toByteArray()).map { it.toInt() and 255 }.toIntArray()), c[8], line)
            }
            "syn" -> {
                same(text(FiniteFieldsCodes.rs2mSyndromes(m, poly, n, k, fr, ints(c[6]))), c[8], line)
                if (m == 8L) same(text(FiniteFieldsCodes.rs2mSyndromesBytes(m, poly, n, k, fr, ints(c[6]).map { it.toByte() }.toByteArray())), c[8], line)
            }
            "dec" -> {
                val places = ints(c[7]).map { it.toLong() }.toLongArray()
                if (c[8] == "FAIL") fail(line) { FiniteFieldsCodes.rs2mDecode(m, poly, n, k, fr, ints(c[6]), places) }
                else {
                    same(text(FiniteFieldsCodes.rs2mDecode(m, poly, n, k, fr, ints(c[6]), places).symbols), c[8], line)
                    if (m == 8L) same(text(FiniteFieldsCodes.rs2mDecodeBytes(m, poly, n, k, fr, ints(c[6]).map { it.toByte() }.toByteArray(), places).bytes.map { it.toInt() and 255 }.toIntArray()), c[8], line)
                }
            }
            "prim" -> if (c[8] == "0") fail(line) { FiniteFieldsCodes.gf2mMul(m, poly, 1, 1) }
                else same(FiniteFieldsCodes.gf2mMul(m, poly, 1, 1).toString(), "1", line)
            else -> error("Unknown GF(2^m) row: $line")
        }
        rows++
    }
    check(rows >= 1000) { "Too few GF(2^m) rows" }
    replayed.addAll(listOf("gf2mAdd", "gf2mMul", "gf2mFillTables", "gf2mMulTables", "gf2mInv", "gf2mPow",
        "rs2mGenerator", "rs2mEncode", "rs2mSyndromes", "rs2mDecode", "rs2mEncodeBytes", "rs2mSyndromesBytes", "rs2mDecodeBytes"))
    println("Kotlin GF(2^m) replay: $rows rows, exact symbols")
}

// Given the NTT data used by Java, when Kotlin replays it, then values and error kinds agree.
private fun replayNtt() {
    var rows = 0
    for (line in Files.readAllLines(Path.of("tests/data/ntt.tsv"))) {
        if (line.isBlank() || line.startsWith('#') || line.startsWith("function\t")) continue
        val c = line.split('\t')
        val name = c[0].removePrefix("ntt::")
        val values = c[2].split(';').associate { val pair = it.split('=', limit = 2); pair[0] to pair[1] }
        val p = Integer.parseUnsignedInt(values.getValue("p"))
        fun list(key: String): IntArray = ints(values.getValue(key).removeSurrounding("[", "]"))
        try {
            val got = when (name) {
                "ntt" -> FiniteFieldsCodes.ntt(p, list("data"), Integer.parseUnsignedInt(values.getValue("root")))
                "intt" -> FiniteFieldsCodes.intt(p, list("data"), Integer.parseUnsignedInt(values.getValue("root")))
                "convolve_mod" -> FiniteFieldsCodes.convolveMod(p, list("a"), list("b"))
                else -> error("Unknown NTT function: $name")
            }
            val result = "out=[" + got.joinToString(",") { Integer.toUnsignedString(it) } + "]"
            check(c[3] == "-" && result == c[4]) { "$name [${c[1]}]: expected ${c[4]}, got $result" }
        } catch (error: FiniteFieldsCodesException) {
            fun squash(value: String): String = value.lowercase().replace(Regex("[^a-z]"), "")
            check(c[3] != "-" && squash(error.kind.name) == squash(c[3].substringBefore(':'))) { "$name: unexpected $error" }
        }
        replayed.add(camel(name)); rows++
    }
    check(rows > 0)
    val root = Integer.toUnsignedLong(FiniteFieldsCodes.nttRoot(field = 17, n = 4))
    val square = root * root % 17
    check(square * square % 17 == 1L && square != 1L)
    fail("root length 3") { FiniteFieldsCodes.nttRoot(17, 3) }
    val a = intArrayOf(1, 2, 3, 4); val b = intArrayOf(5, 6, 7, 8)
    val product = FiniteFieldsCodes.convolveCyclicMod(17, a, b)
    val expected = LongArray(4)
    for (i in a.indices) for (j in b.indices) expected[(i + j) % 4] += a[i].toLong() * b[j]
    check(product.indices.all { product[it].toLong() == expected[it] % 17 })
    println("Kotlin NTT replay: $rows rows, exact symbols")
}

private fun replay() {
    replayTransport(); replayGf2m(); replayNtt()
    val methods = api.declaredMethods.filter { Modifier.isPublic(it.modifiers) && Modifier.isStatic(it.modifiers) && !it.isSynthetic }
    for (method in methods.sortedBy { it.name }) if (method.name !in replayed) {
        println("NO REPLAY: ${method.name}: no row in the Java replay data; checked by coverage or property/error tests")
    }
}

// Given missing tools, when the standalone gate runs, then only missing kotlinc can skip.
private fun gatePrerequisites() {
    val root = Path.of("").toAbsolutePath()
    val folder = Files.createTempDirectory(root.resolve("target/kotlin"), "prerequisites-")
    val bash = Path.of("/bin/bash")
    fun run(): Pair<Int, String> {
        val process = ProcessBuilder(bash.toString(), root.resolve("kotlin/gate.sh").toString())
            .redirectErrorStream(true)
        process.environment()["PATH"] = folder.toString()
        val child = process.start()
        check(child.waitFor(10, java.util.concurrent.TimeUnit.SECONDS)) { "Prerequisite check timed out" }
        return child.exitValue() to child.inputStream.bufferedReader().readText()
    }
    try {
        val missingCompiler = run()
        check(missingCompiler.first == 1 && missingCompiler.second == "MISSING TOOL: kotlinc\n" &&
            !missingCompiler.second.contains("SKIPPED")) { "$missingCompiler" }
        Files.createSymbolicLink(folder.resolve("kotlinc"), Path.of("/bin/true"))
        val missingJavac = run()
        check(missingJavac.first == 1 && missingJavac.second.contains("javac is absent") &&
            !missingJavac.second.contains("SKIPPED")) { "$missingJavac" }
        Files.createSymbolicLink(folder.resolve("javac"), Path.of("/bin/true"))
        val missingJava = run()
        check(missingJava.first == 1 && missingJava.second.contains("java is absent") &&
            !missingJava.second.contains("SKIPPED")) { "$missingJava" }
        Files.createSymbolicLink(folder.resolve("java"), Path.of("/bin/true"))
        Files.createSymbolicLink(folder.resolve("readlink"), Path.of("/usr/bin/readlink"))
        val missingStdlib = run()
        check(missingStdlib.first == 1 && missingStdlib.second.contains("kotlin-stdlib.jar is absent") &&
            !missingStdlib.second.contains("SKIPPED")) { "$missingStdlib" }
    } finally {
        Files.list(folder).use { paths -> paths.forEach { Files.delete(it) } }
        Files.delete(folder)
    }
    println("Kotlin gate prerequisites: missing compiler skips; missing javac, java or stdlib fails")
}

// Given rejected inputs, when Kotlin forwards them, then the original Java diagnostic survives.
private fun errors() {
    gatePrerequisites()
    try {
        FiniteFieldsCodes.hammingEncode(r = 7, message = 1)
        error("Invalid r accepted")
    } catch (error: FiniteFieldsCodesException) {
        check(error.kind == FiniteFieldsCodesException.Kind.INVALID_INPUT && error.field == "r")
        check(error.reason.isNotBlank() && error.code != 0 && error.message.orEmpty().contains("INVALID_INPUT"))
        check(error.set == 0 && error.expected == 0L && error.found == 0L && error.index == 0L)
        check(error.expectedValue == 0.0 && error.foundValue == 0.0)
        check(FiniteFieldsCodes.errorKind(error.code) == error.kind)
        check(FiniteFieldsCodes.errorKindName(error.code) == "invalid_input")
    }
    check(FiniteFieldsCodes.errorKindName(0) == "ok" && FiniteFieldsCodes.version().isNotBlank())
    fail("inverse zero") { FiniteFieldsCodes.gf2mInv(4, 0x13, 0) }
    fail("m zero") { FiniteFieldsCodes.gf2mAdd(0, 0x13, 1, 1) }
    fail("m too big") { FiniteFieldsCodes.gf2mFillTables(17, 0x13) }
    fail("parity too big") { FiniteFieldsCodes.rs2mGenerator(m = 4, polynomial = 0x13, parity = 15) }
    fail("short message") { FiniteFieldsCodes.rs2mEncode(m = 4, polynomial = 0x13, n = 15, k = 11, message = IntArray(3)) }
    fail("k > n") { FiniteFieldsCodes.rs2mSyndromes(m = 4, polynomial = 0x13, n = 11, k = 15, word = IntArray(11)) }
    fail("bad erasure") { FiniteFieldsCodes.rs2mDecode(m = 4, polynomial = 0x13, n = 15, k = 11, word = IntArray(15), erasures = longArrayOf(99)) }
    fail("bytes need m=8") { FiniteFieldsCodes.rs2mEncodeBytes(m = 4, polynomial = 0x13, n = 15, k = 11, message = ByteArray(11)) }
    fail("short tables") { FiniteFieldsCodes.gf2mMulTables(4, 0x13, IntArray(2), IntArray(2), 1, 1) }
    try { FiniteFieldsCodes.gf2mAdd(4, 0x13, 70000, 1); error("Wide symbol accepted") }
    catch (expected: IllegalArgumentException) { check(expected.message.orEmpty().isNotBlank()) }
    val message = 5L
    val word = FiniteFieldsCodes.hammingEncode(message = message, r = 3)
    val decoded = FiniteFieldsCodes.hammingDecode(word = word xor 4L, r = 3)
    check(decoded.message == message && decoded.errors == 1 && decoded.codeword == word)
    val saved = FiniteFieldsCodes.polyAdd(field = 5, a = intArrayOf(1, 2), b = intArrayOf(3))
    FiniteFieldsCodes.polyMul(5, intArrayOf(2), intArrayOf(2))
    check(saved.contentEquals(intArrayOf(4, 2)))
    println("Kotlin errors, named/default arguments and result lifetime: passed")
}

// Given the page, when the example is extracted, then the gate compiles it and compares its output.
private fun page() {
    val page = Files.readString(Path.of("kotlin/README.md"))
    check(!page.contains("<!-- package: in preparation -->"))
    val source = Regex("```kotlin\n(.*?)```", RegexOption.DOT_MATCHES_ALL).find(page)?.groupValues?.get(1)
        ?: error("Missing complete Kotlin example")
    val output = Regex("Output:\n\n```text\n(.*?)```", RegexOption.DOT_MATCHES_ALL).find(page)?.groupValues?.get(1)
        ?: error("Missing example output")
    check(source.contains("fun main("))
    Files.writeString(Path.of("target/kotlin/Example.kt"), source)
    Files.writeString(Path.of("target/kotlin/example-expected.txt"), output)
    println("Kotlin page: complete example and expected output extracted")
}

/** Run the named standalone test; a failed check throws an exception. */
fun main(args: Array<String>) {
    require(args.size == 1) { "Supply coverage, replay, errors or page" }
    when (args.single()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> error("Unknown test: ${args.single()}")
    }
}
