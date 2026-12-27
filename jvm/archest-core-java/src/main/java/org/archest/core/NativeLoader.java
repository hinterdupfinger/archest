package org.archest.core;

import java.io.File;
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.StandardCopyOption;

public class NativeLoader {
    private static boolean loaded = false;

    public static synchronized void load() {
        if (loaded) return;

        String os = System.getProperty("os.name").toLowerCase();
        String arch = System.getProperty("os.arch").toLowerCase();
        boolean isArm64 = arch.contains("aarch64") || arch.contains("arm64");
        String libName;
        String primaryDir;
        String fallbackDir = null;

        if (os.contains("mac")) {
            primaryDir = isArm64 ? "darwin-aarch64" : "darwin-x86-64";
            libName = "libarchest_uniffi.dylib";
        } else if (os.contains("nix") || os.contains("nux")) {
            primaryDir = isArm64 ? "linux-aarch64" : "linux-x86-64";
            fallbackDir = "linux-x86-64";
            libName = "libarchest_uniffi.so";
        } else if (os.contains("win")) {
            primaryDir = isArm64 ? "win32-aarch64" : "win32-x86-64";
            fallbackDir = "win32-x86-64";
            libName = "archest_uniffi.dll";
        } else {
            throw new UnsupportedOperationException("Unsupported OS/Arch: " + os + "/" + arch);
        }

        String primaryPath = "/" + primaryDir + "/" + libName;
        try (InputStream primaryStream = NativeLoader.class.getResourceAsStream(primaryPath);
             InputStream fallbackStream = (primaryStream == null && fallbackDir != null)
                 ? NativeLoader.class.getResourceAsStream("/" + fallbackDir + "/" + libName)
                 : null) {
            InputStream activeStream = primaryStream != null ? primaryStream : fallbackStream;
            if (activeStream == null) {
                throw new UnsatisfiedLinkError("Native library not found in resources: " + primaryPath);
            }
            File temp = File.createTempFile("archest_native_", "_" + libName);
            temp.deleteOnExit();
            Files.copy(activeStream, temp.toPath(), StandardCopyOption.REPLACE_EXISTING);
            System.load(temp.getAbsolutePath());
            loaded = true;
        } catch (Exception e) {
            throw new RuntimeException("Failed to load native Archest library", e);
        }
    }
}
