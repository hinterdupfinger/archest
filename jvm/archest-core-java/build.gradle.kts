import java.io.File

plugins {
    kotlin("jvm")
    `java-library`
    `maven-publish`
}

dependencies {
    api(kotlin("stdlib"))
    api("net.java.dev.jna:jna:5.19.1")
    api("org.jspecify:jspecify:1.0.1")
    testImplementation("org.junit.jupiter:junit-jupiter:6.1.3")
}

val cargoOutputDir = file("../../target/release")
val cargoDepsDir = file("../../target/release/deps")
val generatedUniffiDir = layout.buildDirectory.dir("generated/source/uniffi/main/kotlin")

kotlin {
    sourceSets {
        main {
            kotlin.srcDir(generatedUniffiDir)
        }
    }
}

val generateBindings = tasks.register("generateUniFFIBindings") {
    outputs.dir(generatedUniffiDir)
    onlyIf {
        !file("src/main/kotlin/uniffi/archest_uniffi/archest_uniffi.kt").exists() &&
            !generatedUniffiDir.get().file("uniffi/archest_uniffi/archest_uniffi.kt").asFile.exists()
    }

    doLast {
        val outDir = generatedUniffiDir.get().asFile
        outDir.mkdirs()

        val osName = System.getProperty("os.name").lowercase()
        val expectedExt = when {
            osName.contains("win") -> ".dll"
            osName.contains("mac") -> ".dylib"
            else -> ".so"
        }
        val allFiles = (cargoOutputDir.listFiles()?.toList() ?: emptyList()) + (cargoDepsDir.listFiles()?.toList() ?: emptyList())
        val libFile = allFiles.firstOrNull { file ->
            val name = file.name
            (name.startsWith("libarchest_uniffi") || name.startsWith("archest_uniffi")) && name.endsWith(expectedExt)
        } ?: allFiles.firstOrNull { file ->
            val name = file.name
            (name.startsWith("libarchest_uniffi") || name.startsWith("archest_uniffi")) &&
                    (name.endsWith(".dylib") || name.endsWith(".so") || name.endsWith(".dll"))
        } ?: throw GradleException("Could not find compiled archest_uniffi native library in $cargoOutputDir or $cargoDepsDir. Run cargo build --release -p archest-uniffi first.")

        val bindgenBin = if (osName.contains("win")) {
            File(cargoOutputDir, "uniffi-bindgen.exe")
        } else {
            File(cargoOutputDir, "uniffi-bindgen")
        }

        if (!bindgenBin.exists()) {
            throw GradleException("Could not find uniffi-bindgen binary at ${bindgenBin.absolutePath}")
        }

        val process = ProcessBuilder(
            bindgenBin.absolutePath,
            "generate",
            "--library",
            libFile.absolutePath,
            "--language",
            "kotlin",
            "--out-dir",
            outDir.absolutePath
        ).directory(file("../.."))
         .inheritIO()
         .start()

        val exitCode = process.waitFor()
        if (exitCode != 0) {
            throw GradleException("UniFFI bindgen failed with exit code $exitCode")
        }
    }
}

tasks.compileKotlin {
    dependsOn(generateBindings)
}

val copyNativeLib = tasks.register<Copy>("copyNativeLib") {
    duplicatesStrategy = DuplicatesStrategy.INCLUDE
    into(file("src/main/resources"))

    into("darwin-aarch64") {
        from(cargoOutputDir) { include("libarchest_uniffi.dylib") }
        from(cargoDepsDir) { include("libarchest_uniffi.dylib") }
    }

    into("linux-x86-64") {
        from(cargoOutputDir) { include("libarchest_uniffi.so") }
        from(cargoDepsDir) { include("libarchest_uniffi.so") }
    }

    into("win32-x86-64") {
        from(cargoOutputDir) { include("archest_uniffi.dll", "libarchest_uniffi.dll") }
        from(cargoDepsDir) { include("archest_uniffi.dll", "libarchest_uniffi.dll") }
    }
}

tasks.processResources {
    dependsOn(copyNativeLib)
}

tasks.withType<Jar>().configureEach {
    dependsOn(copyNativeLib)
    dependsOn(generateBindings)
}
