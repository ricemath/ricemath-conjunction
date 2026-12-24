package com.ricemath.conjunction;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.RecordComponent;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Locale;
import java.util.concurrent.Callable;
import java.util.concurrent.Executors;
import java.util.regex.Pattern;
import static java.lang.foreign.ValueLayout.*;

/** Plain Java acceptance tests; no test framework or downloaded packages. */
public final class BindingTest {
    private BindingTest() {}
    private static final Path ROOT = Path.of("").toAbsolutePath();
    private static int replayed;

    private static void require(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static String camel(String text) {
        String[] parts = text.split("_");
        StringBuilder result = new StringBuilder(parts[0]);
        for (int i = 1; i < parts.length; i++) {
            result.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
        }
        return result.toString();
    }

    private static Method method(String name, boolean narrow) {
        return Arrays.stream(Conjunction.class.getDeclaredMethods())
                .filter(m -> m.getName().equals(camel(name)))
                .filter(m -> m.getParameterTypes()[0] != Measured.class)
                .filter(m -> (m.getParameterTypes()[0] == float.class
                        || m.getParameterTypes()[0].getSimpleName().endsWith("F32")) == narrow)
                .findFirst().orElseThrow(() -> new AssertionError("missing Java method: " + name));
    }

    private static Object number(String value, boolean narrow) {
        value = switch (value.toLowerCase(Locale.ROOT)) {
            case "nan" -> "NaN";
            case "inf", "+inf" -> "Infinity";
            case "-inf" -> "-Infinity";
            default -> value;
        };
        // Explicit branches avoid conditional numeric promotion to double.
        if (narrow) return Float.valueOf(value);
        return Double.valueOf(value);
    }

    private static Object[] arguments(Method method, String[] values, boolean narrow) throws Exception {
        List<Object> args = new ArrayList<>();
        int offset = 0;
        for (Class<?> type : method.getParameterTypes()) {
            if (type.isPrimitive()) args.add(number(values[offset++], narrow));
            else {
                RecordComponent[] fields = type.getRecordComponents();
                Class<?>[] types = Arrays.stream(fields).map(RecordComponent::getType).toArray(Class<?>[]::new);
                Object[] components = new Object[fields.length];
                for (int i = 0; i < fields.length; i++) components[i] = number(values[offset++], narrow);
                args.add(type.getConstructor(types).newInstance(components));
            }
        }
        require(offset == values.length, "input arity: " + method);
        return args.toArray();
    }

    private static Object call(Method method, Object[] args) throws Exception {
        try {
            return method.invoke(null, args);
        } catch (InvocationTargetException exception) {
            if (exception.getCause() instanceof ConjunctionException error) throw error;
            throw exception;
        }
    }

    // Given generated references, when both precision overloads run, then the original O/X bounds hold.
    private static void fixtures(boolean narrow) throws Exception {
        Path file = ROOT.resolve("tests/fixtures/values" + (narrow ? "_f32" : "") + ".tsv");
        int count = 0;
        for (String line : Files.readAllLines(file)) {
            if (line.startsWith("#") || line.startsWith("function\t") || line.isBlank()) continue;
            String[] row = line.split("\t", -1);
            Method method = method(row[0], narrow);
            Object[] args = arguments(method, row[2].split(" "), narrow);
            try {
                Object result = call(method, args);
                require(row[3].equals("-"), "expected error: " + line);
                double value = result instanceof Number scalar ? scalar.doubleValue()
                        : ((Number) result.getClass().getMethod(camel(row[1])).invoke(result)).doubleValue();
                double expected = Double.parseDouble(row[4]);
                double scale = Double.parseDouble(row[5]);
                double bound = Double.parseDouble(row[6]) * Math.scalb(1.0, narrow ? -23 : -52) * scale;
                require(Double.isFinite(value) && Math.abs(value - expected) <= bound,
                        "O replay: " + line + " got " + value + " bound " + bound);
                if (!row[7].equals("-")) {
                    double x = Double.parseDouble(row[7]);
                    require(Math.abs(value - x) <= bound + Math.abs(x - expected), "X replay: " + line);
                }
            } catch (ConjunctionException error) {
                String[] expected = row[3].split(":", 2);
                String kind = switch (expected[0]) {
                    case "InvalidInput" -> "INVALID_INPUT";
                    case "NoValue" -> "NO_VALUE";
                    case "NoConvergence" -> "NO_CONVERGENCE";
                    default -> throw new AssertionError("unexpected error: " + line, error);
                };
                require(error.kind().name().equals(kind), "error kind: " + line + " " + error);
                if (expected.length > 1) require(error.field().equals(expected[1]), "error field: " + line);
                require(!error.reason().isBlank(), "missing error reason");
                require(error.getMessage().contains(error.kind().name())
                        && error.getMessage().contains(error.reason()), "error message");
            }
            count++;
        }
        require(count > 500, "too few reference rows: " + count);
        replayed += count;
    }

    // Given the header, when coverage is checked, then every symbol has its correctly typed Java method.
    private static void coverage() throws Exception {
        String header = Files.readString(ROOT.resolve("capi/include/ricemath_conjunction.h"));
        String page = Files.readString(ROOT.resolve("java/README.md"));
        var matcher = Pattern.compile("(?:int32_t|const char \\*)\\s+rm_conjunction_(\\w+)\\((.*?)\\);")
                .matcher(header);
        int count = 0;
        while (matcher.find()) {
            String name = matcher.group(1);
            if (name.equals("version")) require(!Conjunction.version().isBlank(), "version");
            else if (name.equals("error_kind")) require(Conjunction.errorKind(257)
                    == ConjunctionException.Kind.INVALID_INPUT, "error kind");
            else if (name.equals("error_kind_name")) require(Conjunction.errorKindName(257)
                    .equals("invalid_input"), "error kind name");
            else if (name.startsWith("pc_monte_carlo")) {
                // Arrays and a count replace pointer-and-length pairs: the Java method has 5 parameters.
                boolean narrow = name.endsWith("_f32");
                Method method = method("pc_monte_carlo", narrow);
                require(method.getParameterCount() == 5, "argument count: " + name);
                require(method.getReturnType().getSimpleName().equals(narrow ? "MonteCarloF32" : "MonteCarlo"), "result type: " + name);
            } else {
                boolean narrow = name.endsWith("_f32");
                Method method = method(name.replaceFirst("_f32$", ""), narrow);
                String[] cArgs = matcher.group(2).split(", ");
                require(method.getParameterCount() == cArgs.length - 2, "argument count: " + name);
                Class<?>[] types = method.getParameterTypes();
                for (int i = 0; i < types.length; i++) {
                    String cType = cArgs[i].replaceFirst("const ", "").split(" ")[0];
                    if (cType.startsWith("rm_conjunction_")) {
                        String suffix = cType.substring("rm_conjunction_".length());
                        String cls = Character.toUpperCase(camel(suffix).charAt(0)) + camel(suffix).substring(1);
                        require(types[i].getSimpleName().equals(cls), "record type: " + name);
                    } else require(types[i] == (narrow ? float.class : double.class), "scalar type: " + name);
                }
            }
            require(page.contains("`" + camel(name.replaceFirst("_f32$", "")) + "`"),
                    "undocumented function: " + name);
            count++;
        }
        require(count == 65, "unexpected header function count: " + count);
        System.out.println("header coverage: " + count + " functions");
    }

    private static String[] sample(Method method) {
        List<String> inputs = new ArrayList<>();
        int stateIndex = 0;
        for (Class<?> type : method.getParameterTypes()) {
            String name = type.getSimpleName().replace("F32", "");
            String text = switch (name) {
                case "State" -> stateIndex++ == 0 ? "7000 0 0 0 7.5 0" : "7000.1 0.5 -0.2 0 -7.4 0.3";
                case "Cov3" -> "1 0.1 0.05 2 0.1 3";
                case "Encounter" -> "2 1 1 0.2 0.5";
                case "Vec3" -> "1 2 3";
                default -> "0.1";
            };
            inputs.addAll(List.of(text.split(" ")));
        }
        if (method.getName().equals("principal2d")) return new String[]{"1", "0.2", "0.5"};
        if (method.getName().equals("pcDilutionScales")) inputs.set(inputs.size() - 1, "0.00001");
        return inputs.toArray(String[]::new);
    }

    // Given no library property, when the direct C calls need a file, then the file comes from the jar.
    private static Path libraryFile() throws java.io.IOException {
        String property = System.getProperty("ricemath.conjunction.lib");
        if (property != null) return Path.of(property);
        String os = System.getProperty("os.name").toLowerCase(Locale.ROOT);
        String arch = System.getProperty("os.arch").toLowerCase(Locale.ROOT);
        os = os.startsWith("mac") ? "macos" : os.startsWith("win") ? "windows" : "linux";
        arch = arch.equals("amd64") || arch.equals("x86_64") ? "x86_64" : "aarch64";
        String file = System.mapLibraryName("ricemath_conjunction_capi");
        try (var input = BindingTest.class.getResourceAsStream("/native/" + os + "-" + arch + "/" + file)) {
            if (input == null) throw new IllegalStateException("no native library in the jar for " + os + "-" + arch);
            Path target = Files.createTempDirectory("ricemath-replay-").resolve(file);
            Files.copy(input, target);
            target.toFile().deleteOnExit();
            target.getParent().toFile().deleteOnExit();
            return target;
        }
    }

    // Given functions without reference rows, when wrapped and direct C calls run, then bits and details agree.
    @SuppressWarnings("restricted") // Independent FFM test calls follow the C ABI and own all buffers.
    private static void cReplay() throws Throwable {
        String header = Files.readString(ROOT.resolve("capi/include/ricemath_conjunction.h"));
        var matcher = Pattern.compile("int32_t rm_conjunction_(\\w+)\\((.*?)\\);").matcher(header);
        SymbolLookup library = SymbolLookup.libraryLookup(libraryFile(), Arena.global());
        int count = 0;
        while (matcher.find()) {
            String name = matcher.group(1);
            if (name.equals("error_kind") || name.startsWith("pc_monte_carlo")) continue; // own test: monteCarlo()
            boolean narrow = name.endsWith("_f32");
            Method method = method(name.replaceFirst("_f32$", ""), narrow);
            for (boolean invalid : new boolean[]{false, true}) {
                String[] values = sample(method);
                if (invalid) values[0] = "NaN";
                Object[] javaArgs = arguments(method, values, narrow);
                String[] cArgs = matcher.group(2).split(", ");
                MemoryLayout[] layouts = new MemoryLayout[cArgs.length];
                for (int i = 0; i < cArgs.length; i++) layouts[i] = cArgs[i].contains("*") ? ADDRESS
                        : narrow ? JAVA_FLOAT : JAVA_DOUBLE;
                var handle = Linker.nativeLinker().downcallHandle(library.find("rm_conjunction_" + name).orElseThrow(),
                        FunctionDescriptor.of(JAVA_INT, layouts));
                try (Arena arena = Arena.ofConfined()) {
                    Object[] nativeArgs = new Object[cArgs.length];
                    int size = narrow ? 4 : 8;
                    for (int i = 0; i < javaArgs.length; i++) {
                        Object arg = javaArgs[i];
                        if (arg instanceof Number) nativeArgs[i] = arg;
                        else {
                            RecordComponent[] fields = arg.getClass().getRecordComponents();
                            MemorySegment memory = arena.allocate((long) fields.length * size, size);
                            for (int j = 0; j < fields.length; j++) {
                                Number number = (Number) fields[j].getAccessor().invoke(arg);
                                if (narrow) memory.set(JAVA_FLOAT, (long) j * size, number.floatValue());
                                else memory.set(JAVA_DOUBLE, (long) j * size, number.doubleValue());
                            }
                            nativeArgs[i] = memory;
                        }
                    }
                    MemorySegment output = arena.allocate(256, 8);
                    MemorySegment detail = arena.allocate(208, 8);
                    nativeArgs[nativeArgs.length - 2] = output;
                    nativeArgs[nativeArgs.length - 1] = detail;
                    int status = (int) handle.invokeWithArguments(nativeArgs);
                    require(invalid || status == 0, "valid direct C sample rejected: " + name + " " + detail.getString(80));
                    try {
                        Object result = call(method, javaArgs);
                        require(status == 0, "C returned error: " + name);
                        List<Number> numbers = new ArrayList<>();
                        if (result instanceof Number number) numbers.add(number);
                        else for (RecordComponent field : result.getClass().getRecordComponents()) {
                            numbers.add((Number) field.getAccessor().invoke(result));
                        }
                        for (int i = 0; i < numbers.size(); i++) {
                            long actual = narrow ? Float.floatToRawIntBits(numbers.get(i).floatValue())
                                    : Double.doubleToRawLongBits(numbers.get(i).doubleValue());
                            long expected = narrow ? Float.floatToRawIntBits(output.get(JAVA_FLOAT, (long) i * size))
                                    : Double.doubleToRawLongBits(output.get(JAVA_DOUBLE, (long) i * size));
                            require(actual == expected, "C bits: " + name + " component " + i);
                        }
                    } catch (ConjunctionException error) {
                        require(status != 0 && error.code() == status, "C status: " + name);
                        require(error.set() == detail.get(JAVA_INT, 4), "C validity mask");
                        require(error.expected() == detail.get(JAVA_LONG, 8), "C expected");
                        require(error.found() == detail.get(JAVA_LONG, 16), "C found");
                        require(error.index() == detail.get(JAVA_LONG, 24), "C index");
                        require(Double.doubleToRawLongBits(error.expectedValue()) == detail.get(JAVA_LONG, 32), "C expected value");
                        require(Double.doubleToRawLongBits(error.foundValue()) == detail.get(JAVA_LONG, 40), "C found value");
                        require(error.field().equals(detail.getString(48)), "C field");
                        require(error.reason().equals(detail.getString(80)), "C reason");
                    }
                }
                count++;
            }
        }
        require(count == 120, "C replay count");
        System.out.println("direct C replay: " + count + " calls");
    }

    // Given rejected input, when caught in Java, then all diagnostics remain readable after arena closure.
    private static void errors() {
        try {
            Conjunction.normalInterval(2.0, 1.0);
            throw new AssertionError("invalid interval accepted");
        } catch (ConjunctionException error) {
            require(error.kind() == ConjunctionException.Kind.INVALID_INPUT, "invalid input kind");
            require(error.field().equals("hi"), "input name: " + error.field());
            require(error.argumentPosition() == 1, "argument position");
            require(error.code() == 513, "encoded status");
            require(!error.reason().isBlank(), "reason");
        }
        State state = new State(7000, 0, 0, 0, 7.5, 0);
        try {
            Conjunction.closestApproach(state, state);
            throw new AssertionError("same velocity accepted");
        } catch (ConjunctionException error) {
            require(error.kind() == ConjunctionException.Kind.NO_VALUE, "no value kind");
        }
        try {
            Conjunction.closestApproach((State) null, state);
            throw new AssertionError("null state accepted");
        } catch (ConjunctionException error) {
            require(error.kind() == ConjunctionException.Kind.NULL_POINTER, "null pointer kind");
            require(error.argumentPosition() == 0, "null pointer argument position");
            require(error.field().equals("s1"), "null pointer field");
        }
        require(Conjunction.normalInterval(-1.0, 1.0) > 0, "process continues after error");
        require(Conjunction.errorKind(-1) == ConjunctionException.Kind.UNKNOWN_ERROR, "unknown kind");
        require(Conjunction.errorKind(0) == ConjunctionException.Kind.OK, "success kind");
        System.out.println("error diagnostics: pass");
    }

    // Given measured inputs and results, when built and read, then the uncertainty criteria hold.
    private static void uncertain() {
        Measured m = new Measured(2.5, 0.25);
        require(m.value() == 2.5 && m.stdDev() == 0.25, "measured fields");
        require(Measured.exact(3.0).stdDev() == 0.0 && Measured.exact(3.0).value() == 3.0, "exact");
        for (double bad : new double[] {-1.0, Double.POSITIVE_INFINITY, Double.NaN}) {
            try {
                new Measured(1.0, bad);
                throw new AssertionError("bad std_dev accepted: " + bad);
            } catch (ConjunctionException error) {
                require(error.field().equals("std_dev"), "std_dev field");
                require(error.kind() == ConjunctionException.Kind.INVALID_INPUT, "std_dev kind");
            }
        }
        var warn = new UncertainResult.Warning("near_limit", "hbr");
        var r = new UncertainResult(1e-4, 1e-5, new double[] {0.5, -0.25}, List.of(warn));
        require(r.gradient()[1] == -0.25 && r.isAvailable(), "gradient");
        require(r.warnings().get(0).kind().equals("near_limit")
            && r.warnings().toString().contains("hbr"), "warnings");
        require(r.toString().contains("near_limit") && r.toString().contains("hbr"), "toString");
        var u = UncertainResult.unavailable("seam");
        require(!u.isAvailable() && r.isAvailable(), "availability");
        require(r.value() == 1e-4, "available read");
        try {
            u.value();
            throw new AssertionError("unavailable read succeeded");
        } catch (ConjunctionException error) {
            require(error.kind() == ConjunctionException.Kind.UNAVAILABLE, "unavailable kind");
            require(error.reason().equals("seam"), "unavailable reason");
        }
        System.out.println("uncertain types: pass");
    }

    // Given four callers, when native calls overlap, then all results and errors remain deterministic.
    private static void threads() throws Exception {
        try (var executor = Executors.newFixedThreadPool(4)) {
            List<Callable<Boolean>> work = new ArrayList<>();
            double expected = Conjunction.pcFoster(new Encounter(2, 1, 1, 0.2, 0.5), 0.1);
            var start = new java.util.concurrent.CyclicBarrier(4);
            for (int thread = 0; thread < 4; thread++) work.add(() -> {
                start.await();
                for (int i = 0; i < 100; i++) {
                    require(Double.doubleToLongBits(Conjunction.pcFoster(new Encounter(2, 1, 1, 0.2, 0.5), 0.1))
                            == Double.doubleToLongBits(expected), "thread result");
                    try {
                        Conjunction.normalInterval(2.0, 1.0);
                        return false;
                    } catch (ConjunctionException error) {
                        require(error.field().equals("hi"), "thread error isolation");
                    }
                }
                return true;
            });
            for (var result : executor.invokeAll(work)) require(result.get(), "thread completed");
        }
        System.out.println("four thread calls: pass");
    }

    // Given tests/data/monte_carlo.tsv, when each case runs in both precisions, then counts are exact and probabilities agree within 64 eps.
    private static void monteCarlo() throws Exception {
        int checked = 0;
        for (String line : Files.readAllLines(ROOT.resolve("tests/data/monte_carlo.tsv"))) {
            if (line.startsWith("#") || line.startsWith("function")) continue;
            String[] columns = line.split("\t");
            String[] text = columns[2].trim().split("\\s+");
            double[] a = new double[text.length];
            for (int i = 0; i < a.length; i++) a[i] = Double.parseDouble(text[i]);
            double expected = Double.parseDouble(columns[4]);
            MonteCarlo wide = Conjunction.pcMonteCarlo(new State(a[0], a[1], a[2], a[3], a[4], a[5]),
                    java.util.Arrays.copyOfRange(a, 6, 42), a[42], java.util.Arrays.copyOfRange(a, 44, a.length), a[43]);
            float[] c32 = new float[36];
            for (int i = 0; i < 36; i++) c32[i] = (float) a[6 + i];
            float[] z32 = new float[a.length - 44];
            for (int i = 0; i < z32.length; i++) z32[i] = (float) a[44 + i];
            MonteCarloF32 narrow = Conjunction.pcMonteCarlo(new StateF32((float) a[0], (float) a[1], (float) a[2],
                    (float) a[3], (float) a[4], (float) a[5]), c32, (float) a[42], z32, (float) a[43]);
            double wideValue;
            double narrowValue;
            switch (columns[1]) {
                case "hits" -> {
                    require(wide.hits() == (long) expected && narrow.hits() == (long) expected, "monte carlo hits: " + line);
                    checked++;
                    continue;
                }
                case "pc" -> { wideValue = wide.pc(); narrowValue = narrow.pc(); }
                case "low" -> { wideValue = wide.lo(); narrowValue = narrow.lo(); }
                default -> { wideValue = wide.hi(); narrowValue = narrow.hi(); }
            }
            require(Math.abs(wideValue - expected) <= 64 * Math.ulp(1.0), "monte carlo f64: " + line);
            require(Math.abs(narrowValue - expected) <= 64 * Math.ulp(1.0f), "monte carlo f32: " + line);
            checked++;
        }
        require(checked >= 40, "too few monte carlo rows: " + checked);
        MonteCarlo example = Conjunction.pcMonteCarlo(new State(0, 0, 0, 0, 1, 0), new double[36], 1.0, new double[12], 0.05);
        require(example.hits() == 2 && example.samples() == 2 && example.pc() == 1.0 && example.hi() == 1.0
                && Math.abs(example.lo() - 0.0397) < 1e-4, "monte carlo page example");
        try {
            Conjunction.pcMonteCarlo(new State(0, 0, 0, 0, 1, 0), new double[36], 0.0, new double[12], 0.05);
            throw new AssertionError("zero radius accepted");
        } catch (ConjunctionException error) {
            require(error.field().equals("r"), "monte carlo invalid field");
        }
        try {
            Conjunction.pcMonteCarlo(new StateF32(0, 0, 0, 0, 1, 0), new float[36], 1.0f, new float[12], 1.0f);
            throw new AssertionError("alpha one accepted");
        } catch (ConjunctionException error) {
            require(error.field().equals("alpha"), "monte carlo f32 invalid field");
        }
        System.out.println("monte carlo replay: " + checked + " rows");
    }

    /** Runs all acceptance tests.
     * @param args unused
     * @throws Throwable on any test failure
     */
    public static void main(String[] args) throws Throwable {
        if (args.length > 0) {
            System.out.println(Conjunction.version());
            return;
        }
        Locale.setDefault(Locale.ROOT);
        coverage();
        fixtures(false);
        fixtures(true);
        System.out.println("reference replay: " + replayed + " rows");
        cReplay();
        monteCarlo();
        errors();
        uncertain();
        threads();
        System.out.println("JAVA TESTS GREEN");
    }
}
