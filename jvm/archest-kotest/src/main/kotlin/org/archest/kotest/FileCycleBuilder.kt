package org.archest.kotest

import org.archest.core.ArchestProject

class FileCycleBuilder(val project: ArchestProject, val pattern: String) {
    fun shouldBeFreeOfCycles() {
        val targetFiles = project.projectData.files
            .map { it.path }
            .filter { it.matches(Regex(pattern)) }

        val res = project.checkFileCycles(targetFiles, false)
        if (!res.pass) {
            throw java.lang.AssertionError(res.message)
        }
    }
}
