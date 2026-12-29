import java.nio.file.Files
import java.nio.file.Path

/** Standalone checks for the Kotlin package. */
fun main(args: Array<String>) {
    require(args.size == 1) { "Supply coverage, replay, errors or page" }
    val source = Path.of("kotlin/src/main/kotlin/com/ricemath/finitefieldscodes/kotlin/FiniteFieldsCodes.kt")
    check(Files.isRegularFile(source)) { "Missing Kotlin wrapper: $source" }
    error("${args.single()}: Kotlin package has not been implemented")
}
