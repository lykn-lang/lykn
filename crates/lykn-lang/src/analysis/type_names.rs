#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BuiltinDtsType {
    Number,
    String,
    Boolean,
    Function,
    Object,
    Array,
    Symbol,
    Bigint,
    Any,
    Void,
    Promise,
}

impl BuiltinDtsType {
    pub(crate) fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "number" => Self::Number,
            "string" => Self::String,
            "boolean" => Self::Boolean,
            "function" => Self::Function,
            "object" => Self::Object,
            "array" => Self::Array,
            "symbol" => Self::Symbol,
            "bigint" => Self::Bigint,
            "any" => Self::Any,
            "void" => Self::Void,
            "promise" => Self::Promise,
            _ => return None,
        })
    }

    pub(crate) fn as_typescript(self) -> &'static str {
        match self {
            Self::Number => "number",
            Self::String => "string",
            Self::Boolean => "boolean",
            Self::Function => "Function",
            Self::Object => "object",
            Self::Array => "unknown[]",
            Self::Symbol => "symbol",
            Self::Bigint => "bigint",
            Self::Any => "unknown",
            Self::Void => "void",
            Self::Promise => "Promise<unknown>",
        }
    }
}
