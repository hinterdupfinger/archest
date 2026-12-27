//! Architectural rules operating on located `FieldDecl`s.

use archest_ir::RuleReport;

use crate::locators::LocatedField;

pub fn check_be_readonly(items: &[LocatedField<'_>], is_not: bool) -> RuleReport {
  let mut violations = Vec::new();
  for item in items {
    let name = if item.decl.name.is_empty() {
      "Anonymous Property"
    } else {
      item.decl.name.as_str()
    };
    let is_ro = item.decl.is_readonly;

    if is_not && is_ro {
      violations.push(format!("Property {name} is readonly, but it shouldn't be."));
    } else if !is_not && !is_ro {
      violations.push(format!(
        "Property {name} is not readonly, but it should be."
      ));
    }
  }

  RuleReport {
    pass: violations.is_empty(),
    message: violations.join("\n"),
  }
}
