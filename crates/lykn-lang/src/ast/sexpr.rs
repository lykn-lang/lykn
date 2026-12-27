use crate::reader::source_loc::Span;
use std::num::NonZeroU64;

/// Name-resolution tag carried *in* an atom (DD-61 §A1, "resolve once").
///
/// Set by the resolver pass (slice06) after expansion; the reader always
/// yields [`NameRes::Unresolved`]. It travels through clones **by value** — no
/// node-identity fragility (the arc10 mark-propagation lesson, solved
/// structurally). Ordinary tags route dispatch via [`SExpr::as_form_head`].
/// Intrinsic tags also identify references for checked composition lowering.
///
/// `#[non_exhaustive]` so an out-of-crate `match` cannot forget a future
/// variant — a resolution-unaware consumer is forced through the wildcard,
/// which is the fall-through-to-call path (§A6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum NameRes {
    /// Not yet resolved (the reader's output; a name whose meaning is a
    /// macro/form/kernel head until proven bound).
    #[default]
    Unresolved,
    /// A binding **definition** site — the introducing occurrence of a name
    /// (a `bind`/param/loop/pattern/… position). Never dispatches.
    BindingDef,
    /// A **reference** to a lexical binding in scope — a call/use of the bound
    /// name. Dispatch sites treat it as a plain call, never a macro/form.
    BindingRef,
    /// Reference to the compiler-provided bind operation.
    IntrinsicBind,
    /// Reference to the compiler-provided Kleisli composition operation.
    IntrinsicKleisli,
    /// Reference to the compiler-provided forward composition operation.
    IntrinsicForward,
}

/// The payload of an [`SExpr::Atom`] — its name, source span, and resolution
/// tag. **The fields are private to `ast::sexpr`** (DD-61 §A6 by-construction,
/// arc13/slice09): outside this module there is no destructure path to the raw
/// name — the accessors ([`SExpr::as_atom`], [`SExpr::as_form_head`],
/// [`SExpr::span`], [`SExpr::name_res`], [`SExpr::atom_parts`]) are the only
/// door, and `as_form_head` is the only dispatch-purpose one. Construct via
/// [`SExpr::atom`]; retag via [`SExpr::with_name_res`].
#[derive(Debug, Clone)]
pub struct AtomData {
    value: String,
    span: Span,
    /// Resolution tag (DD-61 §A1). Reader → [`NameRes::Unresolved`].
    binding: NameRes,
    intrinsic: Option<IntrinsicId>,
    /// Private compiler-owned result destination identity. Clones retain it;
    /// ordinary reader/source constructors always leave it absent.
    completion_value: Option<CompletionValueId>,
    /// Private marker for a saved callee occurrence awaiting whole-unit host
    /// invocation materialization.
    host_invocation: bool,
    /// Compiler-owned reference to one finite host value. Ordinary source
    /// constructors never set this metadata.
    host_reference: Option<HostReference>,
    /// Preserves that this atom was produced by lowering a `kernel:` escape.
    /// It affects compiler analysis roles only and is ignored by transport.
    kernel_escape: bool,
    /// Distinguishes semantic undefined values synthesized by the emitter from
    /// an explicit Source identifier with the same spelling.
    compiler_undefined: bool,
    /// Per-unit identity assigned to an authenticated qualified-pattern head
    /// after macro expansion. Clones preserve the occurrence through nested
    /// classification and emission.
    qualified_pattern: Option<QualifiedPatternId>,
    /// Per-unit identity assigned to a qualified call head after expansion.
    /// Clones preserve the exact call occurrence for lexical owner resolution.
    qualified_call: Option<QualifiedCallId>,
}

/// Unit-local identity of one resolved intrinsic reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct IntrinsicId(NonZeroU64);

impl IntrinsicId {
    pub(crate) fn new(value: u64) -> Self {
        Self(
            NonZeroU64::new(value.checked_add(1).expect("intrinsic ID overflow"))
                .expect("intrinsic IDs start at zero"),
        )
    }
}

/// Identity for one qualified pattern occurrence in one expanded source unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct QualifiedPatternId(NonZeroU64);

impl QualifiedPatternId {
    pub(crate) fn new(value: u64) -> Self {
        Self(
            NonZeroU64::new(value.checked_add(1).expect("qualified pattern ID overflow"))
                .expect("qualified pattern IDs start at zero"),
        )
    }

    pub(crate) fn value(self) -> u64 {
        self.0.get() - 1
    }
}

/// Identity for one qualified value or constructor-call head in expanded Source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct QualifiedCallId(NonZeroU64);

impl QualifiedCallId {
    pub(crate) fn new(value: u64) -> Self {
        Self(
            NonZeroU64::new(value.checked_add(1).expect("qualified call ID overflow"))
                .expect("qualified call IDs start at zero"),
        )
    }

    pub(crate) fn value(self) -> u64 {
        self.0.get() - 1
    }
}

/// Identity for one expanded Source type annotation occurrence.
/// Identity assigned to one annotation in expanded Source.
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AnnotationOccurrenceId(u64);

impl AnnotationOccurrenceId {
    pub(crate) fn new(value: u64) -> Self {
        Self(value)
    }

    pub(crate) fn value(self) -> u64 {
        self.0
    }
}

/// A compiler-owned host value used by generated guards and errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum HostReference {
    Symbol,
    SymbolFor,
    ObjectFreeze,
    ObjectDefineProperties,
    NumberIsNaN,
    ArrayIsArray,
    Promise,
    TypeError,
    Error,
}

impl HostReference {
    pub(crate) fn root(self) -> &'static str {
        match self {
            Self::Symbol | Self::SymbolFor => "Symbol",
            Self::ObjectFreeze | Self::ObjectDefineProperties => "Object",
            Self::NumberIsNaN => "Number",
            Self::ArrayIsArray => "Array",
            Self::Promise => "Promise",
            Self::TypeError => "TypeError",
            Self::Error => "Error",
        }
    }

    pub(crate) fn member(self) -> Option<&'static str> {
        match self {
            Self::SymbolFor => Some("for"),
            Self::ObjectFreeze => Some("freeze"),
            Self::ObjectDefineProperties => Some("defineProperties"),
            Self::NumberIsNaN => Some("isNaN"),
            Self::ArrayIsArray => Some("isArray"),
            Self::Symbol | Self::Promise | Self::TypeError | Self::Error => None,
        }
    }

    pub(crate) fn alias_stem(self) -> &'static str {
        match self {
            Self::Symbol => "Symbol",
            Self::SymbolFor => "SymbolFor",
            Self::ObjectFreeze => "ObjectFreeze",
            Self::ObjectDefineProperties => "ObjectDefineProperties",
            Self::NumberIsNaN => "NumberIsNaN",
            Self::ArrayIsArray => "ArrayIsArray",
            Self::Promise => "Promise",
            Self::TypeError => "TypeError",
            Self::Error => "Error",
        }
    }
}

/// Identity for one private direct-bind result destination.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct CompletionValueId(u64);

impl CompletionValueId {
    pub(crate) fn new(value: u64) -> Self {
        Self(value)
    }
}

/// `SExpr` derives no `PartialEq` — the `binding` tag is dispatch metadata, not
/// structural identity, so equality is **tag-insensitive** (a manual impl
/// below). This keeps every pre-existing `SExpr` comparison stable across the
/// resolver pass (tension #2, decided at scoping; see the slice06 closing
/// report). List reader origin is also ignored by equality. Other fields
/// (including `span`) compare exactly as the former derive did.
#[derive(Debug, Clone)]
pub enum SExpr {
    /// A bare name; payload private (see [`AtomData`]).
    Atom(AtomData),
    Keyword {
        value: String,
        span: Span,
        annotation_occurrence: Option<AnnotationOccurrenceId>,
    },
    String {
        value: String,
        span: Span,
    },
    Number {
        value: f64,
        span: Span,
    },
    Bool {
        value: bool,
        span: Span,
    },
    Null {
        span: Span,
    },
    List {
        values: Vec<SExpr>,
        span: Span,
        /// Reader sugar on this container, retained through syntax rewrites and
        /// macro transport. Fresh lists use `None`. This metadata is ignored
        /// by structural equality and does not appear in emitted user values.
        origin: Option<ReaderOrigin>,
    },
    Cons {
        car: Box<SExpr>,
        cdr: Box<SExpr>,
        span: Span,
    },
}

/// Reader shorthand on a list container. Freshly constructed syntax is unmarked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReaderOrigin {
    Array,
    Object,
    Quote,
    Quasiquote,
    Unquote,
    UnquoteSplicing,
}

impl ReaderOrigin {
    pub fn wire_name(self) -> &'static str {
        match self {
            Self::Array => "array",
            Self::Object => "object",
            Self::Quote => "quote",
            Self::Quasiquote => "quasiquote",
            Self::Unquote => "unquote",
            Self::UnquoteSplicing => "unquote-splicing",
        }
    }

    pub fn from_wire(name: &str) -> Option<Self> {
        match name {
            "array" => Some(Self::Array),
            "object" => Some(Self::Object),
            "quote" => Some(Self::Quote),
            "quasiquote" => Some(Self::Quasiquote),
            "unquote" => Some(Self::Unquote),
            "unquote-splicing" => Some(Self::UnquoteSplicing),
            _ => None,
        }
    }
}

/// Tag-insensitive structural equality (tension #2, decided at scoping). The
/// `binding` tag is dispatch metadata, not identity — ignoring it keeps every
/// existing `SExpr` comparison (tests, cache keys, macro fixed-point checks)
/// stable whether or not the resolver has run. The private completion-value
/// identity is also metadata; source name and span remain structural identity.
impl PartialEq for SExpr {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            // Metadata-insensitive: compare value + span, skip both private tags.
            (SExpr::Atom(a), SExpr::Atom(b)) => a.value == b.value && a.span == b.span,
            (
                SExpr::Keyword {
                    value: a, span: sa, ..
                },
                SExpr::Keyword {
                    value: b, span: sb, ..
                },
            ) => a == b && sa == sb,
            (SExpr::String { value: a, span: sa }, SExpr::String { value: b, span: sb }) => {
                a == b && sa == sb
            }
            (SExpr::Number { value: a, span: sa }, SExpr::Number { value: b, span: sb }) => {
                a == b && sa == sb
            }
            (SExpr::Bool { value: a, span: sa }, SExpr::Bool { value: b, span: sb }) => {
                a == b && sa == sb
            }
            (SExpr::Null { span: sa }, SExpr::Null { span: sb }) => sa == sb,
            (
                SExpr::List {
                    values: a,
                    span: sa,
                    ..
                },
                SExpr::List {
                    values: b,
                    span: sb,
                    ..
                },
            ) => a == b && sa == sb,
            (
                SExpr::Cons {
                    car: ca,
                    cdr: da,
                    span: sa,
                },
                SExpr::Cons {
                    car: cb,
                    cdr: db,
                    span: sb,
                },
            ) => ca == cb && da == db && sa == sb,
            _ => false,
        }
    }
}

impl std::fmt::Display for SExpr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SExpr::Atom(a) => write!(f, "{}", a.value),
            SExpr::String { value, .. } => write!(f, "\"{value}\""),
            SExpr::Number { value, .. } => write!(f, "{value}"),
            SExpr::Bool { value, .. } => write!(f, "{value}"),
            SExpr::Keyword { value, .. } => write!(f, ":{value}"),
            SExpr::Null { .. } => write!(f, "null"),
            SExpr::List {
                values,
                origin: Some(origin),
                ..
            } if values.len() >= 2
                || (!values.is_empty()
                    && matches!(origin, ReaderOrigin::Array | ReaderOrigin::Object)) =>
            {
                let prefix = match origin {
                    ReaderOrigin::Array => "#a",
                    ReaderOrigin::Object => "#o",
                    ReaderOrigin::Quote => "'",
                    ReaderOrigin::Quasiquote => "`",
                    ReaderOrigin::Unquote => ",",
                    ReaderOrigin::UnquoteSplicing => ",@",
                };
                write!(f, "{prefix}")?;
                if matches!(origin, ReaderOrigin::Array | ReaderOrigin::Object) {
                    write!(f, "(")?;
                    for (index, value) in values[1..].iter().enumerate() {
                        if index > 0 {
                            write!(f, " ")?;
                        }
                        write!(f, "{value}")?;
                    }
                    write!(f, ")")
                } else {
                    write!(f, "{}", values[1])
                }
            }
            SExpr::List { values, .. } => {
                write!(f, "(")?;
                for (i, v) in values.iter().enumerate() {
                    if i > 0 {
                        write!(f, " ")?;
                    }
                    write!(f, "{v}")?;
                }
                write!(f, ")")
            }
            SExpr::Cons { car, cdr, .. } => write!(f, "({car} . {cdr})"),
        }
    }
}

impl SExpr {
    /// Construct an ordinary, unmarked keyword with its source span.
    pub fn keyword(value: impl Into<String>, span: Span) -> Self {
        SExpr::Keyword {
            value: value.into(),
            span,
            annotation_occurrence: None,
        }
    }

    /// Construct an ordinary unresolved source atom — the §A4 invariant point:
    /// reader-created atoms enter as [`NameRes::Unresolved`] and unmarked. The
    /// resolver pass may tag them; only private compiler constructors can add
    /// metadata now that [`AtomData`]'s fields are private (arc13/slice09).
    pub fn atom(value: impl Into<String>, span: Span) -> Self {
        SExpr::Atom(AtomData {
            value: value.into(),
            span,
            binding: NameRes::Unresolved,
            intrinsic: None,
            completion_value: None,
            host_invocation: false,
            host_reference: None,
            kernel_escape: false,
            compiler_undefined: false,
            qualified_pattern: None,
            qualified_call: None,
        })
    }

    pub(crate) fn compiler_undefined(span: Span) -> Self {
        SExpr::Atom(AtomData {
            value: "undefined".to_owned(),
            span,
            binding: NameRes::Unresolved,
            intrinsic: None,
            completion_value: None,
            host_invocation: false,
            host_reference: None,
            kernel_escape: false,
            compiler_undefined: true,
            qualified_pattern: None,
            qualified_call: None,
        })
    }

    /// Construct a private compiler-owned result destination atom.
    pub(crate) fn completion_value_atom(id: CompletionValueId, span: Span) -> Self {
        SExpr::Atom(AtomData {
            value: String::new(),
            span,
            binding: NameRes::Unresolved,
            intrinsic: None,
            completion_value: Some(id),
            host_invocation: false,
            host_reference: None,
            kernel_escape: false,
            compiler_undefined: false,
            qualified_pattern: None,
            qualified_call: None,
        })
    }

    /// Construct a private atom representing one compiler-owned host value.
    pub(crate) fn host_reference_atom(reference: HostReference, span: Span) -> Self {
        SExpr::Atom(AtomData {
            value: String::new(),
            span,
            binding: NameRes::Unresolved,
            intrinsic: None,
            completion_value: None,
            host_invocation: false,
            host_reference: Some(reference),
            kernel_escape: false,
            compiler_undefined: false,
            qualified_pattern: None,
            qualified_call: None,
        })
    }

    pub(crate) fn is_compiler_undefined(&self) -> bool {
        matches!(self, SExpr::Atom(atom) if atom.compiler_undefined)
    }

    pub(crate) fn mark_kernel_escape(mut self) -> Self {
        if let SExpr::Atom(atom) = &mut self {
            atom.kernel_escape = true;
        }
        self
    }

    pub(crate) fn is_kernel_escape(&self) -> bool {
        matches!(self, SExpr::Atom(atom) if atom.kernel_escape)
    }

    pub(crate) fn mark_qualified_pattern(&mut self, id: QualifiedPatternId) {
        if let SExpr::Atom(atom) = self {
            atom.qualified_pattern = Some(id);
        }
    }

    pub(crate) fn qualified_pattern_id(&self) -> Option<QualifiedPatternId> {
        match self {
            SExpr::Atom(atom) => atom.qualified_pattern,
            _ => None,
        }
    }

    pub(crate) fn mark_qualified_call(&mut self, id: QualifiedCallId) {
        if let SExpr::Atom(atom) = self {
            atom.qualified_call = Some(id);
        }
    }

    pub(crate) fn qualified_call_id(&self) -> Option<QualifiedCallId> {
        match self {
            SExpr::Atom(atom) => atom.qualified_call,
            _ => None,
        }
    }

    pub(crate) fn host_reference(&self) -> Option<HostReference> {
        match self {
            SExpr::Atom(atom) => atom.host_reference,
            _ => None,
        }
    }

    pub(crate) fn finalize_host_reference(&mut self, value: String) -> bool {
        if let SExpr::Atom(atom) = self
            && atom.host_reference.take().is_some()
        {
            atom.value = value;
            true
        } else {
            false
        }
    }

    /// Return the private identity carried by a generated destination atom.
    pub(crate) fn completion_value_id(&self) -> Option<CompletionValueId> {
        match self {
            SExpr::Atom(atom) => atom.completion_value,
            _ => None,
        }
    }

    pub(crate) fn mark_host_invocation(&mut self) {
        if let SExpr::Atom(atom) = self {
            atom.host_invocation = true;
        }
    }

    pub(crate) fn is_host_invocation(&self) -> bool {
        matches!(self, SExpr::Atom(atom) if atom.host_invocation)
    }

    pub(crate) fn clear_host_invocation(&mut self) {
        if let SExpr::Atom(atom) = self {
            atom.host_invocation = false;
        }
    }

    /// Replace a private generated destination with its finalized emitted name.
    pub(crate) fn finalize_completion_value(&mut self, value: String) -> bool {
        if let SExpr::Atom(atom) = self
            && atom.completion_value.is_some()
        {
            atom.completion_value = None;
            atom.value = value;
            true
        } else {
            false
        }
    }

    /// The resolution tag on this node ([`NameRes::Unresolved`] for non-atoms).
    pub fn name_res(&self) -> NameRes {
        match self {
            SExpr::Atom(a) => a.binding,
            _ => NameRes::Unresolved,
        }
    }

    pub(crate) fn intrinsic_id(&self) -> Option<IntrinsicId> {
        match self {
            Self::Atom(atom) => atom.intrinsic,
            _ => None,
        }
    }

    pub(crate) fn mark_intrinsic(&mut self, next: &mut u64) {
        match self {
            Self::Atom(atom)
                if matches!(
                    atom.binding,
                    NameRes::IntrinsicBind | NameRes::IntrinsicKleisli | NameRes::IntrinsicForward
                ) =>
            {
                atom.intrinsic = Some(IntrinsicId::new(*next));
                *next = next.checked_add(1).expect("intrinsic ID overflow");
            }
            Self::List { values, .. } => {
                for value in values {
                    value.mark_intrinsic(next);
                }
            }
            Self::Cons { car, cdr, .. } => {
                car.mark_intrinsic(next);
                cdr.mark_intrinsic(next);
            }
            _ => {}
        }
    }

    /// Return `self` with its atom tag set to `res` (no-op on non-atoms). Used
    /// by the resolver pass to stamp def/ref tags.
    #[must_use]
    pub fn with_name_res(mut self, res: NameRes) -> Self {
        if let SExpr::Atom(a) = &mut self {
            a.binding = res;
        }
        self
    }

    pub(crate) fn rename_atom(&mut self, value: &str) -> bool {
        if let SExpr::Atom(atom) = self {
            atom.value.clear();
            atom.value.push_str(value);
            true
        } else {
            false
        }
    }

    pub fn span(&self) -> Span {
        match self {
            SExpr::Atom(a) => a.span,
            SExpr::Keyword { span, .. }
            | SExpr::String { span, .. }
            | SExpr::Number { span, .. }
            | SExpr::Bool { span, .. }
            | SExpr::Null { span }
            | SExpr::List { span, .. }
            | SExpr::Cons { span, .. } => *span,
        }
    }

    pub fn is_atom(&self) -> bool {
        matches!(self, SExpr::Atom(_))
    }

    pub fn is_keyword(&self) -> bool {
        matches!(self, SExpr::Keyword { .. })
    }

    pub fn is_list(&self) -> bool {
        matches!(self, SExpr::List { .. })
    }

    /// The raw atom name, **regardless of resolution** — for non-dispatch uses
    /// only (spans, rendering, argument reads, name slots). For *dispatch*
    /// (deciding whether a head is a macro/form/kernel head) use
    /// [`SExpr::as_form_head`], which honours the resolution tag.
    pub fn as_atom(&self) -> Option<&str> {
        match self {
            SExpr::Atom(a) => Some(&a.value),
            _ => None,
        }
    }

    /// The atom's name **and** span together — the multi-field companion to
    /// [`SExpr::as_atom`], for the (common) sites that read both. Reads through
    /// accessors rather than destructuring the payload, so it survives the
    /// atom-payload-privacy restructure (arc13). `None` for non-atoms.
    pub fn atom_parts(&self) -> Option<(&str, Span)> {
        match self {
            SExpr::Atom(a) => Some((&a.value, a.span)),
            _ => None,
        }
    }

    /// The head name **for dispatch purposes** (DD-61 §A6): `Some(name)` only
    /// for an [`NameRes::Unresolved`] atom; `None` for a resolved binding (def
    /// *or* ref) and for every non-atom. A dispatch site that gets `None` falls
    /// through to the plain-call path — the correct semantics for a lexically
    /// bound name, and structurally impossible to misdispatch.
    #[must_use]
    pub fn as_form_head(&self) -> Option<&str> {
        match self {
            // In-module destructure of the private payload is allowed.
            SExpr::Atom(AtomData {
                value,
                binding: NameRes::Unresolved,
                host_reference: None,
                ..
            }) => Some(value),
            _ => None,
        }
    }

    pub fn as_keyword(&self) -> Option<&str> {
        match self {
            SExpr::Keyword { value, .. } => Some(value),
            _ => None,
        }
    }

    pub(crate) fn annotation_occurrence_id(&self) -> Option<AnnotationOccurrenceId> {
        match self {
            SExpr::Keyword {
                annotation_occurrence,
                ..
            } => *annotation_occurrence,
            _ => None,
        }
    }

    pub(crate) fn mark_annotation_occurrence(&mut self, id: AnnotationOccurrenceId) {
        if let SExpr::Keyword {
            annotation_occurrence,
            ..
        } = self
        {
            *annotation_occurrence = Some(id);
        }
    }

    pub fn as_list(&self) -> Option<&[SExpr]> {
        match self {
            SExpr::List { values, .. } => Some(values),
            _ => None,
        }
    }

    /// A parenthesised or freshly constructed syntax group, excluding reader sugar.
    pub fn as_syntax_list(&self) -> Option<&[SExpr]> {
        match self {
            SExpr::List {
                values,
                origin: None,
                ..
            } => Some(values),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reader::source_loc::Span;

    fn s() -> Span {
        Span::default()
    }

    #[test]
    fn span_returns_correct_span_for_each_variant() {
        let span = Span::new(
            crate::reader::source_loc::SourceLoc { line: 1, column: 2 },
            crate::reader::source_loc::SourceLoc { line: 1, column: 5 },
        );

        assert_eq!(SExpr::atom("x", span).span(), span);
        assert_eq!(
            SExpr::Keyword {
                value: "k".into(),
                span,
                annotation_occurrence: None,
            }
            .span(),
            span
        );
        assert_eq!(
            SExpr::String {
                value: "s".into(),
                span
            }
            .span(),
            span
        );
        assert_eq!(SExpr::Number { value: 1.0, span }.span(), span);
        assert_eq!(SExpr::Bool { value: true, span }.span(), span);
        assert_eq!(SExpr::Null { span }.span(), span);
        assert_eq!(
            SExpr::List {
                origin: None,
                values: vec![],
                span
            }
            .span(),
            span
        );
        assert_eq!(
            SExpr::Cons {
                car: Box::new(SExpr::Null { span }),
                cdr: Box::new(SExpr::Null { span }),
                span,
            }
            .span(),
            span
        );
    }

    #[test]
    fn is_atom() {
        assert!(SExpr::atom("x", s()).is_atom());
        assert!(
            !SExpr::Number {
                value: 1.0,
                span: s()
            }
            .is_atom()
        );
        assert!(
            !SExpr::List {
                origin: None,
                values: vec![],
                span: s()
            }
            .is_atom()
        );
    }

    #[test]
    fn is_keyword() {
        assert!(
            SExpr::Keyword {
                value: "k".into(),
                span: s(),
                annotation_occurrence: None,
            }
            .is_keyword()
        );
        assert!(!SExpr::atom("x", s()).is_keyword());
    }

    #[test]
    fn is_list() {
        assert!(
            SExpr::List {
                origin: None,
                values: vec![],
                span: s()
            }
            .is_list()
        );
        assert!(!SExpr::atom("x", s()).is_list());
    }

    #[test]
    fn as_atom_some() {
        let expr = SExpr::atom("hello", s());
        assert_eq!(expr.as_atom(), Some("hello"));
    }

    #[test]
    fn as_atom_none() {
        let expr = SExpr::Number {
            value: 42.0,
            span: s(),
        };
        assert_eq!(expr.as_atom(), None);
    }

    #[test]
    fn atom_parts_some() {
        let span = Span::new(
            crate::reader::source_loc::SourceLoc { line: 2, column: 3 },
            crate::reader::source_loc::SourceLoc { line: 2, column: 8 },
        );
        let expr = SExpr::atom("hello", span);
        assert_eq!(expr.atom_parts(), Some(("hello", span)));
    }

    #[test]
    fn atom_parts_none() {
        assert_eq!(
            SExpr::Number {
                value: 1.0,
                span: s()
            }
            .atom_parts(),
            None
        );
        assert_eq!(
            SExpr::List {
                origin: None,
                values: vec![],
                span: s()
            }
            .atom_parts(),
            None
        );
    }

    #[test]
    fn as_keyword_some() {
        let expr = SExpr::Keyword {
            value: "name".into(),
            span: s(),
            annotation_occurrence: None,
        };
        assert_eq!(expr.as_keyword(), Some("name"));
    }

    #[test]
    fn as_keyword_none() {
        let expr = SExpr::atom("x", s());
        assert_eq!(expr.as_keyword(), None);
    }

    #[test]
    fn as_list_some() {
        let inner = vec![SExpr::atom("a", s())];
        let expr = SExpr::List {
            origin: None,
            values: inner,
            span: s(),
        };
        assert_eq!(expr.as_list().unwrap().len(), 1);
    }

    #[test]
    fn as_list_none() {
        let expr = SExpr::atom("x", s());
        assert_eq!(expr.as_list(), None);
    }

    #[test]
    fn as_list_empty() {
        let expr = SExpr::List {
            origin: None,
            values: vec![],
            span: s(),
        };
        assert_eq!(expr.as_list().unwrap().len(), 0);
    }
}
