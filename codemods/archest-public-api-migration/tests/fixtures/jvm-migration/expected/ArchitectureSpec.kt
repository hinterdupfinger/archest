package com.example

import org.archest.core.*
import org.archest.kotest.*

fun verifyKotlin(project: ArchestProject) {
    val files = project.getFiles(
        FileQueryOptions()
            .withClass(ClassQueryOptions().matchNamePattern(".*Service$"))
            .withFunction(FunctionQueryOptions().isTopLevel(true))
    )
    RuleChecks.fileCheckDependOnFilesInFolder(files, "repositories", false)
    RuleChecks.fileCheckDependOnExternalModule(files, "kotlinx.coroutines", false)

    val layered = project.layeredArchitecture()
        .layer("Controllers", "controllers")
        .whereLayer("Controllers")
        .shouldNotBeAccessedByAnyLayer()
    layered.shouldPass()
}
