plugins {
    kotlin("jvm")
    `java-library`
    `maven-publish`
}

dependencies {
    api(project(":archest-core-java"))
    api("org.junit.jupiter:junit-jupiter-api:6.1.3")
    implementation("org.jspecify:jspecify:1.0.1")
    
    testImplementation("org.junit.jupiter:junit-jupiter-engine:6.1.3")
    testRuntimeOnly("org.junit.platform:junit-platform-launcher:6.1.3")
}
