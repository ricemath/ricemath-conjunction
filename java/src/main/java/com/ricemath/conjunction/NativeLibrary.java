package com.ricemath.conjunction;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.SymbolLookup;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;

/** Process lifetime native library lookup; call data never lives here. */
final class NativeLibrary {
    private static final String NAME = "ricemath_conjunction_capi";
    private static final SymbolLookup LOOKUP = load();

    private NativeLibrary() {}

    // FFM access is required by this native binding; pointer lifetimes follow the C header.
    @SuppressWarnings("restricted")
    private static SymbolLookup load() {
        String property = System.getProperty("ricemath.conjunction.lib");
        String environment = System.getenv("RICEMATH_CONJUNCTION_LIB");
        String filename = System.mapLibraryName(NAME);
        try {
            if (property != null && !property.isBlank()) {
                return SymbolLookup.libraryLookup(Path.of(property).toAbsolutePath(), Arena.global());
            }
            if (environment != null && !environment.isBlank()) {
                return SymbolLookup.libraryLookup(Path.of(environment).toAbsolutePath(), Arena.global());
            }
            String platform = System.getProperty("os.name").toLowerCase(java.util.Locale.ROOT)
                    .replaceAll("[^a-z0-9]+", "-") + "-" + System.getProperty("os.arch");
            String[] resources = {"/native/" + platform + "/" + filename, "/native/" + filename,
                    "/" + filename};
            for (String resource : resources) {
                try (InputStream input = NativeLibrary.class.getResourceAsStream(resource)) {
                    if (input != null) {
                        Path library = Files.createTempDirectory("ricemath-conjunction-").resolve(filename);
                        library.getParent().toFile().deleteOnExit();
                        library.toFile().deleteOnExit();
                        Files.copy(input, library, StandardCopyOption.REPLACE_EXISTING);
                        return SymbolLookup.libraryLookup(library, Arena.global());
                    }
                }
            }
            System.loadLibrary(NAME);
            return SymbolLookup.loaderLookup();
        } catch (IOException | RuntimeException | UnsatisfiedLinkError error) {
            UnsatisfiedLinkError failure = new UnsatisfiedLinkError("Cannot load " + filename
                    + "; set -Dricemath.conjunction.lib=/absolute/path/" + filename
                    + " or RICEMATH_CONJUNCTION_LIB to the native library file: " + error.getMessage());
            failure.initCause(error);
            throw failure;
        }
    }

    // FFM access is required by this native binding; pointer lifetimes follow the C header.
    @SuppressWarnings("restricted")
    static MethodHandle bind(String name, FunctionDescriptor descriptor) {
        return Linker.nativeLinker().downcallHandle(LOOKUP.find(name)
                .orElseThrow(() -> new UnsatisfiedLinkError("Missing native symbol " + name)), descriptor);
    }
}
