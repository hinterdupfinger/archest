export function serializePattern(pattern: string | RegExp): {
  source: string;
  display: string;
} {
  if (typeof pattern === 'string') {
    return { source: pattern, display: pattern };
  }
  return { source: pattern.source, display: pattern.toString() };
}
