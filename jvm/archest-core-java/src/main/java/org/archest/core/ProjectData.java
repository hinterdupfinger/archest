package org.archest.core;

import org.jspecify.annotations.NonNull;
import org.jspecify.annotations.Nullable;
import uniffi.archest_uniffi.FfiClassData;
import uniffi.archest_uniffi.FfiFileData;
import uniffi.archest_uniffi.FfiFunctionData;
import uniffi.archest_uniffi.FfiProjectData;
import uniffi.archest_uniffi.FfiPropertyData;
import uniffi.archest_uniffi.FfiTypeData;
import java.util.List;

public record ProjectData(
    @NonNull List<FileData> files,
    @Nullable String projectRoot
) {
    public ProjectData(@NonNull List<FileData> files) {
        this(files, null);
    }

    public record FileData(
        @NonNull String path,
        @Nullable String packageName,
        @NonNull List<ClassData> classes,
        @NonNull List<TypeData> types,
        @NonNull List<FunctionData> functions,
        @NonNull List<PropertyData> properties,
        @NonNull List<String> dependencies,
        @NonNull List<String> externalDependencies
    ) {
        public FileData(
            @NonNull String path,
            @Nullable String packageName,
            @NonNull List<ClassData> classes,
            @NonNull List<FunctionData> functions,
            @NonNull List<PropertyData> properties,
            @NonNull List<String> dependencies,
            @NonNull List<String> externalDependencies
        ) {
            this(path, packageName, classes, List.of(), functions, properties, dependencies, externalDependencies);
        }

        static FileData fromFfi(FfiFileData ffi) {
            return new FileData(
                ffi.getPath(),
                ffi.getPackageName(),
                ffi.getClasses().stream().map(ClassData::fromFfi).toList(),
                ffi.getTypes().stream().map(TypeData::fromFfi).toList(),
                ffi.getFunctions().stream().map(FunctionData::fromFfi).toList(),
                ffi.getProperties().stream().map(PropertyData::fromFfi).toList(),
                ffi.getDependencies(),
                ffi.getExternalDependencies()
            );
        }

        FfiFileData toFfi() {
            return new FfiFileData(
                path,
                packageName,
                classes.stream().map(ClassData::toFfi).toList(),
                types.stream().map(TypeData::toFfi).toList(),
                functions.stream().map(FunctionData::toFfi).toList(),
                properties.stream().map(PropertyData::toFfi).toList(),
                dependencies,
                externalDependencies
            );
        }
    }

    public record ClassData(
        @Nullable String name,
        boolean isExported,
        boolean isDefault,
        boolean isAbstract,
        boolean isTopLevel,
        @Nullable String extendsClass,
        @NonNull List<String> implementsInterfaces,
        @NonNull List<String> decorators,
        long cyclomaticComplexity,
        long maintainabilityIndex
    ) {
        public ClassData(
            @Nullable String name,
            boolean isExported,
            boolean isDefault,
            boolean isAbstract,
            @Nullable String extendsClass,
            @NonNull List<String> implementsInterfaces,
            @NonNull List<String> decorators,
            long cyclomaticComplexity,
            long maintainabilityIndex
        ) {
            this(
                name,
                isExported,
                isDefault,
                isAbstract,
                true,
                extendsClass,
                implementsInterfaces,
                decorators,
                cyclomaticComplexity,
                maintainabilityIndex
            );
        }

        static ClassData fromFfi(FfiClassData ffi) {
            return new ClassData(
                ffi.getName(),
                ffi.isExported(),
                ffi.isDefault(),
                ffi.isAbstract(),
                ffi.isTopLevel(),
                ffi.getExtendsClass(),
                ffi.getImplementsInterfaces(),
                ffi.getDecorators(),
                ffi.getCyclomaticComplexity(),
                ffi.getMaintainabilityIndex()
            );
        }

        FfiClassData toFfi() {
            return new FfiClassData(
                name,
                isExported,
                isDefault,
                isAbstract,
                isTopLevel,
                extendsClass,
                implementsInterfaces,
                decorators,
                cyclomaticComplexity,
                maintainabilityIndex
            );
        }
    }

    public record TypeData(
        @Nullable String name,
        @NonNull String kind,
        boolean isExported,
        boolean isDefault,
        boolean isAbstract,
        boolean isTopLevel,
        @NonNull List<String> extendsTypes,
        @NonNull List<String> implementsInterfaces,
        @NonNull List<String> decorators,
        long cyclomaticComplexity,
        long maintainabilityIndex
    ) {
        static TypeData fromFfi(FfiTypeData ffi) {
            return new TypeData(
                ffi.getName(),
                ffi.getKind(),
                ffi.isExported(),
                ffi.isDefault(),
                ffi.isAbstract(),
                ffi.isTopLevel(),
                ffi.getExtendsTypes(),
                ffi.getImplementsInterfaces(),
                ffi.getDecorators(),
                ffi.getCyclomaticComplexity(),
                ffi.getMaintainabilityIndex()
            );
        }

        FfiTypeData toFfi() {
            return new FfiTypeData(
                name,
                kind,
                isExported,
                isDefault,
                isAbstract,
                isTopLevel,
                extendsTypes,
                implementsInterfaces,
                decorators,
                cyclomaticComplexity,
                maintainabilityIndex
            );
        }
    }

    public record FunctionData(
        @Nullable String name,
        boolean isExported,
        boolean isAsync,
        boolean isTopLevel,
        boolean hasExplicitReturnType,
        long cyclomaticComplexity,
        long maintainabilityIndex
    ) {
        static FunctionData fromFfi(FfiFunctionData ffi) {
            return new FunctionData(
                ffi.getName(),
                ffi.isExported(),
                ffi.isAsync(),
                ffi.isTopLevel(),
                ffi.getHasExplicitReturnType(),
                ffi.getCyclomaticComplexity(),
                ffi.getMaintainabilityIndex()
            );
        }

        FfiFunctionData toFfi() {
            return new FfiFunctionData(
                name,
                isExported,
                isAsync,
                isTopLevel,
                hasExplicitReturnType,
                cyclomaticComplexity,
                maintainabilityIndex
            );
        }
    }

    public record PropertyData(
        @NonNull String name,
        boolean isReadonly
    ) {
        static PropertyData fromFfi(FfiPropertyData ffi) {
            return new PropertyData(ffi.getName(), ffi.isReadonly());
        }

        FfiPropertyData toFfi() {
            return new FfiPropertyData(name, isReadonly);
        }
    }

    static ProjectData fromFfi(FfiProjectData ffi) {
        return new ProjectData(
            ffi.getFiles().stream().map(FileData::fromFfi).toList(),
            ffi.getProjectRoot()
        );
    }
}
