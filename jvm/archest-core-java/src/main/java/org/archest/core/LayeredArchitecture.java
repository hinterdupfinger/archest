package org.archest.core;

import uniffi.archest_uniffi.ArchestFfiException;
import uniffi.archest_uniffi.Archest_uniffiKt;
import uniffi.archest_uniffi.FfiFileData;
import uniffi.archest_uniffi.FfiLayerConstraint;
import uniffi.archest_uniffi.FfiLayerDef;
import uniffi.archest_uniffi.FfiRuleResult;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

public class LayeredArchitecture {
    private final List<ProjectData.FileData> files;
    private final ProjectData projectData;
    private final Map<String, String> layers = new LinkedHashMap<>();
    private final List<FfiLayerConstraint> constraints = new ArrayList<>();

    public LayeredArchitecture(List<ProjectData.FileData> files, ProjectData projectData) {
        this.files = files;
        this.projectData = projectData;
    }

    public LayeredArchitecture layer(String name, String folderPattern) {
        layers.put(name, folderPattern);
        return this;
    }

    public WhereLayerBuilder whereLayer(String name) {
        if (!layers.containsKey(name)) {
            throw new IllegalArgumentException("Layer " + name + " is not defined");
        }
        return new WhereLayerBuilder(name);
    }

    public JvmRuleResult check() {
        List<FfiFileData> ffiFiles = files.stream().map(ProjectData.FileData::toFfi).toList();
        List<FfiLayerDef> ffiLayers = layers.entrySet().stream()
            .map(e -> new FfiLayerDef(e.getKey(), e.getValue()))
            .toList();
        try {
            FfiRuleResult res = Archest_uniffiKt.ffiCheckLayeredArchitectureOnFiles(ffiFiles, ffiLayers, constraints);
            return new JvmRuleResult(res.getPass(), res.getMessage());
        } catch (ArchestFfiException e) {
            throw new IllegalArgumentException(e.getMessage(), e);
        }
    }

    public Map<String, String> getLayers() {
        return layers;
    }

    public List<ProjectData.FileData> getFiles() {
        return files;
    }

    public ProjectData getProjectData() {
        return projectData;
    }

    public class WhereLayerBuilder {
        private final String targetLayer;

        public WhereLayerBuilder(String targetLayer) {
            this.targetLayer = targetLayer;
        }

        public LayeredArchitecture shouldNotBeAccessedByAnyLayer() {
            constraints.add(new FfiLayerConstraint(targetLayer, true, List.of()));
            return LayeredArchitecture.this;
        }

        public LayeredArchitecture shouldOnlyBeAccessedBy(String... allowedLayers) {
            constraints.add(new FfiLayerConstraint(targetLayer, false, Arrays.asList(allowedLayers)));
            return LayeredArchitecture.this;
        }
    }
}
