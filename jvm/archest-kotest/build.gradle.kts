plugins {
    kotlin("jvm")
    `java-library`
    `maven-publish`
}

dependencies {
    api(project(":archest-core-java"))
    api("io.kotest:kotest-assertions-core:6.3.0")
    implementation("org.jspecify:jspecify:1.0.1")
    testImplementation("io.kotest:kotest-runner-junit5:6.3.0")
}
