package org.archest.core;

import java.util.List;

public record TypeLocator(
    List<TypeLocatorItem> types,
    ProjectData projectData
) {}
