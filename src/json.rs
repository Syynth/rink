use serde::Deserialize;

mod choice_point;
mod container;
mod control_command;
mod divert;
mod element;
mod native_function;

pub use choice_point::*;
pub use container::*;
pub use control_command::*;
pub use divert::*;
pub use element::*;
pub use native_function::*;

/// Paths won't ever appear on their own in a Container, but are used by
/// various objects (for example, see Diverts) to reference content
/// within the hierarchy.
///
/// Paths are a dot-separated syntax:
///
/// path.to.target
///
/// Where each element of the path references a sub-object, drilling down into the hierarchy.
///
/// However, paths can have several element types between the dots:
///
///    Names - to reference particular knots, stitches, gathers and named choices. These specify a named content object within a Container.
///    Indices - integers that specify the index of a content object within the ordered array section of a Container.
///    Parent - Denoted with a ^. (Similar to using ".." in a file system.)
///
/// Relative paths lead with a dot rather than starting with a name or index.
///
/// Examples:
///
///    building.entrance.3.0 - the first element of a Container at the fourth element of a Container named entrance within a Container named building of the root Container.
///    .^.1 - the second element of the parent Container.
pub type Path = String;

pub type Variable = String;

/// ## Top Level
/// At the top level of the JSON file are two properties.
/// inkVersion is an integer that denotes the format version,
/// and root, which is the outer-most Container for the entire story.
///
/// Broadly speaking, the entire format is composed of Containers, and
/// individual sub-elements of the Story, within those Containers.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct InkJsonDocument {
    pub ink_version: u32,
    pub root: Container,
}

#[derive(Debug, Clone, PartialEq)]
pub enum InkValue {
    String(String),
    Integer(i64),
    Float(f64),
    DivertTarget(Path),
    VariablePointer(Variable),
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub enum VariableAssignment {
    /// { "VAR=": "money", "re": true }
    /// Pop a value from the evaluation stack, and assign it to the
    /// already-declared global variable money.
    GlobalAssignment { variable: String },

    /// { "temp=": "x" }
    /// Pop a value from the evaluation stack, and assign it to a newly
    /// declared temporary variable named x.
    TemporaryAssignment { variable: String, reassign: bool },
}

/// { "VAR?": "danger" }
/// Get an existing global or temporary variable named danger and push its
/// value to the evaluation stack.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct VariableReference {
    pub variable: String,
}

/// { "CNT?": "the_hall.light_switch" }
/// Obtain the read count of a particular named knot, stitch, choice or gather.
/// Note that this is implemented as a Variable Reference with particular flag
/// in the C# ink runtime.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct ReadCountReference {
    pub variable: String,
}
