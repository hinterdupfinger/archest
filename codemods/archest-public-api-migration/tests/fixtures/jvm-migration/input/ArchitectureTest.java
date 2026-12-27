package com.example;

import org.archest.core.*;
import org.archest.junit6.ArchestAssertions;

public class ArchitectureTest {
    public void verify(ArchestProject project) {
        FileQueryOptions opts = new FileQueryOptions()
            .inFolder("controllers")
            .hasClass(new ClassQueryOptions().matchNamePattern(".*Controller$"))
            .hasFunction(new FunctionQueryOptions().isTopLevel(true));

        if (opts.getHasClass() != null && opts.getHasFunction() != null) {
            FileLocator files = project.getFiles(opts);
            RuleChecks.checkDependOnFilesInFolder(files, "services", false);
            RuleChecks.checkDependOnExternalModule(files, "org.slf4j", true);
        }

        LayeredArchitecture layered = project.layeredArchitecture()
            .layer("Controllers", "controllers")
            .whereLayer("Controllers")
            .shouldNotAccessAnyLayer();
        ArchestAssertions.assertThat(layered).toPass();
    }
}
