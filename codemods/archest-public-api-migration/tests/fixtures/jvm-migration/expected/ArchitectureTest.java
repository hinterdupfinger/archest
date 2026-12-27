package com.example;

import org.archest.core.*;
import org.archest.junit6.ArchestAssertions;

public class ArchitectureTest {
    public void verify(ArchestProject project) {
        FileQueryOptions opts = new FileQueryOptions()
            .inFolder("controllers")
            .withClass(new ClassQueryOptions().matchNamePattern(".*Controller$"))
            .withFunction(new FunctionQueryOptions().isTopLevel(true));

        if (opts.getWithClass() != null && opts.getWithFunction() != null) {
            FileLocator files = project.getFiles(opts);
            RuleChecks.fileCheckDependOnFilesInFolder(files, "services", false);
            RuleChecks.fileCheckDependOnExternalModule(files, "org.slf4j", true);
        }

        LayeredArchitecture layered = project.layeredArchitecture()
            .layer("Controllers", "controllers")
            .whereLayer("Controllers")
            .shouldNotBeAccessedByAnyLayer();
        ArchestAssertions.assertThat(layered).toPass();
    }
}
