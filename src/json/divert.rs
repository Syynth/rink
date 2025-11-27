use serde::Deserialize;

use super::Path;

/// Additionally, a "c" property set to true indicates that the divert is
/// conditional, and should therefore pop a value off the evaluation stack to
/// determine whether the divert should actually happen.
#[derive(Debug, Clone, Deserialize, PartialEq, Hash)]
pub enum Divert {
    /// { "->": "path.to.target" }
    /// a standard divert to content at a particular path.
    Target { conditional: bool, path: Path },

    /// { "->": "variableTarget", "var": true }
    /// as above, except that var specifies that the target is the name of a
    /// variable containing a divert target value.
    Variable { conditional: bool, path: Path },

    /// { "f()": "path.to.func" }
    /// a function-call, which is defined as a divert that pushes an element to
    /// the callstack. Note that it doesn't necessarily correspond directly to
    /// an ink function, since choices use them internally too.
    Function { conditional: bool, path: Path },

    /// { "->t->": "path.tunnel" }
    /// a tunnel, which works similarly to a function call by pushing an
    /// element to the callstack. The only difference is that the callstack is
    /// aware of the type of element that was pushed, for error checking.
    Tunnel { conditional: bool, path: Path },

    /// { "x()": "externalFuncName", "exArgs": 5 }
    /// an external (game-side) function call, that optionally takes the specified number of arguments.
    ExternalFunction {
        conditional: bool,
        name: String,
        arg_count: u32,
    },
}
