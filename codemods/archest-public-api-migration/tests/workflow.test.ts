import { describe, test } from 'node:test';
import { assertTree, fixtures, runWorkflow } from 'codemod/testing';

const workflow = new URL('../src/workflow.ts', import.meta.url);

describe('archest-public-api-migration', () => {
  for (const fixture of fixtures(new URL('./fixtures', import.meta.url))) {
    test(fixture.name, async () => {
      const run = await runWorkflow(workflow, {
        target: fixture.input,
        params: fixture.params,
      });
      assertTree(run, fixture.expected);
    });
  }
});
