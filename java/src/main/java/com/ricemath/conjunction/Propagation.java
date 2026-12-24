package com.ricemath.conjunction;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.MemorySegment;
import java.lang.invoke.MethodHandle;
import java.util.ArrayList;
import java.util.List;
import static java.lang.foreign.ValueLayout.*;

/** Shared call path of the uncertainty propagation methods of {@link Conjunction}. */
final class Propagation {
    private Propagation() {}

    /** Logger for near limit warnings. */
    private static final System.Logger LOG = System.getLogger("com.ricemath.conjunction");
    /** Native note text lookup. */
    private static final MethodHandle NOTE_TEXT = NativeLibrary.bind("rm_conjunction_note_text",
            FunctionDescriptor.of(ADDRESS, JAVA_INT));

    /** Describes the eight pointer parameters of every native propagate function.
     * @return the descriptor */
    static FunctionDescriptor descriptor() {
        return FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS,
                ADDRESS, ADDRESS);
    }

    // FFM access is required by this native binding; pointer lifetimes follow the C header.
    @SuppressWarnings("restricted")
    private static String noteText(int note) {
        try {
            MemorySegment text = (MemorySegment) NOTE_TEXT.invokeWithArguments(note);
            return text.reinterpret(256).getString(0);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException("Native call failed", error);
        }
    }

    private static ConjunctionException invalid(String field, String reason, int position) {
        return new ConjunctionException(ConjunctionException.Kind.INVALID_INPUT, field, reason, position);
    }

    /** Joins measured inputs into arrays.
     * @param names the input names, in order
     * @param inputs the measured inputs, in order
     * @return value array then standard deviation array */
    static double[][] split(String[] names, Measured... inputs) {
        double[] value = new double[inputs.length];
        double[] stdDev = new double[inputs.length];
        for (int i = 0; i < inputs.length; i++) {
            if (inputs[i] == null) throw invalid(names[i], "measured input is null", 0);
            value[i] = inputs[i].value();
            stdDev[i] = inputs[i].stdDev();
        }
        return new double[][] {value, stdDev};
    }

    /** Calls one native propagate function.
     * @param handle the native function
     * @param names the input names
     * @param outputs the number of outputs
     * @param value the nominal values
     * @param stdDev the standard deviations
     * @param correlation the correlation matrix, or null for independent inputs
     * @return one result per output
     * @throws ConjunctionException if the native call fails */
    static UncertainResult[] run(MethodHandle handle, String[] names, int outputs, double[] value,
            double[] stdDev, double[][] correlation) {
        int n = names.length;
        if (value == null || value.length != n) throw invalid("value", "expected " + n + " values", 0);
        if (stdDev == null || stdDev.length != n) throw invalid("std_dev", "expected " + n + " standard deviations", 1);
        if (correlation != null) {
            if (correlation.length != n) throw invalid("correlation", "expected " + n + " rows", 2);
            for (double[] row : correlation) {
                if (row == null || row.length != n) throw invalid("correlation", "expected " + n + " columns", 2);
            }
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment v = arena.allocateFrom(JAVA_DOUBLE, value);
            MemorySegment s = arena.allocateFrom(JAVA_DOUBLE, stdDev);
            MemorySegment c = MemorySegment.NULL;
            if (correlation != null) {
                c = arena.allocate(8L * n * n, 8);
                for (int i = 0; i < n; i++) {
                    for (int j = 0; j < n; j++) c.setAtIndex(JAVA_DOUBLE, (long) i * n + j, correlation[i][j]);
                }
            }
            MemorySegment outValue = arena.allocate(8L * outputs, 8);
            MemorySegment outStd = arena.allocate(8L * outputs, 8);
            MemorySegment gradient = arena.allocate(8L * outputs * n, 8);
            MemorySegment note = arena.allocate(4L * outputs, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int status;
            try {
                status = (int) handle.invokeWithArguments(v, s, c, outValue, outStd, gradient, note, detail);
            } catch (RuntimeException | Error error) {
                throw error;
            } catch (Throwable error) {
                throw new IllegalStateException("Native call failed", error);
            }
            if (status != 0) throw new ConjunctionException(detail);
            UncertainResult[] results = new UncertainResult[outputs];
            List<String> logged = new ArrayList<>();
            for (int k = 0; k < outputs; k++) {
                int code = note.getAtIndex(JAVA_INT, k);
                int kind = code & 255;
                int position = code >>> 8;
                if (kind == 2) {
                    results[k] = UncertainResult.unavailable(noteText(code));
                    continue;
                }
                double[] grad = new double[n];
                for (int i = 0; i < n; i++) grad[i] = gradient.getAtIndex(JAVA_DOUBLE, (long) k * n + i);
                List<UncertainResult.Warning> warnings = new ArrayList<>();
                if (kind == 1) {
                    String input = position >= 1 && position <= n ? names[position - 1] : "";
                    warnings.add(new UncertainResult.Warning("near_limit", input));
                    logged.add("output " + k + " near " + input);
                }
                results[k] = new UncertainResult(outValue.getAtIndex(JAVA_DOUBLE, k),
                        outStd.getAtIndex(JAVA_DOUBLE, k), grad, warnings);
            }
            if (!logged.isEmpty()) {
                LOG.log(System.Logger.Level.WARNING, "near_limit: " + String.join(", ", logged));
            }
            return results;
        }
    }
}
