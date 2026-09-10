use crate::{
    config::Policy,
    engine::{human_age, Violation},
};
use anyhow::Result;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Serialize)]
pub struct JsonReport<'a> {
    pub violation_count: usize,
    pub violations: &'a [Violation],
}

pub fn print_json(violations: &[Violation]) -> Result<()> {
    let report = JsonReport {
        violation_count: violations.len(),
        violations,
    };
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}

pub fn print_human(policies: &[Policy], violations: &[Violation]) {
    if violations.is_empty() {
        println!("No retention violations found.");
        return;
    }

    let mut grouped: BTreeMap<&str, Vec<&Violation>> = BTreeMap::new();
    for v in violations {
        grouped.entry(&v.policy).or_default().push(v);
    }

    println!("Retention violations\n");
    for policy in policies {
        let Some(items) = grouped.get(policy.name.as_str()) else {
            continue;
        };
        println!("{} ({})", policy.name, policy.path.display());
        for v in items {
            let rel = v.path.strip_prefix(&policy.path).unwrap_or(&v.path);
            println!("  {:>12}  {}", human_age(v.age_seconds), rel.display());
        }
        println!();
    }
    println!("{} file(s) violate retention policy.", violations.len());
}
