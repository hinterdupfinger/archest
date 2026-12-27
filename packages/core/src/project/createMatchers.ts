import { classCheckExtendClass } from '../classes/classCheckExtendClass';
import { classCheckHaveMaxCyclomaticComplexity } from '../classes/classCheckHaveMaxCyclomaticComplexity';
import { classCheckHaveModifier } from '../classes/classCheckHaveModifier';
import { classCheckHaveNameMatchingFileName } from '../classes/classCheckHaveNameMatchingFileName';
import { classCheckImplementInterface } from '../classes/classCheckImplementInterface';
import { classCheckMatchNamePattern } from '../classes/classCheckMatchNamePattern';
import { classCheckResideInFolder } from '../classes/classCheckResideInFolder';
import { typeCheckExtendClass } from '../declarations/typeCheckExtendClass';
import { typeCheckHaveMaxCyclomaticComplexity } from '../declarations/typeCheckHaveMaxCyclomaticComplexity';
import { typeCheckHaveModifier } from '../declarations/typeCheckHaveModifier';
import { typeCheckHaveNameMatchingFileName } from '../declarations/typeCheckHaveNameMatchingFileName';
import { typeCheckImplementInterface } from '../declarations/typeCheckImplementInterface';
import { typeCheckMatchNamePattern } from '../declarations/typeCheckMatchNamePattern';
import { typeCheckResideInFolder } from '../declarations/typeCheckResideInFolder';
import { fileCheckBeFreeOfCycles } from '../files/fileCheckBeFreeOfCycles';
import { fileCheckDependOnExternalModule } from '../files/fileCheckDependOnExternalModule';
import { fileCheckDependOnFilesInFolder } from '../files/fileCheckDependOnFilesInFolder';
import { fileCheckHaveMaxCyclomaticComplexity } from '../files/fileCheckHaveMaxCyclomaticComplexity';
import { fileCheckHaveMaxExportedFunctions } from '../files/fileCheckHaveMaxExportedFunctions';
import { fileCheckHaveMinMaintainabilityIndex } from '../files/fileCheckHaveMinMaintainabilityIndex';
import { fileCheckMatchNamePattern } from '../files/fileCheckMatchNamePattern';
import { functionCheckHaveExplicitReturnType } from '../functions/functionCheckHaveExplicitReturnType';
import { functionCheckHaveMaxCyclomaticComplexity } from '../functions/functionCheckHaveMaxCyclomaticComplexity';
import { functionCheckHaveMinMaintainabilityIndex } from '../functions/functionCheckHaveMinMaintainabilityIndex';
import { functionCheckHaveModifier } from '../functions/functionCheckHaveModifier';
import { functionCheckHaveNameMatchingFileName } from '../functions/functionCheckHaveNameMatchingFileName';
import { functionCheckMatchNamePattern } from '../functions/functionCheckMatchNamePattern';
import { checkLayeredArchitecture } from '../layers/checkLayeredArchitecture';
import { propertyCheckBeReadonly } from '../properties/propertyCheckBeReadonly';
import { sliceCheckBeFreeOfCycles } from '../slices/sliceCheckBeFreeOfCycles';
import { sliceCheckHaveMaxDistanceFromMainSequence } from '../slices/sliceCheckHaveMaxDistanceFromMainSequence';
import type {
  CustomMatcherMap,
  LocatorData,
  MatcherContext,
  RuleResult,
} from '../types';

export function createMatchers(): CustomMatcherMap {
  const formatOutcome = (
    ctx: MatcherContext,
    outcome: RuleResult,
  ): RuleResult => ({
    pass: ctx.isNot ? !outcome.pass : outcome.pass,
    message: outcome.message,
  });

  return {
    // biome-ignore lint/suspicious/noExplicitAny: Matcher dispatch signature
    toPass(received: any) {
      const outcome: RuleResult =
        received?.data && received.data.type === 'LayeredArchitecture'
          ? checkLayeredArchitecture(received.data)
          : (received as RuleResult);

      return {
        pass: this.isNot ? !outcome.pass : outcome.pass,
        message: outcome.pass
          ? () => 'Expected rule not to pass'
          : () => outcome.message(),
      };
    },

    toResideInFolder(received: LocatorData, folder: string) {
      if (received.type === 'ClassLocator') {
        return formatOutcome(
          this,
          classCheckResideInFolder(received, folder, !!this.isNot),
        );
      }
      if (received.type === 'TypeLocator') {
        return formatOutcome(
          this,
          typeCheckResideInFolder(received, folder, !!this.isNot),
        );
      }
      throw new Error(
        `toResideInFolder matcher does not support ${received.type}`,
      );
    },

    toHaveModifier(received: LocatorData, modifier: string) {
      if (received.type === 'ClassLocator') {
        return formatOutcome(
          this,
          classCheckHaveModifier(received, modifier, !!this.isNot),
        );
      }
      if (received.type === 'TypeLocator') {
        return formatOutcome(
          this,
          typeCheckHaveModifier(received, modifier, !!this.isNot),
        );
      }
      if (received.type === 'FunctionLocator') {
        return formatOutcome(
          this,
          functionCheckHaveModifier(received, modifier, !!this.isNot),
        );
      }
      throw new Error(
        `toHaveModifier matcher does not support ${received.type}`,
      );
    },

    toExtendClass(received: LocatorData, className: string) {
      if (received.type === 'ClassLocator') {
        return formatOutcome(
          this,
          classCheckExtendClass(received, className, !!this.isNot),
        );
      }
      if (received.type === 'TypeLocator') {
        return formatOutcome(
          this,
          typeCheckExtendClass(received, className, !!this.isNot),
        );
      }
      throw new Error(
        `toExtendClass matcher does not support ${received.type}`,
      );
    },

    toImplementInterface(received: LocatorData, interfaceName: string) {
      if (received.type === 'ClassLocator') {
        return formatOutcome(
          this,
          classCheckImplementInterface(received, interfaceName, !!this.isNot),
        );
      }
      if (received.type === 'TypeLocator') {
        return formatOutcome(
          this,
          typeCheckImplementInterface(received, interfaceName, !!this.isNot),
        );
      }
      throw new Error(
        `toImplementInterface matcher does not support ${received.type}`,
      );
    },

    toHaveExplicitReturnType(received: LocatorData) {
      if (received.type !== 'FunctionLocator') {
        throw new Error(
          `toHaveExplicitReturnType matcher does not support ${received.type}`,
        );
      }
      return formatOutcome(
        this,
        functionCheckHaveExplicitReturnType(received, !!this.isNot),
      );
    },

    toBeReadonly(received: LocatorData) {
      if (received.type !== 'PropertyLocator') {
        throw new Error(
          `toBeReadonly matcher does not support ${received.type}`,
        );
      }
      return formatOutcome(
        this,
        propertyCheckBeReadonly(received, !!this.isNot),
      );
    },

    toDependOnFilesInFolder(received: LocatorData, folder: string) {
      if (received.type !== 'FileLocator') {
        throw new Error(
          `toDependOnFilesInFolder matcher does not support ${received.type}`,
        );
      }
      return formatOutcome(
        this,
        fileCheckDependOnFilesInFolder(received, folder, !!this.isNot),
      );
    },

    toDependOnExternalModule(
      received: LocatorData,
      moduleName: string | RegExp,
    ) {
      if (received.type !== 'FileLocator') {
        throw new Error(
          `toDependOnExternalModule matcher does not support ${received.type}`,
        );
      }
      return formatOutcome(
        this,
        fileCheckDependOnExternalModule(received, moduleName, !!this.isNot),
      );
    },

    toBeFreeOfCycles(received: LocatorData) {
      if (received.type === 'FileLocator') {
        return formatOutcome(
          this,
          fileCheckBeFreeOfCycles(received, !!this.isNot),
        );
      }
      if (received.type === 'SliceLocator') {
        return formatOutcome(
          this,
          sliceCheckBeFreeOfCycles(received, !!this.isNot),
        );
      }
      throw new Error(
        `toBeFreeOfCycles matcher does not support ${received.type}`,
      );
    },

    toMatchNamePattern(received: LocatorData, pattern: string | RegExp) {
      if (received.type === 'FileLocator') {
        return formatOutcome(
          this,
          fileCheckMatchNamePattern(received, pattern, !!this.isNot),
        );
      }
      if (received.type === 'ClassLocator') {
        return formatOutcome(
          this,
          classCheckMatchNamePattern(received, pattern, !!this.isNot),
        );
      }
      if (received.type === 'TypeLocator') {
        return formatOutcome(
          this,
          typeCheckMatchNamePattern(received, pattern, !!this.isNot),
        );
      }
      if (received.type === 'FunctionLocator') {
        return formatOutcome(
          this,
          functionCheckMatchNamePattern(received, pattern, !!this.isNot),
        );
      }
      throw new Error(
        `toMatchNamePattern matcher does not support ${received.type}`,
      );
    },

    toHaveMaxCyclomaticComplexity(received: LocatorData, max: number) {
      if (received.type === 'FileLocator') {
        return formatOutcome(
          this,
          fileCheckHaveMaxCyclomaticComplexity(received, max, !!this.isNot),
        );
      }
      if (received.type === 'ClassLocator') {
        return formatOutcome(
          this,
          classCheckHaveMaxCyclomaticComplexity(received, max, !!this.isNot),
        );
      }
      if (received.type === 'TypeLocator') {
        return formatOutcome(
          this,
          typeCheckHaveMaxCyclomaticComplexity(received, max, !!this.isNot),
        );
      }
      if (received.type === 'FunctionLocator') {
        return formatOutcome(
          this,
          functionCheckHaveMaxCyclomaticComplexity(received, max, !!this.isNot),
        );
      }
      throw new Error(
        `toHaveMaxCyclomaticComplexity matcher does not support ${received.type}`,
      );
    },

    toHaveMinMaintainabilityIndex(received: LocatorData, min: number) {
      if (received.type === 'FileLocator') {
        return formatOutcome(
          this,
          fileCheckHaveMinMaintainabilityIndex(received, min, !!this.isNot),
        );
      }
      if (received.type === 'FunctionLocator') {
        return formatOutcome(
          this,
          functionCheckHaveMinMaintainabilityIndex(received, min, !!this.isNot),
        );
      }
      throw new Error(
        `toHaveMinMaintainabilityIndex matcher does not support ${received.type}`,
      );
    },

    toHaveMaxDistanceFromMainSequence(received: LocatorData, max: number) {
      if (received.type !== 'SliceLocator') {
        throw new Error(
          `toHaveMaxDistanceFromMainSequence matcher does not support ${received.type}`,
        );
      }
      return formatOutcome(
        this,
        sliceCheckHaveMaxDistanceFromMainSequence(received, max, !!this.isNot),
      );
    },

    toHaveNameMatchingFileName(received: LocatorData) {
      if (received.type === 'FunctionLocator') {
        return formatOutcome(
          this,
          functionCheckHaveNameMatchingFileName(received, !!this.isNot),
        );
      }
      if (received.type === 'ClassLocator') {
        return formatOutcome(
          this,
          classCheckHaveNameMatchingFileName(received, !!this.isNot),
        );
      }
      if (received.type === 'TypeLocator') {
        return formatOutcome(
          this,
          typeCheckHaveNameMatchingFileName(received, !!this.isNot),
        );
      }
      throw new Error(
        `toHaveNameMatchingFileName matcher does not support ${received.type}`,
      );
    },

    toHaveMaxExportedFunctions(received: LocatorData, max: number) {
      if (received.type !== 'FileLocator') {
        throw new Error(
          `toHaveMaxExportedFunctions matcher does not support ${received.type}`,
        );
      }
      return formatOutcome(
        this,
        fileCheckHaveMaxExportedFunctions(received, max, !!this.isNot),
      );
    },
  };
}
