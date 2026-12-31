package com.ricemath.conjunction.kotlin

import java.io.File
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.util.Locale

/** Acceptance tests of the Kotlin package. Run `main` with one name: coverage, replay, errors, page. */
private val root: File = File("").absoluteFile
private val facade: Class<*> = Class.forName("com.ricemath.conjunction.kotlin.ConjunctionKt")

private fun require(condition: Boolean, message: String) {
    if (!condition) throw AssertionError(message)
}

private fun camelOf(text: String): String {
    val parts = text.split("_")
    return parts[0] + parts.drop(1).joinToString("") { it.replaceFirstChar(Char::uppercase) }
}

private val replayed = sortedSetOf<String>()

private fun lines(path: String): List<String> = File(root, path).readLines()

private val headers = listOf(
    "capi/include/ricemath_conjunction.h",
    "capi/include/ricemath_conjunction_numbers.h",
    "capi/include/ricemath_conjunction_uncertain.h",
    "capi/include/ricemath_measured_types.h",
)

// Given the C headers, when read, then every function has a call in the wrapper or a line in the list.
private fun coverage() {
    val names = sortedSetOf<String>()
    val rx = Regex("""\b(rm_conjunction_\w+)\s*\(""")
    for (h in headers) for (m in rx.findAll(File(root, h).readText())) names.add(m.groupValues[1])
    require(names.isNotEmpty(), "no function name in the C headers")
    val wrapped = sortedSetOf<String>()
    val dir = File(root, "kotlin/src/main/kotlin/com/ricemath/conjunction/kotlin")
    for (f in dir.listFiles { x -> x.name.endsWith(".kt") }!!) {
        for (ln in f.readLines()) {
            if (ln.contains("C function:")) {
                Regex("""rm_conjunction_\w+""").findAll(ln).forEach { wrapped.add(it.value) }
            }
        }
    }
    val absent = mutableMapOf<String, String>()
    for (ln in lines("kotlin/not-in-this-package.tsv")) {
        if (ln.isBlank() || ln.startsWith("#")) continue
        val cells = ln.split("\t")
        require(cells.size == 2 && cells[1].isNotBlank(), "a line of not-in-this-package.tsv has no reason: $ln")
        absent[cells[0]] = cells[1]
    }
    val missing = names.filter { it !in wrapped && it !in absent }
    require(missing.isEmpty(), "no Kotlin call and no line in not-in-this-package.tsv for: $missing")
    val unknown = (wrapped + absent.keys).filter { it !in names }
    require(unknown.isEmpty(), "not a function of the C headers: $unknown")
    val both = absent.keys.filter { it in wrapped }
    require(both.isEmpty(), "both a call and a line in not-in-this-package.tsv: $both")
    println("coverage: ${wrapped.size} functions have a Kotlin call, ${absent.size} are listed as absent")
}

private fun method(name: String, narrow: Boolean): Method =
    facade.declaredMethods.filter { it.name == camelOf(name) && it.parameterTypes.isNotEmpty() }
        .filter { it.parameterTypes[0].simpleName != "Measured" }
        .firstOrNull {
            (it.parameterTypes[0] == Float::class.javaPrimitiveType ||
                it.parameterTypes[0].simpleName.endsWith("F32")) == narrow
        } ?: throw AssertionError("missing Kotlin function: $name")

private fun number(value: String, narrow: Boolean): Any {
    val v = when (value.lowercase(Locale.ROOT)) {
        "nan" -> "NaN"
        "inf", "+inf" -> "Infinity"
        "-inf" -> "-Infinity"
        else -> value
    }
    return if (narrow) v.toFloat() else v.toDouble()
}

private fun arguments(m: Method, values: List<String>, narrow: Boolean): Array<Any> {
    val args = mutableListOf<Any>()
    var offset = 0
    for (type in m.parameterTypes) {
        if (type.isPrimitive) {
            args.add(number(values[offset++], narrow))
        } else {
            val fields = type.recordComponents
            val comps = Array<Any>(fields.size) { number(values[offset++], narrow) }
            args.add(type.getConstructor(*fields.map { it.type }.toTypedArray()).newInstance(*comps))
        }
    }
    require(offset == values.size, "input arity: $m")
    return args.toTypedArray()
}

private fun call(m: Method, args: Array<Any>): Any {
    try {
        return m.invoke(null, *args)
    } catch (e: InvocationTargetException) {
        throw e.cause ?: e
    }
}

private fun kindName(text: String): String = when (text) {
    "InvalidInput" -> "INVALID_INPUT"
    "NoValue" -> "NO_VALUE"
    "NoConvergence" -> "NO_CONVERGENCE"
    else -> throw AssertionError("unexpected error: $text")
}

// Given generated references, when both precision forms run, then the bounds of the Java test hold.
private fun fixtures(narrow: Boolean): Int {
    var count = 0
    for (line in lines("tests/fixtures/values" + (if (narrow) "_f32" else "") + ".tsv")) {
        if (line.startsWith("#") || line.startsWith("function\t") || line.isBlank()) continue
        val row = line.split("\t")
        val m = method(row[0], narrow)
        replayed.add(camelOf(row[0]))
        val args = arguments(m, row[2].split(" "), narrow)
        try {
            val result = call(m, args)
            require(row[3] == "-", "expected error: $line")
            val value = if (result is Number) result.toDouble()
            else (result.javaClass.getMethod(camelOf(row[1])).invoke(result) as Number).toDouble()
            val expected = row[4].toDouble()
            val bound = row[6].toDouble() * Math.scalb(1.0, if (narrow) -23 else -52) * row[5].toDouble()
            require(value.isFinite() && Math.abs(value - expected) <= bound, "O replay: $line got $value")
            if (row[7] != "-") {
                val x = row[7].toDouble()
                require(Math.abs(value - x) <= bound + Math.abs(x - expected), "X replay: $line")
            }
        } catch (error: ConjunctionException) {
            val expected = row[3].split(":", limit = 2)
            require(error.kind().name == kindName(expected[0]), "error kind: $line $error")
            if (expected.size > 1) require(error.field() == expected[1], "error field: $line")
            require(error.reason().isNotBlank(), "missing error reason")
        }
        count++
    }
    require(count > 500, "too few reference rows: $count")
    return count
}

private fun parse(text: String): Double = when (text) {
    "inf" -> Double.POSITIVE_INFINITY
    "-inf" -> Double.NEGATIVE_INFINITY
    "nan", "-nan" -> Double.NaN
    else -> text.toDouble()
}

private fun distance3(file: String, narrow: Boolean): Int {
    val eps = Math.pow(2.0, if (narrow) -23.0 else -52.0)
    val tiny = if (narrow) java.lang.Float.MIN_NORMAL.toDouble() else java.lang.Double.MIN_NORMAL
    var seen = 0
    for (line in lines("tests/data/$file")) {
        if (line.startsWith("#")) continue
        val cells = line.split("\t")
        val tail = cells[0] == "mahalanobis_3d_tail"
        replayed.add(camelOf(cells[0]))
        if (!tail && cells[0] != "mahalanobis_3d") continue
        for (cell in cells.drop(1)) {
            val parts = cell.split("|")
            val a = parts[0].split(" ").map { parse(it) }
            val res = parts[1].split(" ")
            seen++
            var y = Double.NaN
            var error: String? = null
            try {
                y = if (narrow) {
                    val f = a.map { it.toFloat() }
                    if (tail) mahalanobis3dTail(f[0]).toDouble()
                    else mahalanobis3d(
                        vec3F32(f[0], f[1], f[2]), vec3F32(f[3], f[4], f[5]),
                        cov3F32(f[6], f[7], f[8], f[9], f[10], f[11]),
                        cov3F32(f[12], f[13], f[14], f[15], f[16], f[17]),
                    ).toDouble()
                } else if (tail) mahalanobis3dTail(a[0])
                else mahalanobis3d(
                    vec3(a[0], a[1], a[2]), vec3(a[3], a[4], a[5]),
                    cov3(a[6], a[7], a[8], a[9], a[10], a[11]),
                    cov3(a[12], a[13], a[14], a[15], a[16], a[17]),
                )
            } catch (e: ConjunctionException) {
                require(e.kind() == ErrorKind.INVALID_INPUT, "kind: $cell")
                error = "InvalidInput:" + e.field()
            }
            if (res[0] != "-") {
                require(res[0] == error, "expected ${res[0]}: $cell")
                continue
            }
            val o = res[1].toDouble()
            require(error == null && Math.abs(y - o) <= 64 * eps * res[2].toDouble() * Math.abs(o) + tiny,
                "distance3: $cell $y")
        }
    }
    require(seen >= 100, "distance3 rows: $seen")
    return seen
}

private fun monteCarlo(): Int {
    var checked = 0
    val ulp32 = Math.ulp(1.0f).toDouble()
    for (line in lines("tests/data/monte_carlo.tsv")) {
        if (line.startsWith("#") || line.startsWith("function")) continue
        val c = line.split("\t")
        replayed.add("pcMonteCarlo")
        val a = c[2].trim().split(Regex("\\s+")).map { it.toDouble() }
        val expected = c[4].toDouble()
        val wide = pcMonteCarlo(
            relative = state(a[0], a[1], a[2], a[3], a[4], a[5]),
            covariance = a.subList(6, 42).toDoubleArray(), r = a[42],
            normals = a.subList(44, a.size).toDoubleArray(), alpha = a[43],
        )
        val f = a.map { it.toFloat() }
        val narrow = pcMonteCarlo(
            relative = stateF32(f[0], f[1], f[2], f[3], f[4], f[5]),
            covariance = f.subList(6, 42).toFloatArray(), r = f[42],
            normals = f.subList(44, f.size).toFloatArray(), alpha = f[43],
        )
        if (c[1] == "hits") {
            require(wide.hits == expected.toLong() && narrow.hits == expected.toLong(), "hits: $line")
        } else {
            val (w, n) = when (c[1]) {
                "pc" -> wide.pc to narrow.pc
                "low" -> wide.lo to narrow.lo
                else -> wide.hi to narrow.hi
            }
            require(Math.abs(w - expected) <= 64 * Math.ulp(1.0), "monte carlo f64: $line")
            require(Math.abs(n.toDouble() - expected) <= 64 * ulp32, "monte carlo f32: $line")
        }
        checked++
    }
    require(checked >= 40, "too few monte carlo rows: $checked")
    return checked
}

private fun close(actual: Double, expected: Double, message: String) {
    require(Math.abs(actual - expected) <= 1e-9 * Math.abs(expected) + 1e-300, "$message: $actual vs $expected")
}

private fun propagation(): Int {
    var checked = 0
    for (line in lines("tests/data/uncertain_reference.tsv")) {
        if (line.startsWith("#") || line.isBlank()) continue
        val c = line.split("\t")
        val viaMeasured = c[0].endsWith("_u")
        val name = c[0].replace(Regex("_(u|propagate)$"), "")
        val variant = c[1].split("/")
        replayed.add(camelOf(name))
        replayed.add(camelOf(name) + "Propagate")
        val part = if (variant.size > 1) variant[1] else if (name == "principal_2d") "var_major" else ""
        val v = c[2].split(" ").map { it.toDouble() }.toDoubleArray()
        val u = c[3].split(" ").map { it.toDouble() }.toDoubleArray()
        val g = c[4].split(" ").map { it.toDouble() }
        val corr = if (variant[0] == "linked") Array(v.size) { DoubleArray(v.size) { 1.0 } } else null
        val raw: Any = if (viaMeasured) {
            val m = facade.declaredMethods.first {
                it.name == camelOf(name) && it.parameterTypes[0].simpleName == "Measured"
            }
            m.invoke(null, *Array<Any>(v.size) { measured(v[it], u[it]) })
        } else {
            facade.getMethod(camelOf(name) + "Propagate", DoubleArray::class.java, DoubleArray::class.java,
                Array<DoubleArray>::class.java).invoke(null, v, u, corr)
        }
        val r = (if (part.isEmpty()) raw else raw.javaClass.getMethod(camelOf(part)).invoke(raw)) as UncertainResult
        close(r.value(), c[6].toDouble(), "value $line")
        close(r.stdDev(), c[5].toDouble(), "std_dev $line")
        for (i in g.indices) close(r.gradient()[i], g[i], "gradient $line")
        checked++
    }
    require(checked >= 40, "too few propagation rows: $checked")
    return checked
}

// Given the data of the Java tests, when the Kotlin functions replay it, then each result agrees.
private fun replay() {
    var rows = fixtures(false) + fixtures(true)
    rows += distance3("distance3.tsv", false) + distance3("distance3_f32.tsv", true)
    rows += monteCarlo() + propagation()
    println("replay: $rows rows agree at the tolerance of the Java test")
    val wrapped = File(root, "kotlin/src/main/kotlin/com/ricemath/conjunction/kotlin/Conjunction.kt").readText()
    val fnames = Regex("""^fun (\w+)\(""", RegexOption.MULTILINE).findAll(wrapped).map { it.groupValues[1] }
    for (n in fnames.toSortedSet()) {
        if (n in replayed) continue
        println("no replay data for $n: the data of the Java tests has no row for it (not a failure)")
    }
}

// Given rejected input, when caught, then the details stay readable.
private fun errors() {
    try {
        normalInterval(2.0, 1.0)
        throw AssertionError("invalid interval accepted")
    } catch (error: ConjunctionException) {
        require(error.kind() == ErrorKind.INVALID_INPUT, "invalid input kind")
        require(error.field() == "hi", "input name: ${error.field()}")
        require(error.argumentPosition() == 1, "argument position")
        require(error.code() == 513, "encoded status")
        require(error.reason().isNotBlank(), "reason")
    }
    val s = state(7000.0, 0.0, 0.0, 0.0, 7.5, 0.0)
    try {
        closestApproach(s, s)
        throw AssertionError("same velocity accepted")
    } catch (error: ConjunctionException) {
        require(error.kind() == ErrorKind.NO_VALUE, "no value kind")
    }
    try {
        measured(1.0, -1.0)
        throw AssertionError("negative standard deviation accepted")
    } catch (error: ConjunctionException) {
        require(error.field() == "std_dev", "std_dev field")
    }
    val u = UncertainResult.unavailable("seam")
    try {
        u.value()
        throw AssertionError("unavailable read succeeded")
    } catch (error: ConjunctionException) {
        require(error.kind() == ErrorKind.UNAVAILABLE && error.reason() == "seam", "unavailable result")
    }
    require(normalInterval(-1.0, 1.0) > 0, "process continues after error")
    require(errorKind(-1) == ErrorKind.UNKNOWN_ERROR, "unknown kind")
    println("errors: pass")
}

// Given the page, when read, then it has no preparation marker, each function and the example output.
private fun page() {
    val text = File(root, "kotlin/README.md").readText()
    require(!text.contains("package: in preparation"), "the page still says: in preparation")
    val wrapped = File(root, "kotlin/src/main/kotlin/com/ricemath/conjunction/kotlin/Conjunction.kt").readText()
    val fnames = Regex("""^fun (\w+)\(""", RegexOption.MULTILINE).findAll(wrapped).map { it.groupValues[1] }.toSet()
    for (n in fnames) require(text.contains("| `$n` |"), "no table line on the page for $n")
    for (ln in lines("kotlin/not-in-this-package.tsv")) {
        if (ln.isBlank() || ln.startsWith("#")) continue
        val key = camelOf(ln.split("\t")[0].removePrefix("rm_conjunction_").removeSuffix("_f32"))
        require(text.contains("`$key`") || text.contains("`${key}U`") , "no table line on the page for $key")
    }
    require(text.contains("## Release notes"), "no release notes")
    require(Regex("```kotlin\n[\\s\\S]*?```").containsMatchIn(text), "no Kotlin example on the page")
    println("page: pass")
}

fun main(args: Array<String>) {
    Locale.setDefault(Locale.ROOT)
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("give one test name: coverage, replay, errors, page")
    }
}
