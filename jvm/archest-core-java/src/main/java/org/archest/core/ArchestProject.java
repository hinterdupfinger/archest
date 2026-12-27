package org.archest.core;

import org.jspecify.annotations.NonNull;
import uniffi.archest_uniffi.ArchestFfiException;
import uniffi.archest_uniffi.Archest_uniffiKt;
import uniffi.archest_uniffi.FfiFileQuery;
import uniffi.archest_uniffi.FfiFunctionQuery;
import uniffi.archest_uniffi.FfiLocatedSlices;
import uniffi.archest_uniffi.FfiPropertyQuery;
import uniffi.archest_uniffi.FfiRuleResult;
import uniffi.archest_uniffi.FfiTypeQuery;
import java.util.LinkedHashMap;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.regex.Pattern;

public class ArchestProject {

    static {
        NativeLoader.load();
    }

    private final uniffi.archest_uniffi.ArchestProject nativeProject;
    private final ProjectData projectData;

    private ArchestProject(uniffi.archest_uniffi.ArchestProject nativeProject) {
        this.nativeProject = nativeProject;
        this.projectData = ProjectData.fromFfi(nativeProject.projectData());
    }

    @NonNull
    public static ArchestProject parse(@NonNull List<String> files) {
        uniffi.archest_uniffi.ArchestProject nativeProject =
            uniffi.archest_uniffi.ArchestProject.Companion.parse(files);
        return new ArchestProject(nativeProject);
    }

    @NonNull
    public static ArchestProject scanDirectory(@NonNull String dirPath) {
        try {
            uniffi.archest_uniffi.ArchestProject nativeProject =
                uniffi.archest_uniffi.ArchestProject.Companion.scanDirectory(dirPath);
            return new ArchestProject(nativeProject);
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    @NonNull
    public static List<String> discoverSourceFiles(@NonNull String dirPath) {
        try {
            return Archest_uniffiKt.ffiDiscoverSourceFiles(dirPath);
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    @NonNull
    public ProjectData getProjectData() {
        return projectData;
    }

    public uniffi.archest_uniffi.@NonNull ArchestProject getNativeProject() {
        return nativeProject;
    }

    @NonNull
    public JvmRuleResult checkFileCycles(@NonNull List<String> locatorFiles, boolean isNot) {
        FfiRuleResult res = nativeProject.checkFileCycles(locatorFiles, isNot);
        return new JvmRuleResult(res.getPass(), res.getMessage());
    }

    public FileLocator getFiles() {
        return getFiles(null);
    }

    public FileLocator getFiles(FileQueryOptions options) {
        if (options == null) {
            return new FileLocator(projectData.files(), projectData, this);
        }
        try {
            FfiFileQuery query = toFfiFileQuery(options);
            List<ProjectData.FileData> matched = nativeProject.locateFiles(query)
                .stream()
                .map(ProjectData.FileData::fromFfi)
                .toList();
            return new FileLocator(matched, projectData, this);
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    public ClassLocator getClasses() {
        return getClasses(null);
    }

    public ClassLocator getClasses(ClassQueryOptions options) {
        try {
            FfiTypeQuery query = toFfiClassQuery(options);
            List<ClassLocatorItem> matched = nativeProject.locateClasses(query)
                .stream()
                .map(item -> new ClassLocatorItem(
                    ProjectData.ClassData.fromFfi(item.getClassData()),
                    item.getFilePath()
                ))
                .toList();
            return new ClassLocator(matched, projectData);
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    public TypeLocator getTypes() {
        return getTypes(null);
    }

    public TypeLocator getTypes(TypeQueryOptions options) {
        try {
            FfiTypeQuery query = toFfiTypeQuery(options);
            List<TypeLocatorItem> matched = nativeProject.locateTypes(query)
                .stream()
                .map(item -> new TypeLocatorItem(
                    ProjectData.TypeData.fromFfi(item.getTypeData()),
                    item.getFilePath()
                ))
                .toList();
            return new TypeLocator(matched, projectData);
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    public FunctionLocator getFunctions() {
        return getFunctions(null);
    }

    public FunctionLocator getFunctions(FunctionQueryOptions options) {
        try {
            FfiFunctionQuery query = toFfiFunctionQuery(options);
            List<FunctionLocatorItem> matched = nativeProject.locateFunctions(query)
                .stream()
                .map(item -> new FunctionLocatorItem(
                    ProjectData.FunctionData.fromFfi(item.getFunctionData()),
                    item.getFilePath()
                ))
                .toList();
            return new FunctionLocator(matched, projectData);
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    public PropertyLocator getProperties() {
        return getProperties(null);
    }

    public PropertyLocator getProperties(PropertyQueryOptions options) {
        try {
            FfiPropertyQuery query = toFfiPropertyQuery(options);
            List<PropertyLocatorItem> matched = nativeProject.locateProperties(query)
                .stream()
                .map(item -> new PropertyLocatorItem(
                    ProjectData.PropertyData.fromFfi(item.getPropertyData()),
                    item.getFilePath()
                ))
                .toList();
            return new PropertyLocator(matched, projectData);
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    public SliceLocator getSlices(String pattern) {
        try {
            FfiLocatedSlices located = nativeProject.locateSlices(pattern);
            Set<String> sliceIds = new LinkedHashSet<>(located.getSliceIds());
            Map<String, List<ProjectData.FileData>> sliceFiles = new LinkedHashMap<>();
            for (var group : located.getGroups()) {
                sliceFiles.put(
                    group.getSliceId(),
                    group.getFiles().stream().map(ProjectData.FileData::fromFfi).toList()
                );
            }
            Pattern compiled = Pattern.compile(escapeSlicePattern(pattern));
            return new SliceLocator(pattern, compiled, sliceIds, sliceFiles, projectData);
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    public LayeredArchitecture layeredArchitecture() {
        return new LayeredArchitecture(projectData.files(), projectData);
    }

    private static String escapeSlicePattern(String pattern) {
        StringBuilder sb = new StringBuilder();
        for (int i = 0; i < pattern.length(); i++) {
            char ch = pattern.charAt(i);
            if (ch == '*') {
                sb.append("([^/\\\\]+)");
            } else if (".+?^${}()|[]\\".indexOf(ch) != -1) {
                sb.append('\\').append(ch);
            } else {
                sb.append(ch);
            }
        }
        return sb.toString();
    }

    private static FfiTypeQuery toFfiClassQuery(ClassQueryOptions opt) {
        if (opt == null) {
            return new FfiTypeQuery(null, null, null, null, null, null, null);
        }
        return new FfiTypeQuery(
            null,
            opt.getInFolder(),
            opt.getMatchNamePattern() != null ? opt.getMatchNamePattern().pattern() : null,
            opt.getWithDecorator(),
            opt.getExtending(),
            opt.getImplementing(),
            opt.getHavingModifier()
        );
    }

    private static FfiTypeQuery toFfiTypeQuery(TypeQueryOptions opt) {
        if (opt == null) {
            return new FfiTypeQuery(null, null, null, null, null, null, null);
        }
        return new FfiTypeQuery(
            opt.getKind(),
            opt.getInFolder(),
            opt.getMatchNamePatternString(),
            opt.getWithDecorator(),
            opt.getExtending(),
            opt.getImplementing(),
            opt.getHavingModifier()
        );
    }

    private static FfiFunctionQuery toFfiFunctionQuery(FunctionQueryOptions opt) {
        if (opt == null) {
            return new FfiFunctionQuery(null, null, null);
        }
        return new FfiFunctionQuery(
            opt.getInFolder(),
            opt.getMatchNamePattern() != null ? opt.getMatchNamePattern().pattern() : null,
            opt.getIsTopLevel()
        );
    }

    private static FfiPropertyQuery toFfiPropertyQuery(PropertyQueryOptions opt) {
        if (opt == null) {
            return new FfiPropertyQuery(null, null);
        }
        return new FfiPropertyQuery(
            opt.getInFolder(),
            opt.getMatchNamePattern() != null ? opt.getMatchNamePattern().pattern() : null
        );
    }

    private static FfiFileQuery toFfiFileQuery(FileQueryOptions opt) {
        return new FfiFileQuery(
            opt.getInFolder(),
            opt.getMatchNamePattern() != null ? opt.getMatchNamePattern().pattern() : null,
            opt.getWithFunction() != null ? toFfiFunctionQuery(opt.getWithFunction()) : null,
            opt.getWithClass() != null ? toFfiClassQuery(opt.getWithClass()) : null,
            opt.getWithType() != null ? toFfiTypeQuery(opt.getWithType()) : null
        );
    }
}
