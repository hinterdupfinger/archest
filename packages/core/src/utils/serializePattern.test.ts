import { describe, expect, it } from 'vitest';
import { serializePattern } from './serializePattern';

describe('serializePattern', () => {
  it('preserves string patterns verbatim', () => {
    expect(serializePattern('Service$')).toEqual({
      source: 'Service$',
      display: 'Service$',
    });
  });

  it('extracts regex source and formatted display string', () => {
    expect(serializePattern(/Service$/)).toEqual({
      source: 'Service$',
      display: '/Service$/',
    });
  });
});
