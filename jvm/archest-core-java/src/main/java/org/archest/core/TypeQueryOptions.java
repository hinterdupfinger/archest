package org.archest.core;

import java.util.regex.Pattern;

public class TypeQueryOptions {
    private String kind;
    private String inFolder;
    private String matchNamePatternStr;
    private Pattern matchNamePattern;
    private String withDecorator;
    private String extending;
    private String implementing;
    private String havingModifier;

    public TypeQueryOptions kind(String kind) {
        this.kind = kind;
        return this;
    }

    public TypeQueryOptions inFolder(String inFolder) {
        this.inFolder = inFolder;
        return this;
    }

    public TypeQueryOptions matchNamePattern(String pattern) {
        this.matchNamePatternStr = pattern;
        this.matchNamePattern = null;
        return this;
    }

    public TypeQueryOptions matchNamePattern(Pattern pattern) {
        this.matchNamePattern = pattern;
        this.matchNamePatternStr = pattern != null ? pattern.pattern() : null;
        return this;
    }

    public TypeQueryOptions withDecorator(String decorator) {
        this.withDecorator = decorator;
        return this;
    }

    public TypeQueryOptions extending(String extending) {
        this.extending = extending;
        return this;
    }

    public TypeQueryOptions implementing(String implementing) {
        this.implementing = implementing;
        return this;
    }

    public TypeQueryOptions havingModifier(String modifier) {
        this.havingModifier = modifier;
        return this;
    }

    public String getKind() {
        return kind;
    }

    public String getInFolder() {
        return inFolder;
    }

    public Pattern getMatchNamePattern() {
        return matchNamePattern;
    }

    public String getMatchNamePatternString() {
        if (matchNamePatternStr != null) return matchNamePatternStr;
        return matchNamePattern != null ? matchNamePattern.pattern() : null;
    }

    public String getWithDecorator() {
        return withDecorator;
    }

    public String getExtending() {
        return extending;
    }

    public String getImplementing() {
        return implementing;
    }

    public String getHavingModifier() {
        return havingModifier;
    }
}
