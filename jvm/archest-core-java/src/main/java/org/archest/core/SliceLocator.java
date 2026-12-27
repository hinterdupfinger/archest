package org.archest.core;

import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.regex.Pattern;

public record SliceLocator(
    String rawPattern,
    Pattern slicePattern,
    Set<String> sliceIds,
    Map<String, List<ProjectData.FileData>> sliceFiles,
    ProjectData projectData
) {
    public SliceLocator(
        Pattern slicePattern,
        Set<String> sliceIds,
        Map<String, List<ProjectData.FileData>> sliceFiles,
        ProjectData projectData
    ) {
        this("*", slicePattern, sliceIds, sliceFiles, projectData);
    }
}
