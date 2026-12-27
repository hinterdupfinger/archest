package org.archest.core;

import java.util.regex.Pattern;

public class FileQueryOptions {
    private String inFolder;
    private Pattern matchNamePattern;
    private ClassQueryOptions withClass;
    private TypeQueryOptions withType;
    private FunctionQueryOptions withFunction;

    public FileQueryOptions inFolder(String inFolder) {
        this.inFolder = inFolder;
        return this;
    }

    public FileQueryOptions matchNamePattern(String pattern) {
        this.matchNamePattern = Pattern.compile(pattern);
        return this;
    }

    public FileQueryOptions matchNamePattern(Pattern pattern) {
        this.matchNamePattern = pattern;
        return this;
    }

    public FileQueryOptions withClass(ClassQueryOptions withClass) {
        this.withClass = withClass;
        return this;
    }

    public FileQueryOptions withType(TypeQueryOptions withType) {
        this.withType = withType;
        return this;
    }

    public FileQueryOptions withFunction(FunctionQueryOptions withFunction) {
        this.withFunction = withFunction;
        return this;
    }

    public String getInFolder() {
        return inFolder;
    }

    public Pattern getMatchNamePattern() {
        return matchNamePattern;
    }

    public ClassQueryOptions getWithClass() {
        return withClass;
    }

    public TypeQueryOptions getWithType() {
        return withType;
    }

    public FunctionQueryOptions getWithFunction() {
        return withFunction;
    }
}
