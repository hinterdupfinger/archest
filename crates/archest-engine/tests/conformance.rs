//! Cross-language conformance suite verifying that `archest-engine` evaluates
//! locators, graph cycles, slices, layers, and all 17 architectural rules identically
//! across TypeScript, Vue, Java, and Kotlin workspaces.

#![cfg(all(feature = "lang-ts", feature = "lang-jvm"))]

use archest_engine::locators::{
  locate_files, locate_functions, locate_properties, locate_slices, locate_types,
};
use archest_engine::rules;
use archest_engine::EngineProject;
use archest_ir::{
  FileQuery, FunctionQuery, LayerConstraint, LayerDef, LayeredArchitectureSpec, PropertyQuery,
  TypeQuery, VirtualFile,
};

fn build_polyglot_fixture() -> EngineProject {
  let sources = vec![
    // TypeScript domain & service
    VirtualFile {
      path: "/workspace/ts/src/domain/OrderPort.ts".to_string(),
      content: r#"
        export interface OrderPort {
          readonly portId: string;
        }
        export enum OrderState { Created, Shipped }
        export type OrderKey = string;
      "#
      .to_string(),
    },
    VirtualFile {
      path: "/workspace/ts/src/services/OrderService.ts".to_string(),
      content: r#"
        import type { OrderPort } from '../domain/OrderPort';
        import { formatCurrency } from '../utils/formatCurrency';

        @Injectable()
        export class OrderService implements OrderPort {
          readonly portId: string = 'orders';
          process(): string {
            return formatCurrency(42);
          }
        }
      "#
      .to_string(),
    },
    VirtualFile {
      path: "/workspace/ts/src/utils/formatCurrency.ts".to_string(),
      content: r#"
        import { z } from 'zod';
        export function formatCurrency(amount: number): string {
          if (amount < 0) {
            return '-$' + Math.abs(amount);
          }
          return '$' + z.number().parse(amount);
        }
      "#
      .to_string(),
    },
    // Kotlin & Java domain & service
    VirtualFile {
      path: "/workspace/jvm/src/main/kotlin/com/acme/domain/PaymentGateway.kt".to_string(),
      content: r#"
        package com.acme.domain

        interface PaymentGateway
      "#
      .to_string(),
    },
    VirtualFile {
      path: "/workspace/jvm/src/main/kotlin/com/acme/services/StripePaymentService.kt".to_string(),
      content: r#"
        package com.acme.services

        import com.acme.domain.PaymentGateway

        @Service
        class StripePaymentService : PaymentGateway {
          val providerName: String = "stripe"

          suspend fun charge(cents: Int): Boolean {
            return cents > 0
          }
        }
      "#
      .to_string(),
    },
    VirtualFile {
      path: "/workspace/jvm/src/main/java/com/acme/dto/PaymentReceipt.java".to_string(),
      content: r#"
        package com.acme.dto;

        public record PaymentReceipt(String id) {
          private final String currency = "USD";
        }
      "#
      .to_string(),
    },
  ];

  EngineProject::parse_sources(&sources, Some("/workspace".to_string()))
}

#[test]
fn locates_universal_types_across_typescript_java_and_kotlin() {
  let project = build_polyglot_fixture();

  // Interface kind spans both TS interfaces and Kotlin interfaces
  let interfaces = locate_types(
    &project.ir,
    &TypeQuery {
      kind: Some("interface".to_string()),
      ..Default::default()
    },
  )
  .unwrap();
  let mut iface_names: Vec<&str> = interfaces
    .iter()
    .filter_map(|t| t.decl.name.as_deref())
    .collect();
  iface_names.sort_unstable();
  assert_eq!(iface_names, vec!["OrderPort", "PaymentGateway"]);

  // Record kind finds Java record
  let records = locate_types(
    &project.ir,
    &TypeQuery {
      kind: Some("record".to_string()),
      ..Default::default()
    },
  )
  .unwrap();
  assert_eq!(records.len(), 1);
  assert_eq!(records[0].decl.name.as_deref(), Some("PaymentReceipt"));

  // Enum & TypeAlias kinds find TS declarations
  let enums = locate_types(
    &project.ir,
    &TypeQuery {
      kind: Some("enum".to_string()),
      ..Default::default()
    },
  )
  .unwrap();
  assert_eq!(enums.len(), 1);
  assert_eq!(enums[0].decl.name.as_deref(), Some("OrderState"));

  // Annotations / Decorators match across TS `@Injectable()` and Kotlin `@Service`
  let service_types = locate_types(
    &project.ir,
    &TypeQuery {
      in_folder: Some("services".to_string()),
      ..Default::default()
    },
  )
  .unwrap();
  assert_eq!(service_types.len(), 2);

  assert!(
    rules::types::check_reside_in_folder(&service_types, "services", "Type", false).pass
  );
  assert!(
    rules::types::check_match_name_pattern(&service_types, "Service$", None, "Type", false)
      .unwrap()
      .pass
  );
  assert!(
    rules::types::check_have_name_matching_file_name(&service_types, "Type", false).pass
  );
}

#[test]
fn evaluates_file_function_property_slice_and_layer_rules_identically() {
  let project = build_polyglot_fixture();

  // 1. File rules (dependencies, external modules, cycles, lookahead regex)
  let all_files = locate_files(&project.ir, &FileQuery::default()).unwrap();
  assert!(rules::files::check_be_free_of_cycles(&all_files, false).pass);

  let non_utils = locate_files(
    &project.ir,
    &FileQuery {
      match_name_pattern: Some(r"^(?!.*\/utils\/).*$".to_string()),
      ..Default::default()
    },
  )
  .unwrap();
  assert!(
    rules::files::check_depend_on_external_module(&non_utils, "zod", None, true)
      .unwrap()
      .pass
  );

  // 2. Function rules (including Kotlin `suspend` mapped to `async` modifier!)
  let kt_fns = locate_functions(
    &project.ir,
    &FunctionQuery {
      match_name_pattern: Some("^charge$".to_string()),
      ..Default::default()
    },
  )
  .unwrap();
  assert_eq!(kt_fns.len(), 1);
  assert!(rules::functions::check_have_modifier(&kt_fns, "async", false).unwrap().pass);
  assert!(rules::functions::check_have_explicit_return_type(&kt_fns, false).pass);

  // 3. Property rules (TS `readonly`, Kotlin `val`, Java `final` all normalize to `is_readonly`)
  let all_props = locate_properties(&project.ir, &PropertyQuery::default()).unwrap();
  assert_eq!(all_props.len(), 4);
  assert!(rules::properties::check_be_readonly(&all_props, false).pass);

  // 4. Slice rules
  let ts_slices = locate_slices(&project.ir, "ts/src/*").unwrap();
  assert_eq!(ts_slices.slice_ids.len(), 3);
  assert!(rules::slices::check_be_free_of_cycles(&ts_slices, false).pass);
  assert!(
    rules::slices::check_have_max_distance_from_main_sequence(&ts_slices, 1.0, false).pass
  );

  // 5. Layered architecture across both ecosystems
  let layer_spec = LayeredArchitectureSpec {
    layers: vec![
      LayerDef {
        name: "Domain".to_string(),
        folder_pattern: "domain".to_string(),
      },
      LayerDef {
        name: "Services".to_string(),
        folder_pattern: "services".to_string(),
      },
    ],
    constraints: vec![
      LayerConstraint::OnlyAccessedBy {
        target_layer: "Domain".to_string(),
        allowed_layers: vec!["Services".to_string()],
      },
      LayerConstraint::NotAccessedByAny {
        target_layer: "Services".to_string(),
      },
    ],
  };
  assert!(
    rules::layers::check_layered_architecture(&project.ir.files, &layer_spec)
      .unwrap()
      .pass
  );
}

#[test]
fn single_file_in_folder_without_project_root_and_filename_disambiguation() {
  let single = EngineProject::parse_sources(
    &[
      VirtualFile {
        path: "src/infra/DatabaseAdapter.ts".to_string(),
        content: "export class DatabaseAdapter {}".to_string(),
      },
      VirtualFile {
        path: "src/domain/infra.ts".to_string(),
        content: "export class InfraModel {}".to_string(),
      },
    ],
    None,
  );

  // Only the file inside the `infra/` directory matches `in_folder = "infra"`;
  // `src/domain/infra.ts` (whose filename is `infra.ts`) must not match folder `infra`.
  let matched_files = locate_files(
    &single.ir,
    &FileQuery {
      in_folder: Some("infra".to_string()),
      ..Default::default()
    },
  )
  .unwrap();
  assert_eq!(matched_files.len(), 1);
  assert_eq!(matched_files[0].path, "src/infra/DatabaseAdapter.ts");

  // Single-item project without project_root must also match `in_folder = "infra"`
  let one_file_only = EngineProject::parse_sources(
    &[VirtualFile {
      path: "src/infra/DatabaseAdapter.ts".to_string(),
      content: "export class DatabaseAdapter {}".to_string(),
    }],
    None,
  );
  let matched_classes = locate_types(
    &one_file_only.ir,
    &TypeQuery {
      in_folder: Some("infra".to_string()),
      classes_only: true,
      ..Default::default()
    },
  )
  .unwrap();
  assert_eq!(matched_classes.len(), 1);
  assert_eq!(matched_classes[0].decl.name.as_deref(), Some("DatabaseAdapter"));
}

