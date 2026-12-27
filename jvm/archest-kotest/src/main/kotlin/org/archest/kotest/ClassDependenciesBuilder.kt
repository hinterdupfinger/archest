package org.archest.kotest

import org.archest.core.ArchestProject

class ClassDependenciesBuilder(val project: ArchestProject, val pattern: String) {
    infix fun shouldNotDependOn(targetPattern: String) {
        val violations = mutableListOf<String>()
        val data = project.projectData
        val targetFiles = data.files.filter { file ->
            file.classes.any { it.name?.matches(Regex(targetPattern)) == true }
        }.map { it.path }

        for (file in data.files) {
            val hasMatchingClass = file.classes.any { it.name?.matches(Regex(pattern)) == true }
            if (hasMatchingClass) {
                for (dep in file.dependencies) {
                    if (dep in targetFiles) {
                        violations.add("File ${file.path} contains class matching '$pattern' but depends on $dep which contains class matching '$targetPattern'")
                    }
                }
            }
        }

        if (violations.isNotEmpty()) {
            throw java.lang.AssertionError("Architecture validation failed:\n" + violations.joinToString("\n"))
        }
    }
}
