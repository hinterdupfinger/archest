package com.example

import org.archest.core.*
import org.archest.kotest.*

fun verifyKotlin(project: ArchestProject) {
    val files = project.getFiles(
        FileQueryOptions()
            .hasClass(ClassQueryOptions().matchNamePattern(".*Service$"))
            .hasFunction(FunctionQueryOptions().isTopLevel(true))
    )
    RuleChecks.checkDependOnFilesInFolder(files, "repositories", false)
    RuleChecks.checkDependOnExternalModule(files, "kotlinx.coroutines", false)

    val layered = project.layeredArchitecture()
        .layer("Controllers", "controllers")
        .whereLayer("Controllers")
        .shouldNotAccessAnyLayer()
    layered.shouldPass()
}
