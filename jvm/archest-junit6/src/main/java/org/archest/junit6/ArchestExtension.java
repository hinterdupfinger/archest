package org.archest.junit6;

import org.archest.core.ArchestProject;
import org.archest.core.JvmRuleResult;
import org.junit.jupiter.api.extension.BeforeAllCallback;
import org.junit.jupiter.api.extension.ExtensionContext;
import java.lang.reflect.Field;
import java.lang.reflect.Modifier;
import java.util.ArrayList;
import java.util.List;

public class ArchestExtension implements BeforeAllCallback {

    @Override
    public void beforeAll(ExtensionContext context) throws Exception {
        Class<?> testClass = context.getRequiredTestClass();
        AnalyzeClasses analyzeClasses = testClass.getAnnotation(AnalyzeClasses.class);
        if (analyzeClasses == null) {
            return;
        }

        String workDir = System.getProperty("user.dir");
        List<String> files = ArchestProject.discoverSourceFiles(workDir);
        if (files.isEmpty()) {
            throw new IllegalStateException("Archest could not locate any Java/Kotlin files in the directory: " + workDir);
        }

        ArchestProject project = ArchestProject.parse(files);

        List<String> failures = new ArrayList<>();
        for (Field field : testClass.getDeclaredFields()) {
            if (field.isAnnotationPresent(ArchTest.class)) {
                if (!Modifier.isStatic(field.getModifiers())) {
                    throw new IllegalStateException("Field " + field.getName() + " annotated with @ArchTest must be static.");
                }
                if (!ArchestRule.class.isAssignableFrom(field.getType())) {
                    throw new IllegalStateException("Field " + field.getName() + " annotated with @ArchTest must be of type ArchestRule.");
                }

                field.setAccessible(true);
                ArchestRule rule = (ArchestRule) field.get(null);
                if (rule == null) {
                    throw new IllegalStateException("Field " + field.getName() + " is null.");
                }

                JvmRuleResult result = rule.check(project);
                if (!result.pass()) {
                    failures.add("Rule '" + field.getName() + "' failed:\n" + result.message());
                }
            }
        }

        if (!failures.isEmpty()) {
            throw new AssertionError("Archest Architectural Validation Failed:\n" + String.join("\n\n", failures));
        }
    }
}
