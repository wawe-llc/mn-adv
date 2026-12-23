//! Engine-independent `.mnadv` declarative script parser and expression evaluator.
//!
//! Syntax overview:
//! - `; comment` — ignored line comment
//! - `# label` — jump target label
//! - `@command arg key:value flag! !disabled_flag` — command invocation
//! - `speaker: dialogue text` or plain narration line
//! - `{variable}` interpolation and basic assignment/boolean conditions

pub mod expression;
pub mod script;

pub use expression::{Value, Variables, eval_condition, interpolate, parse_assignment};
pub use script::{Command, Line, ParseError, Script, parse_script};
