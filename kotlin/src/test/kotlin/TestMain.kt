import com.ricemath.astroobs.kotlin.AstroObsException
import com.ricemath.astroobs.kotlin.ErrorKind
import com.ricemath.astroobs.kotlin.Measured
import com.ricemath.astroobs.kotlin.MeasuredResult
import com.ricemath.astroobs.kotlin.Settings
import com.ricemath.astroobs.kotlin.airmassPlaneParallel
import com.ricemath.astroobs.kotlin.applyYamlText
import com.ricemath.astroobs.kotlin.fingerprintValue
import com.ricemath.astroobs.kotlin.setNumber
import com.ricemath.astroobs.kotlin.value
import java.io.File
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import kotlin.math.abs
import kotlin.math.max

/** Run one test by name: coverage, replay, errors or page. A failure is an exception. */

private val WRAPPER: Class<*> = Class.forName("com.ricemath.astroobs.kotlin.FunctionsKt")
private val PREFIX = Regex("rm_astroobs_(\\w+)\\(")

private fun need(condition: Boolean, message: String) {
    if (!condition) throw AssertionError(message)
}

private fun camel(name: String): String =
    name.split("_").mapIndexed { i, p -> if (i == 0) p else p.replaceFirstChar { it.uppercase() } }
        .joinToString("")

private fun headerNames(): Set<String> {
    val names = File("capi/include").listFiles { f -> f.name.endsWith(".h") }!!
        .flatMap { f -> PREFIX.findAll(f.readText()).map { it.groupValues[1] }.toList() }.toSet()
    need(names.isNotEmpty(), "no C function found in capi/include")
    return names
}

private fun wrapperSource(): String =
    File("kotlin/src/main/kotlin/com/ricemath/astroobs/kotlin").listFiles { f ->
        f.name.endsWith(".kt")
    }!!.joinToString("\n") { it.readText() }

// Given the C headers, when coverage runs, then each function has a call or a line in the tsv.
private fun coverage() {
    val names = headerNames()
    val source = wrapperSource()
    val listed = File("kotlin/not-in-this-package.tsv").readLines().filter { it.isNotBlank() }
        .associate { it.substringBefore('\t') to it.substringAfter('\t', "") }
    val missing = names.filter {
        !Regex("rm_astroobs_" + it + "(?![a-z0-9_])").containsMatchIn(source) && it !in listed
    }.sorted()
    need(missing.isEmpty(), "C functions with no Kotlin call and no tsv line: $missing")
    need(listed.values.all { it.isNotBlank() }, "a line of the tsv has no reason")
    need(listed.keys.all { it in names }, "the tsv names a function that the headers do not have")
    println("coverage: ${names.size - listed.size} C functions called, ${listed.size} listed")
}

private fun parse(value: String): Double = when (value) {
    "nan" -> Double.NaN
    "inf" -> Double.POSITIVE_INFINITY
    "-inf" -> Double.NEGATIVE_INFINITY
    else -> value.toDouble()
}

private fun method(name: String, single: Boolean): Method {
    val scalar = if (single) java.lang.Float.TYPE else java.lang.Double.TYPE
    val array = if (single) FloatArray::class.java else DoubleArray::class.java
    return WRAPPER.methods.filter { it.name == camel(name) && it.parameterCount > 0 }
        .filter { it.parameterTypes.last().simpleName != "Settings" }
        .firstOrNull {
            val first = it.parameterTypes[0]
            first == scalar || (!single && first == Integer.TYPE) || first == array
        } ?: throw AssertionError("missing overload: $name $single")
}

private fun wrapperNames(): Set<String> =
    WRAPPER.declaredMethods.map { it.name }.filter { !it.contains('$') }.toSortedSet()

private fun array(values: DoubleArray, single: Boolean): Any =
    if (single) FloatArray(values.size) { values[it].toFloat() } else values

private fun scalar(v: Double, single: Boolean): Any = if (single) v.toFloat() else v

private fun invoke(name: String, values: DoubleArray, single: Boolean, wire: Boolean): Any {
    val m = method(name, single)
    val args: Array<Any?> = when (name) {
        "langley_fit" -> {
            val length = if (wire) values[0].toInt() else values.size / 2
            val start = if (wire) 1 else 0
            arrayOf(
                array(values.copyOfRange(start, start + length), single),
                array(values.copyOfRange(start + length, values.size), single),
            )
        }
        "ozone_cross_section_interpolated", "ozone_optical_depth_from_table" -> {
            val nx = values[0].toInt()
            val ny = values[1].toInt()
            val out = arrayOfNulls<Any>(m.parameterCount)
            out[0] = array(values.copyOfRange(2, 2 + nx), single)
            out[1] = array(values.copyOfRange(2 + nx, 2 + nx + ny), single)
            for (i in 2 until out.size) out[i] = scalar(values[nx + ny + i], single)
            out
        }
        "magnitude_total" -> arrayOf(array(values, single))
        else -> Array(values.size) { i ->
            if (!single && m.parameterTypes[i] == Integer.TYPE) values[i].toInt()
            else scalar(values[i], single)
        }
    }
    try {
        return m.invoke(null, *args)!!
    } catch (e: InvocationTargetException) {
        throw e.cause ?: e
    }
}

private fun numbers(value: Any): DoubleArray = when (value) {
    is Number -> doubleArrayOf(value.toDouble())
    else -> {
        val slope = value.javaClass.getMethod("slope").invoke(value) as Number
        val intercept = value.javaClass.getMethod("intercept").invoke(value) as Number
        doubleArrayOf(slope.toDouble(), intercept.toDouble())
    }
}

private fun fixtures(replayed: MutableSet<String>) {
    var count = 0
    for (file in listOf("values.tsv", "values_f32.tsv", "seeing.tsv", "seeing_f32.tsv")) {
        val single = file.contains("f32")
        for (line in File("tests/fixtures/$file").readLines()) {
            if (line.startsWith("#") || line.startsWith("function") || line.isBlank()) continue
            val c = line.split("\t")
            val args = (2 until 10).filter { c[it] != "-" }.map { parse(c[it]) }.toDoubleArray()
            try {
                val values = numbers(invoke(c[0], args, single, false))
                need(c[10] == "-", "expected error: $line")
                val got = values[if (c[1] == "intercept") 1 else 0]
                val expected = c[11].toDouble()
                val bound = c[13].toDouble() * Math.scalb(1.0, if (single) -23 else -52) *
                    c[12].toDouble()
                need(abs(got - expected) <= bound, "O bound: $line got $got")
                if (c[14] != "-") {
                    val x = c[14].toDouble()
                    need(abs(got - x) <= bound + abs(x - expected), "X bound: $line")
                }
            } catch (e: AstroObsException) {
                need(c[10] != "-", "unexpected error: $line: $e")
                val error = c[10].split(":")
                val kind = if (error[0] == "InvalidInput") ErrorKind.INVALID_INPUT else ErrorKind.NO_VALUE
                need(e.kind() == kind, line)
                if (error.size == 2) need(e.field() == error[1], line)
            }
            replayed.add(c[0] + if (single) "/float" else "/double")
            count++
        }
    }
    need(count > 3000, "missing fixtures")
    println("fixture replay: $count rows, double and float")
}

private fun nativeReplay(path: String, replayed: MutableSet<String>) {
    val source = File("wasm/src/lib.rs").readText()
    val registry = source.split("pub const FUNCTION_NAMES:", limit = 2)[1].split("];", limit = 2)[0]
    val names = Regex("\"([a-z_0-9]+)\"").findAll(registry).map { it.groupValues[1] }.toList()
    val lines = File(path).readLines()
    need(lines.last() == "END ${lines.size - 1}", "native stream incomplete")
    for (line in lines.dropLast(1)) {
        val c = line.split("\t")
        val name = names[c[2].toInt()]
        val single = c[1] == "f32"
        val args = if (c[4] == "-") DoubleArray(0) else c[4].split(",")
            .map { Double.fromBits(java.lang.Long.parseUnsignedLong(it, 16)) }.toDoubleArray()
        val status = c[6].toInt()
        try {
            val values = numbers(invoke(name, args, single, true))
            need(status == 0, "expected native error: $line")
            val bits = c[5].split(",")
            need(values.size == bits.size, line)
            for (i in values.indices) {
                need(values[i].toBits() == java.lang.Long.parseUnsignedLong(bits[i], 16),
                    "native bits: $line")
            }
        } catch (e: AstroObsException) {
            need(status != 0, "unexpected native error: $line")
            need(e.argument() == status / 256 - 1, "native argument: $line")
            need((if (e.field().isEmpty()) "-" else e.field()) == c[7], "native field: $line")
        }
        replayed.add(name + if (single) "/float" else "/double")
    }
    println("native replay: ${lines.size - 1} rows")
}

private fun airmassFormulas(path: String, replayed: MutableSet<String>) {
    var rows = 0
    for (line in File(path).readLines()) {
        if (line.startsWith("#")) continue
        val p = line.split("\t")
        val z = Math.toRadians(p[1].toDouble())
        val want = p[2].toDouble()
        val got = invoke(p[0], doubleArrayOf(z), false, false) as Double
        need(abs(got - want) <= 1e-12 * max(abs(want), 1.0), line)
        val single = invoke(p[0], doubleArrayOf(z), true, false) as Float
        need(abs(single - want) <= 1e-4 * max(abs(want), 1.0), "single $line")
        replayed.add(p[0] + "/double")
        rows++
    }
    need(rows > 0, "no rows in $path")
    println("air mass formulas: $rows rows, double and float")
}

private fun uncertainReplay(path: String, replayed: MutableSet<String>) {
    var rows = 0
    val doubles = Array<Class<*>>(8) { java.lang.Double.TYPE }
    for (line in File(path).readLines()) {
        if (line.startsWith("#") || line.isBlank()) continue
        val c = line.split("\t")
        val n = c[1].toInt()
        val v = DoubleArray(n) { c[2 + it].toDouble() }
        val want = DoubleArray(n) { c[10 + it].toDouble() }
        val tiny = want.maxOf { abs(it) } * 1e-14 + 1e-30
        val propagate = WRAPPER.getMethod(
            camel(c[0]) + "Propagate", DoubleArray::class.java, DoubleArray::class.java,
            Array<DoubleArray>::class.java,
        )
        val result = propagate.invoke(null, v, DoubleArray(n), null) as MeasuredResult
        for (i in 0 until n) {
            need(abs(result.gradient()[i] - want[i]) <= 1e-9 * abs(want[i]) + tiny,
                "${c[0]} gradient $i: ${result.gradient()[i]} against ${want[i]}")
        }
        need(result.stdDev() == 0.0, "${c[0]}: exact inputs give a zero standard deviation")
        val plain = WRAPPER.getMethod(camel(c[0]), *doubles.copyOf(n)).invoke(null, *v.toTypedArray())
        need(result.value().toBits() == (plain as Double).toBits(), "${c[0]} value bits")
        replayed.add(c[0] + "/double")
        rows++
    }
    need(rows > 0, "no rows in $path")
    println("uncertain replay: $rows rows, gradient and value bits")
}

// Given the replay data of the Java tests, when the Kotlin replay runs, then results agree.
private fun replay(args: List<String>) {
    need(args.size >= 3, "replay needs the native stream, the air mass table and the uncertain table")
    val replayed = mutableSetOf<String>()
    fixtures(replayed)
    nativeReplay(args[0], replayed)
    airmassFormulas(args[1], replayed)
    uncertainReplay(args[2], replayed)
    val called = replayed.map { it.substringBefore('/') }.toSet()
    val all = wrapperNames()
    val known = called.flatMap { listOf(camel(it), camel(it) + "Propagate") }.toSet()
    for (name in all.filter { it !in known }) {
        println("no replay data: $name: the Java tests replay no table for this function")
    }
}

// Given a bad input, when the call runs, then the error has the kind and the field.
private fun errors() {
    try {
        airmassPlaneParallel(-1.0)
        throw AssertionError("negative zenith accepted")
    } catch (e: AstroObsException) {
        need(e.kind() == ErrorKind.INVALID_INPUT && e.field() == "zenith", "error detail: $e")
    }
    try {
        airmassPlaneParallel(-1.0f)
        throw AssertionError("negative zenith accepted in float")
    } catch (e: AstroObsException) {
        need(e.kind() == ErrorKind.INVALID_INPUT, "float error kind")
    }
    try {
        Measured(1.0, -1.0)
        throw AssertionError("negative standard deviation accepted")
    } catch (e: AstroObsException) {
        need(e.field() == "std_dev", "std_dev field")
    }
    val measured = airmassPlaneParallel(Measured(0.5, 0.01))
    need(measured.isAvailable && measured.value() > 1.0 && measured.stdDev() > 0.0, "measured")
    need(abs(airmassPlaneParallel(0.0) - 1.0) < 1e-12, "airmass at zenith")
    val settings = Settings()
    settings.setNumber("dawes_coefficient", 120.0)
    need(settings.value("dawes_coefficient") == 120.0, "settings round trip")
    need(settings.fingerprintValue() != Settings().fingerprintValue(), "fingerprint changes")
}

// Given the page, when the test runs, then the table lists each function and the page is final.
private fun page() {
    val text = File("kotlin/README.md").readText()
    need(!text.contains("package: in preparation"), "the page still says in preparation")
    val table = text.substringAfter("<!-- BEGIN GENERATED FUNCTION TABLE -->")
        .substringBefore("<!-- END GENERATED FUNCTION TABLE -->")
    val names = wrapperNames()
    val missing = names.filter { !table.contains("| `$it` |") }
    need(missing.isEmpty(), "functions with no line in the table: $missing")
    need(text.contains("## Release notes"), "no release notes")
    println("page: ${names.size} functions in the table")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay(args.drop(1))
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("test name: coverage, replay, errors or page")
    }
    println("kotlin ${args.first()}: PASS")
}
