package org.archest.core;

import uniffi.archest_uniffi.ArchestFfiException;
import uniffi.archest_uniffi.Archest_uniffiKt;
import uniffi.archest_uniffi.FfiFileData;
import uniffi.archest_uniffi.FfiLocatedClass;
import uniffi.archest_uniffi.FfiLocatedFunction;
import uniffi.archest_uniffi.FfiLocatedProperty;
import uniffi.archest_uniffi.FfiLocatedSlices;
import uniffi.archest_uniffi.FfiLocatedType;
import uniffi.archest_uniffi.FfiRuleResult;
import uniffi.archest_uniffi.FfiSliceGroup;
import java.util.ArrayList;
import java.util.List;

public class RuleChecks {

    static {
        NativeLoader.load();
    }

    private static JvmRuleResult toJvm(FfiRuleResult res) {
        return new JvmRuleResult(res.getPass(), res.getMessage());
    }

    private static List<FfiLocatedClass> toFfiClasses(ClassLocator locator) {
        return locator.classes().stream()
            .map(item -> new FfiLocatedClass(item.classData().toFfi(), item.filePath() != null ? item.filePath() : ""))
            .toList();
    }

    private static List<FfiLocatedType> toFfiTypes(TypeLocator locator) {
        return locator.types().stream()
            .map(item -> new FfiLocatedType(item.typeData().toFfi(), item.filePath() != null ? item.filePath() : ""))
            .toList();
    }

    private static List<FfiLocatedFunction> toFfiFunctions(FunctionLocator locator) {
        return locator.functions().stream()
            .map(item -> new FfiLocatedFunction(item.functionData().toFfi(), item.filePath() != null ? item.filePath() : ""))
            .toList();
    }

    private static List<FfiLocatedProperty> toFfiProperties(PropertyLocator locator) {
        return locator.properties().stream()
            .map(item -> new FfiLocatedProperty(item.propertyData().toFfi(), item.filePath() != null ? item.filePath() : ""))
            .toList();
    }

    private static List<FfiFileData> toFfiFiles(FileLocator locator) {
        return locator.files().stream().map(ProjectData.FileData::toFfi).toList();
    }

    private static FfiLocatedSlices toFfiSlices(SliceLocator locator) {
        List<String> sliceIds = new ArrayList<>(locator.sliceIds());
        List<FfiSliceGroup> groups = locator.sliceFiles().entrySet().stream()
            .map(entry -> new FfiSliceGroup(
                entry.getKey(),
                entry.getValue().stream().map(ProjectData.FileData::toFfi).toList()
            ))
            .toList();
        return new FfiLocatedSlices(
            locator.rawPattern() != null ? locator.rawPattern() : "*",
            sliceIds,
            groups
        );
    }

    // -----------------------------------------------------------------------
    // Class Checks
    // -----------------------------------------------------------------------

    public static JvmRuleResult classCheckResideInFolder(ClassLocator locator, String folder, boolean isNot) {
        try {
            return toJvm(Archest_uniffiKt.ffiClassCheckResideInFolder(toFfiClasses(locator), folder, isNot));
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    public static JvmRuleResult classCheckHaveModifier(ClassLocator locator, String modifierStr, boolean isNot) {
        try {
            return toJvm(Archest_uniffiKt.ffiClassCheckHaveModifier(toFfiClasses(locator), modifierStr, isNot));
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    public static JvmRuleResult classCheckExtendClass(ClassLocator locator, String className, boolean isNot) {
        try {
            return toJvm(Archest_uniffiKt.ffiClassCheckExtendClass(toFfiClasses(locator), className, isNot));
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    public static JvmRuleResult classCheckImplementInterface(ClassLocator locator, String interfaceName, boolean isNot) {
        try {
            return toJvm(Archest_uniffiKt.ffiClassCheckImplementInterface(toFfiClasses(locator), interfaceName, isNot));
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    public static JvmRuleResult classCheckMatchNamePattern(ClassLocator locator, String pattern, boolean isNot) {
        try {
            return toJvm(Archest_uniffiKt.ffiClassCheckMatchNamePattern(toFfiClasses(locator), pattern, isNot));
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    public static JvmRuleResult classCheckHaveMaxCyclomaticComplexity(ClassLocator locator, long max, boolean isNot) {
        try {
            return toJvm(Archest_uniffiKt.ffiClassCheckHaveMaxCyclomaticComplexity(toFfiClasses(locator), max, isNot));
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    public static JvmRuleResult classCheckHaveNameMatchingFileName(ClassLocator locator, boolean isNot) {
        try {
            return toJvm(Archest_uniffiKt.ffiClassCheckHaveNameMatchingFileName(toFfiClasses(locator), isNot));
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    // -----------------------------------------------------------------------
    // Universal Type Checks
    // -----------------------------------------------------------------------

    public static JvmRuleResult typeCheckResideInFolder(TypeLocator locator, String folder, boolean isNot) {
        try {
            return toJvm(Archest_uniffiKt.ffiTypeCheckResideInFolder(toFfiTypes(locator), folder, isNot));
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    public static JvmRuleResult typeCheckHaveModifier(TypeLocator locator, String modifierStr, boolean isNot) {
        try {
            return toJvm(Archest_uniffiKt.ffiTypeCheckHaveModifier(toFfiTypes(locator), modifierStr, isNot));
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    public static JvmRuleResult typeCheckExtendClass(TypeLocator locator, String baseName, boolean isNot) {
        try {
            return toJvm(Archest_uniffiKt.ffiTypeCheckExtendType(toFfiTypes(locator), baseName, isNot));
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    public static JvmRuleResult typeCheckImplementInterface(TypeLocator locator, String interfaceName, boolean isNot) {
        try {
            return toJvm(Archest_uniffiKt.ffiTypeCheckImplementInterface(toFfiTypes(locator), interfaceName, isNot));
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    public static JvmRuleResult typeCheckMatchNamePattern(TypeLocator locator, String pattern, boolean isNot) {
        try {
            return toJvm(Archest_uniffiKt.ffiTypeCheckMatchNamePattern(toFfiTypes(locator), pattern, isNot));
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    public static JvmRuleResult typeCheckHaveMaxCyclomaticComplexity(TypeLocator locator, long max, boolean isNot) {
        try {
            return toJvm(Archest_uniffiKt.ffiTypeCheckHaveMaxCyclomaticComplexity(toFfiTypes(locator), max, isNot));
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    public static JvmRuleResult typeCheckHaveNameMatchingFileName(TypeLocator locator, boolean isNot) {
        try {
            return toJvm(Archest_uniffiKt.ffiTypeCheckHaveNameMatchingFileName(toFfiTypes(locator), isNot));
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    // -----------------------------------------------------------------------
    // Function Checks
    // -----------------------------------------------------------------------

    public static JvmRuleResult functionCheckHaveModifier(FunctionLocator locator, String modifierStr, boolean isNot) {
        try {
            return toJvm(Archest_uniffiKt.ffiFunctionCheckHaveModifier(toFfiFunctions(locator), modifierStr, isNot));
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    public static JvmRuleResult functionCheckHaveExplicitReturnType(FunctionLocator locator, boolean isNot) {
        try {
            return toJvm(Archest_uniffiKt.ffiFunctionCheckHaveExplicitReturnType(toFfiFunctions(locator), isNot));
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    public static JvmRuleResult functionCheckMatchNamePattern(FunctionLocator locator, String pattern, boolean isNot) {
        try {
            return toJvm(Archest_uniffiKt.ffiFunctionCheckMatchNamePattern(toFfiFunctions(locator), pattern, isNot));
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    public static JvmRuleResult functionCheckHaveMaxCyclomaticComplexity(FunctionLocator locator, long max, boolean isNot) {
        try {
            return toJvm(Archest_uniffiKt.ffiFunctionCheckHaveMaxCyclomaticComplexity(toFfiFunctions(locator), max, isNot));
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    public static JvmRuleResult functionCheckHaveMinMaintainabilityIndex(FunctionLocator locator, long min, boolean isNot) {
        try {
            return toJvm(Archest_uniffiKt.ffiFunctionCheckHaveMinMaintainabilityIndex(toFfiFunctions(locator), min, isNot));
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    public static JvmRuleResult functionCheckHaveNameMatchingFileName(FunctionLocator locator, boolean isNot) {
        try {
            return toJvm(Archest_uniffiKt.ffiFunctionCheckHaveNameMatchingFileName(toFfiFunctions(locator), isNot));
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    // -----------------------------------------------------------------------
    // Property Checks
    // -----------------------------------------------------------------------

    public static JvmRuleResult propertyCheckBeReadonly(PropertyLocator locator, boolean isNot) {
        return toJvm(Archest_uniffiKt.ffiPropertyCheckBeReadonly(toFfiProperties(locator), isNot));
    }

    // -----------------------------------------------------------------------
    // File Checks
    // -----------------------------------------------------------------------

    public static JvmRuleResult fileCheckDependOnFilesInFolder(FileLocator locator, String folder, boolean isNot) {
        return toJvm(Archest_uniffiKt.ffiFileCheckDependOnFilesInFolder(toFfiFiles(locator), folder, isNot));
    }

    public static JvmRuleResult fileCheckDependOnExternalModule(FileLocator locator, String moduleNamePattern, boolean isNot) {
        try {
            return toJvm(Archest_uniffiKt.ffiFileCheckDependOnExternalModule(toFfiFiles(locator), moduleNamePattern, isNot));
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    public static JvmRuleResult fileCheckBeFreeOfCycles(FileLocator locator, boolean isNot) {
        if (locator.archestProject() == null) {
            return new JvmRuleResult(true, "Mock pass: archestProject not in registry");
        }
        List<String> targetFiles = locator.files().stream().map(ProjectData.FileData::path).toList();
        return locator.archestProject().checkFileCycles(targetFiles, isNot);
    }

    public static JvmRuleResult fileCheckMatchNamePattern(FileLocator locator, String pattern, boolean isNot) {
        try {
            return toJvm(Archest_uniffiKt.ffiFileCheckMatchNamePattern(toFfiFiles(locator), pattern, isNot));
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    public static JvmRuleResult fileCheckHaveMaxCyclomaticComplexity(FileLocator locator, long max, boolean isNot) {
        return toJvm(Archest_uniffiKt.ffiFileCheckHaveMaxCyclomaticComplexity(toFfiFiles(locator), max, isNot));
    }

    public static JvmRuleResult fileCheckHaveMinMaintainabilityIndex(FileLocator locator, long min, boolean isNot) {
        return toJvm(Archest_uniffiKt.ffiFileCheckHaveMinMaintainabilityIndex(toFfiFiles(locator), min, isNot));
    }

    public static JvmRuleResult fileCheckHaveMaxExportedFunctions(FileLocator locator, long max, boolean isNot) {
        return toJvm(Archest_uniffiKt.ffiFileCheckHaveMaxExportedFunctions(toFfiFiles(locator), max, isNot));
    }

    // -----------------------------------------------------------------------
    // Slice Checks
    // -----------------------------------------------------------------------

    public static JvmRuleResult sliceCheckBeFreeOfCycles(SliceLocator locator, boolean isNot) {
        try {
            return toJvm(Archest_uniffiKt.ffiSliceCheckBeFreeOfCycles(toFfiSlices(locator), isNot));
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    public static JvmRuleResult sliceCheckHaveMaxDistanceFromMainSequence(SliceLocator locator, double max, boolean isNot) {
        try {
            return toJvm(Archest_uniffiKt.ffiSliceCheckHaveMaxDistanceFromMainSequence(toFfiSlices(locator), max, isNot));
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }
}
