//! epher-core, the single source of truth for epher's logic.
//!
//! Compiles to both `wasm32-unknown-unknown` (web/PWA/desktop) and native targets
//! (CLI/TUI). Stays pure: no I/O, no threads; the one platform read is the
//! clock behind `now()` (ADR-0037). Numerics per ADR-0005.

pub mod astro;
pub mod graph;
pub mod graph_svg;
pub mod pane;
pub mod quat;
pub mod satellites;

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use bigdecimal::BigDecimal;
use num_bigint::BigInt;
use num_complex::Complex;
use num_rational::BigRational;
use num_traits::{ToPrimitive, Zero};
use quat::Quaternion;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// The shared session snapshot persisted in the store (ADR-0010
/// amendment): the environment's variable bindings, user assignments
/// and `ans`, saved by whichever interactive frontend ran last.
pub type ValueBindings = HashMap<String, Value>;

/// The result of evaluating an Expression, the project's single number
/// representation (ADR-0005). `Float` is the default fast path; the other
/// variants are opt-in exactness layers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Value {
    Float(f64),
    Rational(BigRational),
    Decimal(Decimal),
    Big(BigDecimal),
    Complex(Complex<f64>),
    /// A quaternion (ADR-0085): `w + xi + yj + zk`, Hamilton scalar
    /// first, from `quaternion(1, 2, 3, 4)` or the literal
    /// `1 + 2i + 3j + 4k`. Floats and complex values promote into
    /// quaternion arithmetic; a unit quaternion carries a rotation.
    Quaternion {
        w: f64,
        x: f64,
        y: f64,
        z: f64,
    },
    Bool(bool),
    /// A list of numbers, a data column (ADR-0044): `{1, 2, 3}`.
    /// Elements are floats; complex values are rejected with a type
    /// error at list construction.
    List(Vec<Value>),
    /// A matrix (ADR-0049): a rows × cols grid of floats, row-major,
    /// from the `[[1, 2], [3, 4]]` literal. Floats only, like lists.
    Matrix {
        rows: usize,
        cols: usize,
        data: Vec<f64>,
    },
    /// A quantity (ADR-0046): an SI value plus the seven base
    /// dimensions, and an optional display unit (the typed spelling
    /// with its SI factor) so the value can be shown back in the unit
    /// it was typed or converted to. `3.2 AU` stores 4.7871…e11 m with
    /// unit `("AU", 1.4959…e11)` and displays `3.2 AU`.
    Quantity {
        value: f64,
        dims: Dims,
        unit: Option<(String, f64)>,
    },
    /// A display string, produced by the base-conversion builtins
    /// (`bin`, `oct`, `hex`; ADR-0022), the solve statement, the
    /// regression and test/interval functions (ADR-0044), the stats
    /// builtins, and now written directly: string literals, `+`
    /// concatenation, `str`, and `print` (ADR-0054).
    Str(String),
}

impl Value {
    /// Wrap a plain number as the default `Float` variant.
    pub fn float(n: f64) -> Self {
        Value::Float(n)
    }
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Float(n) => write!(f, "{n}"),
            Value::Rational(r) => {
                if r.denom() == &num_bigint::BigInt::from(1) {
                    write!(f, "{}", r.numer())
                } else {
                    write!(f, "{}/{}", r.numer(), r.denom())
                }
            }
            Value::Decimal(d) => write!(f, "{d}"),
            Value::Big(b) => write!(f, "{b}"),
            Value::Complex(c) => write!(f, "{}", complex_display(*c)),
            Value::Quaternion { w, x, y, z } => {
                write!(f, "{}", quaternion_display(Quaternion::new(*w, *x, *y, *z)))
            }
            Value::Bool(b) => write!(f, "{b}"),
            Value::List(items) => write!(
                f,
                "{{{}}}",
                items
                    .iter()
                    .map(|v| format!("{v}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            // A quantity displays its SI value in its display unit
            // (ADR-0046), `3.2 AU`, `96.56064 km/hr`, `15 N`.
            Value::Quantity { value, dims, unit } => {
                write!(f, "{}", quantity_display(*value, *dims, unit.clone()))
            }
            Value::Matrix { rows, cols, data } => {
                let mut out = String::from("[");
                for r in 0..*rows {
                    if r > 0 {
                        out.push_str(", ");
                    }
                    out.push('[');
                    for c in 0..*cols {
                        if c > 0 {
                            out.push_str(", ");
                        }
                        out.push_str(&data[r * cols + c].to_string());
                    }
                    out.push(']');
                }
                out.push(']');
                write!(f, "{out}")
            }
            Value::Str(s) => write!(f, "{s}"),
        }
    }
}

/// The shortest clean `a+bi` spelling (ADR-0043): zero parts are
/// dropped (`3`, `i`, `-2i`), the unit imaginary keeps no coefficient
/// (`1+i` not `1+1i`), and the real sign separates the terms.
fn complex_display(c: Complex<f64>) -> String {
    let (re, im) = (c.re, c.im);
    if im == 0.0 {
        return auto_float(re);
    }
    let im_abs = im.abs();
    let im_part = if im_abs == 1.0 {
        "i".to_string()
    } else {
        format!("{}i", auto_float(im_abs))
    };
    if re == 0.0 {
        if im < 0.0 {
            format!("-{im_part}")
        } else {
            im_part
        }
    } else {
        let sign = if im < 0.0 { "-" } else { "+" };
        format!("{}{sign}{im_part}", auto_float(re))
    }
}

/// The shortest clean `a + bi + cj + dk` spelling (ADR-0085): zero
/// parts are dropped, the unit coefficients lose their `1`, the signs
/// separate the terms with spaces (the MATLAB/Octave house style), and
/// a pure real renders as a plain number (the ADR-0043 complex rule).
fn quaternion_display(q: Quaternion) -> String {
    let [w, x, y, z] = q.parts();
    if q.is_real() {
        return auto_float(w);
    }
    let mut out = if w == 0.0 {
        String::new()
    } else {
        auto_float(w)
    };
    for (part, unit) in [(x, "i"), (y, "j"), (z, "k")] {
        if part == 0.0 {
            continue;
        }
        let magnitude = part.abs();
        let term = if magnitude == 1.0 {
            unit.to_string()
        } else {
            format!("{}{unit}", auto_float(magnitude))
        };
        if out.is_empty() {
            if part < 0.0 {
                out.push('-');
            }
            out.push_str(&term);
        } else {
            out.push_str(if part < 0.0 { " - " } else { " + " });
            out.push_str(&term);
        }
    }
    out
}

/// Variable bindings available while evaluating an [`Expression`].
#[derive(Debug, Clone)]
pub struct Env {
    bindings: HashMap<String, Value>,
    /// User constants and functions, shared copy-on-write: a function
    /// call forks the environment (`new_child`), and the tables are
    /// read-only in the call, so children share one map instead of
    /// deep-cloning every function body per call (a scan step used to
    /// clone the whole function table per nested call). `Rc::make_mut`
    /// keeps definition sites exclusive: a `def` or `const` writes
    /// through a private copy, exactly the visibility a fresh clone
    /// had.
    constants: Rc<HashMap<String, Value>>,
    functions: Rc<HashMap<String, Function>>,
    /// The seeded generator state (ADR-0045): an `Rc` so child
    /// environments (user-function bodies) share the counter, draws
    /// inside a function advance the session's sequence. `Env::default()`
    /// pins one seed so `evaluate()` and the tests are deterministic;
    /// interactive sessions re-seed from the clock in `Session::new`.
    rng: Rc<Cell<u64>>,
    /// The bitwise word size in bits (ADR-0047): 8, 16, 32, or 64,
    /// shared through child envs like the generator, `bits(8)` in a
    /// script stays in force for its function calls.
    word_bits: Rc<Cell<u32>>,
    /// The names THIS environment defined (constants and functions via
    /// `set_constant`/`set_function`). The script-scope rule (ADR-0012
    /// amendment): a definition only conflicts with what its own
    /// environment defined; names inherited from the session library
    /// (shared definitions, store replay) are shadowed silently, the
    /// same way a `for` loop's variable shadows whatever it found
    /// (ADR-0063). A fresh child owns nothing.
    defined_here: HashSet<String>,
}

impl Default for Env {
    fn default() -> Self {
        Self {
            bindings: HashMap::new(),
            constants: Rc::new(HashMap::new()),
            functions: Rc::new(HashMap::new()),
            rng: Rc::new(Cell::new(0x9E37_79B9_7F4A_7C15)),
            word_bits: Rc::new(Cell::new(64)),
            defined_here: HashSet::new(),
        }
    }
}

/// The keys of a name table, sorted: the one shape behind every
/// name-listing accessor (ADR-0066).
fn sorted_keys<V>(map: &std::collections::HashMap<String, V>) -> Vec<String> {
    let mut names: Vec<String> = map.keys().cloned().collect();
    names.sort();
    names
}

impl Env {
    /// Look up a name.
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.bindings.get(name)
    }

    /// Bind a name to a value.
    pub fn set(&mut self, name: impl Into<String>, value: Value) {
        self.bindings.insert(name.into(), value);
    }

    /// Drop a name's binding (a scoped construct restoring the state it
    /// found; a `for` loop's variable leaves nothing behind).
    pub fn remove(&mut self, name: &str) {
        self.bindings.remove(name);
    }

    /// The session's variable bindings (user assignments plus `ans`), for
    /// the shared-store snapshot every interactive frontend persists
    /// (ADR-0010 amendment): CLI/REPL, TUI, and desktop GUI.
    pub fn bindings(&self) -> &HashMap<String, Value> {
        &self.bindings
    }

    /// Look up a user-defined constant (ADR-0012).
    pub fn constant(&self, name: &str) -> Option<&Value> {
        self.constants.get(name)
    }

    /// Define a user-defined constant. The guards (no redefinition, no
    /// taking a variable's name) live in the script runner, not here.
    pub fn set_constant(&mut self, name: impl Into<String>, value: Value) {
        let name = name.into();
        self.defined_here.insert(name.clone());
        Rc::make_mut(&mut self.constants).insert(name, value);
    }

    /// Whether this environment defined the name itself (as opposed to
    /// inheriting it from the session library): the script-scope rule's
    /// conflict boundary (ADR-0012 amendment).
    pub fn defines(&self, name: &str) -> bool {
        self.defined_here.contains(name)
    }

    /// Look up a user-defined function.
    /// Sorted variable names, for completion (ADR-0066).
    pub fn binding_names(&self) -> Vec<String> {
        sorted_keys(&self.bindings)
    }

    /// Sorted user-defined constant names (ADR-0066); builtins resolve
    /// elsewhere, so `pi` is not here.
    pub fn constant_names(&self) -> Vec<String> {
        sorted_keys(&self.constants)
    }

    /// Sorted user-defined function names (ADR-0066).
    pub fn function_names(&self) -> Vec<String> {
        sorted_keys(&self.functions)
    }

    /// A user-defined function's signature as spelled: `gem(a)`.
    pub fn function_signature(&self, name: &str) -> Option<String> {
        self.functions
            .get(name)
            .map(|f| format!("{}({})", name, f.params.join(", ")))
    }

    pub fn function(&self, name: &str) -> Option<&Function> {
        self.functions.get(name)
    }

    /// Define a user-defined function.
    pub fn set_function(&mut self, name: impl Into<String>, function: Function) {
        let name = name.into();
        self.defined_here.insert(name.clone());
        Rc::make_mut(&mut self.functions).insert(name, function);
    }

    /// A child environment for a function call: the function table and the
    /// constants are visible (so recursion works and constants act like the
    /// built-in `pi`); the caller's bindings are not.
    fn new_child(&self) -> Env {
        Env {
            bindings: HashMap::new(),
            constants: Rc::clone(&self.constants),
            functions: Rc::clone(&self.functions),
            rng: self.rng.clone(),
            word_bits: self.word_bits.clone(),
            defined_here: HashSet::new(),
        }
    }

    /// A child environment for plot sampling (ADR-0006): the session's
    /// bindings come along as a copy, so a graph over `amp = 3` draws
    /// the assignment's value, and the constants and functions are
    /// shared copy-on-write, so a moved constant (the sliders' drag)
    /// re-samples with its fresh value. The function-call child
    /// ([`Env::new_child`]) deliberately drops the caller's bindings;
    /// sampling is the one evaluator surface that must see the
    /// scratchpad, because the curve IS the session's mathematics: the
    /// web pane's re-sample env has always cloned the session for
    /// exactly its fresh bindings.
    fn sampling_child(&self) -> Env {
        Env {
            bindings: self.bindings.clone(),
            constants: Rc::clone(&self.constants),
            functions: Rc::clone(&self.functions),
            rng: Rc::new(Cell::new(self.rng.get())),
            word_bits: Rc::new(Cell::new(self.word_bits.get())),
            defined_here: HashSet::new(),
        }
    }

    /// A child environment for a script run (ADR-0012 amendment): the
    /// session's bindings come along as a copy (the interactive
    /// scratchpad, `ans` included, is readable and writable by the
    /// script and merges back when the scope ends), the constants and
    /// functions are shared copy-on-write (the script shadows inherited
    /// definitions without touching the session's tables), and the
    /// generator and word size are fresh copies seeded with the
    /// session's values, so `randseed` and `bits` inside a script are
    /// the script's own: re-running the same script reproduces its
    /// draws exactly, whatever ran before it.
    fn script_child(&self) -> Env {
        Env {
            bindings: self.bindings.clone(),
            constants: Rc::clone(&self.constants),
            functions: Rc::clone(&self.functions),
            rng: Rc::new(Cell::new(self.rng.get())),
            word_bits: Rc::new(Cell::new(self.word_bits.get())),
            defined_here: HashSet::new(),
        }
    }

    /// Replace the whole bindings table: the script-scope merge at the
    /// end of a run (ADR-0012 amendment). Variables, `ans` included,
    /// are the calculator's scratchpad and cross the boundary
    /// wholesale; definitions cross only by `share`.
    fn set_bindings(&mut self, bindings: HashMap<String, Value>) {
        self.bindings = bindings;
    }

    /// Pull the function and constant definitions `other` carries that
    /// `self` lacks (ADR-0012 amendment). A script-scoped `def` draws
    /// its plot but does not cross back into the session — so the
    /// frontends keep a draw-time snapshot of the environment and
    /// absorb it before every re-sample (zoom, reset, slider, tick),
    /// keeping the pane zoomable and resettable exactly as drawn.
    /// Existing definitions win: the newest scope shadows whatever
    /// earlier scopes left behind. Bindings (variables, `ans`) are
    /// deliberately NOT absorbed — the session's own scratchpad stays
    /// authoritative, so moved constants re-sample with fresh values.
    pub fn absorb_defs(&mut self, other: &Env) {
        if !Rc::ptr_eq(&self.functions, &other.functions) {
            let functions = Rc::make_mut(&mut self.functions);
            for (name, function) in other.functions.iter() {
                functions
                    .entry(name.clone())
                    .or_insert_with(|| function.clone());
            }
        }
        if !Rc::ptr_eq(&self.constants, &other.constants) {
            let constants = Rc::make_mut(&mut self.constants);
            for (name, value) in other.constants.iter() {
                constants
                    .entry(name.clone())
                    .or_insert_with(|| value.clone());
            }
        }
    }
}

/// A parsed piece of mathematics that can be evaluated to a [`Value`], a domain
/// noun (see `GLOSSARY.md`). Public so it can be produced by multiple input
/// forms (plain text, LaTeX) and consumed by both [`eval`] and the graphing
/// Sampler; treated opaquely by tests.
#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    Literal(f64),
    Var(String),
    Call(String, Vec<Expression>),
    Neg(Box<Expression>),
    Add(Box<Expression>, Box<Expression>),
    Sub(Box<Expression>, Box<Expression>),
    Mul(Box<Expression>, Box<Expression>),
    Div(Box<Expression>, Box<Expression>),
    Pow(Box<Expression>, Box<Expression>),
    Factorial(Box<Expression>),
    /// A list literal (ADR-0044): `{1, 2, 3}`; the elements are
    /// expressions, evaluated when the list is.
    List(Vec<Expression>),
    /// A matrix literal (ADR-0049): `[[1, 2], [3, 4]]`, rows of
    /// expressions, evaluated when the matrix is.
    Matrix(Vec<Vec<Expression>>),
    /// A postfix element access (ADR-0044): `d[2]` is the second
    /// element, 1-based; the index is any expression.
    Index(Box<Expression>, Box<Expression>),
    /// A unit suffix (ADR-0046): `5 m`, `60 mile/hr`, `2 m^2`, the
    /// inner expression times the SI factor, carrying the dimensions
    /// and the typed display unit.
    Unit(Box<Expression>, f64, Dims, String),
    /// A unit conversion (ADR-0046): `expr in km/hr` or `expr -> km/hr`
    /// rescales a quantity to the named unit and remembers it as the
    /// display unit.
    In(Box<Expression>, f64, Dims, String),
    Compare(CmpOp, Box<Expression>, Box<Expression>),
    /// Bitwise operations (ADR-0047): `&`, `|`, `xor`, `<<`, `>>`,
    /// integer-only, results are exact `Big` whole numbers masked to
    /// the session's word size.
    BitAnd(Box<Expression>, Box<Expression>),
    BitOr(Box<Expression>, Box<Expression>),
    BitXor(Box<Expression>, Box<Expression>),
    ShiftLeft(Box<Expression>, Box<Expression>),
    ShiftRight(Box<Expression>, Box<Expression>),
    BitNot(Box<Expression>),
    If(Box<Expression>, Box<Expression>, Box<Expression>),
    And(Box<Expression>, Box<Expression>),
    Or(Box<Expression>, Box<Expression>),
    Not(Box<Expression>),
    /// A string literal (ADR-0054): `"hello"`. Strings concatenate
    /// with `+`, compare with `==`/`!=`, index 1-based like lists, and
    /// feed `print`.
    StrLit(String),
}

/// A comparison operator.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CmpOp {
    Gt,
    Lt,
    Ge,
    Le,
    Eq,
    Ne,
}

/// One statement of a [`Script`], the unit of the script seam (GLOSSARY.md).
/// Assignment mutates the [`Env`]; a constant definition binds an immutable
/// name (ADR-0012); plain expressions just evaluate.
#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Assign(String, Expression),
    Const(String, Expression),
    FunctionDef(String, Vec<String>, FunctionBody),
    /// `share name, name` (ADR-0012 amendment): promote the script's
    /// definitions into the session, so a later script (or `save`, or
    /// the completion lists) sees them. A top-level script statement;
    /// evaluated anywhere else it does nothing.
    Share(Vec<String>),
    While(Expression, Box<Statement>),
    /// `for name in iter do body` (ADR-0054): the iterable is either a
    /// range `start to end [step s]` or a list expression. Each body
    /// value is collected; the loop's value is the list of them (an
    /// empty loop produces an empty list).
    For(String, ForIterable, Box<Statement>),
    /// `solve lhs == rhs` (ADR-0043): numeric equation solving, no CAS.
    Solve(Expression),
    Expr(Expression),
    /// A `do ... end` block (ADR-0064): the body of a `def`, run one
    /// statement after another in the call's own environment; the last
    /// statement's value is the call's answer.
    Block(Vec<Statement>),
    /// A statement-level `if cond then stmt else stmt` (ADR-0064). The
    /// expression form stays the chooser of values; the statement form
    /// chooses between statements, which is how `then break` reads.
    /// A missing `else` branch that is taken produces no value, which is
    /// how a `for` loop filters.
    If(Expression, Box<Statement>, Option<Box<Statement>>),
    /// `return expr` (ADR-0064): leave the enclosing function now, with
    /// this value.
    Return(Expression),
    /// `break` (ADR-0064): leave the enclosing loop now.
    Break,
    /// `continue` (ADR-0064): skip to the loop's next pass.
    Continue,
    /// `{a, b} = expr` (ADR-0064): bind several names from one list:
    /// the written form of returning several answers. `_` skips a
    /// position.
    Destructure(Vec<String>, Expression),
}

/// The body of a user-defined function (ADR-0064): a single expression
/// after `=`, the original, unchanged form, or a `do ... end` block of
/// statements whose last value is the answer.
#[derive(Debug, Clone, PartialEq)]
pub enum FunctionBody {
    Expr(Expression),
    Block(Vec<Statement>),
}

/// What a `for` loop iterates (ADR-0054): an inclusive numeric range
/// with an optional step, or the elements of a list.
#[derive(Debug, Clone, PartialEq)]
pub enum ForIterable {
    Range {
        start: Expression,
        end: Expression,
        step: Option<Expression>,
    },
    Items(Expression),
}

/// A user-defined function: parameter names and a body (an expression
/// after `=`, or a `do ... end` block, ADR-0064).
#[derive(Debug, Clone, PartialEq)]
pub struct Function {
    params: Vec<String>,
    body: FunctionBody,
}

/// Errors crossing the epher-core seams.
#[derive(Debug, thiserror::Error)]
pub enum EpherError {
    #[error("parse error: {0}")]
    Parse(KeyedMessage),
    #[error("type error: {0}")]
    Type(KeyedMessage),
    #[error("unknown name: {0}")]
    UnknownName(String),
    #[error("domain error: {0}")]
    Domain(KeyedMessage),
    #[error("dimension error: {0}")]
    Dimension(KeyedMessage),
    #[error("division by zero")]
    ZeroDivision,
    #[error("step limit exceeded")]
    StepLimit,
    #[error("cannot assign to constant {0}")]
    AssignToConstant(String),
    #[error("cannot assign to function {0}")]
    AssignToFunction(String),
    #[error("cannot assign to i: that name is the imaginary unit")]
    ImaginaryReserved,
    #[error("cannot assign to {0}: that name is the quaternion unit")]
    QuaternionUnitReserved(String),
    #[error("constant already defined: {0}")]
    ConstantAlreadyDefined(String),
    #[error(
        "cannot define constant {0}: the name is already a {1} (this session already bound it; `reset` starts a fresh session, or rename the binding)"
    )]
    ConstantNameTaken(String, &'static str),
    #[error("function already defined: {0}")]
    FunctionAlreadyDefined(String),
    #[error(
        "cannot define function {0}: the name is already a {1} (this session already bound it; `reset` starts a fresh session, or rename the definition)"
    )]
    FunctionNameTaken(String, &'static str),
    #[error("io error: {0}")]
    Io(KeyedMessage),
}

/// A localisable error message (ADR-0098): the stable catalogue key
/// and typed arguments a Fluent message fills, beside the English
/// template that [`Display`] renders byte-identically for logs, the
/// CLI, and the tests that pin it. `{name}` slots in the template
/// fill from the arguments by name; text outside a known slot stays
/// literal.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyedMessage {
    key: Option<&'static str>,
    english: String,
    args: Vec<(&'static str, String)>,
}

impl KeyedMessage {
    /// A keyed message: `key` names the catalogue entry (`err-` plus
    /// kebab-cased variant and message slugs), `english` is the Display
    /// template with `{name}` slots, and `args` are the typed
    /// arguments whose names match the catalogue's placeholders.
    pub fn new(key: &'static str, english: &str, args: Vec<(&'static str, String)>) -> Self {
        Self {
            key: Some(key),
            english: english.to_string(),
            args,
        }
    }

    /// The stable catalogue key; always present since the prose
    /// constructors retired (ticket #334). The `Option` remains only
    /// so [`EpherError::message_key`] can hand the renderer seam its
    /// fallback shape.
    pub fn key(&self) -> Option<&'static str> {
        self.key
    }

    /// The typed arguments, named exactly as the catalogue placeholders.
    pub fn args(&self) -> &[(&'static str, String)] {
        &self.args
    }
}

impl std::fmt::Display for KeyedMessage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // One left-to-right pass: a `{name}` run fills from the
        // arguments; any other brace run stays literal. A filled
        // value's own braces (a Debug repr holds some) are never
        // re-scanned, which is what keeps Display byte-identical to
        // the prose the raise sites used to bake.
        let mut rest = self.english.as_str();
        while let Some(open) = rest.find('{') {
            f.write_str(&rest[..open])?;
            let after = &rest[open + 1..];
            match after.find('}') {
                Some(close) => match self.args.iter().find(|(k, _)| *k == &after[..close]) {
                    Some((_, value)) => {
                        f.write_str(value)?;
                        rest = &after[close + 1..];
                    }
                    None => {
                        f.write_str("{")?;
                        rest = after;
                    }
                },
                None => {
                    f.write_str("{")?;
                    rest = after;
                }
            }
        }
        f.write_str(rest)
    }
}

impl EpherError {
    /// Wrap an I/O failure in the keyed Io variant (ADR-0098): the
    /// underlying OS text travels as the message's `{ $error }`
    /// argument, so the catalogue owns the wrapping words and Display
    /// stays byte-identical. The CLI and the desktop launcher raise
    /// the only Io values today; both construct through here.
    pub fn keyed_io(error: String) -> EpherError {
        EpherError::Io(KeyedMessage::new(
            "err-io",
            "{error}",
            vec![("error", error)],
        ))
    }

    /// The `unexpected end of input` parse error (ADR-0098): the one
    /// grammar dead-end the parser raises at several sites, so the
    /// catalogue literal gets a named constructor.
    pub fn parse_eof() -> EpherError {
        EpherError::Parse(KeyedMessage::new(
            "err-parse-unexpected-end-of-input",
            "unexpected end of input",
            vec![],
        ))
    }

    /// The stable catalogue key this error localises under (ADR-0098).
    /// The English Display stays the one true text beside it: logs,
    /// piping, and the CLI read Display. Since ticket #334 retired the
    /// prose constructors, every variant answers with a key, so a
    /// renderer never falls back to Display in practice; the `None`
    /// arm stays as the seam's contract, not a reachable path.
    pub fn message_key(&self) -> Option<&'static str> {
        match self {
            EpherError::UnknownName(_) => Some("err-unknown-name"),
            EpherError::Type(m) => m.key(),
            EpherError::Parse(m) => m.key(),
            EpherError::Domain(m) => m.key(),
            EpherError::Dimension(m) => m.key(),
            EpherError::Io(m) => m.key(),
            EpherError::AssignToConstant(_) => Some("err-assign-to-constant"),
            EpherError::AssignToFunction(_) => Some("err-assign-to-function"),
            EpherError::ImaginaryReserved => Some("err-imaginary-reserved"),
            EpherError::QuaternionUnitReserved(_) => Some("err-quaternion-unit-reserved"),
            EpherError::ConstantAlreadyDefined(_) => Some("err-constant-already-defined"),
            EpherError::ConstantNameTaken(_, _) => Some("err-constant-name-taken"),
            EpherError::FunctionAlreadyDefined(_) => Some("err-function-already-defined"),
            EpherError::FunctionNameTaken(_, _) => Some("err-function-name-taken"),
            EpherError::ZeroDivision => Some("err-zero-division"),
            EpherError::StepLimit => Some("err-step-limit"),
        }
    }

    /// The typed arguments the key's message fills, named exactly as
    /// the catalogue placeholders (`{ $name }`).
    pub fn message_args(&self) -> Vec<(&'static str, String)> {
        match self {
            EpherError::UnknownName(name) => vec![("name", name.clone())],
            EpherError::Type(m) => m.args().to_vec(),
            EpherError::Parse(m) => m.args().to_vec(),
            EpherError::AssignToConstant(name)
            | EpherError::AssignToFunction(name)
            | EpherError::QuaternionUnitReserved(name)
            | EpherError::ConstantAlreadyDefined(name)
            | EpherError::FunctionAlreadyDefined(name) => vec![("name", name.clone())],
            // The kind travels as the raw English kind word: locales
            // localise it in the catalogue with a select expression
            // over `$kind`, keeping core free of locale knowledge.
            EpherError::ConstantNameTaken(name, kind)
            | EpherError::FunctionNameTaken(name, kind) => {
                vec![("name", name.clone()), ("kind", kind.to_string())]
            }
            EpherError::Domain(m) | EpherError::Dimension(m) | EpherError::Io(m) => {
                m.args().to_vec()
            }
            EpherError::ZeroDivision | EpherError::StepLimit | EpherError::ImaginaryReserved => {
                Vec::new()
            }
        }
    }
}

/// Parse plain text into an [`Expression`] (the plain-text input seam).
///
/// Tokenizer + recursive-descent parser with precedence (additive below
/// multiplicative) and left-associative operator folding.
/// A half-open byte-offset range in the source text: where a token, a
/// statement, or an error lives. Offsets are bytes (UTF-8); frontends
/// map them onto their own line and column coordinates (ADR-0066).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

/// A parse failure together with where it sits in the source: the span
/// covers the blame, always present (ADR-0066).
#[derive(Debug)]
pub struct SpannedError {
    pub error: EpherError,
    pub span: Span,
}

/// A tokenized-with-span failure at a known range: the shared shape of
/// every tokenizer error.
fn spanned(error: EpherError, start: usize, end: usize) -> SpannedError {
    SpannedError {
        error,
        span: Span { start, end },
    }
}

/// A statement together with the source range it was parsed from: the
/// anchor for inline results and error attribution (ADR-0066).
#[derive(Debug)]
pub struct SpannedStatement {
    pub node: Statement,
    pub span: Span,
}

/// What kind of token a classified token is (ADR-0066). Coarser than
/// the parser's tokens on purpose: this is the coloring-and-hover
/// view, not the grammar's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenClass {
    Number,
    Name,
    Keyword,
    Operator,
    String,
    /// A unit suffix: the name directly attached to a number (`2 m`,
    /// `9.8 m/s^2`'s leading `m`). Colors by meaning, not like a
    /// variable that happens to follow a number.
    Unit,
}

/// A classified token: its class, where it sits, and its text (the
/// source slice, so names arrive ready for lookup).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpannedToken {
    pub class: TokenClass,
    pub span: Span,
    pub text: String,
}

/// The language's keywords, in one place. They are ordinary
/// identifiers to the lexer; the parser reads them by spelling, and
/// anything not on this list is a name.
pub const KEYWORDS: &[&str] = &[
    "and", "break", "const", "continue", "def", "do", "else", "end", "for", "if", "in", "not",
    "or", "return", "share", "solve", "step", "then", "to", "while", "xor",
];

pub fn is_keyword(name: &str) -> bool {
    KEYWORDS.contains(&name)
}

/// Classify the source token by token (ADR-0066): the editor view of
/// the real lexer. Comments and separators produce nothing; a parse
/// error ends the classification with the failure and its span.
pub fn token_classes(text: &str) -> Result<Vec<SpannedToken>, SpannedError> {
    let tokens = tokenize(text)?;
    // Classify everything, separators included: the unit pass must see
    // whether a separator sits between a number and a name (then the
    // name starts a new statement, it is not a unit).
    let mut classified: Vec<(SpannedToken, bool)> = tokens
        .into_iter()
        .map(|(token, span)| {
            let (class, text, separator) = match token {
                Token::Number(_) | Token::ImaginaryUnit(..) => {
                    (TokenClass::Number, String::new(), false)
                }
                Token::Str(_) => (TokenClass::String, String::new(), false),
                Token::Ident(name) => {
                    let class = if is_keyword(&name) {
                        TokenClass::Keyword
                    } else {
                        TokenClass::Name
                    };
                    (class, name, false)
                }
                Token::Semicolon => (TokenClass::Operator, String::new(), true),
                _ => (TokenClass::Operator, String::new(), false),
            };
            (SpannedToken { class, span, text }, separator)
        })
        .collect();
    // A name whose previous token is a number is a unit suffix
    // (ADR-0037): the `m` in `2 m`, the `h` in `3.5h`. Token adjacency
    // is the same rule the parser reads; a `(` means the name is a
    // call. A number's own `i` stays inside its Number token: `4i` is
    // one literal, not a number times a name.
    for i in 1..classified.len() {
        let (prev, prev_separator) = &classified[i - 1];
        let follows_number = !prev_separator && prev.class == TokenClass::Number;
        let is_call = text[classified[i].0.span.end..].starts_with('(');
        if follows_number
            && !classified[i].1
            && classified[i].0.class == TokenClass::Name
            && !is_call
        {
            classified[i].0.class = TokenClass::Unit;
        }
    }
    // Statement-command words (`graph`, `save`, `table`): not grammar
    // keywords — the spellings stay usable mid-statement — but a line
    // that opens with one is a shell-level statement, so the editor
    // colors and hovers it like a keyword (ADR-0069: consistent hover
    // across the editors). Statement start: nothing but whitespace
    // since the previous newline or semicolon.
    const STATEMENT_COMMANDS: &[&str] = &["graph", "graph3d", "solar3d", "save", "table"];
    let opens_statement = |start: usize| -> bool {
        match text[..start].rfind(['\n', ';']) {
            Some(i) => text[i + 1..start].trim().is_empty(),
            None => true,
        }
    };
    for token in classified.iter_mut() {
        if token.0.class == TokenClass::Name
            && STATEMENT_COMMANDS.contains(&token.0.text.as_str())
            && opens_statement(token.0.span.start)
        {
            token.0.class = TokenClass::Keyword;
        }
    }
    Ok(classified
        .into_iter()
        .filter_map(|(token, separator)| if separator { None } else { Some(token) })
        .collect())
}

pub fn parse(text: &str) -> Result<Expression, EpherError> {
    let tokens = tokenize(text).map_err(|e| e.error)?;
    let mut parser = Parser { tokens, pos: 0 };
    let expr = parser.parse_expression()?;
    if parser.peek().is_some() {
        return Err(EpherError::Parse(KeyedMessage::new(
            "err-parse-unexpected-trailing-input",
            "unexpected trailing input",
            vec![],
        )));
    }
    Ok(expr)
}

/// Parse LaTeX math into an [`Expression`], the LaTeX input form (Q5). A
/// translation layer rewrites LaTeX constructs into plain epher text, then the
/// same grammar parses it: one grammar, two input forms.
pub fn parse_latex(text: &str) -> Result<Expression, EpherError> {
    parse(&translate_latex(text)?)
}

fn translate_latex(text: &str) -> Result<String, EpherError> {
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' {
            let mut cmd = String::new();
            while let Some(&c2) = chars.peek() {
                if c2.is_ascii_alphabetic() {
                    cmd.push(c2);
                    chars.next();
                } else {
                    break;
                }
            }
            match cmd.as_str() {
                "frac" => {
                    let num = translate_latex(&take_braced(&mut chars)?)?;
                    let den = translate_latex(&take_braced(&mut chars)?)?;
                    out.push_str(&format!("({num})/({den})"));
                }
                "sqrt" => {
                    let inner = translate_latex(&take_braced(&mut chars)?)?;
                    out.push_str(&format!("sqrt({inner})"));
                }
                "cdot" | "times" => out.push('*'),
                "div" => out.push('/'),
                "pi" => out.push_str("pi"),
                "left" | "right" => {
                    // \( \left( ... \right) \): keep the delimiter char
                    if let Some(&c2) = chars.peek() {
                        out.push(c2);
                        chars.next();
                    }
                }
                _ => {
                    return Err(EpherError::Parse(KeyedMessage::new(
                        "err-parse-unsupported-latex-command",
                        "unsupported LaTeX command: \\{cmd}",
                        vec![("cmd", cmd.clone())],
                    )));
                }
            }
        } else if c == '{' {
            // bare grouping → parentheses
            let inner = translate_latex(&take_braced(&mut chars)?)?;
            out.push_str(&format!("({inner})"));
        } else {
            out.push(c);
        }
    }
    Ok(out)
}

/// Take the contents of the next `{...}` group, tracking nested braces.
fn take_braced(chars: &mut impl Iterator<Item = char>) -> Result<String, EpherError> {
    match chars.next() {
        Some('{') => {}
        Some(other) => {
            return Err(EpherError::Parse(KeyedMessage::new(
                "err-parse-expected-brace-found",
                "expected '{', found {other}",
                vec![("other", other.to_string())],
            )));
        }
        None => {
            return Err(EpherError::Parse(KeyedMessage::new(
                "err-parse-expected-brace",
                "expected '{'",
                vec![],
            )))
        }
    }
    let mut depth = 1;
    let mut inner = String::new();
    for c in chars.by_ref() {
        match c {
            '{' => {
                depth += 1;
                inner.push(c);
            }
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Ok(inner);
                }
                inner.push(c);
            }
            _ => inner.push(c),
        }
    }
    Err(EpherError::Parse(KeyedMessage::new(
        "err-parse-unbalanced-braces-latex",
        "unbalanced braces in LaTeX",
        vec![],
    )))
}

/// Parse a sequence of statements separated by `;` (the script seam).
pub fn parse_script(text: &str) -> Result<Vec<Statement>, EpherError> {
    parse_script_with_spans(text)
        .map(|stmts| stmts.into_iter().map(|s| s.node).collect())
        .map_err(|e| e.error)
}

/// Parse a script keeping each statement's source span (ADR-0066): the
/// anchor every editor feature hangs off. A parse failure carries the
/// span of the token the parser stopped at.
pub fn parse_script_with_spans(text: &str) -> Result<Vec<SpannedStatement>, SpannedError> {
    let tokens = tokenize(text)?;
    let mut parser = Parser { tokens, pos: 0 };
    let mut statements = Vec::new();
    loop {
        // Newlines and `;` are the same separator; redundant ones (blank
        // lines, `;;`) are skipped, like empty lines at the input layer.
        while matches!(parser.peek(), Some(Token::Semicolon)) {
            parser.next();
        }
        if parser.peek().is_none() {
            break;
        }
        let start = parser.peek_span().expect("checked above").start;
        let node = parser.parse_statement().map_err(|e| parser.error_at(e))?;
        let span = Span {
            start,
            end: parser.last_end(),
        };
        statements.push(SpannedStatement { node, span });
        match parser.peek() {
            Some(Token::Semicolon) => {
                parser.next();
                // trailing ';' is fine
            }
            None => break,
            Some(_) => {
                return Err(parser.error_at_next(EpherError::Parse(KeyedMessage::new(
                    "err-parse-expected-statement-separator",
                    "expected ';' or a newline between statements",
                    vec![],
                ))));
            }
        }
    }
    Ok(statements)
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    Comma,
    GreaterThan,
    LessThan,
    GreaterEqual,
    LessEqual,
    EqualEqual,
    NotEqual,
    Equals,
    Semicolon,
    Bang,
    Percent,
    Amp,
    Pipe,
    Tilde,
    ShiftLeft,
    ShiftRight,
    LParen,
    RParen,
    /// List literal delimiters (ADR-0044): `{1, 2, 3}`.
    LBrace,
    RBrace,
    /// Postfix index brackets (ADR-0044): `d[2]`.
    LBracket,
    RBracket,
    /// A number with one of the imaginary units attached (ADR-0043,
    /// extended by ADR-0085): `4i`, `2.5i`, `0xFFi`, `3j`, `3k`. The
    /// tokenizer folds the suffix in so `3 + 4i` parses as one literal;
    /// the parser spells it `4 * i`, `3 * j`, `3 * k`.
    ImaginaryUnit(f64, char),
    /// A string literal (ADR-0054): `"hello"`. The tokenizer reads to
    /// the closing quote; there are no escape sequences, so a string
    /// cannot contain a double quote.
    Str(String),
}

/// Tokenize with source spans (ADR-0066): every token records the byte
/// range it was scanned from. The scan itself is unchanged from the
/// unspanned lexer it replaced: same tokens, same order, same errors.
fn tokenize(text: &str) -> Result<Vec<(Token, Span)>, SpannedError> {
    let mut tokens: Vec<(Token, Span)> = Vec::new();
    let mut chars = text.chars().peekable();
    // Bytes consumed so far; every advance keeps this current.
    let mut offset = 0usize;
    macro_rules! adv {
        () => {
            if let Some(c) = chars.next() {
                offset += c.len_utf8();
            }
        };
    }
    while let Some(&c) = chars.peek() {
        let tok_start = offset;
        match c {
            c if c.is_whitespace() => {
                // Newlines are statement separators, exactly like `;`
                // (ADR-0001 seam unification): the language has no
                // strings or multi-line constructs, so a newline can
                // only ever appear between statements (a comment's
                // newlines are consumed by the comment itself).
                adv!();
                if c == '\n' || c == '\r' {
                    tokens.push((
                        Token::Semicolon,
                        Span {
                            start: tok_start,
                            end: offset,
                        },
                    ));
                }
            }
            '#' => {
                // Line comment, PHP style (ADR-0040): `#` runs to the
                // end of the line. The newline itself is left for the
                // whitespace arm, so it still separates statements.
                while let Some(&c2) = chars.peek() {
                    if c2 == '\n' || c2 == '\r' {
                        break;
                    }
                    adv!();
                }
            }
            '/' => {
                adv!();
                match chars.peek() {
                    // Block comment, PHP style: `/* ... */` may span
                    // lines and may sit inline between tokens. Its
                    // newlines belong to the comment, not to the
                    // statement separator.
                    Some('*') => {
                        adv!();
                        loop {
                            match chars.next() {
                                Some('*') if matches!(chars.peek(), Some('/')) => {
                                    offset += 1; // the '*' this arm consumed
                                    adv!(); // the '/' it saw ahead
                                    break;
                                }
                                Some(consumed) => offset += consumed.len_utf8(),
                                None => {
                                    return Err(spanned(
                                        EpherError::Parse(KeyedMessage::new(
                                            "err-parse-unterminated-block-comment",
                                            "unterminated block comment: expected */",
                                            vec![],
                                        )),
                                        tok_start,
                                        offset,
                                    ));
                                }
                            }
                        }
                    }
                    // Line comment, PHP style: `//` runs to the end of
                    // the line; the newline still separates statements.
                    Some('/') => {
                        adv!();
                        while let Some(&c2) = chars.peek() {
                            if c2 == '\n' || c2 == '\r' {
                                break;
                            }
                            adv!();
                        }
                    }
                    _ => tokens.push((
                        Token::Slash,
                        Span {
                            start: tok_start,
                            end: offset,
                        },
                    )),
                }
            }
            '+' => {
                adv!();
                tokens.push((
                    Token::Plus,
                    Span {
                        start: tok_start,
                        end: offset,
                    },
                ));
            }
            '-' => {
                adv!();
                tokens.push((
                    Token::Minus,
                    Span {
                        start: tok_start,
                        end: offset,
                    },
                ));
            }
            '*' => {
                adv!();
                tokens.push((
                    Token::Star,
                    Span {
                        start: tok_start,
                        end: offset,
                    },
                ));
            }
            '^' => {
                adv!();
                tokens.push((
                    Token::Caret,
                    Span {
                        start: tok_start,
                        end: offset,
                    },
                ));
            }
            ',' => {
                adv!();
                tokens.push((
                    Token::Comma,
                    Span {
                        start: tok_start,
                        end: offset,
                    },
                ));
            }
            '>' => {
                adv!();
                if matches!(chars.peek(), Some('>')) {
                    adv!();
                    tokens.push((
                        Token::ShiftRight,
                        Span {
                            start: tok_start,
                            end: offset,
                        },
                    ));
                } else if matches!(chars.peek(), Some('=')) {
                    adv!();
                    tokens.push((
                        Token::GreaterEqual,
                        Span {
                            start: tok_start,
                            end: offset,
                        },
                    ));
                } else {
                    tokens.push((
                        Token::GreaterThan,
                        Span {
                            start: tok_start,
                            end: offset,
                        },
                    ));
                }
            }
            '<' => {
                adv!();
                if matches!(chars.peek(), Some('<')) {
                    adv!();
                    tokens.push((
                        Token::ShiftLeft,
                        Span {
                            start: tok_start,
                            end: offset,
                        },
                    ));
                } else if matches!(chars.peek(), Some('=')) {
                    adv!();
                    tokens.push((
                        Token::LessEqual,
                        Span {
                            start: tok_start,
                            end: offset,
                        },
                    ));
                } else {
                    tokens.push((
                        Token::LessThan,
                        Span {
                            start: tok_start,
                            end: offset,
                        },
                    ));
                }
            }
            '&' => {
                adv!();
                tokens.push((
                    Token::Amp,
                    Span {
                        start: tok_start,
                        end: offset,
                    },
                ));
            }
            '|' => {
                adv!();
                tokens.push((
                    Token::Pipe,
                    Span {
                        start: tok_start,
                        end: offset,
                    },
                ));
            }
            '~' => {
                adv!();
                tokens.push((
                    Token::Tilde,
                    Span {
                        start: tok_start,
                        end: offset,
                    },
                ));
            }
            '=' => {
                adv!();
                if matches!(chars.peek(), Some('=')) {
                    adv!();
                    tokens.push((
                        Token::EqualEqual,
                        Span {
                            start: tok_start,
                            end: offset,
                        },
                    ));
                } else {
                    tokens.push((
                        Token::Equals,
                        Span {
                            start: tok_start,
                            end: offset,
                        },
                    ));
                }
            }
            '!' => {
                adv!();
                if matches!(chars.peek(), Some('=')) {
                    adv!();
                    tokens.push((
                        Token::NotEqual,
                        Span {
                            start: tok_start,
                            end: offset,
                        },
                    ));
                } else {
                    tokens.push((
                        Token::Bang,
                        Span {
                            start: tok_start,
                            end: offset,
                        },
                    ));
                }
            }
            '%' => {
                adv!();
                tokens.push((
                    Token::Percent,
                    Span {
                        start: tok_start,
                        end: offset,
                    },
                ));
            }
            ';' => {
                adv!();
                tokens.push((
                    Token::Semicolon,
                    Span {
                        start: tok_start,
                        end: offset,
                    },
                ));
            }
            '(' => {
                adv!();
                tokens.push((
                    Token::LParen,
                    Span {
                        start: tok_start,
                        end: offset,
                    },
                ));
            }
            ')' => {
                adv!();
                tokens.push((
                    Token::RParen,
                    Span {
                        start: tok_start,
                        end: offset,
                    },
                ));
            }
            '{' => {
                adv!();
                tokens.push((
                    Token::LBrace,
                    Span {
                        start: tok_start,
                        end: offset,
                    },
                ));
            }
            '}' => {
                adv!();
                tokens.push((
                    Token::RBrace,
                    Span {
                        start: tok_start,
                        end: offset,
                    },
                ));
            }
            '[' => {
                adv!();
                tokens.push((
                    Token::LBracket,
                    Span {
                        start: tok_start,
                        end: offset,
                    },
                ));
            }
            ']' => {
                adv!();
                tokens.push((
                    Token::RBracket,
                    Span {
                        start: tok_start,
                        end: offset,
                    },
                ));
            }
            '"' => {
                // A string literal (ADR-0054): read to the closing
                // quote. No escape sequences; a string cannot contain a
                // double quote, which keeps the tokenizer one pass.
                adv!(); // the opening quote
                let mut s = String::new();
                loop {
                    match chars.next() {
                        Some('"') => {
                            offset += 1;
                            break;
                        }
                        // Escape sequences (ADR-0064): the five the
                        // calculator needs, newline, tab, carriage
                        // return, the backslash itself, and the quote.
                        // Anything else is named as a mistake, so a
                        // typo like `\d` cannot silently mean `d`.
                        Some('\\') => {
                            let escaped = chars.next();
                            offset += escaped.as_ref().map_or(0, |c| c.len_utf8());
                            match escaped {
                                Some('n') => s.push('\n'),
                                Some('t') => s.push('\t'),
                                Some('r') => s.push('\r'),
                                Some('\\') => s.push('\\'),
                                Some('"') => s.push('"'),
                                Some(other) => {
                                    return Err(spanned(
                                        EpherError::Parse(KeyedMessage::new(
                                            "err-parse-unknown-string-escape",
                                            "unknown escape \\{other} in a string: the escapes are \\n, \\t, \\r and \\\\",
                                            vec![("other", other.to_string())],
                                        )),
                                        tok_start,
                                        offset,
                                    ));
                                }
                                None => {
                                    return Err(spanned(
                                        EpherError::Parse(KeyedMessage::new(
                                            "err-parse-string-lone-backslash",
                                            "a string ends on a lone backslash",
                                            vec![],
                                        )),
                                        tok_start,
                                        offset,
                                    ));
                                }
                            }
                        }
                        Some(c2) => {
                            s.push(c2);
                            offset += c2.len_utf8();
                        }
                        None => {
                            return Err(spanned(
                                EpherError::Parse(KeyedMessage::new(
                                    "err-parse-unterminated-string",
                                    "unterminated string: a literal needs its closing quote",
                                    vec![],
                                )),
                                tok_start,
                                offset,
                            ));
                        }
                    }
                }
                tokens.push((
                    Token::Str(s),
                    Span {
                        start: tok_start,
                        end: offset,
                    },
                ));
            }
            '0' if matches!(
                chars.clone().nth(1),
                Some('b' | 'B' | 'o' | 'O' | 'x' | 'X')
            ) =>
            {
                // Based literals (ADR-0022): 0b/0o/0x with the digits the
                // community expects, 0b101, 0o17, 0xFF. The value is the
                // plain number; a base prefix changes the spelling, never
                // the result. Like decimal literals, the token is an f64
                // (exact up to 2^53), so `0xFF` and `255` are the same.
                chars.next(); // the 0
                offset += 1;
                let marker = chars.next().expect("peeked above");
                offset += marker.len_utf8();
                let radix: u32 = match marker.to_ascii_lowercase() {
                    'b' => 2,
                    'o' => 8,
                    _ => 16,
                };
                let mut digits = String::new();
                while let Some(&c2) = chars.peek() {
                    let ok = match radix {
                        2 => matches!(c2, '0' | '1'),
                        8 => matches!(c2, '0'..='7'),
                        _ => c2.is_ascii_hexdigit(),
                    };
                    if ok {
                        digits.push(c2);
                        adv!();
                    } else {
                        break;
                    }
                }
                if digits.is_empty() {
                    if let Some(ch) = chars.peek().copied() {
                        if ch.is_ascii_alphanumeric() {
                            return Err(spanned(
                                EpherError::Parse(KeyedMessage::new(
                                    "err-parse-invalid-digit-after-prefix",
                                    "invalid digit {ch} after 0{marker}",
                                    vec![("ch", ch.to_string()), ("marker", marker.to_string())],
                                )),
                                tok_start,
                                offset,
                            ));
                        }
                    }
                    return Err(spanned(
                        EpherError::Parse(KeyedMessage::new(
                            "err-parse-expected-digits-after-prefix",
                            "expected digits after 0{marker}",
                            vec![("marker", marker.to_string())],
                        )),
                        tok_start,
                        offset,
                    ));
                }
                let big = num_bigint::BigInt::parse_bytes(digits.as_bytes(), radix)
                    .expect("only valid digits were collected");
                let n: f64 = match big.to_string().parse() {
                    Ok(n) => n,
                    Err(_) => {
                        return Err(spanned(
                            EpherError::Parse(KeyedMessage::new(
                                "err-parse-invalid-number-prefix",
                                "invalid number: 0{marker}{digits}",
                                vec![("marker", marker.to_string()), ("digits", digits.clone())],
                            )),
                            tok_start,
                            offset,
                        ))
                    }
                };
                let token = imaginary_unit_or_number(n, &mut chars, &mut offset);
                tokens.push((
                    token,
                    Span {
                        start: tok_start,
                        end: offset,
                    },
                ));
            }
            c if c.is_ascii_digit() || c == '.' => {
                let mut num = String::new();
                while let Some(&c2) = chars.peek() {
                    if c2.is_ascii_digit() || c2 == '.' {
                        num.push(c2);
                        adv!();
                    } else {
                        break;
                    }
                }
                // scientific notation: an e/E exponent with an optional sign
                // and at least one digit (looked ahead so `2e` and `2eggs`
                // still tokenize as 2 followed by a name)
                if matches!(chars.peek(), Some('e') | Some('E')) {
                    let mut rest = chars.clone();
                    rest.next(); // the e
                    let signed = matches!(rest.peek(), Some('+') | Some('-'));
                    if signed {
                        rest.next();
                    }
                    if matches!(rest.peek(), Some(c3) if c3.is_ascii_digit()) {
                        let e = chars.next().expect("checked above");
                        offset += e.len_utf8();
                        num.push(e);
                        if signed {
                            let s = chars.next().expect("checked above");
                            offset += s.len_utf8();
                            num.push(s);
                        }
                        while let Some(&c2) = chars.peek() {
                            if c2.is_ascii_digit() {
                                num.push(c2);
                                adv!();
                            } else {
                                break;
                            }
                        }
                    }
                }
                let n: f64 = match num.parse() {
                    Ok(n) => n,
                    Err(_) => {
                        return Err(spanned(
                            EpherError::Parse(KeyedMessage::new(
                                "err-parse-invalid-number",
                                "invalid number: {num}",
                                vec![("num", format!("{num:?}"))],
                            )),
                            tok_start,
                            offset,
                        ))
                    }
                };
                let token = imaginary_unit_or_number(n, &mut chars, &mut offset);
                tokens.push((
                    token,
                    Span {
                        start: tok_start,
                        end: offset,
                    },
                ));
            }
            c if c.is_alphabetic() || c == '_' => {
                let mut ident = String::new();
                while let Some(&c2) = chars.peek() {
                    // identifiers may contain digits after the first
                    // character (atan2, log10, x2), but must start with
                    // a letter or `_` so numbers still tokenize as
                    // numbers
                    if c2.is_alphanumeric() || c2 == '_' {
                        ident.push(c2);
                        adv!();
                    } else {
                        break;
                    }
                }
                tokens.push((
                    Token::Ident(ident),
                    Span {
                        start: tok_start,
                        end: offset,
                    },
                ));
            }
            other => {
                return Err(spanned(
                    EpherError::Parse(KeyedMessage::new(
                        "err-parse-unexpected-character",
                        "unexpected character: {other}",
                        vec![("other", format!("{other:?}"))],
                    )),
                    tok_start,
                    tok_start + other.len_utf8(),
                ));
            }
        }
    }
    Ok(tokens)
}

/// A number directly followed by an `i`, `j`, or `k` that is not part of
/// a longer identifier becomes an imaginary literal (ADR-0043, extended
/// by ADR-0085): `4i` is a token, `4it` stays a number and a name; `3j`
/// and `3k` fold the same way. Based literals share the suffix, so
/// `0xFFi` works too. The consumed suffix keeps the offset current.
fn imaginary_unit_or_number(
    n: f64,
    chars: &mut std::iter::Peekable<std::str::Chars>,
    offset: &mut usize,
) -> Token {
    if let Some(unit @ ('i' | 'j' | 'k')) = chars.peek().copied() {
        let mut rest = chars.clone();
        rest.next();
        if !matches!(rest.peek(), Some(c) if c.is_alphanumeric() || *c == '_') {
            chars.next();
            *offset += 1; // the suffix letter is one byte
            return Token::ImaginaryUnit(n, unit);
        }
    }
    Token::Number(n)
}

struct Parser {
    tokens: Vec<(Token, Span)>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos).map(|(t, _)| t)
    }

    /// The span of the token the parser sits at.
    fn peek_span(&self) -> Option<Span> {
        self.tokens.get(self.pos).map(|(_, s)| *s)
    }

    /// The end offset of the last consumed token: where a statement's
    /// span closes.
    fn last_end(&self) -> usize {
        self.tokens[..self.pos]
            .last()
            .map(|(_, s)| s.end)
            .unwrap_or(0)
    }

    /// The span to blame for a parse failure. Most parser errors are
    /// raised after consuming the offending token (parse_primary takes
    /// `self.next()` and then complains), so the blame lands on the
    /// last consumed token; a failure with nothing consumed (an empty
    /// source) has nowhere to point.
    fn error_span(&self) -> Span {
        if self.pos > 0 {
            if let Some((_, s)) = self.tokens.get(self.pos - 1) {
                return *s;
            }
        }
        Span { start: 0, end: 0 }
    }

    fn error_at(&self, error: EpherError) -> SpannedError {
        spanned(error, self.error_span().start, self.error_span().end)
    }

    /// Like [`Parser::error_at`], but the blame lands on the token the
    /// parser sits at (not yet consumed): the shape of a missing
    /// separator, where the next token is the one in the wrong place.
    fn error_at_next(&self, error: EpherError) -> SpannedError {
        let span = self.peek_span().unwrap_or_else(|| self.error_span());
        spanned(error, span.start, span.end)
    }

    fn next(&mut self) -> Option<Token> {
        let (token, _) = self.tokens.get(self.pos).cloned()?;
        self.pos += 1;
        Some(token)
    }

    /// A statement is `while cond do stmt` (loop), `def name(params) = expr`
    /// (function definition), `const name = expr` (constant definition,
    /// ADR-0012), `name = expr` (assignment), or `expr`. ADR-0064 adds
    /// the statement-level `if`, `break`/`continue`/`return`, the
    /// `{a, b} = list` destructure, and `do ... end` block bodies for
    /// `def`.
    fn parse_statement(&mut self) -> Result<Statement, EpherError> {
        if matches!(self.peek(), Some(Token::Ident(kw)) if kw == "break") {
            self.next(); // consume 'break'
            return Ok(Statement::Break);
        }
        if matches!(self.peek(), Some(Token::Ident(kw)) if kw == "continue") {
            self.next(); // consume 'continue'
            return Ok(Statement::Continue);
        }
        if matches!(self.peek(), Some(Token::Ident(kw)) if kw == "return") {
            self.next(); // consume 'return'
            let value = self.parse_expression()?;
            return Ok(Statement::Return(value));
        }
        if matches!(self.peek(), Some(Token::Ident(kw)) if kw == "if") {
            // The statement form of `if` (ADR-0064): it chooses between
            // statements, so `then break` and `then continue` read the
            // way they sound. Without `else`, a false condition produces
            // no value, which is how a for loop filters.
            self.next(); // consume 'if'
            let cond = self.parse_expression()?;
            self.expect_keyword("then")?;
            self.skip_semicolons();
            let then = Box::new(self.parse_statement()?);
            let els = if matches!(self.peek(), Some(Token::Ident(kw)) if kw == "else") {
                self.next(); // consume 'else'
                self.skip_semicolons();
                Some(Box::new(self.parse_statement()?))
            } else {
                None
            };
            return Ok(Statement::If(cond, then, els));
        }
        if matches!(self.peek(), Some(Token::Ident(kw)) if kw == "while") {
            self.next(); // consume 'while'
            let cond = self.parse_expression()?;
            self.expect_keyword("do")?;
            self.skip_semicolons();
            let body = Box::new(self.parse_statement()?);
            return Ok(Statement::While(cond, body));
        }
        if matches!(self.peek(), Some(Token::Ident(kw)) if kw == "for") {
            // `for i in 1 to 5 [step s] do body` or `for x in d do body`
            // (ADR-0054). The iterable is parsed as an ordinary
            // expression: `to`, `step`, and `do` are ordinary names the
            // expression grammar cannot continue with, so the range
            // forms end cleanly after their expressions.
            self.next(); // consume 'for'
            let var = self.expect_ident("loop variable")?;
            self.expect_keyword("in")?;
            let first = self.parse_expression()?;
            let iterable = if matches!(self.peek(), Some(Token::Ident(kw)) if kw == "to") {
                self.next(); // consume 'to'
                let end = self.parse_expression()?;
                let step = if matches!(self.peek(), Some(Token::Ident(kw)) if kw == "step") {
                    self.next(); // consume 'step'
                    Some(self.parse_expression()?)
                } else {
                    None
                };
                ForIterable::Range {
                    start: first,
                    end,
                    step,
                }
            } else {
                ForIterable::Items(first)
            };
            self.expect_keyword("do")?;
            self.skip_semicolons();
            let body = Box::new(self.parse_statement()?);
            return Ok(Statement::For(var, iterable, body));
        }
        if matches!(self.peek(), Some(Token::Ident(kw)) if kw == "solve") {
            // `solve lhs == rhs` (ADR-0043): the comparison level of the
            // grammar parses the equation; anything else is rejected by
            // the solver, not the parser.
            self.next(); // consume 'solve'
            let equation = self.parse_expression()?;
            return Ok(Statement::Solve(equation));
        }
        if matches!(self.peek(), Some(Token::Ident(kw)) if kw == "const") {
            self.next(); // consume 'const'
            let name = self.expect_ident("constant name")?;
            self.expect_token(Token::Equals, "'='")?;
            let expr = self.parse_expression()?;
            return Ok(Statement::Const(name, expr));
        }
        if matches!(self.peek(), Some(Token::Ident(kw)) if kw == "def") {
            self.next(); // consume 'def'
            let name = self.expect_ident("function name")?;
            self.expect_token(Token::LParen, "'('")?;
            let mut params = Vec::new();
            if !matches!(self.peek(), Some(Token::RParen)) {
                loop {
                    params.push(self.expect_ident("parameter name")?);
                    match self.next() {
                        Some(Token::Comma) => continue,
                        Some(Token::RParen) => break,
                        Some(other) => {
                            return Err(EpherError::Parse(KeyedMessage::new(
                                "err-parse-expected-comma-or-paren",
                                "expected ',' or ')', found {other}",
                                vec![("other", format!("{other:?}"))],
                            )));
                        }
                        None => return Err(EpherError::parse_eof()),
                    }
                }
            } else {
                self.next(); // zero-parameter function
            }
            // Two body forms (ADR-0064): `= expr`, the original
            // one-expression body, or `do stmt ... end`, a block of
            // statements whose last value is the answer.
            if matches!(self.peek(), Some(Token::Ident(kw)) if kw == "do") {
                self.next(); // consume 'do'
                let stmts = self.parse_block()?;
                return Ok(Statement::FunctionDef(
                    name,
                    params,
                    FunctionBody::Block(stmts),
                ));
            }
            self.expect_token(Token::Equals, "'=' or 'do'")?;
            let body = self.parse_expression()?;
            return Ok(Statement::FunctionDef(
                name,
                params,
                FunctionBody::Expr(body),
            ));
        }
        if matches!(self.peek(), Some(Token::Ident(kw)) if kw == "share") {
            // `share name, name` (ADR-0012 amendment): promote the
            // script's definitions into the session. Names only — the
            // values ride along from the script's own tables.
            self.next(); // consume 'share'
            let mut names = vec![self.expect_ident("name to share")?];
            while matches!(self.peek(), Some(Token::Comma)) {
                self.next(); // consume ','
                names.push(self.expect_ident("name to share")?);
            }
            return Ok(Statement::Share(names));
        }
        // `{a, b} = expr` (ADR-0064): a list pattern of names before an
        // `=` is a destructure. The pattern grammar is tried first and
        // rewound on any deviation, so `{1, 2}` at the start of a line
        // stays the list expression it always was.
        if matches!(self.peek(), Some(Token::LBrace)) {
            let save = self.pos;
            let parsed = (|| {
                let names = self.parse_name_pattern()?;
                self.expect_token(Token::Equals, "'='")?;
                let expr = self.parse_expression()?;
                Ok(Statement::Destructure(names, expr))
            })();
            if parsed.is_ok() {
                return parsed;
            }
            self.pos = save; // a plain list expression, as always
        }
        if let Some(Token::Ident(name)) = self.peek().cloned() {
            if matches!(self.tokens.get(self.pos + 1), Some((Token::Equals, _))) {
                self.next(); // consume the identifier
                self.next(); // consume '='
                let expr = self.parse_expression()?;
                return Ok(Statement::Assign(name, expr));
            }
        }
        let expr = self.parse_expression()?;
        Ok(Statement::Expr(expr))
    }

    /// A `do ... end` block's statements (ADR-0064): the caller has
    /// consumed `do`; statements run one after another, separated by `;`
    /// or newlines, until `end`.
    fn parse_block(&mut self) -> Result<Vec<Statement>, EpherError> {
        let mut stmts = Vec::new();
        loop {
            while matches!(self.peek(), Some(Token::Semicolon)) {
                self.next();
            }
            if matches!(self.peek(), Some(Token::Ident(kw)) if kw == "end") {
                self.next(); // consume 'end'
                return Ok(stmts);
            }
            if self.peek().is_none() {
                return Err(EpherError::Parse(KeyedMessage::new(
                    "err-parse-unterminated-do-block",
                    "unterminated block: a `do` body needs its `end`",
                    vec![],
                )));
            }
            stmts.push(self.parse_statement()?);
            match self.next() {
                Some(Token::Semicolon) => {}
                Some(Token::Ident(kw)) if kw == "end" => return Ok(stmts),
                Some(other) => {
                    return Err(EpherError::Parse(KeyedMessage::new(
                        "err-parse-expected-separator-or-end",
                        "expected ';' or 'end' in a do body, found {other}",
                        vec![("other", format!("{other:?}"))],
                    )));
                }
                None => {
                    return Err(EpherError::Parse(KeyedMessage::new(
                        "err-parse-unterminated-do-block",
                        "unterminated block: a `do` body needs its `end`",
                        vec![],
                    )))
                }
            }
        }
    }

    /// A destructuring pattern's names (ADR-0064): `{a, b, _}`, plain
    /// names, with `_` marking a position to skip.
    fn parse_name_pattern(&mut self) -> Result<Vec<String>, EpherError> {
        self.next(); // consume '{'
        let mut names = Vec::new();
        loop {
            match self.next() {
                Some(Token::Ident(name)) => names.push(name),
                Some(other) => {
                    return Err(EpherError::Parse(KeyedMessage::new(
                        "err-parse-destructuring-holds-names",
                        "a destructuring pattern holds names, found {other}",
                        vec![("other", format!("{other:?}"))],
                    )));
                }
                None => {
                    return Err(EpherError::Parse(KeyedMessage::new(
                        "err-parse-unexpected-end-destructuring",
                        "unexpected end of input in a destructuring pattern",
                        vec![],
                    )))
                }
            }
            match self.next() {
                Some(Token::Comma) => continue,
                Some(Token::RBrace) => return Ok(names),
                Some(other) => {
                    return Err(EpherError::Parse(KeyedMessage::new(
                        "err-parse-expected-comma-or-brace-destructuring",
                        "expected ',' or '}' in a destructuring pattern, found {other}",
                        vec![("other", format!("{other:?}"))],
                    )));
                }
                None => {
                    return Err(EpherError::Parse(KeyedMessage::new(
                        "err-parse-unexpected-end-destructuring",
                        "unexpected end of input in a destructuring pattern",
                        vec![],
                    )))
                }
            }
        }
    }

    /// A body may open on the line after `do`/`then`/`else`: the
    /// tokenizer turned those newlines into `;` tokens, and a body
    /// simply does not start with one (ADR-0064).
    fn skip_semicolons(&mut self) {
        while matches!(self.peek(), Some(Token::Semicolon)) {
            self.next();
        }
    }

    fn expect_ident(&mut self, what: &str) -> Result<String, EpherError> {
        match self.next() {
            Some(Token::Ident(name)) => Ok(name),
            Some(other) => Err(EpherError::Parse(KeyedMessage::new(
                "err-parse-expected-token-found",
                "expected {what}, found {other}",
                vec![("what", what.to_string()), ("other", format!("{other:?}"))],
            ))),
            None => Err(EpherError::parse_eof()),
        }
    }

    fn expect_token(&mut self, token: Token, what: &str) -> Result<(), EpherError> {
        match self.next() {
            Some(found) if found == token => Ok(()),
            Some(other) => Err(EpherError::Parse(KeyedMessage::new(
                "err-parse-expected-token-found",
                "expected {what}, found {other}",
                vec![("what", what.to_string()), ("other", format!("{other:?}"))],
            ))),
            None => Err(EpherError::parse_eof()),
        }
    }

    /// Top level: `if cond then a else b` or a comparison.
    fn parse_expression(&mut self) -> Result<Expression, EpherError> {
        if matches!(self.peek(), Some(Token::Ident(kw)) if kw == "if") {
            self.next(); // consume 'if'
            let cond = self.parse_expression()?;
            self.expect_keyword("then")?;
            let then_expr = self.parse_expression()?;
            self.expect_keyword("else")?;
            let else_expr = self.parse_expression()?;
            Ok(Expression::If(
                Box::new(cond),
                Box::new(then_expr),
                Box::new(else_expr),
            ))
        } else {
            self.parse_or()
        }
    }

    /// Boolean `or` level.
    fn parse_or(&mut self) -> Result<Expression, EpherError> {
        let mut left = self.parse_and()?;
        while matches!(self.peek(), Some(Token::Ident(kw)) if kw == "or") {
            self.next();
            let right = self.parse_and()?;
            left = Expression::Or(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    /// Boolean `and` level.
    fn parse_and(&mut self) -> Result<Expression, EpherError> {
        let mut left = self.parse_not()?;
        while matches!(self.peek(), Some(Token::Ident(kw)) if kw == "and") {
            self.next();
            let right = self.parse_not()?;
            left = Expression::And(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    /// Boolean `not` level: binds looser than comparison (`not x > 3` is
    /// `not (x > 3)`).
    fn parse_not(&mut self) -> Result<Expression, EpherError> {
        if matches!(self.peek(), Some(Token::Ident(kw)) if kw == "not") {
            self.next();
            let inner = self.parse_not()?;
            Ok(Expression::Not(Box::new(inner)))
        } else {
            self.parse_comparison()
        }
    }

    fn expect_keyword(&mut self, kw: &str) -> Result<(), EpherError> {
        match self.next() {
            Some(Token::Ident(found)) if found == kw => Ok(()),
            Some(other) => Err(EpherError::Parse(KeyedMessage::new(
                "err-parse-expected-keyword-found",
                "expected '{kw}', found {other}",
                vec![("kw", kw.to_string()), ("other", format!("{other:?}"))],
            ))),
            None => Err(EpherError::parse_eof()),
        }
    }

    /// Comparison level: `>` `<` `>=` `<=` `==` `!=`, non-chaining, with
    /// arithmetic binding tighter.
    fn parse_comparison(&mut self) -> Result<Expression, EpherError> {
        let left = self.parse_bitwise()?;
        let op = match self.peek() {
            Some(Token::GreaterThan) => Some(CmpOp::Gt),
            Some(Token::LessThan) => Some(CmpOp::Lt),
            Some(Token::GreaterEqual) => Some(CmpOp::Ge),
            Some(Token::LessEqual) => Some(CmpOp::Le),
            Some(Token::EqualEqual) => Some(CmpOp::Eq),
            Some(Token::NotEqual) => Some(CmpOp::Ne),
            _ => None,
        };
        if let Some(op) = op {
            self.next();
            let right = self.parse_bitwise()?;
            Ok(Expression::Compare(op, Box::new(left), Box::new(right)))
        } else {
            Ok(left)
        }
    }

    /// Bitwise levels (ADR-0047), C-style between the comparisons and
    /// the arithmetic: `|`/`xor` bind loosest, then `&`, then the
    /// shifts. `5 & 3 == 1` is `(5 & 3) == 1`, `1 | 2 << 3` is 17.
    fn parse_bitwise(&mut self) -> Result<Expression, EpherError> {
        let mut left = self.parse_bit_and()?;
        loop {
            let is_xor = matches!(self.peek(), Some(Token::Ident(kw)) if kw == "xor");
            let is_pipe = matches!(self.peek(), Some(Token::Pipe));
            if !(is_xor || is_pipe) {
                break;
            }
            self.next();
            let right = self.parse_bit_and()?;
            left = if is_xor {
                Expression::BitXor(Box::new(left), Box::new(right))
            } else {
                Expression::BitOr(Box::new(left), Box::new(right))
            };
        }
        Ok(left)
    }

    /// The `&` level of the bitwise family.
    fn parse_bit_and(&mut self) -> Result<Expression, EpherError> {
        let mut left = self.parse_shift()?;
        while matches!(self.peek(), Some(Token::Amp)) {
            self.next();
            let right = self.parse_shift()?;
            left = Expression::BitAnd(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    /// The shift level: `<<` and `>>`, left-associative.
    fn parse_shift(&mut self) -> Result<Expression, EpherError> {
        let mut left = self.parse_additive()?;
        loop {
            match self.peek() {
                Some(Token::ShiftLeft) => {
                    self.next();
                    let right = self.parse_additive()?;
                    left = Expression::ShiftLeft(Box::new(left), Box::new(right));
                }
                Some(Token::ShiftRight) => {
                    self.next();
                    let right = self.parse_additive()?;
                    left = Expression::ShiftRight(Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }
        Ok(left)
    }

    /// The unit power bound to a unit token (ADR-0046): `m^2` scales
    /// the factor and dims and extends the display spelling. Returns
    /// the suffix node over `expr` with the folded unit.
    fn apply_unit_suffix(
        &mut self,
        expr: Expression,
        mut factor: f64,
        mut dims: Dims,
        mut unit: String,
    ) -> Result<Expression, EpherError> {
        if matches!(self.peek(), Some(Token::Caret)) {
            self.next();
            match self.next() {
                Some(Token::Number(e)) if e.fract() == 0.0 && e.abs() <= 127.0 => {
                    let e = e as i8;
                    factor = factor.powf(e as f64);
                    dims = scale_dims(dims, e)?;
                    if e != 1 {
                        unit = format!("{unit}^{e}");
                    }
                }
                other => {
                    return Err(EpherError::Parse(KeyedMessage::new(
                        "err-parse-expected-unit-power",
                        "expected a whole-number power after the unit, found {other}",
                        vec![("other", format!("{other:?}"))],
                    )))
                }
            }
        }
        Ok(Expression::Unit(Box::new(expr), factor, dims, unit))
    }

    /// The unit path of a conversion (ADR-0046): `km/hr`, `m^2`,
    /// `km/hr^2`: unit idents with optional whole-number powers joined
    /// by `/`. Returns the folded (SI factor, dims, display spelling).
    fn parse_unit_path(&mut self) -> Result<(f64, Dims, String), EpherError> {
        let mut factor = 1.0;
        let mut dims = [0i8; 7];
        let mut display = String::new();
        let mut first = true;
        loop {
            let name = match self.next() {
                Some(Token::Ident(n)) => n,
                other => {
                    return Err(EpherError::Parse(KeyedMessage::new(
                        "err-parse-expected-unit",
                        "expected a unit after the conversion, found {other}",
                        vec![("other", format!("{other:?}"))],
                    )))
                }
            };
            let Some(UnitDef { factor: f, dims: d }) = unit_def_with_prefix(&name) else {
                return Err(EpherError::Parse(KeyedMessage::new(
                    "err-parse-unknown-unit",
                    "unknown unit '{name}'",
                    vec![("name", name.clone())],
                )));
            };
            let (mut f, mut d, mut u) = (f, d, name);
            if matches!(self.peek(), Some(Token::Caret)) {
                self.next();
                match self.next() {
                    Some(Token::Number(e)) if e.fract() == 0.0 && e.abs() <= 127.0 => {
                        let e = e as i8;
                        f = f.powf(e as f64);
                        d = scale_dims(d, e)?;
                        if e != 1 {
                            u = format!("{u}^{e}");
                        }
                    }
                    other => {
                        return Err(EpherError::Parse(KeyedMessage::new(
                            "err-parse-expected-unit-power-inner",
                            "expected a whole-number power in the unit, found {other}",
                            vec![("other", format!("{other:?}"))],
                        )))
                    }
                }
            }
            if first {
                factor = f;
                dims = d;
                first = false;
            } else {
                factor /= f;
                dims = sub_dims(dims, d)?;
            }
            if !display.is_empty() {
                display.push('/');
            }
            display.push_str(&u);
            if !matches!(self.peek(), Some(Token::Slash)) {
                break;
            }
            self.next();
        }
        Ok((factor, dims, display))
    }

    /// Additive level: `+` and `-`, folded left-associatively, plus
    /// the conversion operator (ADR-0046) which binds loosest of all:
    /// `5 m + 3 m in km` converts the whole sum.
    fn parse_additive(&mut self) -> Result<Expression, EpherError> {
        let mut left = self.parse_term()?;
        loop {
            let is_in = matches!(self.peek(), Some(Token::Ident(kw)) if kw == "in");
            let is_arrow = matches!(self.peek(), Some(Token::Minus))
                && matches!(self.tokens.get(self.pos + 1), Some((Token::GreaterThan, _)));
            if is_in || is_arrow {
                self.next();
                if is_arrow {
                    self.next();
                }
                let (factor, dims, unit) = self.parse_unit_path()?;
                left = Expression::In(Box::new(left), factor, dims, unit);
                continue;
            }
            match self.peek() {
                Some(Token::Plus) => {
                    self.next();
                    let right = self.parse_term()?;
                    left = Expression::Add(Box::new(left), Box::new(right));
                }
                Some(Token::Minus) => {
                    self.next();
                    let right = self.parse_term()?;
                    left = Expression::Sub(Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }
        Ok(left)
    }

    /// Multiplicative level: `*` and `/`, folded left-associatively.
    /// A `/` directly after a suffixed number continues the unit chain
    /// (ADR-0046): `60 mile/hr` and `5 m/s^2` are single units, while
    /// `x / hr` still divides by the variable `hr`.
    fn parse_term(&mut self) -> Result<Expression, EpherError> {
        let mut left = self.parse_unary()?;
        loop {
            match self.peek() {
                Some(Token::Star) => {
                    self.next();
                    let right = self.parse_unary()?;
                    left = Expression::Mul(Box::new(left), Box::new(right));
                }
                Some(Token::Slash) => {
                    self.next();
                    if let Expression::Unit(inner, f, d, u) = &left {
                        if let Some(Token::Ident(unit)) = self.peek().cloned() {
                            if let Some(UnitDef { factor, dims }) = unit_def_with_prefix(&unit) {
                                if !matches!(
                                    self.tokens.get(self.pos + 1),
                                    Some((Token::LParen, _))
                                ) {
                                    self.next();
                                    let mut u2 = unit;
                                    let mut f2 = factor;
                                    let mut d2 = dims;
                                    if matches!(self.peek(), Some(Token::Caret)) {
                                        self.next();
                                        match self.next() {
                                            Some(Token::Number(e))
                                                if e.fract() == 0.0 && e.abs() <= 127.0 =>
                                            {
                                                let e = e as i8;
                                                f2 = f2.powf(e as f64);
                                                d2 = scale_dims(d2, e)?;
                                                if e != 1 {
                                                    u2 = format!("{u2}^{e}");
                                                }
                                            }
                                            other => {
                                                return Err(EpherError::Parse(KeyedMessage::new(
                                                    "err-parse-expected-unit-power",
                                                    "expected a whole-number power after the unit, found {other}",
                                                    vec![("other", format!("{other:?}"))],
                                                )))
                                            }
                                        }
                                    }
                                    left = Expression::Unit(
                                        inner.clone(),
                                        *f / f2,
                                        sub_dims(*d, d2)?,
                                        format!("{u}/{u2}"),
                                    );
                                    continue;
                                }
                            }
                        }
                    }
                    let right = self.parse_unary()?;
                    left = Expression::Div(Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }
        Ok(left)
    }

    /// Unary level: `-` binds looser than `^` (math convention: `-2 ^ 2 = -4`).
    fn parse_unary(&mut self) -> Result<Expression, EpherError> {
        match self.peek() {
            Some(Token::Minus) => {
                self.next();
                let inner = self.parse_unary()?;
                Ok(Expression::Neg(Box::new(inner)))
            }
            Some(Token::Tilde) => {
                self.next();
                let inner = self.parse_unary()?;
                Ok(Expression::BitNot(Box::new(inner)))
            }
            _ => self.parse_pow(),
        }
    }

    /// Power level: `^`, right-associative, binds tighter than `*` and `/`; the
    /// exponent may itself be a unary expression (`2 ^ -2`).
    fn parse_pow(&mut self) -> Result<Expression, EpherError> {
        let base = self.parse_factor()?;
        if matches!(self.peek(), Some(Token::Caret)) {
            self.next();
            let exponent = self.parse_unary()?;
            Ok(Expression::Pow(Box::new(base), Box::new(exponent)))
        } else {
            Ok(base)
        }
    }

    fn parse_factor(&mut self) -> Result<Expression, EpherError> {
        let primary = self.parse_primary()?;
        // postfix factorial and percent bind tightest: 3! ^ 2 is (3!) ^ 2,
        // and 4!! is (4!)!; `!=` lexes as one token so `5! != 3` still
        // works. Percent is a transparent /100 suffix (ADR-0042): 5% is
        // 0.05, 200 + 10% is 200.1. The Casio add-on reading (200 + 10%
        // = 220) is deliberately not a grammar rule - "increase 200 by
        // 10%" is spelled 200 * (1 + 10%), which teaches what the
        // calculation actually is.
        let mut expr = primary;
        loop {
            match self.peek() {
                Some(Token::Bang) => {
                    self.next();
                    expr = Expression::Factorial(Box::new(expr));
                }
                Some(Token::Percent) => {
                    self.next();
                    expr = Expression::Div(Box::new(expr), Box::new(Expression::Literal(100.0)));
                }
                Some(Token::LBracket) => {
                    // Postfix index (ADR-0044): `d[2]` is the second
                    // element, 1-based. Binds tighter than `^`, so
                    // `d[2]^2` is `(d[2])^2`.
                    self.next();
                    let index = self.parse_expression()?;
                    self.expect_token(Token::RBracket, "']' after the index")?;
                    expr = Expression::Index(Box::new(expr), Box::new(index));
                }
                _ => break,
            }
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expression, EpherError> {
        match self.next() {
            Some(Token::Number(n)) => {
                // Unit-suffix literal (ADR-0037, extended by ADR-0046):
                // a number immediately followed by a unit token is that
                // number times the unit's SI factor, carrying the
                // dimensions and the typed display unit - baked in at
                // grammar level, so user shadowing cannot change what
                // `2 AU` means. An Ident followed by `(` is always a
                // call, never a suffix, so `30 deg(x)` stays a
                // (trailing-input) parse error and `min(3, 7)` keeps
                // working next to `5 min`. A whole-number power binds
                // to the unit, not the number: `2 m^2` is two square
                // metres, `(2 m)^2` the square of two metres.
                if let Some(Token::Ident(name)) = self.peek().cloned() {
                    if let Some(UnitDef { factor, dims }) = unit_def_with_prefix(&name) {
                        if !matches!(self.tokens.get(self.pos + 1), Some((Token::LParen, _))) {
                            self.next();
                            return self.apply_unit_suffix(
                                Expression::Literal(n),
                                factor,
                                dims,
                                name,
                            );
                        }
                    }
                }
                Ok(Expression::Literal(n))
            }
            Some(Token::ImaginaryUnit(n, unit)) => {
                // `4i` is the literal spelling of `4 * i` (ADR-0043); i,
                // j, and k resolve as the builtin unit constants.
                Ok(Expression::Mul(
                    Box::new(Expression::Literal(n)),
                    Box::new(Expression::Var(unit.to_string())),
                ))
            }
            Some(Token::Str(s)) => Ok(Expression::StrLit(s)),
            Some(Token::Ident(name)) => {
                if matches!(self.peek(), Some(Token::LParen)) {
                    self.next(); // consume '(', call syntax
                    let mut args = Vec::new();
                    if matches!(self.peek(), Some(Token::RParen)) {
                        self.next(); // zero-argument call
                    } else {
                        loop {
                            let arg = self.parse_expression()?;
                            args.push(arg);
                            match self.next() {
                                Some(Token::Comma) => continue,
                                Some(Token::RParen) => break,
                                Some(other) => {
                                    return Err(EpherError::Parse(KeyedMessage::new(
                                        "err-parse-expected-comma-or-paren",
                                        "expected ',' or ')', found {other}",
                                        vec![("other", format!("{other:?}"))],
                                    )));
                                }
                                None => return Err(EpherError::parse_eof()),
                            }
                        }
                    }
                    Ok(Expression::Call(name, args))
                        // A unit token directly after a call result
                        // converts the count to SI - the ADR-0037 worked
                        // example is `mag2jy(20) Jy`: functions return
                        // counts, suffixes convert. Same call-versus-
                        // suffix disambiguation: the next token may not
                        // be a `(`.
                        .and_then(|expr| {
                            if let Some(Token::Ident(unit)) = self.peek().cloned() {
                                if let Some(UnitDef { factor, dims }) = unit_def_with_prefix(&unit)
                                {
                                    if !matches!(
                                        self.tokens.get(self.pos + 1),
                                        Some((Token::LParen, _))
                                    ) {
                                        self.next();
                                        return self.apply_unit_suffix(expr, factor, dims, unit);
                                    }
                                }
                            }
                            Ok(expr)
                        })
                } else {
                    Ok(Expression::Var(name))
                }
            }
            Some(Token::LParen) => {
                let expr = self.parse_expression()?;
                match self.next() {
                    Some(Token::RParen) => Ok(expr),
                    Some(other) => Err(EpherError::Parse(KeyedMessage::new(
                        "err-parse-expected-paren-found",
                        "expected ')', found {other}",
                        vec![("other", format!("{other:?}"))],
                    ))),
                    None => Err(EpherError::parse_eof()),
                }
            }
            // A matrix literal (ADR-0049): an expression-start `[`
            // begins the row-of-rows spelling `[[1, 2], [3, 4]]`.
            // Postfix `[` stays the index operator; the two positions
            // never collide.
            Some(Token::LBracket) => {
                // (the match already consumed the opening '[')
                let mut rows = Vec::new();
                if matches!(self.peek(), Some(Token::RBracket)) {
                    return Err(EpherError::Parse(KeyedMessage::new(
                        "err-parse-matrix-needs-rows",
                        "a matrix needs rows: [[1, 2], [3, 4]]",
                        vec![],
                    )));
                }
                loop {
                    self.expect_token(Token::LBracket, "'[' to start a row")?;
                    let mut row = Vec::new();
                    if matches!(self.peek(), Some(Token::RBracket)) {
                        return Err(EpherError::Parse(KeyedMessage::new(
                            "err-parse-matrix-row-empty",
                            "a matrix row needs at least one element",
                            vec![],
                        )));
                    }
                    loop {
                        row.push(self.parse_expression()?);
                        match self.next() {
                            Some(Token::Comma) => continue,
                            Some(Token::RBracket) => break,
                            Some(other) => {
                                return Err(EpherError::Parse(KeyedMessage::new(
                                    "err-parse-expected-comma-or-bracket-row",
                                    "expected ',' or ']' in the row, found {other}",
                                    vec![("other", format!("{other:?}"))],
                                )))
                            }
                            None => return Err(EpherError::parse_eof()),
                        }
                    }
                    rows.push(row);
                    match self.next() {
                        Some(Token::Comma) => continue,
                        Some(Token::RBracket) => break,
                        Some(other) => {
                            return Err(EpherError::Parse(KeyedMessage::new(
                                "err-parse-expected-comma-or-bracket-rows",
                                "expected ',' or ']' between rows, found {other}",
                                vec![("other", format!("{other:?}"))],
                            )))
                        }
                        None => return Err(EpherError::parse_eof()),
                    }
                }
                Ok(Expression::Matrix(rows))
            }
            Some(Token::LBrace) => {
                // A list literal (ADR-0044): `{1, 2, 3}`, `{}`, elements
                // are expressions. A trailing comma is allowed (`{1, 2,}`;
                // the comma is a separator, not a terminator).
                let mut items = Vec::new();
                if matches!(self.peek(), Some(Token::RBrace)) {
                    self.next();
                    return Ok(Expression::List(items));
                }
                loop {
                    let item = self.parse_expression()?;
                    items.push(item);
                    match self.next() {
                        Some(Token::Comma) => {
                            if matches!(self.peek(), Some(Token::RBrace)) {
                                self.next();
                                break;
                            }
                        }
                        Some(Token::RBrace) => break,
                        Some(other) => {
                            return Err(EpherError::Parse(KeyedMessage::new(
                                "err-parse-expected-comma-or-brace-list",
                                "expected ',' or '}' in the list, found {other}",
                                vec![("other", format!("{other:?}"))],
                            )))
                        }
                        None => {
                            return Err(EpherError::Parse(KeyedMessage::new(
                                "err-parse-unexpected-end-list",
                                "unexpected end of input in the list",
                                vec![],
                            )))
                        }
                    }
                }
                Ok(Expression::List(items))
            }
            Some(other) => Err(EpherError::Parse(KeyedMessage::new(
                "err-parse-expected-number-found",
                "expected a number, found {other}",
                vec![("other", format!("{other:?}"))],
            ))),
            None => Err(EpherError::parse_eof()),
        }
    }
}

/// Evaluate an [`Expression`] to a [`Value`] against an [`Env`] (the evaluation
/// seam).
pub fn eval(expr: &Expression, env: &Env) -> Result<Value, EpherError> {
    match expr {
        Expression::Literal(n) => Ok(Value::float(*n)),
        Expression::Var(name) => env
            .get(name)
            .cloned()
            .or_else(|| env.constant(name).cloned())
            .or_else(|| builtin_const(name))
            .ok_or_else(|| EpherError::UnknownName(name.clone())),
        Expression::Neg(inner) => match eval(inner, env)? {
            Value::Float(n) => Ok(Value::Float(-n)),
            Value::Complex(c) => Ok(Value::Complex(-c)),
            Value::Quaternion { w, x, y, z } => Ok(Value::Quaternion {
                w: -w,
                x: -x,
                y: -y,
                z: -z,
            }),
            Value::Quantity { value, dims, unit } => Ok(Value::Quantity {
                value: -value,
                dims,
                unit,
            }),
            Value::Matrix { rows, cols, data } => Ok(Value::Matrix {
                rows,
                cols,
                data: data.iter().map(|x| -x).collect(),
            }),
            Value::List(items) => {
                let mut out = Vec::with_capacity(items.len());
                for v in items {
                    match v {
                        Value::Float(n) => out.push(Value::Float(-n)),
                        other => {
                            return Err(EpherError::Type(KeyedMessage::new(
                                "err-type-cannot-negate",
                                "cannot negate {value}",
                                vec![("value", format!("{other:?}"))],
                            )))
                        }
                    }
                }
                Ok(Value::List(out))
            }
            other => Err(EpherError::Type(KeyedMessage::new(
                "err-type-cannot-negate",
                "cannot negate {value}",
                vec![("value", format!("{other:?}"))],
            ))),
        },
        Expression::Add(lhs, rhs) => binop(eval(lhs, env)?, eval(rhs, env)?, BinOp::Add),
        Expression::Sub(lhs, rhs) => binop(eval(lhs, env)?, eval(rhs, env)?, BinOp::Sub),
        Expression::Mul(lhs, rhs) => binop(eval(lhs, env)?, eval(rhs, env)?, BinOp::Mul),
        Expression::Div(lhs, rhs) => binop(eval(lhs, env)?, eval(rhs, env)?, BinOp::Div),
        Expression::Pow(lhs, rhs) => binop(eval(lhs, env)?, eval(rhs, env)?, BinOp::Pow),
        // Bitwise operations (ADR-0047): exact Big integers masked to
        // the session's word size.
        Expression::BitAnd(lhs, rhs) => {
            bitwise_binop(BitOp::And, eval(lhs, env)?, eval(rhs, env)?, env)
        }
        Expression::BitOr(lhs, rhs) => {
            bitwise_binop(BitOp::Or, eval(lhs, env)?, eval(rhs, env)?, env)
        }
        Expression::BitXor(lhs, rhs) => {
            bitwise_binop(BitOp::Xor, eval(lhs, env)?, eval(rhs, env)?, env)
        }
        Expression::ShiftLeft(lhs, rhs) => {
            bitwise_binop(BitOp::Shl, eval(lhs, env)?, eval(rhs, env)?, env)
        }
        Expression::ShiftRight(lhs, rhs) => {
            bitwise_binop(BitOp::Shr, eval(lhs, env)?, eval(rhs, env)?, env)
        }
        Expression::BitNot(inner) => {
            let v = eval(inner, env)?;
            let x = value_to_bigint("~", &v)?;
            Ok(mask_word(-x - 1, env.word_bits.get()))
        }
        // A unit suffix (ADR-0046): the value times the SI factor,
        // carrying the dimensions and the typed display unit.
        Expression::Unit(inner, factor, dims, unit) => match eval(inner, env)? {
            Value::Float(n) => Ok(Value::Quantity {
                value: n * factor,
                dims: *dims,
                unit: Some((unit.clone(), *factor)),
            }),
            other => Err(EpherError::Type(KeyedMessage::new(
                "err-type-a-unit-suffix-applies-to-a-number-got",
                "a unit suffix applies to a number, got {other}",
                vec![("other", format!("{:?}", other))],
            ))),
        },
        // A unit conversion (ADR-0046): `expr in unit` rescales the
        // SI value to the named unit and remembers it as the display
        // unit; the dimensions must match.
        Expression::In(inner, factor, dims, unit) => match eval(inner, env)? {
            Value::Float(n) => Ok(Value::Quantity {
                value: n * factor,
                dims: *dims,
                unit: Some((unit.clone(), *factor)),
            }),
            Value::Quantity {
                value,
                dims: d,
                unit: _,
            } => {
                if d != *dims {
                    return Err(dimension_error(
                        "err-dimension-cannot-convert",
                        "cannot convert {v} to {unit}: the dimensions do not match",
                        vec![
                            ("v", quantity_display(value, d, None)),
                            ("unit", unit.to_string()),
                        ],
                    ));
                }
                // The SI value is unchanged; the display unit only
                // rescales what is shown.
                Ok(Value::Quantity {
                    value,
                    dims: d,
                    unit: Some((unit.clone(), *factor)),
                })
            }
            other => Err(EpherError::Type(KeyedMessage::new(
                "err-type-cannot-convert-unit",
                "cannot convert {value} to {unit}",
                vec![("value", format!("{other:?}")), ("unit", unit.to_string())],
            ))),
        },
        Expression::List(items) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                let v = eval(item, env)?;
                match v {
                    // Numbers are the data column (ADR-0044); strings
                    // joined the list family in ADR-0064, so `{"a", "b"}`
                    // and split's results can be written and joined.
                    Value::Float(_) | Value::Str(_) => out.push(v),
                    other => {
                        return Err(EpherError::Type(KeyedMessage::new(
                            "err-type-lists-hold-numbers-and-strings-got",
                            "lists hold numbers and strings, got {other}",
                            vec![("other", format!("{:?}", other))],
                        )))
                    }
                }
            }
            Ok(Value::List(out))
        }
        // A matrix literal (ADR-0049): rows of floats, uniform length.
        Expression::Matrix(rows) => {
            let mut data = Vec::new();
            let cols = rows.first().map(|r| r.len()).unwrap_or(0);
            for row in rows {
                if row.len() != cols {
                    return Err(EpherError::Type(KeyedMessage::new(
                        "err-type-matrix-rows-must-have-the-same-length",
                        "matrix rows must have the same length: {left} and {right}",
                        vec![("left", cols.to_string()), ("right", row.len().to_string())],
                    )));
                }
                for item in row {
                    match eval(item, env)? {
                        Value::Float(x) => data.push(x),
                        other => {
                            return Err(EpherError::Type(KeyedMessage::new(
                                "err-type-matrices-hold-numbers-got",
                                "matrices hold numbers, got {other}",
                                vec![("other", format!("{:?}", other))],
                            )))
                        }
                    }
                }
            }
            let rows = rows.len();
            if rows == 0 || cols == 0 {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-a-matrix-needs-at-least-one-row",
                    "a matrix needs at least one row",
                    vec![],
                )));
            }
            Ok(Value::Matrix { rows, cols, data })
        }
        Expression::Index(list, index) => {
            let list = eval(list, env)?;
            let index = eval(index, env)?;
            let Value::Float(i) = index else {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-the-index-must-be-a-whole-number-got",
                    "the index must be a whole number, got {got}",
                    vec![("got", format!("{:?}", index))],
                )));
            };
            let i = float_to_int(i).ok_or_else(|| {
                EpherError::Type(KeyedMessage::new(
                    "err-type-the-index-must-be-a-whole-number-got",
                    "the index must be a whole number, got {got}",
                    vec![("got", i.to_string())],
                ))
            })?;
            match &list {
                Value::List(items) => {
                    if !(1..=items.len() as i64).contains(&i) {
                        return Err(EpherError::Type(KeyedMessage::new(
                            "err-type-index-is-out-of-range-for-a-list",
                            "index {i} is out of range for a list of {len} element(s)",
                            vec![("i", i.to_string()), ("len", items.len().to_string())],
                        )));
                    }
                    Ok(items[(i - 1) as usize].clone())
                }
                // A matrix row is a list (ADR-0049): `M[2][1]` chains.
                Value::Matrix { rows, cols, data } => {
                    if !(1..=*rows as i64).contains(&i) {
                        return Err(EpherError::Type(KeyedMessage::new(
                            "err-type-index-is-out-of-range-for-a-matrix",
                            "index {i} is out of range for a matrix with {rows} rows",
                            vec![("i", i.to_string()), ("rows", rows.to_string())],
                        )));
                    }
                    let start = (i - 1) as usize * *cols;
                    Ok(Value::List(
                        data[start..start + *cols]
                            .iter()
                            .map(|x| Value::Float(*x))
                            .collect(),
                    ))
                }
                // A 1-based character (ADR-0054): `"hello"[1]` is "h".
                Value::Str(s) => {
                    let n = s.chars().count();
                    if !(1..=n as i64).contains(&i) {
                        return Err(EpherError::Type(KeyedMessage::new(
                            "err-type-index-is-out-of-range-for-a-string",
                            "index {i} is out of range for a string of {n} character(s)",
                            vec![("i", i.to_string()), ("n", n.to_string())],
                        )));
                    }
                    Ok(Value::Str(
                        s.chars()
                            .nth((i - 1) as usize)
                            .expect("in range")
                            .to_string(),
                    ))
                }
                other => Err(EpherError::Type(KeyedMessage::new(
                    "err-type-indexing-needs-a-list-matrix-or-string-got",
                    "indexing needs a list, matrix, or string, got {other}",
                    vec![("other", format!("{:?}", other))],
                ))),
            }
        }
        Expression::StrLit(s) => Ok(Value::Str(s.clone())),
        Expression::Factorial(inner) => {
            let v = eval(inner, env)?;
            let x = one_float("!", &[v])?;
            let n = float_to_int(x).ok_or_else(|| {
                EpherError::Type(KeyedMessage::new(
                    "err-type-factorial-expects-integers-got",
                    "! expects integers, got {x}",
                    vec![("x", x.to_string())],
                ))
            })?;
            Ok(Value::Float(factorial_value(n)?))
        }
        Expression::Compare(op, lhs, rhs) => {
            let l = eval(lhs, env)?;
            let r = eval(rhs, env)?;
            match (&l, &r) {
                (Value::Float(x), Value::Float(y)) => {
                    let result = match op {
                        CmpOp::Gt => x > y,
                        CmpOp::Lt => x < y,
                        CmpOp::Ge => x >= y,
                        CmpOp::Le => x <= y,
                        CmpOp::Eq => x == y,
                        CmpOp::Ne => x != y,
                    };
                    Ok(Value::Bool(result))
                }
                // Whole-list equality (ADR-0044): `{1, 2} == {1, 2}` is
                // true; ordering comparisons stay a type error.
                (Value::List(a), Value::List(b)) if matches!(op, CmpOp::Eq | CmpOp::Ne) => {
                    Ok(Value::Bool(if matches!(op, CmpOp::Eq) {
                        a == b
                    } else {
                        a != b
                    }))
                }
                // Quaternions (ADR-0085): component equality of the same
                // kind, no order. `q == 3` is a type error, the same rule
                // the complex plane follows.
                (Value::Quaternion { .. }, _) | (_, Value::Quaternion { .. }) => match (&l, &r) {
                    (Value::Quaternion { .. }, Value::Quaternion { .. }) => match op {
                        CmpOp::Eq => Ok(Value::Bool(l == r)),
                        CmpOp::Ne => Ok(Value::Bool(l != r)),
                        _ => Err(EpherError::Type(KeyedMessage::new(
                            "err-type-quaternion-no-order",
                            "quaternions have no order; compare them with == or !=",
                            Vec::new(),
                        ))),
                    },
                    _ => {
                        let other = if matches!(&l, Value::Quaternion { .. }) {
                            &r
                        } else {
                            &l
                        };
                        Err(EpherError::Type(KeyedMessage::new(
                            "err-type-cannot-compare-quaternion",
                            "cannot compare a quaternion with {value}: quaternions only compare with quaternions",
                            vec![("value", other.to_string())],
                        )))
                    }
                },
                // Quantity comparisons (ADR-0046): values compare when
                // the dimensions match (a plain number is dimensionless);
                // a mismatch is a dimension error, not a false answer.
                (Value::Quantity { .. }, _) | (_, Value::Quantity { .. }) => {
                    let (a, da, ua) = as_quantity(l)?;
                    let (b, db, ub) = as_quantity(r)?;
                    if da != db {
                        return Err(dimension_error(
                            "err-dimension-cannot-compare",
                            "cannot compare {a} and {b}",
                            vec![
                                ("a", quantity_display(a, da, ua)),
                                ("b", quantity_display(b, db, ub)),
                            ],
                        ));
                    }
                    let result = match op {
                        CmpOp::Gt => a > b,
                        CmpOp::Lt => a < b,
                        CmpOp::Ge => a >= b,
                        CmpOp::Le => a <= b,
                        CmpOp::Eq => a == b,
                        CmpOp::Ne => a != b,
                    };
                    Ok(Value::Bool(result))
                }
                // Whole-matrix equality (ADR-0049): `A == B` compares
                // elementwise; ordering comparisons stay a type error.
                (Value::Matrix { .. }, Value::Matrix { .. })
                    if matches!(op, CmpOp::Eq | CmpOp::Ne) =>
                {
                    Ok(Value::Bool(if matches!(op, CmpOp::Eq) {
                        l == r
                    } else {
                        l != r
                    }))
                }
                // String comparisons (ADR-0054, ADR-0064): `==`/`!=`
                // compare whole strings; the ordering comparisons read
                // dictionary order, so word lists can sort and search.
                (Value::Str(a), Value::Str(b)) => {
                    let ord = a.chars().cmp(b.chars());
                    let result = match op {
                        CmpOp::Gt => ord == std::cmp::Ordering::Greater,
                        CmpOp::Lt => ord == std::cmp::Ordering::Less,
                        CmpOp::Ge => ord != std::cmp::Ordering::Less,
                        CmpOp::Le => ord != std::cmp::Ordering::Greater,
                        CmpOp::Eq => ord == std::cmp::Ordering::Equal,
                        CmpOp::Ne => ord != std::cmp::Ordering::Equal,
                    };
                    Ok(Value::Bool(result))
                }
                // Numeric comparisons across all the numeric types
                // (ADR-0047): same-type exact pairs compare exactly;
                // anything with a float or mixed exact types compares
                // through f64. Bitwise results are Big, so `1 & 3 == 1`
                // must work.
                _ => {
                    let ord = match (&l, &r) {
                        (Value::Float(x), Value::Float(y)) => x.partial_cmp(y),
                        (Value::Big(x), Value::Big(y)) => x.partial_cmp(y),
                        (Value::Rational(x), Value::Rational(y)) => x.partial_cmp(y),
                        (Value::Decimal(x), Value::Decimal(y)) => x.partial_cmp(y),
                        (Value::Float(x), other) => x.partial_cmp(&numeric_f64(other)?),
                        (other, Value::Float(y)) => numeric_f64(other)?.partial_cmp(y),
                        (a, b) => numeric_f64(a)?.partial_cmp(&numeric_f64(b)?),
                    };
                    let Some(ord) = ord else {
                        return Err(EpherError::Type(KeyedMessage::new(
                            "err-type-cannot-compare-two",
                            "cannot compare {left} and {right}",
                            vec![("left", format!("{l:?}")), ("right", format!("{r:?}"))],
                        )));
                    };
                    let result = match op {
                        CmpOp::Gt => ord == std::cmp::Ordering::Greater,
                        CmpOp::Lt => ord == std::cmp::Ordering::Less,
                        CmpOp::Ge => ord != std::cmp::Ordering::Less,
                        CmpOp::Le => ord != std::cmp::Ordering::Greater,
                        CmpOp::Eq => ord == std::cmp::Ordering::Equal,
                        CmpOp::Ne => ord != std::cmp::Ordering::Equal,
                    };
                    Ok(Value::Bool(result))
                }
            }
        }
        Expression::If(cond, then_expr, else_expr) => match eval(cond, env)? {
            Value::Bool(true) => eval(then_expr, env),
            Value::Bool(false) => eval(else_expr, env),
            other => Err(EpherError::Type(KeyedMessage::new(
                "err-type-if-condition-must-be-a-boolean-got",
                "if condition must be a boolean, got {other}",
                vec![("other", format!("{:?}", other))],
            ))),
        },
        Expression::And(lhs, rhs) => match eval(lhs, env)? {
            Value::Bool(false) => Ok(Value::Bool(false)),
            Value::Bool(true) => match eval(rhs, env)? {
                Value::Bool(b) => Ok(Value::Bool(b)),
                other => Err(EpherError::Type(KeyedMessage::new(
                    "err-type-and-expects-booleans-got",
                    "and expects booleans, got {other}",
                    vec![("other", format!("{:?}", other))],
                ))),
            },
            other => Err(EpherError::Type(KeyedMessage::new(
                "err-type-and-expects-booleans-got",
                "and expects booleans, got {other}",
                vec![("other", format!("{:?}", other))],
            ))),
        },
        Expression::Or(lhs, rhs) => match eval(lhs, env)? {
            Value::Bool(true) => Ok(Value::Bool(true)),
            Value::Bool(false) => match eval(rhs, env)? {
                Value::Bool(b) => Ok(Value::Bool(b)),
                other => Err(EpherError::Type(KeyedMessage::new(
                    "err-type-or-expects-booleans-got",
                    "or expects booleans, got {other}",
                    vec![("other", format!("{:?}", other))],
                ))),
            },
            other => Err(EpherError::Type(KeyedMessage::new(
                "err-type-or-expects-booleans-got",
                "or expects booleans, got {other}",
                vec![("other", format!("{:?}", other))],
            ))),
        },
        Expression::Not(inner) => match eval(inner, env)? {
            Value::Bool(b) => Ok(Value::Bool(!b)),
            other => Err(EpherError::Type(KeyedMessage::new(
                "err-type-not-expects-a-boolean-got",
                "not expects a boolean, got {other}",
                vec![("other", format!("{:?}", other))],
            ))),
        },
        Expression::Call(name, args) => {
            if let Some(f) = env.function(name) {
                let mut values = Vec::with_capacity(args.len());
                for arg in args {
                    values.push(eval(arg, env)?);
                }
                if f.params.len() != values.len() {
                    return Err(EpherError::Type(KeyedMessage::new(
                        "err-type-expects-arguments-got",
                        "{name} expects {want} arguments, got {got}",
                        vec![
                            ("name", name.to_string()),
                            ("want", f.params.len().to_string()),
                            ("got", values.len().to_string()),
                        ],
                    )));
                }
                let mut child = Env::new_child(env);
                for (param, value) in f.params.iter().zip(values) {
                    child.set(param.clone(), value);
                }
                // A block body runs its statements in the call's own
                // environment (ADR-0064). Each call carries its own
                // step budget: the runaway guard bounds every function
                // activation the way it bounds a script.
                return match &f.body {
                    FunctionBody::Expr(body) => eval(body, &child),
                    FunctionBody::Block(stmts) => {
                        let mut steps = STEP_LIMIT;
                        match run_block(stmts, &mut child, &mut steps)? {
                            Flow::Normal(Some(v)) => Ok(v),
                            Flow::Normal(None) => Err(EpherError::Type(
                                KeyedMessage::new(
                                    "err-type-produced-no-value-end-with-expression-or-return",
                                    "{name} produced no value: end the body with an expression or a return",
                                    vec![("name", name.to_string())],
                                ))),
                            Flow::Return(v) => Ok(v),
                            Flow::Break => Err(EpherError::Type(KeyedMessage::new(
                                "err-type-break-outside-a-loop",
                                "break outside a loop",
                                vec![],
                            ))),
                            Flow::Continue => {
                                Err(EpherError::Type(KeyedMessage::new(
                                    "err-type-continue-outside-a-loop",
                                    "continue outside a loop",
                                    vec![],
                                )))
                            }
                        }
                    }
                };
            }
            // Numeric calculus (ADR-0043): the first argument stays an
            // expression - derivative(x^2, 3) differentiates, and
            // derivative(x^3, x) plots the derivative because the graph
            // sampler supplies x.
            match name.as_str() {
                "derivative" => eval_derivative(args, env),
                "integral" => eval_integral(args, env),
                // Seeded random numbers (ADR-0045): the generator state
                // lives in the environment, so these need `env` like the
                // calculus forms do.
                "random" | "randint" | "randseed" | "randn" => {
                    let mut values = Vec::with_capacity(args.len());
                    for arg in args {
                        values.push(eval(arg, env)?);
                    }
                    eval_random(name, values, env)
                }
                // The bitwise word size (ADR-0047): `bits()` reports,
                // `bits(8|16|32|64)` sets it and reports it.
                "bits" => {
                    let mut values = Vec::with_capacity(args.len());
                    for arg in args {
                        values.push(eval(arg, env)?);
                    }
                    match values.len() {
                        0 => Ok(Value::Float(env.word_bits.get() as f64)),
                        1 => {
                            let n = integer_arg(name, &values)?;
                            if !matches!(n, 8 | 16 | 32 | 64) {
                                return Err(domain_error(
                                    "err-domain-bits-expects",
                                    "bits expects 8, 16, 32, or 64, got {n}",
                                    vec![("n", n.to_string())],
                                ));
                            }
                            env.word_bits.set(n as u32);
                            Ok(Value::Float(n as f64))
                        }
                        _ => Err(EpherError::Type(KeyedMessage::new(
                            "err-type-bits-takes-0-or-1-arguments-got",
                            "bits takes 0 or 1 arguments, got {got}",
                            vec![("got", values.len().to_string())],
                        ))),
                    }
                }
                _ => {
                    let mut values = Vec::with_capacity(args.len());
                    for arg in args {
                        values.push(eval(arg, env)?);
                    }
                    call_builtin(name, values)
                }
            }
        }
    }
}

/// The differentiation variable of a calculus expression (ADR-0043):
/// `x` when it appears (symbolic, even when the session holds a value
/// for it, like solve), otherwise the single other free variable.
/// Constants (builtin and user) are parameters, never unknowns; bound
/// variables are parameters too when x is not the one differentiated.
/// No candidates means the expression is constant; several is an error.
fn calculus_var(expr: &Expression, env: &Env) -> Result<Option<String>, EpherError> {
    let mut names = std::collections::BTreeSet::new();
    crate::graph::free_names(expr, &mut names);
    names.retain(|n| builtin_const(n).is_none() && env.constant(n).is_none());
    if names.is_empty() {
        return Ok(None);
    }
    let variable = if names.contains("x") {
        "x"
    } else if names.len() == 1 {
        names.iter().next().expect("len checked").as_str()
    } else {
        return Err(EpherError::Type(KeyedMessage::new(
            "err-type-the-expression-uses-several-variables",
            "the expression uses several variables: {variables}",
            vec![(
                "variables",
                names
                    .iter()
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", ")
                    .to_string(),
            )],
        )));
    };
    // every name besides the differentiated one must be a bound
    // parameter (a value, not an unknown)
    for other in names.iter().filter(|n| n.as_str() != variable) {
        if env.get(other).is_none() {
            return Err(EpherError::Type(KeyedMessage::new(
                "err-type-the-expression-uses-several-variables",
                "the expression uses several variables: {variables}",
                vec![(
                    "variables",
                    names
                        .iter()
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(", ")
                        .to_string(),
                )],
            )));
        }
    }
    Ok(Some(variable.to_string()))
}

/// The calculus child environment: the caller's bindings (bound names
/// are parameters), the constants, the functions, and the calculus
/// variable bound to a fresh value - shadowing any session value.
fn calculus_child(env: &Env, var: &str, value: f64) -> Env {
    let mut child = Env {
        bindings: env.bindings.clone(),
        constants: env.constants.clone(),
        functions: env.functions.clone(),
        rng: env.rng.clone(),
        word_bits: env.word_bits.clone(),
        defined_here: HashSet::new(),
    };
    child.set(var.to_string(), Value::float(value));
    child
}

/// `derivative(expr, p)` (ADR-0043): the numeric derivative of the
/// expression at p, 5-point central difference with step
/// 1e-4 * (1 + |p|). A constant expression differentiates to 0.
/// SplitMix64: one 64-bit counter, three mixes per draw. Deterministic
/// per seed, wasm-safe, and small enough to inline in the evaluator
/// (ADR-0045). The returned value is the draw; `state` advances.
fn splitmix_next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The bitwise operations (ADR-0047): operands are integers (whole
/// floats, integral rationals/decimals, or Big), the result is the
/// exact Big integer masked to the session's word size as a signed
/// two's complement word. Shifts by a negative amount reverse, and
/// right shift is arithmetic.
fn bitwise_binop(op: BitOp, lhs: Value, rhs: Value, env: &Env) -> Result<Value, EpherError> {
    let a = value_to_bigint("&", &lhs)?;
    let b = value_to_bigint("&", &rhs)?;
    let n = match op {
        BitOp::And => a & b,
        BitOp::Or => a | b,
        BitOp::Xor => a ^ b,
        BitOp::Shl | BitOp::Shr => {
            let shift = b.to_i64().ok_or_else(|| {
                EpherError::Type(KeyedMessage::new(
                    "err-type-shift-amount-too-large",
                    "shift amount {b} is too large",
                    vec![("b", b.to_string())],
                ))
            })?;
            let shift_abs = shift.unsigned_abs();
            // A negative shift reverses the direction; right shift is
            // arithmetic (floor for negatives, like Python).
            if matches!(op, BitOp::Shl) {
                if shift >= 0 {
                    a << shift_abs
                } else {
                    a >> shift_abs
                }
            } else if shift >= 0 {
                a >> shift_abs
            } else {
                a << shift_abs
            }
        }
    };
    Ok(mask_word(n, env.word_bits.get()))
}

/// Mask a mathematical integer to a signed n-bit two's complement word
/// (ADR-0047): the low n bits, with the top bit deciding the sign.
fn mask_word(v: num_bigint::BigInt, bits: u32) -> Value {
    let mask: num_bigint::BigInt = (num_bigint::BigInt::from(1) << bits as usize) - 1;
    let m: num_bigint::BigInt = v & mask;
    let sign: num_bigint::BigInt = num_bigint::BigInt::from(1) << (bits as usize - 1);
    let word = if m >= sign { m - (sign << 1) } else { m };
    Value::Big(word.to_string().parse().expect("whole big"))
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum BitOp {
    And,
    Or,
    Xor,
    Shl,
    Shr,
}

/// Seeded random numbers (ADR-0045): `random()` is uniform in [0, 1),
/// `random(a, b)` uniform in [a, b), `randint(a, b)` a whole number in
/// the closed range [a, b] (Lemire's rejection method, no modulo bias),
/// and `randseed(n)` re-seeds and reports n. The state lives in the
/// environment, shared with user-function bodies through the child envs.
fn eval_random(name: &str, args: Vec<Value>, env: &Env) -> Result<Value, EpherError> {
    let next = |env: &Env| -> u64 {
        let mut state = env.rng.get();
        let z = splitmix_next(&mut state);
        env.rng.set(state);
        z
    };
    match name {
        "randseed" => {
            let n = integer_arg(name, &args)?;
            env.rng.set(n as u64);
            Ok(Value::Float(n as f64))
        }
        "random" => {
            let u = ((next(env) >> 11) as f64) * (1.0 / 9_007_199_254_740_992.0);
            match args.len() {
                0 => Ok(Value::Float(u)),
                2 => {
                    let (a, b) = two_floats(name, &args)?;
                    if a.partial_cmp(&b) != Some(std::cmp::Ordering::Less) {
                        return Err(domain_error(
                            "err-domain-random-needs-a-lt-b",
                            "random(a, b) needs a < b, got {a} and {b}",
                            vec![("a", a.to_string()), ("b", b.to_string())],
                        ));
                    }
                    Ok(Value::Float(a + (b - a) * u))
                }
                _ => Err(EpherError::Type(KeyedMessage::new(
                    "err-type-takes-no-arguments-or-two-got",
                    "{name} takes no arguments or two, got {got}",
                    vec![("name", name.to_string()), ("got", args.len().to_string())],
                ))),
            }
        }
        "randn" => {
            // Normal draws (ADR-0054): Box-Muller on the seeded
            // generator, so `randseed` makes every draw reproducible
            // exactly like `random` (Desmos randomNormal, TI randNorm).
            let (mu, sigma) = two_floats(name, &args)?;
            if sigma <= 0.0 {
                return Err(domain_error(
                    "err-domain-needs-sigma",
                    "{name} needs sigma > 0, got {sigma}",
                    vec![("name", name.to_string()), ("sigma", sigma.to_string())],
                ));
            }
            let uniform = || {
                let u = ((next(env) >> 11) as f64) * (1.0 / 9_007_199_254_740_992.0);
                // 0.0 is measure-zero but a ln(0) would poison the draw
                if u == 0.0 {
                    f64::MIN_POSITIVE
                } else {
                    u
                }
            };
            let u1 = uniform();
            let u2 = uniform();
            let z = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();
            Ok(Value::Float(mu + sigma * z))
        }
        _ => {
            let (a, b) = integer_pair(name, &args)?;
            if a > b {
                return Err(domain_error(
                    "err-domain-randint-needs-a-le-b",
                    "randint(a, b) needs a <= b, got {a} and {b}",
                    vec![("a", a.to_string()), ("b", b.to_string())],
                ));
            }
            let m = (b - a) as u64 + 1;
            let high = loop {
                let x = next(env);
                let prod = (x as u128) * (m as u128);
                let low = prod as u64;
                if low >= m {
                    break (prod >> 64) as u64;
                }
                let threshold = (0u64).wrapping_sub(m) % m;
                if low >= threshold {
                    break (prod >> 64) as u64;
                }
            };
            Ok(Value::Float(a as f64 + high as f64))
        }
    }
}

fn eval_derivative(args: &[Expression], env: &Env) -> Result<Value, EpherError> {
    if args.len() != 2 {
        return Err(EpherError::Type(KeyedMessage::new(
            "err-type-derivative-expects-2-arguments-got",
            "derivative expects 2 arguments, got {got}",
            vec![("got", args.len().to_string())],
        )));
    }
    let p = match eval(&args[1], env)? {
        Value::Float(x) => x,
        other => {
            return Err(EpherError::Type(KeyedMessage::new(
                "err-type-derivative-expects-a-number-at-the-point-got",
                "derivative expects a number at the point, got {other}",
                vec![("other", other.to_string())],
            )))
        }
    };
    derivative_at(&args[0], p, env).map(Value::float)
}

/// Numeric derivative of `expr` at `p` (the 5-point stencil,
/// ADR-0043): the shared engine behind `derivative(expr, p)` and the
/// table's derivative column (ADR-0044). A constant expression (no
/// free variable) differentiates to 0.
pub(crate) fn derivative_at(expr: &Expression, p: f64, env: &Env) -> Result<f64, EpherError> {
    let Some(var) = calculus_var(expr, env)? else {
        return Ok(0.0);
    };
    let h = 1e-4 * (1.0 + p.abs());
    let at = |x: f64| -> Result<f64, EpherError> {
        let child = calculus_child(env, &var, x);
        match eval(expr, &child)? {
            Value::Float(y) => Ok(y),
            other => Err(EpherError::Type(KeyedMessage::new(
                "err-type-derivative-expects-a-real-valued-expression-got",
                "derivative expects a real-valued expression, got {other}",
                vec![("other", other.to_string())],
            ))),
        }
    };
    // 5-point stencil: error ~ h^4 in the function, rounding ~ eps/h
    let ym2 = at(p - 2.0 * h)?;
    let ym1 = at(p - h)?;
    let y1 = at(p + h)?;
    let y2 = at(p + 2.0 * h)?;
    Ok((ym2 - 8.0 * ym1 + 8.0 * y1 - y2) / (12.0 * h))
}

/// `integral(expr, a, b)` (ADR-0043): adaptive Simpson with a relative
/// tolerance of 1e-9, depth-capped; a == b integrates to 0, a > b gives
/// the signed integral. The expression's free variable is the
/// integration variable.
fn eval_integral(args: &[Expression], env: &Env) -> Result<Value, EpherError> {
    if args.len() != 3 {
        return Err(EpherError::Type(KeyedMessage::new(
            "err-type-integral-expects-3-arguments-got",
            "integral expects 3 arguments, got {got}",
            vec![("got", args.len().to_string())],
        )));
    }
    let (a, b) = match (eval(&args[1], env)?, eval(&args[2], env)?) {
        (Value::Float(a), Value::Float(b)) => (a, b),
        (other_a, other_b) => {
            return Err(EpherError::Type(KeyedMessage::new(
                "err-type-integral-expects-numbers-for-the-bounds-got-and",
                "integral expects numbers for the bounds, got {other_a} and {other_b}",
                vec![
                    ("other_a", other_a.to_string()),
                    ("other_b", other_b.to_string()),
                ],
            )))
        }
    };
    let Some(var) = calculus_var(&args[0], env)? else {
        // integrating a constant over [a, b] is (b - a) * c
        let child = calculus_child(env, "__epher_const", a);
        match eval(&args[0], &child)? {
            Value::Float(c) => return Ok(Value::float((b - a) * c)),
            other => {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-integral-expects-a-real-valued-expression-got",
                    "integral expects a real-valued expression, got {other}",
                    vec![("other", other.to_string())],
                )))
            }
        }
    };
    if a == b {
        return Ok(Value::float(0.0));
    }
    let f = |t: f64| -> Result<f64, EpherError> {
        let child = calculus_child(env, &var, t);
        match eval(&args[0], &child)? {
            Value::Float(y) => Ok(y),
            other => Err(EpherError::Type(KeyedMessage::new(
                "err-type-integral-expects-a-real-valued-expression-got",
                "integral expects a real-valued expression, got {other}",
                vec![("other", other.to_string())],
            ))),
        }
    };
    Ok(Value::float(adaptive_simpson(&f, a, b, 1e-9)?))
}

/// Adaptive Simpson quadrature (ADR-0043): halves the interval while
/// the composite rule disagrees with the whole-interval rule, then
/// Richardson-extrapolates the correction; depth-capped so a
/// pathological integrand still returns a value.
fn adaptive_simpson(
    f: &impl Fn(f64) -> Result<f64, EpherError>,
    a: f64,
    b: f64,
    tol: f64,
) -> Result<f64, EpherError> {
    let fa = f(a)?;
    let fm = f((a + b) / 2.0)?;
    let fb = f(b)?;
    let whole = (b - a) / 6.0 * (fa + 4.0 * fm + fb);
    adaptive_step(f, a, b, fa, fm, fb, whole, tol, 0, 20)
}

// kept: the recursion re-uses cached f(a), f(m), f(b) and the Simpson
// partial, so f never re-evaluates.
#[allow(clippy::too_many_arguments)]
fn adaptive_step(
    f: &impl Fn(f64) -> Result<f64, EpherError>,
    a: f64,
    b: f64,
    fa: f64,
    fm: f64,
    fb: f64,
    whole: f64,
    tol: f64,
    depth: u32,
    max_depth: u32,
) -> Result<f64, EpherError> {
    let m = (a + b) / 2.0;
    let lm = (a + m) / 2.0;
    let rm = (m + b) / 2.0;
    let fl = f(lm)?;
    let fr = f(rm)?;
    let left = (m - a) / 6.0 * (fa + 4.0 * fl + fm);
    let right = (b - m) / 6.0 * (fm + 4.0 * fr + fb);
    let delta = left + right - whole;
    if depth >= max_depth || delta.abs() <= 15.0 * tol {
        return Ok(left + right + delta / 15.0);
    }
    let half = tol / 2.0;
    Ok(
        adaptive_step(f, a, m, fa, fl, fm, left, half, depth + 1, max_depth)?
            + adaptive_step(f, m, b, fm, fr, fb, right, half, depth + 1, max_depth)?,
    )
}

/// Evaluate source text as an expression with an empty environment, the CLI
/// one-shot convenience (composition of `parse` + `eval`, not a seam).
pub fn evaluate(text: &str) -> Result<Value, EpherError> {
    let env = Env::default();
    eval(&parse(text)?, &env)
}

/// A point on a sampled graph (ADR-0006: the core computes plot data, each
/// frontend renders it).
#[derive(Debug, Clone, PartialEq)]
pub struct Sample {
    pub x: f64,
    pub y: f64,
}

/// Sample an [`Expression`] as `y = f(x)` over `x_min..=x_max` at `points`
/// evenly spaced values of `x`, which is bound in a child environment for each
/// point. Points where evaluation errors (domain gaps, division by zero) are
/// skipped so renderers can leave gaps.
pub fn sample(
    expr: &Expression,
    x_min: f64,
    x_max: f64,
    points: usize,
    env: &Env,
) -> Result<Vec<Sample>, EpherError> {
    let mut child = env.sampling_child();
    let mut out = Vec::new();
    for i in 0..points {
        let t = if points == 1 {
            0.0
        } else {
            i as f64 / (points - 1) as f64
        };
        let x = x_min + t * (x_max - x_min);
        child.set("x", Value::float(x));
        if let Ok(Value::Float(y)) = eval(expr, &child) {
            out.push(Sample { x, y });
        }
    }
    Ok(out)
}

/// Sample a parametric curve `x(t), y(t)` over `t_min..=t_max` (ADR-0006).
/// `t` is bound in a child environment for each point; erroring points are
/// skipped.
pub fn sample_parametric(
    x_expr: &Expression,
    y_expr: &Expression,
    t_min: f64,
    t_max: f64,
    points: usize,
    env: &Env,
) -> Result<Vec<Sample>, EpherError> {
    let mut child = env.sampling_child();
    let mut out = Vec::new();
    for i in 0..points {
        let t = if points == 1 {
            0.0
        } else {
            i as f64 / (points - 1) as f64
        };
        let t = t_min + t * (t_max - t_min);
        child.set("t", Value::float(t));
        let (Ok(Value::Float(x)), Ok(Value::Float(y))) =
            (eval(x_expr, &child), eval(y_expr, &child))
        else {
            continue;
        };
        out.push(Sample { x, y });
    }
    Ok(out)
}

/// Sample a polar curve `r(θ)` over `θ_min..=θ_max`, converted to x/y
/// (ADR-0006). `theta` is bound for each point; erroring points are skipped.
pub fn sample_polar(
    r_expr: &Expression,
    theta_min: f64,
    theta_max: f64,
    points: usize,
    env: &Env,
) -> Result<Vec<Sample>, EpherError> {
    let mut child = env.sampling_child();
    let mut out = Vec::new();
    for i in 0..points {
        let t = if points == 1 {
            0.0
        } else {
            i as f64 / (points - 1) as f64
        };
        let theta = theta_min + t * (theta_max - theta_min);
        child.set("theta", Value::float(theta));
        let Ok(Value::Float(r)) = eval(r_expr, &child) else {
            continue;
        };
        out.push(Sample {
            x: r * theta.cos(),
            y: r * theta.sin(),
        });
    }
    Ok(out)
}

/// The unit-suffix table (ADR-0037): exact token → SI factor. Length in
/// metres, angle in radians, time in seconds, flux in watts per square
/// metre hertz. `h` is deliberately absent - Planck's constant owns the
/// single letter, and hours are spelled `hr`.
/// The seven SI base dimensions (ADR-0046): length, mass, time,
/// electric current, thermodynamic temperature, amount of substance,
/// and luminous intensity, the exponent of each in a quantity.
pub type Dims = [i8; 7];

pub const DIMS_L: Dims = [1, 0, 0, 0, 0, 0, 0];
pub const DIMS_M: Dims = [0, 1, 0, 0, 0, 0, 0];
pub const DIMS_T: Dims = [0, 0, 1, 0, 0, 0, 0];

/// A unit table entry: the SI factor and the base dimensions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnitDef {
    pub factor: f64,
    pub dims: Dims,
}

/// The unit table (ADR-0037, extended by ADR-0046): exact token →
/// (SI factor, dimensions). Angle units are dimensionless; `h` is
/// absent (Planck's constant keeps its name, hours are `hr`), and so
/// is `in` (the conversion operator; inches are `inch`).
fn unit_def(token: &str) -> Option<UnitDef> {
    let d = |f: f64, dims: Dims| Some(UnitDef { factor: f, dims });
    match token {
        // SI base units
        "m" => d(1.0, DIMS_L),
        "s" => d(1.0, DIMS_T),
        "g" => d(1e-3, DIMS_M),
        "kg" => d(1.0, DIMS_M),
        "A" => d(1.0, [0, 0, 0, 1, 0, 0, 0]),
        "K" => d(1.0, [0, 0, 0, 0, 1, 0, 0]),
        "mol" => d(1.0, [0, 0, 0, 0, 0, 1, 0]),
        "cd" => d(1.0, [0, 0, 0, 0, 0, 0, 1]),
        // SI derived units (exact display names for the same dims)
        "Hz" => d(1.0, [0, 0, -1, 0, 0, 0, 0]),
        "N" => d(1.0, [1, 1, -2, 0, 0, 0, 0]),
        "Pa" => d(1.0, [-1, 1, -2, 0, 0, 0, 0]),
        "J" => d(1.0, [2, 1, -2, 0, 0, 0, 0]),
        "W" => d(1.0, [2, 1, -3, 0, 0, 0, 0]),
        "C" => d(1.0, [0, 0, 1, 1, 0, 0, 0]),
        "V" => d(1.0, [2, 1, -3, -1, 0, 0, 0]),
        "F" => d(1.0, [-2, 1, 4, 2, 0, 0, 0]),
        "ohm" | "Ohm" => d(1.0, [2, 1, -3, -2, 0, 0, 0]),
        "S" => d(1.0, [-2, 1, 3, 2, 0, 0, 0]),
        "Wb" => d(1.0, [2, 1, -2, -1, 0, 0, 0]),
        "T" => d(1.0, [0, 1, -2, -1, 0, 0, 0]),
        "H" => d(1.0, [2, 1, -2, -2, 0, 0, 0]),
        "lm" => d(1.0, [0, 0, 0, 0, 0, 1, 1]),
        "lx" => d(1.0, [-2, 0, 0, 0, 0, 1, 1]),
        "Bq" => d(1.0, [0, 0, -1, 0, 0, 0, 0]),
        "Gy" | "Sv" => d(1.0, [2, 0, -2, 0, 0, 0, 0]),
        // Common non-SI units
        "L" | "l" => d(1e-3, [3, 0, 0, 0, 0, 0, 0]),
        "t" => d(1e3, DIMS_M),
        "bar" => d(1e5, [-1, 1, -2, 0, 0, 0, 0]),
        "atm" => d(101_325.0, [-1, 1, -2, 0, 0, 0, 0]),
        "torr" => d(133.322_368_421_052_63, [-1, 1, -2, 0, 0, 0, 0]),
        "psi" => d(6_894.757_293_168_361, [-1, 1, -2, 0, 0, 0, 0]),
        "eV" => d(1.602_176_634e-19, [2, 1, -2, 0, 0, 0, 0]),
        // Time (ADR-0037) and angles (dimensionless)
        "min" => d(60.0, DIMS_T),
        "hr" => d(3_600.0, DIMS_T),
        "d" => d(86_400.0, DIMS_T),
        "yr" => d(31_557_600.0, DIMS_T),
        "rad" => d(1.0, [0; 7]),
        "deg" => d(std::f64::consts::PI / 180.0, [0; 7]),
        "arcmin" => d(std::f64::consts::PI / 10_800.0, [0; 7]),
        "arcsec" => d(std::f64::consts::PI / 648_000.0, [0; 7]),
        // Imperial and everyday units
        "mile" => d(1_609.344, DIMS_L),
        "yd" => d(0.9144, DIMS_L),
        "ft" => d(0.3048, DIMS_L),
        "inch" => d(0.0254, DIMS_L),
        "nmi" => d(1_852.0, DIMS_L),
        "lb" => d(0.453_592_37, DIMS_M),
        "oz" => d(0.028_349_523_125, DIMS_M),
        "gal" => d(3.785_411_784e-3, [3, 0, 0, 0, 0, 0, 0]),
        "qt" => d(9.463_529_46e-4, [3, 0, 0, 0, 0, 0, 0]),
        "pt" => d(4.731_764_73e-4, [3, 0, 0, 0, 0, 0, 0]),
        "mph" => d(0.447_04, [1, 0, -1, 0, 0, 0, 0]),
        "knot" => d(0.514_444_444_444_444_5, [1, 0, -1, 0, 0, 0, 0]),
        // Astronomy (ADR-0037): lengths, jansky = W m-2 Hz-1
        "AU" | "au" => d(1.495_978_707e11, DIMS_L),
        "pc" => d(3.085_677_581_491_367e16, DIMS_L),
        "ly" => d(9.460_730_472_580_8e15, DIMS_L),
        "Jy" => d(1e-26, [0, 1, -2, 0, 0, 0, 0]),
        _ => None,
    }
}

/// The SI prefixes (longest first, so `da` wins over `d` and `µ` over
/// `u`): token → factor.
const UNIT_PREFIXES: &[(&str, f64)] = &[
    ("da", 1e1),
    ("Y", 1e24),
    ("Z", 1e21),
    ("E", 1e18),
    ("P", 1e15),
    ("T", 1e12),
    ("G", 1e9),
    ("M", 1e6),
    ("k", 1e3),
    ("h", 1e2),
    ("d", 1e-1),
    ("c", 1e-2),
    ("m", 1e-3),
    ("µ", 1e-6),
    ("u", 1e-6),
    ("n", 1e-9),
    ("p", 1e-12),
    ("f", 1e-15),
    ("a", 1e-18),
    ("z", 1e-21),
    ("y", 1e-24),
];

/// A unit token with its prefix resolved: exact table match first
/// (`kg` is the kilogram, `Pa` the pascal, `cd` the candela), then a
/// prefix plus a table unit (`km`, `ms`, `µm`, `MPa`, `dam`).
fn unit_def_with_prefix(token: &str) -> Option<UnitDef> {
    if let Some(def) = unit_def(token) {
        return Some(def);
    }
    for (prefix, p) in UNIT_PREFIXES {
        if let Some(rest) = token.strip_prefix(prefix) {
            if let Some(UnitDef { factor, dims }) = unit_def(rest) {
                return Some(UnitDef {
                    factor: p * factor,
                    dims,
                });
            }
        }
    }
    None
}

/// The SI spelling of a dims vector (ADR-0046): the exact derived
/// name when the dims match one (`N`, `W`, `Pa`, …), else the composed
/// base form (`m/s^2`, `kg m/s^2`, `1/s`).
pub fn si_unit_str(dims: Dims) -> String {
    const DERIVED: &[(Dims, &str)] = &[
        ([0, 0, -1, 0, 0, 0, 0], "Hz"),
        ([1, 1, -2, 0, 0, 0, 0], "N"),
        ([-1, 1, -2, 0, 0, 0, 0], "Pa"),
        ([2, 1, -2, 0, 0, 0, 0], "J"),
        ([2, 1, -3, 0, 0, 0, 0], "W"),
        ([0, 0, 1, 1, 0, 0, 0], "C"),
        ([2, 1, -3, -1, 0, 0, 0], "V"),
        ([-2, 1, 4, 2, 0, 0, 0], "F"),
        ([2, 1, -3, -2, 0, 0, 0], "ohm"),
        ([-2, 1, 3, 2, 0, 0, 0], "S"),
        ([2, 1, -2, -1, 0, 0, 0], "Wb"),
        ([0, 1, -2, -1, 0, 0, 0], "T"),
        ([2, 1, -2, -2, 0, 0, 0], "H"),
        ([0, 0, 0, 0, 0, 1, 1], "lm"),
        ([-2, 0, 0, 0, 0, 1, 1], "lx"),
        ([2, 0, -2, 0, 0, 0, 0], "Gy"),
    ];
    if dims == [0; 7] {
        return String::new();
    }
    for (d, name) in DERIVED {
        if *d == dims {
            return (*name).to_string();
        }
    }
    let base = [
        ("m", 0),
        ("kg", 1),
        ("s", 2),
        ("A", 3),
        ("K", 4),
        ("mol", 5),
        ("cd", 6),
    ];
    let mut pos = Vec::new();
    let mut neg = Vec::new();
    for (name, i) in base {
        let e = dims[i];
        if e > 0 {
            pos.push(if e == 1 {
                name.to_string()
            } else {
                format!("{name}^{e}")
            });
        } else if e < 0 {
            neg.push(if e == -1 {
                name.to_string()
            } else {
                format!("{name}^{}", -e)
            });
        }
    }
    let head = if pos.is_empty() {
        "1".to_string()
    } else {
        pos.join(" ")
    };
    if neg.is_empty() {
        head
    } else {
        format!("{head}/{}", neg.join(" "))
    }
}

/// Is the token a unit (with its prefix resolved)? The frontends use
/// this so the autocomplete never hijacks a unit-ending entry
/// (ADR-0046): `5 m` plus Enter evaluates instead of completing `m`
/// to `m_P(`.
pub fn is_unit_token(token: &str) -> bool {
    unit_def_with_prefix(token).is_some()
}

/// The old unit_suffix spelling: no callers exist today; kept
/// deliberately as the SI-factor helper for the ADR-0046 units work.
#[allow(dead_code)]
fn unit_factor(token: &str) -> Option<f64> {
    unit_def_with_prefix(token).map(|u| u.factor)
}

/// Deterministic Miller-Rabin on u64: this witness set decides every
/// n < 2^64 exactly (no probabilistic error), so primality is exact on
/// the whole range f64 can address (ADR-0042).
fn is_prime_u64(n: u64) -> bool {
    const WITNESSES: [u64; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];
    if n < 2 {
        return false;
    }
    for p in WITNESSES {
        if n.is_multiple_of(p) {
            return n == p;
        }
    }
    let mut d = n - 1;
    let mut s = 0u32;
    while d.is_multiple_of(2) {
        d /= 2;
        s += 1;
    }
    'witness: for a in WITNESSES {
        let mut x = mod_pow_u64(a, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }
        for _ in 1..s {
            x = mul_mod_u64(x, x, n);
            if x == n - 1 {
                continue 'witness;
            }
        }
        return false;
    }
    true
}

/// (base ^ exp) mod m with u128 intermediates - no overflow for any u64
/// input.
fn mod_pow_u64(mut base: u64, mut exp: u64, m: u64) -> u64 {
    if m == 1 {
        return 0;
    }
    let mut acc = 1u64;
    base %= m;
    while exp > 0 {
        if !exp.is_multiple_of(2) {
            acc = mul_mod_u64(acc, base, m);
        }
        base = mul_mod_u64(base, base, m);
        exp /= 2;
    }
    acc
}

fn mul_mod_u64(a: u64, b: u64, m: u64) -> u64 {
    ((a as u128 * b as u128) % m as u128) as u64
}

/// Pollard rho (Floyd-style stepping): a nontrivial factor of composite n.
/// Degenerate runs (the cycle swallowed n itself) retry with the next
/// polynomial x^2 + c.
fn pollard_rho(n: u64) -> u64 {
    let mut c = 1u64;
    loop {
        let step = |x: u64| (mul_mod_u64(x, x, n) + c) % n;
        let mut x = 2u64;
        let mut y = 2u64;
        let mut d = 1u64;
        while d == 1 {
            x = step(x);
            y = step(step(y));
            d = gcd_u64(x.abs_diff(y), n);
        }
        if d != n {
            return d;
        }
        c += 1;
    }
}

fn gcd_u64(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a
}

/// The prime factorization of n >= 1 as (prime, exponent) pairs ascending:
/// small primes by trial division, then splits proved prime with the exact
/// Miller-Rabin. Powers stay grouped, so 360 is 2^3 * 3^2 * 5.
fn prime_factorization(mut n: u64) -> Vec<(u64, u32)> {
    let mut out: Vec<(u64, u32)> = Vec::new();
    for p in [
        2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83,
        89, 97,
    ] {
        if n.is_multiple_of(p) {
            let mut k = 0u32;
            while n.is_multiple_of(p) {
                n /= p;
                k += 1;
            }
            out.push((p, k));
        }
    }
    if n == 1 {
        return out;
    }
    let mut stack = vec![n];
    let mut found: Vec<u64> = Vec::new();
    while let Some(m) = stack.pop() {
        if is_prime_u64(m) {
            found.push(m);
            continue;
        }
        let d = pollard_rho(m);
        stack.push(d);
        stack.push(m / d);
    }
    found.sort_unstable();
    for p in found {
        match out.last_mut() {
            Some(last) if last.0 == p => last.1 += 1,
            _ => out.push((p, 1)),
        }
    }
    out
}

/// Built-in constants (pi, e, tau, phi), resolved when a name isn't in the
/// environment.
fn builtin_const(name: &str) -> Option<Value> {
    match name {
        "pi" => Some(Value::float(std::f64::consts::PI)),
        "e" => Some(Value::float(std::f64::consts::E)),
        "tau" => Some(Value::float(std::f64::consts::TAU)),
        "phi" => Some(Value::float(std::f64::consts::GOLDEN_RATIO)),
        // The imaginary unit (ADR-0043): `i` is a constant like `pi`,
        // and `4i` is its literal spelling. The one reserved name
        // (ADR-0065): assignment refuses it, so no store can shadow it.
        "i" => Some(Value::Complex(Complex::new(0.0, 1.0))),
        // The quaternion units (ADR-0085): `j` and `k` complete the
        // literal `1 + 2i + 3j + 4k`. Reserved like `i` (ADR-0065's
        // mechanics), so `3j` always means the unit.
        "j" => Some(Value::Quaternion {
            w: 0.0,
            x: 0.0,
            y: 1.0,
            z: 0.0,
        }),
        "k" => Some(Value::Quaternion {
            w: 0.0,
            x: 0.0,
            y: 0.0,
            z: 1.0,
        }),
        // Astronomy constants (ADR-0037): SI values throughout - metres,
        // seconds, kilograms, watts. Shadowable like `pi` (resolution
        // order: user variable, user constant, builtin).
        "au" => Some(Value::float(1.495_978_707e11)),
        "pc" => Some(Value::float(3.085_677_581_491_367e16)),
        "ly" => Some(Value::float(9.460_730_472_580_8e15)),
        "c" => Some(Value::float(2.997_924_58e8)),
        "g" => Some(Value::float(9.806_65)),
        "h" => Some(Value::float(6.626_070_15e-34)),
        "h_bar" => Some(Value::float(
            6.626_070_15e-34 / (2.0 * std::f64::consts::PI),
        )),
        "k_b" => Some(Value::float(1.380_649e-23)),
        "sigma_sb" => Some(Value::float(5.670_374_419e-8)),
        "m_sun" => Some(Value::float(1.988_47e30)),
        "r_sun" => Some(Value::float(6.957e8)),
        "l_sun" => Some(Value::float(3.828e26)),
        "m_earth" => Some(Value::float(5.972_2e24)),
        "r_earth" => Some(Value::float(6.371e6)),
        // Lunar mass/radius (IAU, ADR-0045): SI like the solar ones.
        "m_moon" => Some(Value::float(7.342e22)),
        "r_moon" => Some(Value::float(1.737_4e6)),
        // Physical constants (ADR-0042): CODATA 2022 values, SI units
        // throughout (eV in joules, atm in pascals). Shadowable like `pi`
        // - a user `const` wins by the resolution order.
        "G" => Some(Value::float(6.6743e-11)),
        "gamma" => Some(Value::float(std::f64::consts::EULER_GAMMA)),
        "q_e" => Some(Value::float(1.602_176_634e-19)),
        "ev" => Some(Value::float(1.602_176_634e-19)),
        "eps_0" => Some(Value::float(8.854_187_812_8e-12)),
        "mu_0" => Some(Value::float(1.256_637_062_12e-6)),
        "z_0" => Some(Value::float(376.730_313_668)),
        "m_e" => Some(Value::float(9.109_383_713_9e-31)),
        "m_p" => Some(Value::float(1.672_621_925_95e-27)),
        "m_n" => Some(Value::float(1.674_927_500_56e-27)),
        "m_u" => Some(Value::float(1.660_539_068_92e-27)),
        "a_0" => Some(Value::float(5.291_772_105_44e-11)),
        "alpha" => Some(Value::float(7.297_352_564_3e-3)),
        "r_inf" => Some(Value::float(10_973_731.568_16)),
        "mu_b" => Some(Value::float(9.274_010_078_3e-24)),
        "n_a" => Some(Value::float(6.022_140_76e23)),
        "faraday" => Some(Value::float(96_485.332_12)),
        "r_gas" => Some(Value::float(8.314_462_618_153_24)),
        "atm" => Some(Value::float(101_325.0)),
        "wien" => Some(Value::float(2.897_771_955e-3)),
        "phi_0" => Some(Value::float(2.067_833_848e-15)),
        // The rest of the standard CODATA 2022 set (ADR-0045), SI units
        // like their peers: Planck mass/length/time, the classical
        // electron radius, the Compton wavelength, the nuclear magneton.
        "m_P" => Some(Value::float(2.176_434e-8)),
        "l_P" => Some(Value::float(1.616_255e-35)),
        "t_P" => Some(Value::float(5.391_247e-44)),
        "r_e" => Some(Value::float(2.817_940_320_5e-15)),
        "lambda_c" => Some(Value::float(2.426_310_238_67e-12)),
        "mu_n" => Some(Value::float(5.050_783_699e-27)),
        _ => None,
    }
}

/// The group a builtin constant belongs to, mirroring the guide's
/// tables, what the constants browsers (ADR-0045) use to organize
/// their lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstGroup {
    Math,
    Astronomy,
    Physics,
    Chemistry,
}

/// The SI value of a builtin constant, for the constants browsers
/// (ADR-0045): the same resolution the evaluator uses, so a browser can
/// never show a value the language would not evaluate. Constants with
/// non-float values (the imaginary unit `i`) return `None`.
pub fn builtin_constant_value(name: &str) -> Option<f64> {
    match builtin_const(name) {
        Some(Value::Float(x)) => Some(x),
        _ => None,
    }
}

/// Every builtin constant with its group, the single source of truth
/// for the frontends' browsers: name and group, sorted by name. The
/// values come from [`builtin_const`] via the evaluator's name
/// resolution, so the browser can never drift from what evaluates.
pub fn builtin_constant_groups() -> &'static [(&'static str, ConstGroup)] {
    &[
        ("G", ConstGroup::Physics),
        ("a_0", ConstGroup::Physics),
        ("alpha", ConstGroup::Physics),
        ("atm", ConstGroup::Chemistry),
        ("au", ConstGroup::Astronomy),
        ("c", ConstGroup::Astronomy),
        ("e", ConstGroup::Math),
        ("eps_0", ConstGroup::Physics),
        ("ev", ConstGroup::Physics),
        ("faraday", ConstGroup::Chemistry),
        ("g", ConstGroup::Astronomy),
        ("gamma", ConstGroup::Math),
        ("h", ConstGroup::Astronomy),
        ("h_bar", ConstGroup::Astronomy),
        ("i", ConstGroup::Math),
        ("j", ConstGroup::Math),
        ("k", ConstGroup::Math),
        ("k_b", ConstGroup::Astronomy),
        ("l_P", ConstGroup::Physics),
        ("l_sun", ConstGroup::Astronomy),
        ("lambda_c", ConstGroup::Physics),
        ("ly", ConstGroup::Astronomy),
        ("m_P", ConstGroup::Physics),
        ("m_e", ConstGroup::Physics),
        ("m_earth", ConstGroup::Astronomy),
        ("m_moon", ConstGroup::Astronomy),
        ("m_n", ConstGroup::Physics),
        ("m_p", ConstGroup::Physics),
        ("m_sun", ConstGroup::Astronomy),
        ("m_u", ConstGroup::Physics),
        ("mu_0", ConstGroup::Physics),
        ("mu_b", ConstGroup::Physics),
        ("mu_n", ConstGroup::Physics),
        ("n_a", ConstGroup::Chemistry),
        ("pc", ConstGroup::Astronomy),
        ("phi", ConstGroup::Math),
        ("phi_0", ConstGroup::Physics),
        ("pi", ConstGroup::Math),
        ("q_e", ConstGroup::Physics),
        ("r_e", ConstGroup::Physics),
        ("r_earth", ConstGroup::Astronomy),
        ("r_gas", ConstGroup::Chemistry),
        ("r_inf", ConstGroup::Physics),
        ("r_moon", ConstGroup::Astronomy),
        ("r_sun", ConstGroup::Astronomy),
        ("sigma_sb", ConstGroup::Astronomy),
        ("t_P", ConstGroup::Physics),
        ("tau", ConstGroup::Math),
        ("wien", ConstGroup::Physics),
        ("z_0", ConstGroup::Physics),
    ]
}

/// What kind of thing a builtin catalog entry names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogKind {
    Function,
    Constant,
}

// --- data platform: statistics, distributions, and tests (ADR-0044) --

/// The median of a sorted slice (the `mean`-style middle for the
/// five-number summary and quartiles).
pub(crate) fn median_sorted(xs: &[f64]) -> f64 {
    let n = xs.len();
    if n % 2 == 1 {
        xs[n / 2]
    } else {
        (xs[n / 2 - 1] + xs[n / 2]) / 2.0
    }
}

/// The k-th quartile, TI-style median-of-halves (ADR-0044): Q1 is the
/// median of the lower half, Q3 of the upper; the halves include the
/// middle element when the count is odd.
pub(crate) fn quartile_sorted(xs: &[f64], k: u32) -> f64 {
    let n = xs.len();
    let (lo, hi) = if n % 2 == 1 {
        (n / 2 + 1, n / 2)
    } else {
        (n / 2, n / 2)
    };
    match k {
        1 => median_sorted(&xs[..lo]),
        3 => median_sorted(&xs[hi..]),
        _ => median_sorted(xs),
    }
}

/// The least-squares fit of `ys ~ a*x + b` plus Pearson's r (ADR-0044).
/// Two or more points, at least two distinct x values. Returns (a, b, r).
pub(crate) fn linear_fit(xs: &[f64], ys: &[f64]) -> Result<(f64, f64, f64), EpherError> {
    let n = xs.len();
    if n < 2 {
        return Err(domain_error(
            "err-domain-linear-fit-needs-2-points",
            "linear fit needs at least 2 points",
            vec![],
        ));
    }
    let mx = xs.iter().sum::<f64>() / n as f64;
    let my = ys.iter().sum::<f64>() / n as f64;
    let mut sxx = 0.0;
    let mut sxy = 0.0;
    let mut syy = 0.0;
    for (x, y) in xs.iter().zip(ys.iter()) {
        let dx = x - mx;
        let dy = y - my;
        sxx += dx * dx;
        sxy += dx * dy;
        syy += dy * dy;
    }
    if sxx == 0.0 {
        return Err(domain_error(
            "err-domain-linear-fit-needs-distinct-x",
            "linear fit needs at least 2 distinct x values",
            vec![],
        ));
    }
    let a = sxy / sxx;
    let b = my - a * mx;
    let r = if syy == 0.0 {
        // every y equal: a horizontal line fits perfectly
        1.0
    } else {
        (sxy / (sxx * syy).sqrt()).clamp(-1.0, 1.0)
    };
    Ok((a, b, r))
}

/// The regression family (ADR-0054): the models real calculators fit
/// on a list pair. `Exponential` fits `y = a·e^(bx)` (y > 0), `Power`
/// fits `y = a·x^b` (x, y > 0), `Logarithmic` fits `y = a + b·ln(x)`
/// (x > 0), each through a linear fit on the transformed pair, and r
/// is the correlation of that linearized fit, which is what TI and
/// NumWorks report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FitKind {
    Linear,
    Quadratic,
    Exponential,
    Power,
    Logarithmic,
}

/// A fitted model: the coefficients (`c` only for the quadratic) and
/// the reported r. `Fit::eval` draws the overlay; `Fit::caption` is
/// the display string the `*reg` builtins return.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fit {
    pub kind: FitKind,
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub r: f64,
}

impl Fit {
    /// The model's value at x. Outside the domain of a transformed
    /// model (`Power`/`Logarithmic` at x <= 0) the value is NaN, which
    /// renderers skip like any other hole.
    pub fn eval(&self, x: f64) -> f64 {
        match self.kind {
            FitKind::Linear => self.a * x + self.b,
            FitKind::Quadratic => (self.a * x + self.b) * x + self.c,
            FitKind::Exponential => self.a * (self.b * x).exp(),
            FitKind::Power => {
                if x > 0.0 {
                    self.a * x.powf(self.b)
                } else {
                    f64::NAN
                }
            }
            FitKind::Logarithmic => {
                if x > 0.0 {
                    self.a + self.b * x.ln()
                } else {
                    f64::NAN
                }
            }
        }
    }

    /// The display string: the same `y = a*x + b (r = r)` spelling
    /// `linreg` has always returned, extended per model.
    pub fn caption(&self) -> String {
        match self.kind {
            FitKind::Linear => {
                format!(
                    "y = {}*x + {} (r = {})",
                    stat_str(self.a),
                    stat_str(self.b),
                    stat_str(self.r)
                )
            }
            FitKind::Quadratic => format!(
                "y = {}*x^2 + {}*x + {} (r = {})",
                stat_str(self.a),
                stat_str(self.b),
                stat_str(self.c),
                stat_str(self.r)
            ),
            FitKind::Exponential => format!(
                "y = {}*e^({}*x) (r = {})",
                stat_str(self.a),
                stat_str(self.b),
                stat_str(self.r)
            ),
            FitKind::Power => {
                format!(
                    "y = {}*x^{} (r = {})",
                    stat_str(self.a),
                    stat_str(self.b),
                    stat_str(self.r)
                )
            }
            FitKind::Logarithmic => format!(
                "y = {} + {}*ln(x) (r = {})",
                stat_str(self.a),
                stat_str(self.b),
                stat_str(self.r)
            ),
        }
    }
}

/// Fit one of the regression models to a list pair (ADR-0054).
pub fn fit_regression(kind: FitKind, xs: &[f64], ys: &[f64]) -> Result<Fit, EpherError> {
    if xs.len() != ys.len() {
        return Err(EpherError::Type(KeyedMessage::new(
            "err-type-the-fit-needs-two-same-length-lists-got",
            "the fit needs two same-length lists, got {left} and {right}",
            vec![
                ("left", xs.len().to_string()),
                ("right", ys.len().to_string()),
            ],
        )));
    }
    match kind {
        FitKind::Linear => {
            let (a, b, r) = linear_fit(xs, ys)?;
            Ok(Fit {
                kind,
                a,
                b,
                c: 0.0,
                r,
            })
        }
        FitKind::Quadratic => {
            if xs.len() < 3 {
                return Err(domain_error(
                    "err-domain-quadratic-fit-needs-3-points",
                    "quadratic fit needs at least 3 points",
                    vec![],
                ));
            }
            // The normal equations of the Vandermonde design [x² x 1]:
            // solve the 3×3 Gram system for [a, b, c].
            let (mut s0, mut s1, mut s2, mut s3, mut s4) = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
            let (mut t0, mut t1, mut t2) = (0.0f64, 0.0f64, 0.0f64);
            for (x, y) in xs.iter().zip(ys.iter()) {
                let x2 = x * x;
                s0 += 1.0;
                s1 += x;
                s2 += x2;
                s3 += x2 * x;
                s4 += x2 * x2;
                t0 += y;
                t1 += x * y;
                t2 += x2 * y;
            }
            let Some([a, b, c]) = solve3([[s4, s3, s2], [s3, s2, s1], [s2, s1, s0]], [t2, t1, t0])
            else {
                return Err(domain_error(
                    "err-domain-quadratic-fit-needs-distinct-x",
                    "quadratic fit needs at least 3 distinct x values",
                    vec![],
                ));
            };
            let fitted: Vec<f64> = xs.iter().map(|&x| (a * x + b) * x + c).collect();
            let r = pearson(ys, &fitted);
            Ok(Fit { kind, a, b, c, r })
        }
        FitKind::Exponential => {
            if xs.len() < 2 {
                return Err(domain_error(
                    "err-domain-exponential-fit-needs-2-points",
                    "exponential fit needs at least 2 points",
                    vec![],
                ));
            }
            if ys.iter().any(|&y| y <= 0.0) {
                return Err(domain_error(
                    "err-domain-exponential-fit-needs-positive-y",
                    "exponential fit needs y > 0 (the model is y = a*e^(b*x))",
                    vec![],
                ));
            }
            let ly: Vec<f64> = ys.iter().map(|y| y.ln()).collect();
            let (b, ln_a, r) = linear_fit(xs, &ly)?;
            if ln_a > 700.0 {
                return Err(domain_error(
                    "err-domain-exponential-fit-overflows",
                    "the exponential fit overflows",
                    vec![],
                ));
            }
            Ok(Fit {
                kind,
                a: ln_a.exp(),
                b,
                c: 0.0,
                r,
            })
        }
        FitKind::Power => {
            if xs.len() < 2 {
                return Err(domain_error(
                    "err-domain-power-fit-needs-2-points",
                    "power fit needs at least 2 points",
                    vec![],
                ));
            }
            if xs.iter().any(|&x| x <= 0.0) || ys.iter().any(|&y| y <= 0.0) {
                return Err(domain_error(
                    "err-domain-power-fit-needs-positive-x-y",
                    "power fit needs x > 0 and y > 0 (the model is y = a*x^b)",
                    vec![],
                ));
            }
            let lx: Vec<f64> = xs.iter().map(|x| x.ln()).collect();
            let ly: Vec<f64> = ys.iter().map(|y| y.ln()).collect();
            let (b, ln_a, r) = linear_fit(&lx, &ly)?;
            if ln_a > 700.0 {
                return Err(domain_error(
                    "err-domain-power-fit-overflows",
                    "the power fit overflows",
                    vec![],
                ));
            }
            Ok(Fit {
                kind,
                a: ln_a.exp(),
                b,
                c: 0.0,
                r,
            })
        }
        FitKind::Logarithmic => {
            if xs.len() < 2 {
                return Err(domain_error(
                    "err-domain-logarithmic-fit-needs-2-points",
                    "logarithmic fit needs at least 2 points",
                    vec![],
                ));
            }
            if xs.iter().any(|&x| x <= 0.0) {
                return Err(domain_error(
                    "err-domain-logarithmic-fit-needs-positive-x",
                    "logarithmic fit needs x > 0 (the model is y = a + b*ln(x))",
                    vec![],
                ));
            }
            let lx: Vec<f64> = xs.iter().map(|x| x.ln()).collect();
            let (b, a, r) = linear_fit(&lx, ys)?;
            Ok(Fit {
                kind,
                a,
                b,
                c: 0.0,
                r,
            })
        }
    }
}

/// The Pearson correlation of an already-transformed pair, with the
/// degenerate conventions `linear_fit` uses: a constant side fits
/// perfectly.
fn pearson(xs: &[f64], ys: &[f64]) -> f64 {
    let n = xs.len() as f64;
    let mx = xs.iter().sum::<f64>() / n;
    let my = ys.iter().sum::<f64>() / n;
    let (mut sxx, mut sxy, mut syy) = (0.0f64, 0.0f64, 0.0f64);
    for (x, y) in xs.iter().zip(ys.iter()) {
        let dx = x - mx;
        let dy = y - my;
        sxx += dx * dx;
        sxy += dx * dy;
        syy += dy * dy;
    }
    if sxx == 0.0 || syy == 0.0 {
        return 1.0;
    }
    (sxy / (sxx * syy).sqrt()).clamp(-1.0, 1.0)
}

/// Solve a 3×3 system by Gaussian elimination with partial pivoting.
/// Own code by the reuse ladder's last resort (ADR-0054): a plain-float
/// 3×3 solve is ~20 lines, and pulling in a linear-algebra crate for it
/// (nalgebra, statrs) would out-weigh the feature.
fn solve3(m: [[f64; 3]; 3], v: [f64; 3]) -> Option<[f64; 3]> {
    let mut a = m;
    let mut b = v;
    for col in 0..3 {
        let pivot = (col..3).max_by(|&i, &j| a[i][col].total_cmp(&a[j][col]))?;
        if a[pivot][col] == 0.0 {
            return None; // singular: duplicate x values
        }
        a.swap(col, pivot);
        b.swap(col, pivot);
        for row in (col + 1)..3 {
            let f = a[row][col] / a[col][col];
            // The pivot row is copied first: rows below the pivot never
            // overlap it, and a plain double index would fight the borrow
            // checker on the way to the iterator form.
            let pivot = a[col];
            for (target, &p) in a[row].iter_mut().zip(pivot.iter()).skip(col) {
                *target -= f * p;
            }
            b[row] -= f * b[col];
        }
    }
    let mut x = [0.0f64; 3];
    for row in (0..3).rev() {
        let sum: f64 = (row + 1..3).map(|k| a[row][k] * x[k]).sum();
        x[row] = (b[row] - sum) / a[row][row];
    }
    Some(x)
}

/// The F distribution CDF through the incomplete beta (ADR-0054):
/// P(F <= f; d1, d2) = I_x(d1/2, d2/2) at x = d1·f / (d1·f + d2).
fn f_cdf(f: f64, d1: f64, d2: f64) -> f64 {
    if f <= 0.0 {
        return 0.0;
    }
    let x = d1 * f / (d1 * f + d2);
    regularized_beta(d1 / 2.0, d2 / 2.0, x)
}

/// Extract the `(xs, ys)` pair the regression builtins fit: two
/// same-length lists of numbers.
fn reg_pair(name: &str, args: &[Value]) -> Result<(Vec<f64>, Vec<f64>), EpherError> {
    let to = |items: &Value| -> Result<Vec<f64>, EpherError> {
        let Value::List(items) = items else {
            return Err(EpherError::Type(KeyedMessage::new(
                "err-type-expects-two-same-length-lists-got-arguments",
                "{name} expects two same-length lists, got {got} argument(s)",
                vec![("name", name.to_string()), ("got", args.len().to_string())],
            )));
        };
        let mut out = Vec::with_capacity(items.len());
        for item in items {
            match item {
                Value::Float(x) => out.push(*x),
                other => {
                    return Err(EpherError::Type(KeyedMessage::new(
                        "err-type-expects-numbers-got",
                        "{name} expects numbers, got {got}",
                        vec![("name", name.to_string()), ("got", format!("{:?}", other))],
                    )))
                }
            }
        }
        Ok(out)
    };
    match args {
        [a, b] if matches!(a, Value::List(_)) && matches!(b, Value::List(_)) => {
            let xs = to(a)?;
            let ys = to(b)?;
            if xs.len() != ys.len() {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-argument-lists-have-different-lengths",
                    "{name} lists have different lengths: {left} and {right}",
                    vec![
                        ("name", name.to_string()),
                        ("left", xs.len().to_string()),
                        ("right", ys.len().to_string()),
                    ],
                )));
            }
            Ok((xs, ys))
        }
        _ => Err(EpherError::Type(KeyedMessage::new(
            "err-type-expects-two-same-length-lists-got-arguments",
            "{name} expects two same-length lists, got {got} argument(s)",
            vec![("name", name.to_string()), ("got", args.len().to_string())],
        ))),
    }
}

/// The regularized upper incomplete gamma Q(a, x) = 1 - P(a, x), by
/// puruspe's NR-style
/// `gammq` (continued fraction below the switch, Gauss-Legendre
/// quadrature for large a), direct in the tail so extreme survivors
/// keep their digits (ADR-0052). Pure f64, deterministic, wasm-safe.
fn regularized_gamma_q(a: f64, x: f64) -> f64 {
    puruspe::gammq(a, x)
}

/// Lanczos ln(gamma), puruspe's double-precision implementation
/// (Fukushima-class, ~eps relative).
fn ln_gamma(x: f64) -> f64 {
    puruspe::ln_gamma(x)
}

/// The regularized incomplete beta I_x(a, b), puruspe's NR-style
/// `betai`: for a, b > 0 and x clamped into [0, 1] (the crate's
/// betai asserts on its domain, so the clamp lives here).
fn regularized_beta(a: f64, b: f64, x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    puruspe::betai(a, b, x)
}

/// The standard normal CDF through the complementary error function:
/// norm_cdf(x) = 0.5*erfc(-x/sqrt(2)), puruspe's erfcx-based erfc,
/// which keeps relative accuracy deep into the tails (down to the
/// underflow floor) instead of cancelling 1 - tiny. Exact at 0. The
/// inverse CDF is Acklam's rational approximation (1.15e-9) polished
/// by Newton steps against the tail-space survivor.
fn norm_cdf(x: f64) -> f64 {
    if x.is_nan() {
        return f64::NAN;
    }
    if x == 0.0 {
        return 0.5;
    }
    // 0.5*erfc(-x/sqrt(2)): erfc is accurate on both sides, no
    // cancellation against 1 - tiny.
    0.5 * puruspe::erfc(-x / std::f64::consts::SQRT_2)
}

fn inv_norm(p: f64) -> f64 {
    const A: [f64; 6] = [
        -3.969683028665376e1,
        2.209460984245205e2,
        -2.759285104469687e2,
        1.38357751867269e2,
        -3.066479806614716e1,
        2.506628277459239,
    ];
    const B: [f64; 5] = [
        -5.447609879822406e1,
        1.615858368580409e2,
        -1.556989798598866e2,
        6.680131188771972e1,
        -1.328068155288572e1,
    ];
    const C: [f64; 6] = [
        -7.784894002430293e-3,
        -3.223964580411365e-1,
        -2.400758277161838,
        -2.549732539343734,
        4.374664141464968,
        2.938163982698783,
    ];
    const D: [f64; 4] = [
        7.784695709041462e-3,
        3.224671290700398e-1,
        2.445134137142996,
        3.754408661907416,
    ];
    if p <= 0.0 {
        return f64::NEG_INFINITY;
    }
    if p >= 1.0 {
        return f64::INFINITY;
    }
    // Acklam's rational approximation (1.15e-9 class), polished by
    // Newton against the gamma-based tail below. The polish runs in
    // tail space (ADR-0052): g(x) = 0.5*q(0.5, x^2/2) is the survivor
    // for both signs, so the target is min(p, 1-p). Polishing against
    // norm_cdf(x) = 1 - 0.5*q would lose the tail's digits once the
    // CDF saturates toward 1, which stalled extreme quantiles (p ~
    // 1 - 1e-10 and beyond) at 1e-8 relative error.
    let x = if p < 0.02425 {
        let q = (-2.0 * p.ln()).sqrt();
        (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    } else if p > 0.97575 {
        let q = (-2.0 * (1.0 - p).ln()).sqrt();
        -(((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    } else {
        let q = p - 0.5;
        let r = q * q;
        q * (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5])
            / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    };
    if p == 0.5 {
        return 0.0;
    }
    let target = if p > 0.5 { 1.0 - p } else { p };
    let mut x = x;
    for _ in 0..6 {
        // g(x) = 0.5*q(0.5, x^2/2) is even, so the derivative is
        // -sign(x)*pdf(x) and the Newton step is
        // x += (g - target) / (sign(x) * pdf(x)).
        let g = 0.5 * puruspe::erfc(x.abs() / std::f64::consts::SQRT_2);
        let denom = norm_pdf(x) * x.signum();
        if denom == 0.0 {
            break;
        }
        let step = (g - target) / denom;
        if step.abs() <= 5e-15 * x.abs().max(1.0) {
            break;
        }
        x += step;
    }
    x
}

fn norm_pdf(x: f64) -> f64 {
    (-0.5 * x * x).exp() / std::f64::consts::TAU.sqrt()
}

/// The Student t CDF (regularized incomplete beta: t_cdf = 1 - 0.5 *
/// I_{df/(df+t^2)}(df/2, 1/2)) and PDF; `invt` inverts by Newton on
/// the CDF with the PDF as the derivative.
fn t_cdf(t: f64, df: f64) -> f64 {
    if t.is_nan() {
        return f64::NAN;
    }
    let x = df / (df + t * t);
    let ib = regularized_beta(df / 2.0, 0.5, x);
    if t >= 0.0 {
        1.0 - 0.5 * ib
    } else {
        0.5 * ib
    }
}

fn t_pdf(t: f64, df: f64) -> f64 {
    (ln_gamma((df + 1.0) / 2.0)
        - ln_gamma(df / 2.0)
        - 0.5 * (df * std::f64::consts::PI).ln()
        - ((df + 1.0) / 2.0) * (1.0 + t * t / df).ln())
    .exp()
}

/// 1 - t_cdf(t) computed without cancellation: the upper tail is
/// 0.5*I for positive t, and 1 - 0.5*I for negative t (where the CDF
/// itself is the tiny 0.5*I). The survivor is what extreme upper
/// quantiles invert against (ADR-0052).
fn t_survivor(t: f64, df: f64) -> f64 {
    let ib = regularized_beta(df / 2.0, 0.5, df / (df + t * t));
    if t >= 0.0 {
        0.5 * ib
    } else {
        1.0 - 0.5 * ib
    }
}

/// The chi-squared CDF, the lower probability P(X <= x), the
/// regularized incomplete gamma P(df/2, x/2); `invchi2` inverts by
/// Newton with the PDF as the derivative.
fn chi2_cdf(x: f64, df: f64) -> f64 {
    1.0 - regularized_gamma_q(df / 2.0, x / 2.0)
}

fn chi2_pdf(x: f64, df: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    ((df / 2.0 - 1.0) * x.ln() - x / 2.0 - ln_gamma(df / 2.0) - (df / 2.0) * 2.0f64.ln()).exp()
}

/// Newton inversion of a monotone CDF with a PDF derivative, bracketed
/// by doubling (so p values near 0 or 1 still converge). The `survivor`
/// is 1 - cdf computed without cancellation (the tail), used for p >
/// 0.5: inverting the CDF directly loses the last digits once it
/// saturates toward 1, which stalled extreme quantiles at 1e-8..1e-12
/// relative error and clamped invt at the caller's bracket (ADR-0052).
/// Convergence is measured on the Newton step relative to |x|, not on
/// the CDF residual, whose size varies by orders of magnitude across
/// the tails. Degenerate probabilities (0 or 1) return the bracket
/// edge, exactly as the old bisection floor did.
fn invert_cdf(
    cdf: impl Fn(f64) -> f64,
    survivor: impl Fn(f64) -> f64,
    pdf: impl Fn(f64) -> f64,
    p: f64,
    lo: f64,
    hi: f64,
) -> f64 {
    if p <= 0.0 {
        return lo;
    }
    if p >= 1.0 {
        return hi;
    }
    let mut lo = lo;
    let mut hi = hi;
    // Straddle the root before iterating: the caller's bracket (e.g.
    // [-100, 100] for t) may lie entirely below an extreme quantile.
    if p <= 0.5 {
        for _ in 0..64 {
            if cdf(lo) >= p {
                lo = 2.0 * lo - hi;
            } else {
                break;
            }
        }
        for _ in 0..64 {
            if cdf(hi) <= p {
                hi = 2.0 * hi - lo;
            } else {
                break;
            }
        }
    } else {
        let q = 1.0 - p;
        for _ in 0..64 {
            if survivor(lo) <= q {
                lo = 2.0 * lo - hi;
            } else {
                break;
            }
        }
        for _ in 0..64 {
            if survivor(hi) >= q {
                hi = 2.0 * hi - lo;
            } else {
                break;
            }
        }
    }
    let mut x = 0.5 * (lo + hi);
    for _ in 0..200 {
        let target = if p <= 0.5 { p } else { 1.0 - p };
        let g = if p <= 0.5 { cdf(x) } else { survivor(x) };
        // f is the residual of the increasing-equivalent form: zero at
        // the root, positive below it (the survivor path flips sign).
        let f = if p <= 0.5 { g - target } else { target - g };
        if f == 0.0 {
            break;
        }
        if f < 0.0 {
            lo = x;
        } else {
            hi = x;
        }
        let d = pdf(x);
        let step = if d > 1e-300 { f / d } else { 0.0 };
        if step.abs() <= 5e-14 * x.abs().max(1.0) {
            break;
        }
        let nx = x - step;
        x = if nx > lo && nx < hi {
            nx
        } else {
            0.5 * (lo + hi)
        };
    }
    x
}

/// The binomial PDF by the numerically stable recurrence (p^i q^(n-i)
/// built up from the peak) and the Poisson PDF by the log-gamma form.
fn binom_pdf(k: i64, n: i64, p: f64) -> f64 {
    if k < 0 || k > n {
        return 0.0;
    }
    if p == 0.0 {
        return if k == 0 { 1.0 } else { 0.0 };
    }
    if p == 1.0 {
        return if k == n { 1.0 } else { 0.0 };
    }
    let log = ln_gamma(n as f64 + 1.0) - ln_gamma(k as f64 + 1.0) - ln_gamma((n - k) as f64 + 1.0)
        + k as f64 * p.ln()
        + (n - k) as f64 * (1.0 - p).ln();
    log.exp()
}

fn poisson_pdf(k: i64, lambda: f64) -> f64 {
    if k < 0 {
        return 0.0;
    }
    if lambda == 0.0 {
        return if k == 0 { 1.0 } else { 0.0 };
    }
    (k as f64 * lambda.ln() - lambda - ln_gamma(k as f64 + 1.0)).exp()
}

/// The count-typed argument of the discrete distributions.
fn count_arg(name: &str, v: f64) -> Result<i64, EpherError> {
    float_to_int(v).ok_or_else(|| {
        EpherError::Type(KeyedMessage::new(
            "err-type-expects-a-whole-number-got",
            "{name} expects a whole number, got {v}",
            vec![("name", name.to_string()), ("v", v.to_string())],
        ))
    })
}

/// The probability argument of a CDF inverse or a test level.
fn prob_arg(name: &str, v: f64) -> Result<f64, EpherError> {
    if !(0.0..=1.0).contains(&v) {
        return Err(domain_error(
            "err-domain-expects-probability",
            "{name} expects a probability in 0..1, got {v}",
            vec![("name", name.to_string()), ("v", v.to_string())],
        ));
    }
    Ok(v)
}

/// A data list as floats, with its length; the tests and intervals
/// take a named column.
fn data_list(name: &str, args: &[Value], arg: usize) -> Result<Vec<f64>, EpherError> {
    let v = args.get(arg).ok_or_else(|| {
        EpherError::Type(KeyedMessage::new(
            "err-type-expects-a-data-list-got-arguments",
            "{name} expects a data list, got {got} argument(s)",
            vec![("name", name.to_string()), ("got", args.len().to_string())],
        ))
    })?;
    let Value::List(items) = v else {
        return Err(EpherError::Type(KeyedMessage::new(
            "err-type-expects-a-data-list-got",
            "{name} expects a data list, got {v}",
            vec![("name", name.to_string()), ("v", v.to_string())],
        )));
    };
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        match item {
            Value::Float(x) => out.push(*x),
            other => {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-expects-numbers-in-the-list-got",
                    "{name} expects numbers in the list, got {other}",
                    vec![
                        ("name", name.to_string()),
                        ("other", format!("{:?}", other)),
                    ],
                )))
            }
        }
    }
    Ok(out)
}

/// The sample mean and the sample (n-1) standard deviation, the
/// building blocks of the tests and intervals.
fn sample_mean_std(data: &[f64]) -> (f64, f64) {
    let n = data.len();
    let mean = data.iter().sum::<f64>() / n as f64;
    let var = data.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / (n - 1) as f64;
    (mean, var.sqrt())
}

/// Two-sided p of a z statistic and a t statistic.
fn z_two_sided(z: f64) -> f64 {
    2.0 * (1.0 - norm_cdf(z.abs()))
}

fn t_two_sided(t: f64, df: f64) -> f64 {
    2.0 * (1.0 - t_cdf(t.abs(), df))
}

/// One rounded stat, for the test result strings (ADR-0044).
fn stat_str(x: f64) -> String {
    format!("{x:.4}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_string()
}

/// The `(lo, hi)` spelling of a confidence interval.
fn interval_str(lo: f64, hi: f64) -> String {
    format!("({}, {})", stat_str(lo), stat_str(hi))
}

/// One builtin name - the autocomplete/F1 index (ADR-0042). Descriptive
/// only: a name missing from the catalog still evaluates; it just does not
/// suggest. Frontends merge the session's user functions and constants on
/// top of this table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalogEntry {
    pub name: &'static str,
    pub kind: CatalogKind,
    /// How the call is spelled: `deg(x)`, or the constant's own name.
    /// Single-sourced from the language reference (ADR-0066).
    pub signature: &'static str,
    /// The one-line meaning, word for word from the reference.
    pub description: &'static str,
}

impl CatalogEntry {
    /// A constant, not a callable: how hover and completion say so
    /// without each re-matching the kind.
    pub fn is_constant(&self) -> bool {
        self.kind == CatalogKind::Constant
    }
}

/// The builtin catalog, sorted by name so suggestions appear in a stable
/// order everywhere.
static BUILTIN_CATALOG: &[CatalogEntry] = &[
    CatalogEntry {
        name: "G",
        kind: CatalogKind::Constant,
        signature: "G",
        description: "gravitational constant (m³/(kg·s²))",
    },
    CatalogEntry {
        name: "a_0",
        kind: CatalogKind::Constant,
        signature: "a_0",
        description: "Bohr radius (m)",
    },
    CatalogEntry {
        name: "abs",
        kind: CatalogKind::Function,
        signature: "abs(z)",
        description: "magnitude: for complex, distance from the origin",
    },
    CatalogEntry {
        name: "acos",
        kind: CatalogKind::Function,
        signature: "acos(z)",
        description: "inverse circular functions; real `asin(2)` falls back to complex",
    },
    CatalogEntry {
        name: "acosh",
        kind: CatalogKind::Function,
        signature: "acosh(z)",
        description: "inverse hyperbolic functions",
    },
    CatalogEntry {
        name: "alpha",
        kind: CatalogKind::Constant,
        signature: "alpha",
        description: "fine-structure constant",
    },
    CatalogEntry {
        name: "alt",
        kind: CatalogKind::Function,
        signature: "alt(body, jd, lat, lon)",
        description: "topocentric horizon coordinates, degrees",
    },
    CatalogEntry {
        name: "amort",
        kind: CatalogKind::Function,
        signature: "amort(p, r, n, k)",
        description: "balance after period `k` of an `n`-period loan",
    },
    CatalogEntry {
        name: "arg",
        kind: CatalogKind::Function,
        signature: "arg(z)",
        description: "principal argument",
    },
    CatalogEntry {
        name: "asin",
        kind: CatalogKind::Function,
        signature: "asin(z)",
        description: "inverse circular functions; real `asin(2)` falls back to complex",
    },
    CatalogEntry {
        name: "asinh",
        kind: CatalogKind::Function,
        signature: "asinh(z)",
        description: "inverse hyperbolic functions",
    },
    CatalogEntry {
        name: "atan",
        kind: CatalogKind::Function,
        signature: "atan(z)",
        description: "inverse circular functions; real `asin(2)` falls back to complex",
    },
    CatalogEntry {
        name: "atan2",
        kind: CatalogKind::Function,
        signature: "atan2(y, x)",
        description: "angle of the point `(x, y)`, quadrant-correct",
    },
    CatalogEntry {
        name: "atanh",
        kind: CatalogKind::Function,
        signature: "atanh(z)",
        description: "inverse hyperbolic functions",
    },
    CatalogEntry {
        name: "atm",
        kind: CatalogKind::Constant,
        signature: "atm",
        description: "standard atmosphere (Pa)",
    },
    CatalogEntry {
        name: "au",
        kind: CatalogKind::Constant,
        signature: "au",
        description: "astronomical unit (m)",
    },
    CatalogEntry {
        name: "az",
        kind: CatalogKind::Function,
        signature: "az(body, jd, lat, lon)",
        description: "topocentric horizon coordinates, degrees",
    },
    CatalogEntry {
        name: "big",
        kind: CatalogKind::Function,
        signature: "big(x)",
        description: "the value as an exact (big) integer",
    },
    CatalogEntry {
        name: "bin",
        kind: CatalogKind::Function,
        signature: "bin(n)",
        description: "spelling with prefix: `bin(10)` is `0b1010`; negatives keep the sign on the prefix",
    },
    CatalogEntry {
        name: "binomcdf",
        kind: CatalogKind::Function,
        signature: "binomcdf(k, n, p)",
        description: "binomial",
    },
    CatalogEntry {
        name: "binompdf",
        kind: CatalogKind::Function,
        signature: "binompdf(k, n, p)",
        description: "binomial",
    },
    CatalogEntry {
        name: "bits",
        kind: CatalogKind::Function,
        signature: "bits() / bits(w)",
        description: "the current bitwise word size (8, 16, 32, or 64); set the word size to `w` and report it",
    },
    CatalogEntry {
        name: "c",
        kind: CatalogKind::Constant,
        signature: "c",
        description: "speed of light in vacuum (m/s)",
    },
    CatalogEntry {
        name: "cbrt",
        kind: CatalogKind::Function,
        signature: "cbrt(z)",
        description: "real cube root (principal complex root for complex)",
    },
    CatalogEntry {
        name: "ceil",
        kind: CatalogKind::Function,
        signature: "ceil(x)",
        description: "round down, up, toward zero",
    },
    CatalogEntry {
        name: "chi2cdf",
        kind: CatalogKind::Function,
        signature: "chi2cdf(x, df)",
        description: "chi-square",
    },
    CatalogEntry {
        name: "chi2pdf",
        kind: CatalogKind::Function,
        signature: "chi2pdf(x, df)",
        description: "chi-square",
    },
    CatalogEntry {
        name: "chisq_gof",
        kind: CatalogKind::Function,
        signature: "chisq_gof(observed, expected)",
        description: "chi-square goodness of fit",
    },
    CatalogEntry {
        name: "compound_interest",
        kind: CatalogKind::Function,
        signature: "compound_interest(p, r, n)",
        description: "interest earned: `p(1+r)^n − p`",
    },
    CatalogEntry {
        name: "conj",
        kind: CatalogKind::Function,
        signature: "conj(z)",
        description: "complex conjugate (a real passes through)",
    },
    CatalogEntry {
        name: "cos",
        kind: CatalogKind::Function,
        signature: "cos(z)",
        description: "circular functions",
    },
    CatalogEntry {
        name: "cosh",
        kind: CatalogKind::Function,
        signature: "cosh(z)",
        description: "hyperbolic functions",
    },
    CatalogEntry {
        name: "date",
        kind: CatalogKind::Function,
        signature: "date(jd)",
        description: "`{y, m, d}`",
    },
    CatalogEntry {
        name: "dec",
        kind: CatalogKind::Function,
        signature: "dec(x)",
        description: "the value as an exact decimal",
    },
    CatalogEntry {
        name: "decl",
        kind: CatalogKind::Function,
        signature: "decl(body, jd)",
        description: "geocentric equatorial coordinates, degrees",
    },
    CatalogEntry {
        name: "deg",
        kind: CatalogKind::Function,
        signature: "deg(x)",
        description: "`x` radians to degrees",
    },
    CatalogEntry {
        name: "deg2hms",
        kind: CatalogKind::Function,
        signature: "deg2hms(x)",
        description: "decimal degrees to sexagesimal text",
    },
    CatalogEntry {
        name: "delta_t",
        kind: CatalogKind::Function,
        signature: "delta_t(jd)",
        description: "TT − UT1 in seconds",
    },
    CatalogEntry {
        name: "derivative",
        kind: CatalogKind::Function,
        signature: "derivative(expr, at)",
        description: "5-point central difference of `expr` at `at`; `expr` stays symbolic, and the unknown is `x` when `x` appears, else the single free name",
    },
    CatalogEntry {
        name: "det",
        kind: CatalogKind::Function,
        signature: "det(M)",
        description: "square-matrix determinant and trace",
    },
    CatalogEntry {
        name: "dim",
        kind: CatalogKind::Function,
        signature: "dim(M)",
        description: "`{rows, cols}`",
    },
    CatalogEntry {
        name: "dist",
        kind: CatalogKind::Function,
        signature: "dist(body, jd)",
        description: "distance in AU",
    },
    CatalogEntry {
        name: "e",
        kind: CatalogKind::Constant,
        signature: "e",
        description: "Euler's number, the natural-log base",
    },
    CatalogEntry {
        name: "engineering",
        kind: CatalogKind::Function,
        signature: "engineering(x)",
        description: "the value in engineering notation (exponent a multiple of 3), as text",
    },
    CatalogEntry {
        name: "eps_0",
        kind: CatalogKind::Constant,
        signature: "eps_0",
        description: "vacuum permittivity (F/m)",
    },
    CatalogEntry {
        name: "ev",
        kind: CatalogKind::Constant,
        signature: "ev",
        description: "electronvolt (J)",
    },
    CatalogEntry {
        name: "exact",
        kind: CatalogKind::Function,
        signature: "exact(x)",
        description: "the rational behind a float, when one agrees through all twelve displayed digits (`exact(0.3333333333333333)` is `1/3`); irrationals pass through",
    },
    CatalogEntry {
        name: "exp",
        kind: CatalogKind::Function,
        signature: "exp(z)",
        description: "e to the `x`",
    },
    CatalogEntry {
        name: "fact",
        kind: CatalogKind::Function,
        signature: "fact(n)",
        description: "`n!`",
    },
    CatalogEntry {
        name: "factors",
        kind: CatalogKind::Function,
        signature: "factors(n)",
        description: "the prime factorization, as text: `factors(360)` is `2^3 * 3^2 * 5`",
    },
    CatalogEntry {
        name: "faraday",
        kind: CatalogKind::Constant,
        signature: "faraday",
        description: "Faraday constant (C/mol)",
    },
    CatalogEntry {
        name: "find",
        kind: CatalogKind::Function,
        signature: "find(s, sub)",
        description: "1-based position of `sub`, or 0",
    },
    CatalogEntry {
        name: "fixed",
        kind: CatalogKind::Function,
        signature: "fixed(x, d)",
        description: "the value with exactly `d` decimals (0–15), as text",
    },
    CatalogEntry {
        name: "floor",
        kind: CatalogKind::Function,
        signature: "floor(x)",
        description: "round down, up, toward zero",
    },
    CatalogEntry {
        name: "frac",
        kind: CatalogKind::Function,
        signature: "frac(n, d)",
        description: "the exact fraction `n/d`",
    },
    CatalogEntry {
        name: "g",
        kind: CatalogKind::Constant,
        signature: "g",
        description: "standard gravity (m/s²)",
    },
    CatalogEntry {
        name: "gamma",
        kind: CatalogKind::Constant,
        signature: "gamma",
        description: "the Euler–Mascheroni constant",
    },
    CatalogEntry {
        name: "gcd",
        kind: CatalogKind::Function,
        signature: "gcd(a, b)",
        description: "whole-number gcd and lcm",
    },
    CatalogEntry {
        name: "grouped",
        kind: CatalogKind::Function,
        signature: "grouped(x)",
        description: "the value with thin-space thousands grouping, as text",
    },
    CatalogEntry {
        name: "h",
        kind: CatalogKind::Constant,
        signature: "h",
        description: "Planck constant (J·s)",
    },
    CatalogEntry {
        name: "h_bar",
        kind: CatalogKind::Constant,
        signature: "h_bar",
        description: "reduced Planck constant (J·s)",
    },
    CatalogEntry {
        name: "hex",
        kind: CatalogKind::Function,
        signature: "hex(n)",
        description: "spelling with prefix: `bin(10)` is `0b1010`; negatives keep the sign on the prefix",
    },
    CatalogEntry {
        name: "hms2deg",
        kind: CatalogKind::Function,
        signature: "hms2deg(h, m, s)",
        description: "sexagesimal to decimal degrees",
    },
    CatalogEntry {
        name: "hypot",
        kind: CatalogKind::Function,
        signature: "hypot(a, b)",
        description: "`sqrt(a^2 + b^2)` without the overflow",
    },
    CatalogEntry {
        name: "i",
        kind: CatalogKind::Constant,
        signature: "i",
        description: "the imaginary unit (reserved: assignment refuses it)",
    },
    CatalogEntry {
        name: "im",
        kind: CatalogKind::Function,
        signature: "im(z)",
        description: "real and imaginary part (0 for a real)",
    },
    CatalogEntry {
        name: "integral",
        kind: CatalogKind::Function,
        signature: "integral(expr, a, b)",
        description: "definite integral of `expr` from `a` to `b`",
    },
    CatalogEntry {
        name: "inv",
        kind: CatalogKind::Function,
        signature: "inv(M)",
        description: "square-matrix inverse",
    },
    CatalogEntry {
        name: "invchi2",
        kind: CatalogKind::Function,
        signature: "invchi2(p, df)",
        description: "chi-square",
    },
    CatalogEntry {
        name: "invnorm",
        kind: CatalogKind::Function,
        signature: "invnorm(p)",
        description: "standard normal (1 argument) or general (`x, mu, sigma`)",
    },
    CatalogEntry {
        name: "invt",
        kind: CatalogKind::Function,
        signature: "invt(p, df)",
        description: "Student's t",
    },
    CatalogEntry {
        name: "irr",
        kind: CatalogKind::Function,
        signature: "irr(flows)",
        description: "internal rate of return of a flow list",
    },
    CatalogEntry {
        name: "iso",
        kind: CatalogKind::Function,
        signature: "iso(jd)",
        description: "the instant as `YYYY-MM-DDTHH:MM:SS` text",
    },
    CatalogEntry {
        name: "isprime",
        kind: CatalogKind::Function,
        signature: "isprime(n)",
        description: "whether `n` is prime (deterministic Miller–Rabin)",
    },
    CatalogEntry {
        name: "j",
        kind: CatalogKind::Constant,
        signature: "j",
        description: "the quaternion unit j: reserved (assignment refuses it)",
    },
    CatalogEntry {
        name: "jd",
        kind: CatalogKind::Function,
        signature: "jd(y, m, d[, hr])",
        description: "Julian Date of a calendar date (Gregorian from 1582-10-15, Julian before)",
    },
    CatalogEntry {
        name: "join",
        kind: CatalogKind::Function,
        signature: "join(L, sep)",
        description: "elements spelled as `print` would, joined",
    },
    CatalogEntry {
        name: "k",
        kind: CatalogKind::Constant,
        signature: "k",
        description: "the quaternion unit k: reserved (assignment refuses it)",
    },
    CatalogEntry {
        name: "k_b",
        kind: CatalogKind::Constant,
        signature: "k_b",
        description: "Boltzmann constant (J/K)",
    },
    CatalogEntry {
        name: "kepler",
        kind: CatalogKind::Function,
        signature: "kepler(M, e)",
        description: "Kepler's equation: eccentric anomaly for mean anomaly `M`",
    },
    CatalogEntry {
        name: "l_P",
        kind: CatalogKind::Constant,
        signature: "l_P",
        description: "Planck length (m)",
    },
    CatalogEntry {
        name: "l_sun",
        kind: CatalogKind::Constant,
        signature: "l_sun",
        description: "solar luminosity (W)",
    },
    CatalogEntry {
        name: "lambda_c",
        kind: CatalogKind::Constant,
        signature: "lambda_c",
        description: "electron Compton wavelength (m)",
    },
    CatalogEntry {
        name: "lcm",
        kind: CatalogKind::Function,
        signature: "lcm(a, b)",
        description: "whole-number gcd and lcm",
    },
    CatalogEntry {
        name: "len",
        kind: CatalogKind::Function,
        signature: "len(v)",
        description: "length of a list, or character count of a string",
    },
    CatalogEntry {
        name: "linreg",
        kind: CatalogKind::Function,
        signature: "linreg(xs, ys)",
        description: "least-squares line and `r`, as text",
    },
    CatalogEntry {
        name: "ln",
        kind: CatalogKind::Function,
        signature: "ln(z)",
        description: "natural logarithm; `ln(-1)` is `i*pi`",
    },
    CatalogEntry {
        name: "log",
        kind: CatalogKind::Function,
        signature: "log(z)",
        description: "base-10 logarithm (calculator convention)",
    },
    CatalogEntry {
        name: "log2",
        kind: CatalogKind::Function,
        signature: "log2(z)",
        description: "base-2 logarithm",
    },
    CatalogEntry {
        name: "logb",
        kind: CatalogKind::Function,
        signature: "logb(base, x)",
        description: "logarithm of `x` to the given `base`",
    },
    CatalogEntry {
        name: "lower",
        kind: CatalogKind::Function,
        signature: "lower(s)",
        description: "case and whitespace",
    },
    CatalogEntry {
        name: "lst",
        kind: CatalogKind::Function,
        signature: "lst(jd, lon)",
        description: "local sidereal time in **hours** at longitude `lon`",
    },
    CatalogEntry {
        name: "ly",
        kind: CatalogKind::Constant,
        signature: "ly",
        description: "light year (m)",
    },
    CatalogEntry {
        name: "m2q",
        kind: CatalogKind::Function,
        signature: "m2q(M)",
        description: "quaternion of a 3x3 rotation matrix (scalar part >= 0)",
    },
    CatalogEntry {
        name: "m_P",
        kind: CatalogKind::Constant,
        signature: "m_P",
        description: "Planck mass (kg)",
    },
    CatalogEntry {
        name: "m_e",
        kind: CatalogKind::Constant,
        signature: "m_e",
        description: "electron mass (kg)",
    },
    CatalogEntry {
        name: "m_earth",
        kind: CatalogKind::Constant,
        signature: "m_earth",
        description: "Earth mass (kg)",
    },
    CatalogEntry {
        name: "m_moon",
        kind: CatalogKind::Constant,
        signature: "m_moon",
        description: "lunar mass (kg)",
    },
    CatalogEntry {
        name: "m_n",
        kind: CatalogKind::Constant,
        signature: "m_n",
        description: "neutron mass (kg)",
    },
    CatalogEntry {
        name: "m_p",
        kind: CatalogKind::Constant,
        signature: "m_p",
        description: "proton mass (kg)",
    },
    CatalogEntry {
        name: "m_sun",
        kind: CatalogKind::Constant,
        signature: "m_sun",
        description: "solar mass (kg)",
    },
    CatalogEntry {
        name: "m_u",
        kind: CatalogKind::Constant,
        signature: "m_u",
        description: "atomic mass unit (kg)",
    },
    CatalogEntry {
        name: "mag2jy",
        kind: CatalogKind::Function,
        signature: "mag2jy(m)",
        description: "Jansky ↔ magnitude (AB, 3631 Jy zero point)",
    },
    CatalogEntry {
        name: "max",
        kind: CatalogKind::Function,
        signature: "max(x…)",
        description: "extreme of any number of reals",
    },
    CatalogEntry {
        name: "mean",
        kind: CatalogKind::Function,
        signature: "mean(L)",
        description: "centers",
    },
    CatalogEntry {
        name: "median",
        kind: CatalogKind::Function,
        signature: "median(L)",
        description: "centers",
    },
    CatalogEntry {
        name: "min",
        kind: CatalogKind::Function,
        signature: "min(x…)",
        description: "extreme of any number of reals",
    },
    CatalogEntry {
        name: "mjd",
        kind: CatalogKind::Function,
        signature: "mjd(y, m, d[, hr])",
        description: "Modified Julian Date",
    },
    CatalogEntry {
        name: "mode",
        kind: CatalogKind::Function,
        signature: "mode(L)",
        description: "centers",
    },
    CatalogEntry {
        name: "mu_0",
        kind: CatalogKind::Constant,
        signature: "mu_0",
        description: "vacuum permeability (H/m)",
    },
    CatalogEntry {
        name: "mu_b",
        kind: CatalogKind::Constant,
        signature: "mu_b",
        description: "Bohr magneton (J/T)",
    },
    CatalogEntry {
        name: "mu_n",
        kind: CatalogKind::Constant,
        signature: "mu_n",
        description: "nuclear magneton (J/T)",
    },
    CatalogEntry {
        name: "n_a",
        kind: CatalogKind::Constant,
        signature: "n_a",
        description: "Avogadro constant (1/mol)",
    },
    CatalogEntry {
        name: "ncr",
        kind: CatalogKind::Function,
        signature: "ncr(n, r)",
        description: "combinations and permutations",
    },
    CatalogEntry {
        name: "ndivisors",
        kind: CatalogKind::Function,
        signature: "ndivisors(n)",
        description: "how many whole numbers divide `n`",
    },
    CatalogEntry {
        name: "nextprime",
        kind: CatalogKind::Function,
        signature: "nextprime(n)",
        description: "nearest prime above/below",
    },
    CatalogEntry {
        name: "normcdf",
        kind: CatalogKind::Function,
        signature: "normcdf(x)",
        description: "standard normal (1 argument) or general (`x, mu, sigma`)",
    },
    CatalogEntry {
        name: "normpdf",
        kind: CatalogKind::Function,
        signature: "normpdf(x)",
        description: "standard normal (1 argument) or general (`x, mu, sigma`)",
    },
    CatalogEntry {
        name: "now",
        kind: CatalogKind::Function,
        signature: "now()",
        description: "the current Julian Date",
    },
    CatalogEntry {
        name: "npr",
        kind: CatalogKind::Function,
        signature: "npr(n, r)",
        description: "combinations and permutations",
    },
    CatalogEntry {
        name: "npv",
        kind: CatalogKind::Function,
        signature: "npv(r, flows)",
        description: "net present value of a flow list",
    },
    CatalogEntry {
        name: "oct",
        kind: CatalogKind::Function,
        signature: "oct(n)",
        description: "spelling with prefix: `bin(10)` is `0b1010`; negatives keep the sign on the prefix",
    },
    CatalogEntry {
        name: "pc",
        kind: CatalogKind::Constant,
        signature: "pc",
        description: "parsec (m)",
    },
    CatalogEntry {
        name: "phi",
        kind: CatalogKind::Constant,
        signature: "phi",
        description: "the golden ratio, (1+√5)/2",
    },
    CatalogEntry {
        name: "phi_0",
        kind: CatalogKind::Constant,
        signature: "phi_0",
        description: "magnetic flux quantum (Wb)",
    },
    CatalogEntry {
        name: "pi",
        kind: CatalogKind::Constant,
        signature: "pi",
        description: "the circle constant",
    },
    CatalogEntry {
        name: "poissoncdf",
        kind: CatalogKind::Function,
        signature: "poissoncdf(k, lambda)",
        description: "Poisson",
    },
    CatalogEntry {
        name: "poissonpdf",
        kind: CatalogKind::Function,
        signature: "poissonpdf(k, lambda)",
        description: "Poisson",
    },
    CatalogEntry {
        name: "prevprime",
        kind: CatalogKind::Function,
        signature: "prevprime(n)",
        description: "nearest prime above/below",
    },
    CatalogEntry {
        name: "product",
        kind: CatalogKind::Function,
        signature: "product(L)",
        description: "total and product (lists or bare numbers)",
    },
    CatalogEntry {
        name: "q2m",
        kind: CatalogKind::Function,
        signature: "q2m(q)",
        description: "3x3 rotation matrix of the quaternion",
    },
    CatalogEntry {
        name: "q_e",
        kind: CatalogKind::Constant,
        signature: "q_e",
        description: "elementary charge (C)",
    },
    CatalogEntry {
        name: "qangle",
        kind: CatalogKind::Function,
        signature: "qangle(q)",
        description: "rotation angle in radians",
    },
    CatalogEntry {
        name: "qaxis",
        kind: CatalogKind::Function,
        signature: "qaxis(axis, angle) / qaxis(q)",
        description: "unit quaternion for a turn, or the axis of a rotation",
    },
    CatalogEntry {
        name: "qconj",
        kind: CatalogKind::Function,
        signature: "qconj(q)",
        description: "quaternion conjugate",
    },
    CatalogEntry {
        name: "qeq2hor",
        kind: CatalogKind::Function,
        signature: "qeq2hor(jd, lat, lon)",
        description: "equatorial to horizon rotation (east, north, up)",
    },
    CatalogEntry {
        name: "qinv",
        kind: CatalogKind::Function,
        signature: "qinv(q)",
        description: "multiplicative inverse",
    },
    CatalogEntry {
        name: "qnorm",
        kind: CatalogKind::Function,
        signature: "qnorm(q)",
        description: "magnitude",
    },
    CatalogEntry {
        name: "qrot",
        kind: CatalogKind::Function,
        signature: "qrot(q, v)",
        description: "rotate a 3-element vector by `q`",
    },
    CatalogEntry {
        name: "qslerp",
        kind: CatalogKind::Function,
        signature: "qslerp(q1, q2, t)",
        description: "spherical interpolation along the shortest path",
    },
    CatalogEntry {
        name: "quartile",
        kind: CatalogKind::Function,
        signature: "quartile(L, k)",
        description: "quartile `k` in `1..3`",
    },
    CatalogEntry {
        name: "quaternion",
        kind: CatalogKind::Function,
        signature: "quaternion(w, x, y, z)",
        description: "a quaternion, scalar first; also written `1 + 2i + 3j + 4k`",
    },
    CatalogEntry {
        name: "qunit",
        kind: CatalogKind::Function,
        signature: "qunit(q)",
        description: "unit quaternion in the same direction",
    },
    CatalogEntry {
        name: "qw",
        kind: CatalogKind::Function,
        signature: "qw(q)",
        description: "scalar part",
    },
    CatalogEntry {
        name: "qx",
        kind: CatalogKind::Function,
        signature: "qx(q)",
        description: "coefficient of i",
    },
    CatalogEntry {
        name: "qy",
        kind: CatalogKind::Function,
        signature: "qy(q)",
        description: "coefficient of j",
    },
    CatalogEntry {
        name: "qz",
        kind: CatalogKind::Function,
        signature: "qz(q)",
        description: "coefficient of k",
    },
    CatalogEntry {
        name: "r_e",
        kind: CatalogKind::Constant,
        signature: "r_e",
        description: "classical electron radius (m)",
    },
    CatalogEntry {
        name: "r_earth",
        kind: CatalogKind::Constant,
        signature: "r_earth",
        description: "Earth mean radius (m)",
    },
    CatalogEntry {
        name: "r_gas",
        kind: CatalogKind::Constant,
        signature: "r_gas",
        description: "molar gas constant (J/(mol·K))",
    },
    CatalogEntry {
        name: "r_inf",
        kind: CatalogKind::Constant,
        signature: "r_inf",
        description: "Rydberg constant (1/m)",
    },
    CatalogEntry {
        name: "r_moon",
        kind: CatalogKind::Constant,
        signature: "r_moon",
        description: "lunar mean radius (m)",
    },
    CatalogEntry {
        name: "r_sun",
        kind: CatalogKind::Constant,
        signature: "r_sun",
        description: "solar radius (m)",
    },
    CatalogEntry {
        name: "ra",
        kind: CatalogKind::Function,
        signature: "ra(body, jd)",
        description: "geocentric equatorial coordinates, degrees",
    },
    CatalogEntry {
        name: "rad",
        kind: CatalogKind::Function,
        signature: "rad(x)",
        description: "`x` degrees to radians",
    },
    CatalogEntry {
        name: "randint",
        kind: CatalogKind::Function,
        signature: "randint(a, b)",
        description: "whole number in the closed range `[a, b]`",
    },
    CatalogEntry {
        name: "random",
        kind: CatalogKind::Function,
        signature: "random() / random(a, b)",
        description: "uniform draw in `[0, 1)`; uniform draw in `[a, b)`",
    },
    CatalogEntry {
        name: "randseed",
        kind: CatalogKind::Function,
        signature: "randseed(n)",
        description: "re-seed the generator and report `n`; a fresh session seeds from the clock, `randseed` makes draws reproducible",
    },
    CatalogEntry {
        name: "range",
        kind: CatalogKind::Function,
        signature: "range(L)",
        description: "max minus min",
    },
    CatalogEntry {
        name: "re",
        kind: CatalogKind::Function,
        signature: "re(z)",
        description: "real and imaginary part (0 for a real)",
    },
    CatalogEntry {
        name: "ref",
        kind: CatalogKind::Function,
        signature: "ref(M)",
        description: "row echelon and reduced row echelon form",
    },
    CatalogEntry {
        name: "replace",
        kind: CatalogKind::Function,
        signature: "replace(s, old, new)",
        description: "every `old` replaced",
    },
    CatalogEntry {
        name: "rise",
        kind: CatalogKind::Function,
        signature: "rise(body, jd, lat, lon)",
        description: "the event's JD for the local day containing `jd`; a named error when the event never happens that day",
    },
    CatalogEntry {
        name: "root",
        kind: CatalogKind::Function,
        signature: "root(n, x)",
        description: "real `n`-th root; odd roots of negatives are negative",
    },
    CatalogEntry {
        name: "round",
        kind: CatalogKind::Function,
        signature: "round(x)",
        description: "half away from zero, like a calculator",
    },
    CatalogEntry {
        name: "rref",
        kind: CatalogKind::Function,
        signature: "rref(M)",
        description: "row echelon and reduced row echelon form",
    },
    CatalogEntry {
        name: "scientific",
        kind: CatalogKind::Function,
        signature: "scientific(x)",
        description: "the value in scientific notation, as text",
    },
    CatalogEntry {
        name: "set",
        kind: CatalogKind::Function,
        signature: "set(…)",
        description: "the event's JD for the local day containing `jd`; a named error when the event never happens that day",
    },
    CatalogEntry {
        name: "sigma_sb",
        kind: CatalogKind::Constant,
        signature: "sigma_sb",
        description: "Stefan–Boltzmann constant (W/(m²·K⁴))",
    },
    CatalogEntry {
        name: "sign",
        kind: CatalogKind::Function,
        signature: "sign(x)",
        description: "`-1`, `0`, or `1`",
    },
    CatalogEntry {
        name: "simple_interest",
        kind: CatalogKind::Function,
        signature: "simple_interest(p, r, t)",
        description: "`p*r*t`",
    },
    CatalogEntry {
        name: "sin",
        kind: CatalogKind::Function,
        signature: "sin(z)",
        description: "circular functions",
    },
    CatalogEntry {
        name: "sinh",
        kind: CatalogKind::Function,
        signature: "sinh(z)",
        description: "hyperbolic functions",
    },
    CatalogEntry {
        name: "sort",
        kind: CatalogKind::Function,
        signature: "sort(L)",
        description: "the list, ascending",
    },
    CatalogEntry {
        name: "split",
        kind: CatalogKind::Function,
        signature: "split(s, sep)",
        description: "the parts, as a list of strings (non-empty `sep`)",
    },
    CatalogEntry {
        name: "sqrt",
        kind: CatalogKind::Function,
        signature: "sqrt(q)",
        description: "square root; negative reals fall back to complex; quantities need even dimensions",
    },
    CatalogEntry {
        name: "stdev",
        kind: CatalogKind::Function,
        signature: "stdev(L)",
        description: "spread",
    },
    CatalogEntry {
        name: "str",
        kind: CatalogKind::Function,
        signature: "str(v)",
        description: "one value spelled the way the answer panel spells it",
    },
    CatalogEntry {
        name: "substr",
        kind: CatalogKind::Function,
        signature: "substr(s, start[, len])",
        description: "1-based slice; no `len` means the rest",
    },
    CatalogEntry {
        name: "sum",
        kind: CatalogKind::Function,
        signature: "sum(L)",
        description: "total and product (lists or bare numbers)",
    },
    CatalogEntry {
        name: "t_P",
        kind: CatalogKind::Constant,
        signature: "t_P",
        description: "Planck time (s)",
    },
    CatalogEntry {
        name: "tan",
        kind: CatalogKind::Function,
        signature: "tan(z)",
        description: "circular functions",
    },
    CatalogEntry {
        name: "tanh",
        kind: CatalogKind::Function,
        signature: "tanh(z)",
        description: "hyperbolic functions",
    },
    CatalogEntry {
        name: "tau",
        kind: CatalogKind::Constant,
        signature: "tau",
        description: "two pi",
    },
    CatalogEntry {
        name: "tcdf",
        kind: CatalogKind::Function,
        signature: "tcdf(x, df)",
        description: "Student's t",
    },
    CatalogEntry {
        name: "time",
        kind: CatalogKind::Function,
        signature: "time(jd)",
        description: "`{h, min, s}`",
    },
    CatalogEntry {
        name: "tinterval",
        kind: CatalogKind::Function,
        signature: "tinterval(L, level)",
        description: "confidence interval, as text",
    },
    CatalogEntry {
        name: "totient",
        kind: CatalogKind::Function,
        signature: "totient(n)",
        description: "Euler's totient",
    },
    CatalogEntry {
        name: "tpdf",
        kind: CatalogKind::Function,
        signature: "tpdf(x, df)",
        description: "Student's t",
    },
    CatalogEntry {
        name: "trace",
        kind: CatalogKind::Function,
        signature: "trace(M)",
        description: "square-matrix determinant and trace",
    },
    CatalogEntry {
        name: "transpose",
        kind: CatalogKind::Function,
        signature: "transpose(M)",
        description: "rows and columns swapped",
    },
    CatalogEntry {
        name: "trim",
        kind: CatalogKind::Function,
        signature: "trim(s)",
        description: "case and whitespace",
    },
    CatalogEntry {
        name: "trunc",
        kind: CatalogKind::Function,
        signature: "trunc(x)",
        description: "round down, up, toward zero",
    },
    CatalogEntry {
        name: "ttest",
        kind: CatalogKind::Function,
        signature: "ttest(L, mu0)",
        description: "one-sample t test",
    },
    CatalogEntry {
        name: "tvm_fv",
        kind: CatalogKind::Function,
        signature: "tvm_fv(n, r, pv, pmt)",
        description: "future value",
    },
    CatalogEntry {
        name: "tvm_i",
        kind: CatalogKind::Function,
        signature: "tvm_i(n, pv, pmt, fv)",
        description: "periodic rate that makes the amounts balance",
    },
    CatalogEntry {
        name: "tvm_n",
        kind: CatalogKind::Function,
        signature: "tvm_n(r, pv, pmt, fv)",
        description: "periods needed",
    },
    CatalogEntry {
        name: "tvm_pmt",
        kind: CatalogKind::Function,
        signature: "tvm_pmt(n, r, pv, fv)",
        description: "payment per period",
    },
    CatalogEntry {
        name: "tvm_pv",
        kind: CatalogKind::Function,
        signature: "tvm_pv(n, r, pmt, fv)",
        description: "present value",
    },
    CatalogEntry {
        name: "upper",
        kind: CatalogKind::Function,
        signature: "upper(s)",
        description: "case and whitespace",
    },
    CatalogEntry {
        name: "wien",
        kind: CatalogKind::Constant,
        signature: "wien",
        description: "Wien displacement constant (m·K)",
    },
    CatalogEntry {
        name: "z_0",
        kind: CatalogKind::Constant,
        signature: "z_0",
        description: "vacuum impedance (Ω)",
    },
    CatalogEntry {
        name: "zinterval",
        kind: CatalogKind::Function,
        signature: "zinterval(L, sigma, level)",
        description: "confidence interval, as text",
    },
    CatalogEntry {
        name: "ztest",
        kind: CatalogKind::Function,
        signature: "ztest(L, mu0, sigma)",
        description: "one-sample z test, `z = …, p = …`",
    },
];

/// Callables the reference documents but the catalog does not
/// list (the astronomy family, `print`, the calculus specials):
/// hover and completion fuel for names users type but the data
/// keypad banks never suggested (ADR-0066). Membership of
/// `catalog()` itself is unchanged.
static SUPPLEMENTARY_CATALOG: &[CatalogEntry] = &[
    CatalogEntry {
        name: "airmass",
        kind: CatalogKind::Function,
        signature: "airmass(alt)",
        description: "the sec(z) airmass for altitude `alt` in degrees",
    },
    CatalogEntry {
        name: "anova",
        kind: CatalogKind::Function,
        signature: "anova(G1, G2, …)",
        description: "one-way ANOVA, `F = …, p = …`",
    },
    CatalogEntry {
        name: "dawes",
        kind: CatalogKind::Function,
        signature: "dawes(aperture)",
        description: "Dawes limit in arcseconds for an aperture in mm",
    },
    CatalogEntry {
        name: "december_solstice",
        kind: CatalogKind::Function,
        signature: "december_solstice(y)",
        description: "the JD of the Earth's season mark in year `y`",
    },
    CatalogEntry {
        name: "deg2dms",
        kind: CatalogKind::Function,
        signature: "deg2dms(x)",
        description: "decimal degrees to sexagesimal text",
    },
    CatalogEntry {
        name: "diam",
        kind: CatalogKind::Function,
        signature: "diam(body, jd)",
        description: "angular diameter, degrees",
    },
    CatalogEntry {
        name: "dist_mod",
        kind: CatalogKind::Function,
        signature: "dist_mod(mu)",
        description: "distance modulus `mu` to distance in parsecs",
    },
    CatalogEntry {
        name: "dms2deg",
        kind: CatalogKind::Function,
        signature: "dms2deg(d, m, s)",
        description: "sexagesimal to decimal degrees",
    },
    CatalogEntry {
        name: "expreg",
        kind: CatalogKind::Function,
        signature: "expreg(xs, ys)",
        description: "exponential fit and `r`, as text",
    },
    CatalogEntry {
        name: "illum",
        kind: CatalogKind::Function,
        signature: "illum(body, jd)",
        description: "illuminated fraction",
    },
    CatalogEntry {
        name: "june_solstice",
        kind: CatalogKind::Function,
        signature: "june_solstice(y)",
        description: "the JD of the Earth's season mark in year `y`",
    },
    CatalogEntry {
        name: "jy2mag",
        kind: CatalogKind::Function,
        signature: "jy2mag(f)",
        description: "Jansky ↔ magnitude (AB, 3631 Jy zero point)",
    },
    CatalogEntry {
        name: "logreg",
        kind: CatalogKind::Function,
        signature: "logreg(xs, ys)",
        description: "logarithmic fit and `r`, as text",
    },
    CatalogEntry {
        name: "mag",
        kind: CatalogKind::Function,
        signature: "mag(body, jd)",
        description: "apparent magnitude",
    },
    CatalogEntry {
        name: "march_equinox",
        kind: CatalogKind::Function,
        signature: "march_equinox(y)",
        description: "the JD of the Earth's season mark in year `y`",
    },
    CatalogEntry {
        name: "mod",
        kind: CatalogKind::Function,
        signature: "mod(a, b)",
        description: "truncated remainder: the sign of the dividend",
    },
    CatalogEntry {
        name: "modpow",
        kind: CatalogKind::Function,
        signature: "modpow(b, e, m)",
        description: "`b` to the `e` modulo `m`, exact via big integers",
    },
    CatalogEntry {
        name: "phase",
        kind: CatalogKind::Function,
        signature: "phase(body, jd)",
        description: "phase angle, degrees",
    },
    CatalogEntry {
        name: "powreg",
        kind: CatalogKind::Function,
        signature: "powreg(xs, ys)",
        description: "power fit and `r`, as text",
    },
    CatalogEntry {
        name: "print",
        kind: CatalogKind::Function,
        signature: "print(v…)",
        description: "the arguments joined with spaces, as one string",
    },
    CatalogEntry {
        name: "quadreg",
        kind: CatalogKind::Function,
        signature: "quadreg(xs, ys)",
        description: "quadratic fit and `r`, as text",
    },
    CatalogEntry {
        name: "randn",
        kind: CatalogKind::Function,
        signature: "randn(mu, sigma)",
        description: "normal draw with mean `mu` and standard deviation `sigma` (Box–Muller)",
    },
    CatalogEntry {
        name: "satphen",
        kind: CatalogKind::Function,
        signature: "satphen(planet, sat, jd)",
        description: "the moon's state: 0 visible, 1 transit, 2 occulted, 3 in eclipse, 4 shadow transit",
    },
    CatalogEntry {
        name: "satsep",
        kind: CatalogKind::Function,
        signature: "satsep(planet, sat, jd)",
        description: "the moon's separation from the planet's centre, in arcseconds",
    },
    CatalogEntry {
        name: "satx",
        kind: CatalogKind::Function,
        signature: "satx(planet, sat, jd)",
        description: "a Jupiter or Saturn moon's offset from its planet, in planet radii (Jupiter `sat` 1..4 = Io..Callisto, Saturn 1..8 = Mimas..Iapetus)",
    },
    CatalogEntry {
        name: "saty",
        kind: CatalogKind::Function,
        signature: "saty(…)",
        description: "a Jupiter or Saturn moon's offset from its planet, in planet radii (Jupiter `sat` 1..4 = Io..Callisto, Saturn 1..8 = Mimas..Iapetus)",
    },
    CatalogEntry {
        name: "satz",
        kind: CatalogKind::Function,
        signature: "satz(…)",
        description: "a Jupiter or Saturn moon's offset from its planet, in planet radii (Jupiter `sat` 1..4 = Io..Callisto, Saturn 1..8 = Mimas..Iapetus)",
    },
    CatalogEntry {
        name: "september_equinox",
        kind: CatalogKind::Function,
        signature: "september_equinox(y)",
        description: "the JD of the Earth's season mark in year `y`",
    },
    CatalogEntry {
        name: "transit",
        kind: CatalogKind::Function,
        signature: "transit(…)",
        description: "the event's JD for the local day containing `jd`; a named error when the event never happens that day",
    },
    CatalogEntry {
        name: "ttestpaired",
        kind: CatalogKind::Function,
        signature: "ttestpaired(A, B)",
        description: "paired t on the differences",
    },
    CatalogEntry {
        name: "variance",
        kind: CatalogKind::Function,
        signature: "variance(L)",
        description: "spread",
    },
];

/// The supplementary callables (ADR-0066): documented names
/// outside the curated catalog.
pub fn supplementary_catalog() -> &'static [CatalogEntry] {
    SUPPLEMENTARY_CATALOG
}

/// The sorted builtin catalog: every function and constant the language
/// ships, for autocomplete and F1 help (ADR-0042).
pub fn catalog() -> &'static [CatalogEntry] {
    BUILTIN_CATALOG
}

/// Take exactly one string argument (ADR-0064 string library).
fn one_string(name: &str, args: &[Value]) -> Result<String, EpherError> {
    match args {
        [Value::Str(s)] => Ok(s.clone()),
        other => Err(EpherError::Type(KeyedMessage::new(
            "err-type-expects-a-string-got-arguments",
            "{name} expects a string, got {got} argument(s)",
            vec![("name", name.to_string()), ("got", other.len().to_string())],
        ))),
    }
}

/// The substring of `s` (ADR-0064): 1-based `start`, and either the rest
/// of the string (`len` infinite) or exactly `len` characters, clamped
/// to the end. Chars, not bytes, so accented letters count as one.
fn substr_chars(s: &str, start: f64, len: f64) -> Result<String, EpherError> {
    if start < 1.0 || start.fract() != 0.0 {
        return Err(domain_error(
            "err-domain-substr-start",
            "substr's start is a whole number from 1, got {start}",
            vec![("start", start.to_string())],
        ));
    }
    // An infinite length means "the rest of the string" (the one-argument
    // form); only a finite length is validated.
    if !len.is_infinite() && (len < 0.0 || len.fract() != 0.0) {
        return Err(domain_error(
            "err-domain-substr-length",
            "substr's length is a whole number from 0, got {len}",
            vec![("len", len.to_string())],
        ));
    }
    let chars: Vec<char> = s.chars().collect();
    let begin = (start as usize - 1).min(chars.len());
    let end = if len.is_infinite() {
        chars.len()
    } else {
        begin.saturating_add(len as usize).min(chars.len())
    };
    Ok(chars[begin..end].iter().collect())
}

/// Take exactly one Float argument.
fn one_float(name: &str, args: &[Value]) -> Result<f64, EpherError> {
    match args {
        [Value::Float(x)] => Ok(*x),
        // A quantity's SI value (ADR-0046): the numeric builtins
        // consume the base-unit value, SpeedCrunch-style.
        [Value::Quantity { value, .. }] => Ok(*value),
        _ => Err(EpherError::Type(KeyedMessage::new(
            "err-type-expects-1-number-got-arguments",
            "{name} expects 1 number, got {got} argument(s)",
            vec![("name", name.to_string()), ("got", args.len().to_string())],
        ))),
    }
}

/// Take exactly one argument of any kind.
fn one_arg<'a>(name: &str, args: &'a [Value]) -> Result<&'a Value, EpherError> {
    match args {
        [v] => Ok(v),
        _ => Err(EpherError::Type(KeyedMessage::new(
            "err-type-expects-1-argument-got-arguments",
            "{name} expects 1 argument, got {got} argument(s)",
            vec![("name", name.to_string()), ("got", args.len().to_string())],
        ))),
    }
}

/// The one quaternion argument of a builtin, promoted from a plain
/// number or a complex value (the ADR-0085 tower).
fn one_quaternion(name: &str, args: &[Value]) -> Result<Quaternion, EpherError> {
    let v = one_arg(name, args)?;
    as_quaternion(v).ok_or_else(|| {
        EpherError::Type(KeyedMessage::new(
            "err-type-expects-a-quaternion-got",
            "{name} expects a quaternion, got {v}",
            vec![("name", name.to_string()), ("v", v.to_string())],
        ))
    })
}

/// One component of the `quaternion(w, x, y, z)` constructor: a real
/// number, named in the error so a complex argument says which part and
/// what a quaternion cannot hold (ADR-0085 refuses biquaternions).
fn real_component(part: &str, v: &Value) -> Result<f64, EpherError> {
    match v {
        Value::Float(x) => Ok(*x),
        other => Err(EpherError::Type(KeyedMessage::new(
            "err-type-quaternion-part-must-be-a-real-number",
            "quaternion's {part} part must be a real number, got {other}",
            vec![("part", part.to_string()), ("other", other.to_string())],
        ))),
    }
}

fn quaternion_value(q: Quaternion) -> Value {
    Value::Quaternion {
        w: q.w,
        x: q.x,
        y: q.y,
        z: q.z,
    }
}

/// The three floats of a vector argument (a 3-list), for the rotation
/// family (ADR-0085): quaternions are never list elements, so every
/// element here is a plain number.
fn vector_of(name: &str, v: &Value) -> Result<[f64; 3], EpherError> {
    let Value::List(items) = v else {
        return Err(EpherError::Type(KeyedMessage::new(
            "err-type-expects-a-vector-as-a-3-element-list",
            "{name} expects a vector as a 3-element list, got {v}",
            vec![("name", name.to_string()), ("v", v.to_string())],
        )));
    };
    let bad = || {
        EpherError::Type(KeyedMessage::new(
            "err-type-expects-a-vector-of-3-numbers-got",
            "{name} expects a vector of 3 numbers, got {v}",
            vec![("name", name.to_string()), ("v", v.to_string())],
        ))
    };
    match items.as_slice() {
        [Value::Float(x), Value::Float(y), Value::Float(z)] => Ok([*x, *y, *z]),
        _ => Err(bad()),
    }
}

/// The extended transcendentals (ADR-0085): `exp`, `ln`, `log`, and
/// `sqrt` accept a quaternion through this gate, while the rest of the
/// family keeps refusing it (the `real_or_complex` path never sees a
/// quaternion).
fn quaternion_or_real_complex(
    name: &str,
    args: &[Value],
    quaternion: impl Fn(Quaternion) -> Result<Quaternion, EpherError>,
    real_complex: impl FnOnce() -> Result<Value, EpherError>,
) -> Result<Value, EpherError> {
    if let Value::Quaternion { w, x, y, z } = one_arg(name, args)? {
        let q = Quaternion::new(*w, *x, *y, *z);
        return Ok(quaternion_value(quaternion(q)?));
    }
    real_complex()
}

/// The one-argument transcendental bridge (ADR-0043): a complex
/// argument computes in the complex plane; a real argument computes
/// with `real`, and a domain error there falls back to the principal
/// complex result - `sqrt(-1)` is `i`, `ln(-1)` is `i*pi`, `asin(2)`
/// is complex. Non-domain errors (step limits, division by zero) pass
/// through unchanged.
fn real_or_complex(
    name: &str,
    args: &[Value],
    real: impl Fn(f64) -> Result<f64, EpherError>,
    complex: impl Fn(Complex<f64>) -> Complex<f64>,
) -> Result<Value, EpherError> {
    let v = one_arg(name, args)?;
    match v {
        Value::Float(x) => match real(*x) {
            Ok(y) => Ok(Value::Float(y)),
            Err(EpherError::Domain(_)) => Ok(Value::Complex(complex(Complex::new(*x, 0.0)))),
            Err(e) => Err(e),
        },
        // A quantity computes with its SI value (ADR-0046).
        Value::Quantity { value, .. } => match real(*value) {
            Ok(y) => Ok(Value::Float(y)),
            Err(EpherError::Domain(_)) => Ok(Value::Complex(complex(Complex::new(*value, 0.0)))),
            Err(e) => Err(e),
        },
        Value::Complex(c) => Ok(Value::Complex(complex(*c))),
        other => Err(EpherError::Type(KeyedMessage::new(
            "err-type-expects-a-number-got",
            "{name} expects a number, got {got}",
            vec![("name", name.to_string()), ("got", other.to_string())],
        ))),
    }
}

/// The whole-number reading of a value, for the base-conversion builtins
/// (ADR-0022). Exact values convert exactly (rationals and decimals too);
/// a fractional or non-numeric value is a type error.
fn value_to_bigint(name: &str, v: &Value) -> Result<num_bigint::BigInt, EpherError> {
    let bad = || {
        EpherError::Type(KeyedMessage::new(
            "err-type-expects-an-integer-got",
            "{name} expects an integer, got {v}",
            vec![("name", name.to_string()), ("v", v.to_string())],
        ))
    };
    match v {
        Value::Big(b) => {
            if !b.is_integer() {
                return Err(bad());
            }
            num_bigint::BigInt::parse_bytes(b.to_string().as_bytes(), 10).ok_or_else(bad)
        }
        Value::Float(n) => {
            if !n.is_finite() || n.fract() != 0.0 {
                return Err(bad());
            }
            // An integral f64 formats exactly, the shortest round-trip
            // representation of an integral float is its exact integer.
            num_bigint::BigInt::parse_bytes(format!("{n:.0}").as_bytes(), 10).ok_or_else(bad)
        }
        Value::Rational(r) => {
            if r.denom() != &num_bigint::BigInt::from(1) {
                return Err(bad());
            }
            Ok(r.numer().clone())
        }
        Value::Decimal(d) => {
            if !d.fract().is_zero() {
                return Err(bad());
            }
            num_bigint::BigInt::parse_bytes(d.trunc().to_string().as_bytes(), 10).ok_or_else(bad)
        }
        _ => Err(bad()),
    }
}

/// Take exactly four Float arguments (quantities unwrap).
fn four_floats(name: &str, args: &[Value]) -> Result<(f64, f64, f64, f64), EpherError> {
    match args {
        [a, b, c, d] => Ok((
            one_float(name, std::slice::from_ref(a))?,
            one_float(name, std::slice::from_ref(b))?,
            one_float(name, std::slice::from_ref(c))?,
            one_float(name, std::slice::from_ref(d))?,
        )),
        _ => Err(EpherError::Type(KeyedMessage::new(
            "err-type-expects-4-numbers-got-arguments",
            "{name} expects 4 numbers, got {got} argument(s)",
            vec![("name", name.to_string()), ("got", args.len().to_string())],
        ))),
    }
}

/// Take exactly three Float arguments.
fn three_floats(name: &str, args: &[Value]) -> Result<(f64, f64, f64), EpherError> {
    match args {
        [Value::Float(a), Value::Float(b), Value::Float(c)] => Ok((*a, *b, *c)),
        _ => Err(EpherError::Type(KeyedMessage::new(
            "err-type-expects-3-numbers-got-arguments",
            "{name} expects 3 numbers, got {got} argument(s)",
            vec![("name", name.to_string()), ("got", args.len().to_string())],
        ))),
    }
}

/// Take exactly two Float arguments.
fn two_floats(name: &str, args: &[Value]) -> Result<(f64, f64), EpherError> {
    match args {
        [Value::Float(a), Value::Float(b)] => Ok((*a, *b)),
        // Quantities unwrap to their SI values (ADR-0046).
        [a, b] => Ok((
            one_float(name, std::slice::from_ref(a))?,
            one_float(name, std::slice::from_ref(b))?,
        )),
        _ => Err(EpherError::Type(KeyedMessage::new(
            "err-type-expects-2-numbers-got-arguments",
            "{name} expects 2 numbers, got {got} argument(s)",
            vec![("name", name.to_string()), ("got", args.len().to_string())],
        ))),
    }
}

/// One or more Float arguments, or a single list of them (ADR-0044):
/// `mean({1, 2, 3})` and `mean(1, 2, 3)` are the same call, and
/// `linreg({..}, {..})` feeds the stats machinery. An empty list is a
/// domain error for statistics that divide by the count.
fn any_floats(name: &str, args: &[Value]) -> Result<Vec<f64>, EpherError> {
    if args.is_empty() {
        return Err(EpherError::Type(KeyedMessage::new(
            "err-type-expects-at-least-1-number-got-0",
            "{name} expects at least 1 number, got 0",
            vec![("name", name.to_string())],
        )));
    }
    if args.len() == 1 {
        if let Value::List(items) = &args[0] {
            if items.is_empty() {
                return Err(domain_error(
                    "err-domain-of-an-empty-list",
                    "{name} of an empty list",
                    vec![("name", name.to_string())],
                ));
            }
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                match item {
                    Value::Float(x) => out.push(*x),
                    other => {
                        return Err(EpherError::Type(KeyedMessage::new(
                            "err-type-expects-numbers-got",
                            "{name} expects numbers, got {got}",
                            vec![("name", name.to_string()), ("got", format!("{:?}", other))],
                        )))
                    }
                }
            }
            return Ok(out);
        }
    }
    let mut out = Vec::with_capacity(args.len());
    for arg in args {
        match arg {
            Value::Float(x) => out.push(*x),
            other => {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-expects-numbers-got",
                    "{name} expects numbers, got {got}",
                    vec![("name", name.to_string()), ("got", format!("{:?}", other))],
                )))
            }
        }
    }
    Ok(out)
}

/// Reject an out-of-domain argument with a keyed message (ADR-0098).
fn domain_error(key: &'static str, english: &str, args: Vec<(&'static str, String)>) -> EpherError {
    EpherError::Domain(KeyedMessage::new(key, english, args))
}

// --- exact fractions and display formats (ADR-0043) -------------------

/// The float reading of a numeric value for the display verbs.
fn numeric_as_float(name: &str, v: &Value) -> Result<f64, EpherError> {
    let bad = || {
        EpherError::Type(KeyedMessage::new(
            "err-type-expects-a-number-got",
            "{name} expects a number, got {got}",
            vec![("name", name.to_string()), ("got", v.to_string())],
        ))
    };
    match v {
        Value::Float(x) => Ok(*x),
        Value::Rational(r) => r.to_f64().ok_or_else(bad),
        Value::Decimal(d) => d.to_f64().ok_or_else(bad),
        Value::Big(b) => b.to_f64().ok_or_else(bad),
        _ => Err(bad()),
    }
}

/// Continued-fraction rational reconstruction (ADR-0043): the first
/// convergent whose denominator stays within the bound and whose error
/// is below the relative tolerance. `reconstruct_fraction(1.0 / 3.0,
/// 1000, 1e-9)` is 1/3; pi and sqrt(2) return None because their good
/// convergents either exceed the bound or miss the tolerance.
pub fn reconstruct_fraction(x: f64, denom_bound: i64, tol: f64) -> Option<BigRational> {
    if !x.is_finite() || x == 0.0 {
        return None;
    }
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let a = x.abs();
    let bound = BigInt::from(denom_bound);
    let mut h0 = BigInt::from(0);
    let mut h1 = BigInt::from(1);
    let mut k0 = BigInt::from(1);
    let mut k1 = BigInt::from(0);
    let mut r = a;
    for _ in 0..64 {
        let n = r.floor();
        let n_int = BigInt::from(n as i64);
        let h2 = &n_int * &h1 + &h0;
        let k2 = &n_int * &k1 + &k0;
        let within_bound = k2 <= bound;
        let (h, k) = if within_bound { (&h2, &k2) } else { (&h1, &k1) };
        if !k.is_zero() {
            let guess = h.to_f64()? / k.to_f64()?;
            // Relative tolerance: an absolute test would call every
            // tiny value (m_e, h, epsilon_0) a perfect "0" within tol.
            if (guess - a).abs() <= tol * a.abs() {
                let numer = (sign * h.to_f64()?).round() as i64;
                return Some(BigRational::new(BigInt::from(numer), k.clone()));
            }
        }
        if !within_bound || n == r {
            break;
        }
        let f = r - n;
        if f < 1e-15 {
            break;
        }
        h0 = h1;
        h1 = h2;
        k0 = k1;
        k1 = k2;
        r = 1.0 / f;
    }
    None
}

/// Engineering notation (ADR-0043): the mantissa in [1, 1000) and the
/// exponent a multiple of 3 - `12.345e3`, `500e-3`, `999e0` stays `999`.
fn engineering_str(x: f64) -> String {
    if x == 0.0 {
        return "0".into();
    }
    let sign = if x < 0.0 { "-" } else { "" };
    let a = x.abs();
    let e = a.log10().floor() as i64;
    let e3 = e - e.rem_euclid(3);
    let m = a / 10f64.powi(e3 as i32);
    if e3 == 0 {
        format!("{sign}{m}")
    } else {
        format!("{sign}{m}e{e3}")
    }
}

/// Thin-space thousands grouping (ADR-0043), locale-neutral ISO style:
/// `1 234 567.89`. Only the integer part groups; the exponent and any
/// trailing fraction digits stay put.
fn grouped_str(s: &str) -> String {
    let (head, tail) = match s.split_once('.') {
        Some((i, rest)) => (i, format!(".{rest}")),
        None => (s, String::new()),
    };
    let (neg, digits) = match head.strip_prefix('-') {
        Some(d) => ("-", d),
        None => ("", head),
    };
    let mut out = String::new();
    let len = digits.len();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (len - i) % 3 == 0 {
            out.push('\u{2009}');
        }
        out.push(c);
    }
    format!("{neg}{out}{tail}")
}

/// How the interactive frontends render results (ADR-0043): the exact
/// fraction toggle (default on - 1/3 shows as 1/3), the notation, and
/// the thousands separator. The value itself is untouched (ADR-0005).
/// It serializes for the desktop's IPC: the shell hands the resolved
/// preferences to the webview in `InitState` (ADR-0010 amendment,
/// 2026-11-28).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisplayPrefs {
    pub exact_fractions: bool,
    pub notation: Notation,
    pub separators: bool,
}

/// Result notation (ADR-0043/0051): Auto is the float rounded to
/// twelve significant digits (exact integers keep every digit); the
/// other two force their exponent shape. It serializes under its
/// setting's spelling (below), so the desktop's wire and the store say
/// the same thing (ADR-0010 amendment, 2026-11-28).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Notation {
    Auto,
    Scientific,
    Engineering,
}

impl Notation {
    /// The setting's spelling (ADR-0043): what `setting/format.json`
    /// holds and every Settings menu saves.
    pub fn setting_name(self) -> &'static str {
        match self {
            Notation::Auto => "auto",
            Notation::Scientific => "scientific",
            Notation::Engineering => "engineering",
        }
    }

    /// Read the setting's spelling: the two forced shapes by name, and
    /// anything else Auto (the TUI's rule since ADR-0043, now the one
    /// door for every frontend).
    pub fn from_setting(name: &str) -> Self {
        match name {
            "scientific" => Notation::Scientific,
            "engineering" => Notation::Engineering,
            _ => Notation::Auto,
        }
    }
}

impl Default for DisplayPrefs {
    fn default() -> Self {
        DisplayPrefs {
            exact_fractions: true,
            notation: Notation::Auto,
            separators: false,
        }
    }
}

/// The Auto-mode float spelling (ADR-0051): the shortest round-trip
/// decimal, rounded to twelve significant digits when that shortens
/// it; the reference-calculator convention that turns the float
/// 0.30000000000000004 into "0.3". Exact integers never round: their
/// rounded spelling is no shorter, so the guard keeps the original.
/// The rounding works on the decimal spelling, not the float: scaling
/// a double and back can land on a value whose shortest spelling
/// still needs more digits (5.551115123125783e-17 comes back as
/// 5.551115123130001e-17, not a clean twelve).
pub fn auto_float(x: f64) -> String {
    let s = format!("{x}");
    if significant_digits(&s) <= 12 {
        return s;
    }
    let (sign, body) = match s.strip_prefix('-') {
        Some(b) => ("-", b),
        None => ("", s.as_str()),
    };
    let (int_part, frac_part) = match body.split_once('.') {
        Some((i, f)) => (i, f),
        None => (body, ""),
    };
    let int_len = int_part.len();
    let mut digits: Vec<char> = int_part.chars().chain(frac_part.chars()).collect();
    // The exponent of the first significant digit; leading zeros then
    // drop off so the vector holds exactly the significant digits.
    let dpos = digits
        .iter()
        .position(|c| *c != '0')
        .unwrap_or(digits.len());
    let mut k = int_len as i64 - 1 - dpos as i64;
    digits.drain(..dpos);
    if digits.len() > 12 {
        let rest = digits.split_off(12);
        if rest[0] >= '5' {
            // Round the twelfth digit up, propagating the carry; a
            // carry past the front shifts the first digit's exponent.
            let mut i = digits.len();
            loop {
                if i == 0 {
                    digits.insert(0, '1');
                    break;
                }
                i -= 1;
                if digits[i] == '9' {
                    digits[i] = '0';
                } else {
                    digits[i] = (digits[i] as u8 + 1) as char;
                    break;
                }
            }
            if digits.len() > 12 {
                // 999… carried to 1000…: one more leading digit, so
                // the first significant digit moved one place up.
                digits.pop();
                k += 1;
            }
        }
    }
    // Trailing zeros after the decimal point are spelling noise.
    while digits.len() > 1 && k - digits.len() as i64 + 1 < 0 && *digits.last().unwrap() == '0' {
        digits.pop();
    }
    render_rounded(sign, &digits, k, &s)
}

/// Re-emit the rounded significant digits as a plain decimal and keep
/// whichever spelling is shorter (the guard that protects exact
/// integers: rounding 1234567890123456 gives the same length).
fn render_rounded(sign: &str, digits: &[char], k: i64, s: &str) -> String {
    let digits: String = digits.iter().collect();
    let out = if k >= 0 {
        if (digits.len() as i64) > k + 1 {
            let at = (k + 1) as usize;
            format!("{}.{}", &digits[..at], &digits[at..])
        } else {
            format!(
                "{digits}{}",
                "0".repeat((k + 1 - digits.len() as i64) as usize)
            )
        }
    } else {
        format!("0.{}{}", "0".repeat((-k - 1) as usize), digits)
    };
    let out = format!("{sign}{out}");
    if out.len() < s.len() {
        out
    } else {
        s.to_string()
    }
}

/// Count the significant digits of a plain-decimal float spelling
/// ("-0.30000000000000004" has 17, "1234567890123" has 13, "0.0001"
/// has 1). Rust's Display always spells floats without an exponent.
fn significant_digits(s: &str) -> usize {
    let mut seen = false;
    let mut count = 0;
    for ch in s.chars() {
        if ch.is_ascii_digit() && (seen || ch != '0') {
            seen = true;
            count += 1;
        }
    }
    count
}

/// Whether the reduced fraction has a finite decimal expansion; the
/// denominator holds only the factors 2 and 5. Reconstructed
/// denominators are at most 1000, so the divisibility loop is short.
/// A terminating fraction displays as a decimal (0.3, 0.125); only a
/// repeating value keeps the fraction spelling (ADR-0051).
pub fn terminating_decimal(r: &BigRational) -> bool {
    let mut d = r.denom().clone();
    if d.sign() == num_bigint::Sign::Minus {
        d = -d;
    }
    let two = BigInt::from(2);
    let five = BigInt::from(5);
    loop {
        if d == BigInt::from(1) {
            return true;
        }
        if (&d % &two).is_zero() {
            d /= &two;
        } else if (&d % &five).is_zero() {
            d /= &five;
        } else {
            return false;
        }
    }
}

/// The result string for a value under the display preferences
/// (ADR-0043). Exact fractions apply in Auto mode; the notation modes
/// always win, and separators group Auto and notation digits alike.
pub fn format_value(v: &Value, prefs: &DisplayPrefs) -> String {
    match v {
        Value::Float(x) => {
            let s = match prefs.notation {
                Notation::Auto => {
                    if prefs.exact_fractions {
                        // Half a display unit (5e-13 relative): a
                        // fraction shows only when it agrees with the
                        // value through all twelve displayed digits.
                        // The old 1e-9 tolerance let large decimals
                        // with a coincidental convergent show as
                        // fractions (123456.789 became 13456790/109).
                        if let Some(r) = reconstruct_fraction(*x, 1000, 5e-13) {
                            // A terminating decimal shows as a decimal
                            // (0.1 + 0.2 is 0.3, not 3/10); only a
                            // repeating value keeps the fraction.
                            if !terminating_decimal(&r) {
                                return format!("{r}");
                            }
                        }
                    }
                    auto_float(*x)
                }
                Notation::Scientific => format!("{x:e}"),
                Notation::Engineering => engineering_str(*x),
            };
            if prefs.separators {
                grouped_str(&s)
            } else {
                s
            }
        }
        other => match other {
            Value::List(items) => {
                let inner = items
                    .iter()
                    .map(|v| format_value(v, prefs))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("{{{inner}}}")
            }
            Value::Matrix { rows, cols, data } => {
                let mut out = String::from("[");
                for r in 0..*rows {
                    if r > 0 {
                        out.push_str(", ");
                    }
                    out.push('[');
                    for c in 0..*cols {
                        if c > 0 {
                            out.push_str(", ");
                        }
                        out.push_str(&format_value(
                            &Value::Float(data[r * cols + c] + 0.0),
                            prefs,
                        ));
                    }
                    out.push(']');
                }
                out.push(']');
                out
            }
            // A quantity (ADR-0046): the SI value converted to its
            // display unit, formatted with the session's prefs. The
            // unit text itself is not reformatted. The value goes
            // through the same twelve-digit rounding as every other
            // result line (ADR-0052): `30 deg in rad` shows
            // 0.523598775598, not the raw 16-digit spelling.
            Value::Quantity { value, dims, unit } => {
                let shown = if *dims == [0; 7] {
                    // Dimensionless (angles, plain conversions): the SI
                    // value, no unit text.
                    auto_float(*value)
                } else {
                    match unit {
                        Some((name, factor)) => format!("{} {name}", auto_float(value / factor)),
                        None => format!("{} {}", auto_float(*value), si_unit_str(*dims)),
                    }
                };
                let shown = if prefs.separators {
                    let (head, tail) = match shown.split_once(' ') {
                        Some((h, t)) => (h, Some(t)),
                        None => (shown.as_str(), None),
                    };
                    let mut out = grouped_str(head);
                    if let Some(t) = tail {
                        out.push(' ');
                        out.push_str(t);
                    }
                    out
                } else {
                    shown
                };
                shown
            }
            _ => format!("{other}"),
        },
    }
}

/// A finite float with an integer value, as i64 (shared by the integer
/// function family: frac, fact, ncr, npr, gcd, lcm, mod).
fn float_to_int(x: f64) -> Option<i64> {
    if x.is_finite() && x.fract() == 0.0 && x.abs() <= i64::MAX as f64 {
        Some(x as i64)
    } else {
        None
    }
}

/// Exactly one integer-valued Float argument, as i64.
fn integer_arg(name: &str, args: &[Value]) -> Result<i64, EpherError> {
    let x = one_float(name, args)?;
    float_to_int(x).ok_or_else(|| {
        EpherError::Type(KeyedMessage::new(
            "err-type-expects-integers-got",
            "{name} expects integers, got {x}",
            vec![("name", name.to_string()), ("x", x.to_string())],
        ))
    })
}

/// Exactly two integer-valued Float arguments, as i64.
fn integer_pair(name: &str, args: &[Value]) -> Result<(i64, i64), EpherError> {
    let (a, b) = two_floats(name, args)?;
    let (Some(a), Some(b)) = (float_to_int(a), float_to_int(b)) else {
        return Err(EpherError::Type(KeyedMessage::new(
            "err-type-expects-integers-got-and",
            "{name} expects integers, got {a} and {b}",
            vec![
                ("name", name.to_string()),
                ("a", a.to_string()),
                ("b", b.to_string()),
            ],
        )));
    };
    Ok((a, b))
}

/// n! as a float, erroring for negatives and beyond 170! (the f64 limit).
fn factorial_value(n: i64) -> Result<f64, EpherError> {
    if n < 0 {
        return Err(domain_error(
            "err-domain-factorial-negative",
            "factorial of negative number {n}",
            vec![("n", n.to_string())],
        ));
    }
    let mut acc = 1.0;
    for i in 2..=n {
        acc *= i as f64;
        if !acc.is_finite() {
            return Err(domain_error(
                "err-domain-factorial-overflows",
                "factorial of {n} overflows",
                vec![("n", n.to_string())],
            ));
        }
    }
    Ok(acc)
}

// --- equation solving (ADR-0043) --------------------------------------
// `solve lhs == rhs` finds roots of f = lhs - rhs. Polynomial equations
// get every root, real and complex, through Durand-Kerner iteration on a
// coefficient vector; anything else is scanned numerically over -100..100
// with sign-change brackets, bisection safeguard, and Newton polish. No
// CAS: both paths are pure f64 arithmetic.

/// The display for a solved root: `x = 2` (roots within 1e-5 of an
/// integer print without a decimal point - repeated-root clusters land
/// at 1e-6 to 1e-5 even after refinement), `x = i` for the pure unit,
/// `x = 1+2i` otherwise.
fn root_display(root: Complex<f64>) -> String {
    if root.im.abs() < 1e-5 * (1.0 + root.re.abs()) {
        let re = root.re;
        let re = if (re - re.round()).abs() <= 1e-5 * (1.0 + re.abs()) {
            re.round()
        } else {
            re
        };
        format!("{re}")
    } else {
        complex_display(root)
    }
}

/// Solve a `solve` statement (ADR-0043). The equation must be a `==`
/// comparison; the variable solved for is `x` when it appears, otherwise
/// the single free variable.
pub fn solve_statement(equation: &Expression, env: &Env) -> Result<Value, EpherError> {
    let (lhs, rhs) = match equation {
        Expression::Compare(CmpOp::Eq, l, r) => (l.as_ref(), r.as_ref()),
        _ => {
            return Err(EpherError::Type(KeyedMessage::new(
                "err-type-solve-needs-an-equation-with-like-solve-x",
                "solve needs an equation with ==, like solve x^2 == 9",
                vec![],
            )))
        }
    };
    let mut names = std::collections::BTreeSet::new();
    epher_core_graph_free_names_helper(lhs, &mut names);
    epher_core_graph_free_names_helper(rhs, &mut names);
    // constants (builtin or user) are parameters, never unknowns; user
    // variables stay in the running, the solved-for one is symbolic
    // even when the session holds a value for it (like every calculator)
    names.retain(|n| builtin_const(n).is_none() && env.constant(n).is_none());
    let variable = if names.contains("x") {
        "x"
    } else if names.len() == 1 {
        names.iter().next().expect("len checked").as_str()
    } else if names.is_empty() {
        return Err(EpherError::Type(KeyedMessage::new(
            "err-type-solve-found-no-variable-in-the-equation",
            "solve found no variable in the equation",
            vec![],
        )));
    } else {
        return Err(EpherError::Type(KeyedMessage::new(
            "err-type-solve-found-several-variables",
            "solve found several variables: {variables}",
            vec![(
                "variables",
                names.into_iter().collect::<Vec<_>>().join(", ").to_string(),
            )],
        )));
    };
    // every name besides the solved-for one must be a bound parameter
    // (a value, not an unknown): `solve a*x == 6` works once `a = 2`
    for other in names.iter().filter(|n| n.as_str() != variable) {
        if env.get(other).is_none() {
            return Err(EpherError::Type(KeyedMessage::new(
                "err-type-solve-needs-an-equation-in-one-bound-variable",
                "solve needs an equation in one variable; {other} is not bound, so {variable} is not the only unknown ({unknowns})",
                vec![
                    ("other", other.to_string()),
                    ("variable", variable.to_string()),
                    ("unknowns", names.iter().cloned().collect::<Vec<_>>().join(", ").to_string()),
                ],
            )));
        }
    }

    // Polynomial path: all roots, real and complex.
    if let Some(coeffs) = poly_coeffs(lhs, variable, env) {
        if let Some(rhs_coeffs) = poly_coeffs(rhs, variable, env) {
            let mut f = subtract_polys(coeffs, rhs_coeffs);
            trim_poly(&mut f);
            if f.len() <= 1 {
                // constant f: 0 == 0 solves trivially, anything else has
                // no roots
                if f.first().map(|c| *c == 0.0).unwrap_or(true) {
                    return Ok(Value::Str("x is any number".into()));
                }
                return Ok(Value::Str("no solution".into()));
            }
            let mut roots = durand_kerner(&f);
            roots.sort_by(|a, b| {
                (a.re, a.im)
                    .partial_cmp(&(b.re, b.im))
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            let out = roots
                .iter()
                .map(|r| format!("x = {}", root_display(*r)))
                .collect::<Vec<_>>()
                .join(", ");
            return Ok(Value::Str(out));
        }
    }

    // Numeric path: scan -100..100 for sign changes, bisection then
    // Newton; poles are rejected by the residual check.
    let eval_f = |v: f64| -> Result<f64, EpherError> {
        let mut child = env.new_child();
        child.set(variable.to_string(), Value::float(v));
        let a = eval(lhs, &child)?;
        let b = eval(rhs, &child)?;
        let (Value::Float(a), Value::Float(b)) = (a, b) else {
            return Err(EpherError::Type(KeyedMessage::new(
                "err-type-solve-needs-a-real-valued-equation",
                "solve needs a real-valued equation over the domain",
                vec![],
            )));
        };
        Ok(a - b)
    };
    let lo = -100.0;
    let hi = 100.0;
    let n = 2000usize;
    let mut brackets: Vec<(f64, f64)> = Vec::new();
    let mut prev_x = lo;
    let mut prev_y = eval_f(lo)?;
    for i in 1..=n {
        let x = lo + (hi - lo) * (i as f64) / (n as f64);
        let y = eval_f(x)?;
        if prev_y.is_finite() && y.is_finite() && prev_y * y <= 0.0 {
            // a root sitting exactly on a sample point (sin at 0) still
            // brackets: the product is zero, and the bisection below
            // finds it; poles are rejected later by the residual check
            brackets.push((prev_x, x));
        }
        prev_x = x;
        prev_y = y;
    }
    let mut roots: Vec<f64> = Vec::new();
    for (a, b) in brackets {
        // bisection to a tight bracket
        let mut lo_b = a;
        let mut hi_b = b;
        let mut f_lo = eval_f(lo_b)?;
        for _ in 0..60 {
            let mid = (lo_b + hi_b) / 2.0;
            let f_mid = eval_f(mid)?;
            if f_lo * f_mid <= 0.0 {
                hi_b = mid;
            } else {
                lo_b = mid;
                f_lo = f_mid;
            }
        }
        // Newton polish from the bracket's mid
        let mut x = (lo_b + hi_b) / 2.0;
        for _ in 0..30 {
            let h = 1e-7 * (1.0 + x.abs());
            let fx = eval_f(x)?;
            let fp = (eval_f(x + h)? - eval_f(x - h)?) / (2.0 * h);
            if fp == 0.0 {
                break;
            }
            let next = x - fx / fp;
            if (next - x).abs() < 1e-12 * (1.0 + x.abs()) {
                x = next;
                break;
            }
            x = next;
        }
        // residual check rejects poles and escaped iterates
        if eval_f(x)?.abs() < 1e-6 * (1.0 + x.abs())
            && x > lo - 1e-6
            && x < hi + 1e-6
            && roots.iter().all(|r| (r - x).abs() > 1e-6)
        {
            roots.push(x);
        }
    }
    roots.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    if roots.is_empty() {
        return Ok(Value::Str("no real roots found in -100..100".into()));
    }
    let out = roots
        .iter()
        .map(|r| format!("x = {}", root_display(Complex::new(*r, 0.0))))
        .collect::<Vec<_>>()
        .join(", ");
    Ok(Value::Str(out))
}

/// The free names of one side of a solve equation (graph.rs owns the
/// shared walk; reuse it through this shim so solve sees the same names).
pub fn epher_core_graph_free_names_helper(
    expr: &Expression,
    out: &mut std::collections::BTreeSet<String>,
) {
    crate::graph::free_names(expr, out);
}

/// Structural polynomial extraction (ADR-0043): coefficients of the
/// expression as a polynomial in `variable`, lowest degree first, or
/// None when the expression is not polynomial (calls on the variable,
/// division by a non-constant, fractional exponents). Constants resolve
/// against the environment, so `solve a*x == 12` works with `a` bound.
fn poly_coeffs(expr: &Expression, variable: &str, env: &Env) -> Option<Vec<f64>> {
    const MAX_DEGREE: usize = 12;
    let poly = |coeffs: Vec<f64>| -> Option<Vec<f64>> {
        if coeffs.len() > MAX_DEGREE + 1 {
            None
        } else {
            Some(coeffs)
        }
    };
    match expr {
        Expression::Literal(n) => Some(vec![*n]),
        // A string literal is not a polynomial (ADR-0054).
        Expression::StrLit(_) => None,
        Expression::Var(name) => {
            if name == variable {
                Some(vec![0.0, 1.0])
            } else if let Some(v) = env
                .get(name)
                .cloned()
                .or_else(|| env.constant(name).cloned())
                .or_else(|| builtin_const(name))
            {
                match v {
                    Value::Float(x) => Some(vec![x]),
                    Value::Rational(r) => r.to_f64().map(|x| vec![x]),
                    Value::Decimal(d) => d.to_f64().map(|x| vec![x]),
                    Value::Big(b) => b.to_f64().map(|x| vec![x]),
                    _ => None,
                }
            } else {
                None
            }
        }
        Expression::Unit(inner, factor, _, _) => {
            poly_coeffs(inner, variable, env).map(|c| c.into_iter().map(|x| x * factor).collect())
        }
        Expression::In(inner, factor, _, _) => {
            poly_coeffs(inner, variable, env).map(|c| c.into_iter().map(|x| x / factor).collect())
        }
        Expression::Neg(e) => {
            poly_coeffs(e, variable, env).map(|c| c.into_iter().map(|x| -x).collect())
        }
        Expression::Add(a, b) => Some(add_polys(
            poly_coeffs(a, variable, env)?,
            poly_coeffs(b, variable, env)?,
        )),
        Expression::Sub(a, b) => Some(subtract_polys(
            poly_coeffs(a, variable, env)?,
            poly_coeffs(b, variable, env)?,
        )),
        Expression::Mul(a, b) => Some(mul_polys(
            poly_coeffs(a, variable, env)?,
            poly_coeffs(b, variable, env)?,
        )),
        Expression::Div(a, b) => {
            let denom = poly_coeffs(b, variable, env)?;
            if denom.len() != 1 || denom[0] == 0.0 {
                return None; // division by a non-constant is not polynomial
            }
            poly_coeffs(a, variable, env).map(|c| c.into_iter().map(|x| x / denom[0]).collect())
        }
        Expression::Pow(base, exp) => {
            // An integer-literal (or constant-valued) exponent; a
            // polynomial base raised to it stays polynomial.
            let n = match exp.as_ref() {
                Expression::Literal(k)
                    if *k >= 0.0 && k.fract() == 0.0 && *k <= MAX_DEGREE as f64 =>
                {
                    *k as usize
                }
                _ => {
                    let coeffs = poly_coeffs(exp, variable, env)?;
                    if coeffs.len() != 1 {
                        return None;
                    }
                    let k = coeffs[0];
                    if k < 0.0 || k.fract() != 0.0 || k > MAX_DEGREE as f64 {
                        return None;
                    }
                    k as usize
                }
            };
            let base_coeffs = poly_coeffs(base, variable, env)?;
            let mut acc = vec![1.0];
            for _ in 0..n {
                acc = mul_polys(acc, base_coeffs.clone());
                if acc.len() > MAX_DEGREE + 1 {
                    return None;
                }
            }
            Some(acc)
        }
        Expression::Call(name, args) => {
            // A call that mentions the variable is not polynomial; a
            // call that does not is a constant factor (sin(1), log(10)).
            let mut names = std::collections::BTreeSet::new();
            for a in args {
                crate::graph::free_names(a, &mut names);
            }
            if names.iter().any(|n| n == variable) {
                return None;
            }
            let child = env.new_child();
            let mut values = Vec::with_capacity(args.len());
            for a in args {
                values.push(eval(a, &child).ok()?);
            }
            match call_builtin(name, values).ok()? {
                Value::Float(x) => Some(vec![x]),
                Value::Rational(r) => r.to_f64().map(|x| vec![x]),
                Value::Decimal(d) => d.to_f64().map(|x| vec![x]),
                Value::Big(b) => b.to_f64().map(|x| vec![x]),
                _ => None,
            }
        }
        Expression::Matrix(rows) => {
            for row in rows {
                for item in row {
                    poly_coeffs(item, variable, env)?;
                }
            }
            None
        }
        Expression::Factorial(_)
        | Expression::Compare(_, _, _)
        | Expression::BitAnd(_, _)
        | Expression::BitOr(_, _)
        | Expression::BitXor(_, _)
        | Expression::ShiftLeft(_, _)
        | Expression::ShiftRight(_, _)
        | Expression::BitNot(_)
        | Expression::If(_, _, _)
        | Expression::And(_, _)
        | Expression::Or(_, _)
        | Expression::Not(_)
        | Expression::List(_)
        | Expression::Index(_, _) => None,
    }
    .and_then(poly)
}

fn add_polys(a: Vec<f64>, b: Vec<f64>) -> Vec<f64> {
    let n = a.len().max(b.len());
    let mut out = vec![0.0; n];
    for (i, x) in a.iter().enumerate() {
        out[i] += x;
    }
    for (i, x) in b.iter().enumerate() {
        out[i] += x;
    }
    out
}

fn subtract_polys(a: Vec<f64>, b: Vec<f64>) -> Vec<f64> {
    let n = a.len().max(b.len());
    let mut out = vec![0.0; n];
    for (i, x) in a.iter().enumerate() {
        out[i] += x;
    }
    for (i, x) in b.iter().enumerate() {
        out[i] -= x;
    }
    out
}

fn mul_polys(a: Vec<f64>, b: Vec<f64>) -> Vec<f64> {
    let mut out = vec![0.0; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] += x * y;
        }
    }
    out
}

fn trim_poly(p: &mut Vec<f64>) {
    while p.len() > 1 && p.last().map(|c| *c == 0.0).unwrap_or(false) {
        p.pop();
    }
}

/// All roots of a polynomial by Durand-Kerner (Weierstrass) iteration
/// (ADR-0043): numeric, wasm-safe, no CAS. Simple roots land at machine
/// precision; repeated roots converge linearly, so the roots are
/// clustered and each cluster is refined through deflation: a double
/// root's mirror average is exact, higher multiplicities polish by
/// Newton on the deflated polynomial.
fn durand_kerner(coeffs: &[f64]) -> Vec<Complex<f64>> {
    let n = coeffs.len() - 1; // degree
    let mut roots: Vec<Complex<f64>> = (0..n)
        .map(|j| {
            let angle = 2.0 * std::f64::consts::PI * (j as f64 + 0.5) / (n as f64);
            Complex::new(angle.cos(), angle.sin()) * 0.4
        })
        .collect();
    let lead = coeffs[n];
    let eval_p = |z: Complex<f64>| -> Complex<f64> {
        let mut acc = Complex::new(0.0, 0.0);
        for c in coeffs.iter().rev() {
            acc = acc * z + Complex::new(*c, 0.0);
        }
        acc / lead
    };
    for _ in 0..200 {
        let mut converged = true;
        for j in 0..n {
            let mut denom = Complex::new(1.0, 0.0);
            for (k, rk) in roots.iter().enumerate() {
                if k != j {
                    denom *= roots[j] - rk;
                }
            }
            let delta = if denom.norm() > 1e-300 {
                eval_p(roots[j]) / denom
            } else {
                Complex::new(0.0, 0.0)
            };
            if delta.norm() > 1e-13 {
                converged = false;
            }
            roots[j] -= delta;
        }
        if converged {
            break;
        }
    }
    let scale = coeffs.iter().cloned().fold(0.0_f64, f64::max).max(1e-300);
    // cluster the roots; each cluster is one (possibly repeated) root
    let mut clusters: Vec<Vec<Complex<f64>>> = Vec::new();
    for r in roots {
        let tol = 1e-4 * (1.0 + r.norm());
        if let Some(c) = clusters
            .iter_mut()
            .find(|c| c.iter().any(|x| (x - r).norm() < tol))
        {
            c.push(r);
        } else {
            clusters.push(vec![r]);
        }
    }
    let mut out: Vec<Complex<f64>> = Vec::new();
    for cluster in clusters {
        let centroid =
            cluster.iter().fold(Complex::new(0.0, 0.0), |a, b| a + *b) / cluster.len() as f64;
        // deflate the original polynomial by the centroid: the quotient
        // keeps the other roots, the remainder is p(centroid)
        let (q, rem1) = deflate_poly(coeffs, centroid);
        if rem1.norm() > 1e-6 * scale {
            out.push(centroid); // defensively; DK roots satisfy this
            continue;
        }
        // the remainder of the second deflation is q(centroid), which
        // is p'(centroid): small only when the root is repeated
        let rem2 = eval_complex_poly(&q, centroid);
        if rem2.norm() >= 1e-6 * scale {
            // a simple root: Durand-Kerner already reached machine
            // precision, keep the centroid
            out.push(centroid);
            continue;
        }
        // a repeated root. The cluster size IS the multiplicity: a
        // double root's deflated quotient has the mirror root (simple,
        // quadratic convergence), and the average of the pair is the
        // exact root; higher multiplicities converge linearly on the
        // deflated polynomial to the root itself.
        let polished = newton_root(&q, centroid);
        if cluster.len() == 2 {
            out.push((centroid + polished) / 2.0);
        } else {
            out.push(polished);
        }
    }
    out
}

/// Synthetic division of a polynomial (lowest degree first) by `(x - r)`:
/// the quotient and the remainder p(r).
fn deflate_poly(coeffs: &[f64], r: Complex<f64>) -> (Vec<Complex<f64>>, Complex<f64>) {
    let mut q = deflate_complex(
        &coeffs
            .iter()
            .map(|c| Complex::new(*c, 0.0))
            .collect::<Vec<_>>(),
        r,
    );
    let rem = q.pop().expect("deflation keeps one remainder");
    (q, rem)
}

/// Synthetic division with complex coefficients (the quotient of a
/// first deflation stays complex): returns the quotient plus the
/// remainder as the popped last element.
fn deflate_complex(coeffs: &[Complex<f64>], r: Complex<f64>) -> Vec<Complex<f64>> {
    let n = coeffs.len() - 1;
    let mut q = vec![Complex::new(0.0, 0.0); n];
    q[n - 1] = coeffs[n];
    for k in (1..n).rev() {
        q[k - 1] = coeffs[k] + r * q[k];
    }
    let rem = coeffs[0] + r * q[0];
    q.push(rem);
    q
}

/// Horner evaluation of a complex-coefficient polynomial.
fn eval_complex_poly(coeffs: &[Complex<f64>], z: Complex<f64>) -> Complex<f64> {
    let mut acc = Complex::new(0.0, 0.0);
    for c in coeffs.iter().rev() {
        acc = acc * z + *c;
    }
    acc
}

/// Newton iteration on a polynomial (lowest degree first) from a start
/// point; the step p/p' is evaluated by a one-pass Horner.
fn newton_root(coeffs: &[Complex<f64>], start: Complex<f64>) -> Complex<f64> {
    let mut z = start;
    for _ in 0..40 {
        let mut p = Complex::new(0.0, 0.0);
        let mut dp = Complex::new(0.0, 0.0);
        for c in coeffs.iter().rev() {
            dp = dp * z + p;
            p = p * z + *c;
        }
        let step = if dp.norm() > 1e-300 {
            p / dp
        } else {
            Complex::new(0.0, 0.0)
        };
        if step.norm() < 1e-14 * (1.0 + z.norm()) {
            z -= step;
            break;
        }
        z -= step;
    }
    z
}

/// The TVM solver (ADR-0050): the five functions solve one field of
/// the time-value equation
/// `pv*(1+i)^n + pmt*(1+i*begin)*((1+i)^n - 1)/i + fv = 0`
/// (TI sign convention: money out negative, in positive; `i` is the
/// per-period fraction, 0.01 = 1%; `begin` = 1 for annuity-due
/// payments). The linear fields have closed forms; n and i bisect the
/// factorized balance, which stays finite where the expanded form
/// overflows.
fn eval_tvm(name: &str, args: &[Value]) -> Result<Value, EpherError> {
    let timed = |n: f64, i: f64, pv: f64, pmt: f64, fv: f64, begin: f64| -> f64 {
        if i == 0.0 {
            pv + pmt * n + fv
        } else {
            let g = (1.0 + i).powf(n);
            let b = pmt * (1.0 + i * begin) / i;
            (pv + b) * g - b + fv
        }
    };
    // parse the fields and the optional timing
    let (begin, rest): (f64, &[Value]) = match args {
        [_, _, _, _] => (0.0, args),
        [_, _, _, _, e] => {
            let begin = one_float(name, std::slice::from_ref(e))?;
            if begin != 0.0 && begin != 1.0 {
                return Err(domain_error(
                    "err-domain-payment-timing",
                    "the payment timing is 0 (end) or 1 (beginning), got {begin}",
                    vec![("begin", begin.to_string())],
                ));
            }
            (begin, &args[..4])
        }
        _ => {
            return Err(EpherError::Type(KeyedMessage::new(
                "err-type-expects-4-arguments-plus-optional-timing-got",
                "{name} expects 4 arguments (plus an optional 0/1 timing), got {got}",
                vec![("name", name.to_string()), ("got", args.len().to_string())],
            )))
        }
    };
    let nums = |i: usize| -> f64 { one_float(name, &[rest[i].clone()]).expect("float") };
    let (n, i, pv, pmt, fv) = match name {
        "tvm_n" => {
            // the unknown n: bisect over [0, 1e7]
            let (i, pv, pmt, fv) = (nums(0), nums(1), nums(2), nums(3));
            let f = |n: f64| timed(n, i, pv, pmt, fv, begin);
            (bisect_n(name, f)?, i, pv, pmt, fv)
        }
        "tvm_i" => {
            let (n, pv, pmt, fv) = (nums(0), nums(1), nums(2), nums(3));
            let f = |i: f64| timed(n, i, pv, pmt, fv, begin);
            (n, bisect_rate(name, f, -0.999_999, 1.0)?, pv, pmt, fv)
        }
        "tvm_pv" => {
            let (n, i, pmt, fv) = (nums(0), nums(1), nums(2), nums(3));
            let pv = if i == 0.0 {
                -(pmt * n + fv)
            } else {
                let g = (1.0 + i).powf(n);
                -(pmt * (1.0 + i * begin) * (g - 1.0) / i + fv) / g
            };
            (n, i, pv, pmt, fv)
        }
        "tvm_fv" => {
            let (n, i, pv, pmt) = (nums(0), nums(1), nums(2), nums(3));
            let fv = if i == 0.0 {
                -(pv + pmt * n)
            } else {
                let g = (1.0 + i).powf(n);
                -(pv * g + pmt * (1.0 + i * begin) * (g - 1.0) / i)
            };
            (n, i, pv, pmt, fv)
        }
        _ => {
            let (n, i, pv, fv) = (nums(0), nums(1), nums(2), nums(3));
            let pmt = if i == 0.0 {
                -(pv + fv) / n
            } else {
                let g = (1.0 + i).powf(n);
                -(pv * g + fv) * i / ((1.0 + i * begin) * (g - 1.0))
            };
            (n, i, pv, pmt, fv)
        }
    };
    let value = match name {
        "tvm_n" => n,
        "tvm_i" => i,
        "tvm_pv" => pv,
        "tvm_pmt" => pmt,
        _ => fv,
    };
    Ok(Value::Float(value))
}

/// Bisect `f` over `lo..=hi` for a sign change; none is a domain error
/// naming the searched range.
fn bisect_rate(name: &str, f: impl Fn(f64) -> f64, lo: f64, hi: f64) -> Result<f64, EpherError> {
    let mut lo = lo;
    let mut hi = hi;
    let mut flo = f(lo);
    let fhi0 = f(hi);
    if flo.is_nan() || fhi0.is_nan() || flo * fhi0 > 0.0 {
        return Err(domain_error(
            "err-domain-no-solution-found",
            "{name}: no solution found between {lo} and {hi}",
            vec![
                ("name", name.to_string()),
                ("lo", format!("{lo:.4}")),
                ("hi", format!("{hi:.4}")),
            ],
        ));
    }
    for _ in 0..200 {
        let mid = (lo + hi) / 2.0;
        let fm = f(mid);
        if flo * fm <= 0.0 {
            hi = mid;
        } else {
            lo = mid;
            flo = fm;
        }
    }
    Ok((lo + hi) / 2.0)
}

/// Bisect the TVM term over `[0, 1e7]` (the factorized balance stays
/// finite; the rate is fixed).
fn bisect_n(name: &str, f: impl Fn(f64) -> f64) -> Result<f64, EpherError> {
    bisect_rate(name, f, 0.0, 1e7)
}

/// The (rate, flows) pair of npv.
fn finance_rate_and_flows(name: &str, args: &[Value]) -> Result<(f64, Vec<f64>), EpherError> {
    match args {
        [rate, Value::List(items)] => {
            let rate = one_float(name, std::slice::from_ref(rate))?;
            let mut flows = Vec::with_capacity(items.len());
            for item in items {
                match item {
                    Value::Float(x) => flows.push(*x),
                    other => {
                        return Err(EpherError::Type(KeyedMessage::new(
                            "err-type-expects-cash-flows-as-numbers-got",
                            "{name} expects cash flows as numbers, got {other}",
                            vec![
                                ("name", name.to_string()),
                                ("other", format!("{:?}", other)),
                            ],
                        )))
                    }
                }
            }
            if flows.is_empty() {
                return Err(domain_error(
                    "err-domain-needs-cash-flow",
                    "{name} needs at least one cash flow",
                    vec![("name", name.to_string())],
                ));
            }
            Ok((rate, flows))
        }
        _ => Err(EpherError::Type(KeyedMessage::new(
            "err-type-expects-rate-and-cash-flow-list-like-npv",
            "{name} expects a rate and a cash-flow list, like npv(0.1, {-100, 60, 60})",
            vec![("name", name.to_string())],
        ))),
    }
}

/// The cash-flow list of irr (a single list argument).
fn finance_flows(name: &str, args: &[Value]) -> Result<Vec<f64>, EpherError> {
    let Value::List(items) = one_arg(name, args)? else {
        return Err(EpherError::Type(KeyedMessage::new(
            "err-type-expects-cash-flow-list-like-irr",
            "{name} expects a cash-flow list, like irr({-100, 60, 60})",
            vec![("name", name.to_string())],
        )));
    };
    let mut flows = Vec::with_capacity(items.len());
    for item in items {
        match item {
            Value::Float(x) => flows.push(*x),
            other => {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-expects-cash-flows-as-numbers-got",
                    "{name} expects cash flows as numbers, got {other}",
                    vec![
                        ("name", name.to_string()),
                        ("other", format!("{:?}", other)),
                    ],
                )))
            }
        }
    }
    if flows.is_empty() {
        return Err(domain_error(
            "err-domain-needs-cash-flow",
            "{name} needs at least one cash flow",
            vec![("name", name.to_string())],
        ));
    }
    Ok(flows)
}

/// The matrix argument of the matrix functions (ADR-0049).
fn matrix_arg(name: &str, args: &[Value]) -> Result<(usize, usize, Vec<f64>), EpherError> {
    let Value::Matrix { rows, cols, data } = one_arg(name, args)? else {
        return Err(EpherError::Type(KeyedMessage::new(
            "err-type-expects-a-matrix",
            "{name} expects a matrix",
            vec![("name", name.to_string())],
        )));
    };
    Ok((*rows, *cols, data.clone()))
}

/// The square-matrix check shared by det, inv, and trace.
fn square_matrix(name: &str, m: &Value) -> Result<(usize, Vec<f64>), EpherError> {
    let Value::Matrix { rows, cols, data } = m else {
        return Err(EpherError::Type(KeyedMessage::new(
            "err-type-expects-a-matrix",
            "{name} expects a matrix",
            vec![("name", name.to_string())],
        )));
    };
    if rows != cols {
        return Err(domain_error(
            "err-domain-needs-square-matrix",
            "{name} needs a square matrix, got {rows}x{cols}",
            vec![
                ("name", name.to_string()),
                ("rows", rows.to_string()),
                ("cols", cols.to_string()),
            ],
        ));
    }
    Ok((*rows, data.clone()))
}

/// The determinant with partial pivoting (ADR-0049): Gaussian
/// elimination tracking the pivot product and the row-swap sign.
fn det_value(n: usize, mut a: Vec<f64>) -> Result<f64, EpherError> {
    let mut det = 1.0;
    for col in 0..n {
        let pivot = (col..n).max_by(|&i, &j| {
            a[i * n + col]
                .abs()
                .partial_cmp(&a[j * n + col].abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let Some(pivot) = pivot else { break };
        if a[pivot * n + col].abs() < 1e-300 {
            return Ok(0.0);
        }
        if pivot != col {
            for k in 0..n {
                a.swap(pivot * n + k, col * n + k);
            }
            det = -det;
        }
        det *= a[col * n + col];
        for row in (col + 1)..n {
            let factor = a[row * n + col] / a[col * n + col];
            for k in col..n {
                a[row * n + k] -= factor * a[col * n + k];
            }
        }
    }
    Ok(det)
}

/// Gauss-Jordan on the augmented matrix: `rref` is the reduced row
/// echelon form, `ref` stops after the forward pass, and `inv` works
/// on [M | I] (a singular pivot is a domain error).
fn gauss_jordan(
    n: usize,
    m: usize,
    mut a: Vec<f64>,
    reduce_above: bool,
    singular_errors: bool,
) -> Result<Vec<f64>, EpherError> {
    let mut row = 0usize;
    for col in 0..m {
        // For an inverse, only the first n columns can host matrix
        // pivots: a pivot in the augmented part would mask a singular
        // matrix (ADR-0049).
        if singular_errors && col >= n {
            break;
        }
        // the pivot: the largest |value| at or below `row` in this column
        let pivot = (row..n)
            .max_by(|&i, &j| {
                a[i * m + col]
                    .abs()
                    .partial_cmp(&a[j * m + col].abs())
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .filter(|&i| a[i * m + col].abs() > 1e-12);
        let Some(pivot) = pivot else {
            continue; // this column is all zeros below; not a pivot
        };
        if pivot != row {
            for k in 0..m {
                a.swap(pivot * m + k, row * m + k);
            }
        }
        let p = a[row * m + col];
        for k in 0..m {
            a[row * m + k] /= p;
        }
        // eliminate every other row (rref) or only the rows below (ref)
        for r in 0..n {
            if r == row {
                continue;
            }
            if !reduce_above && r < row {
                continue;
            }
            let factor = a[r * m + col];
            if factor == 0.0 {
                continue;
            }
            for k in 0..m {
                a[r * m + k] -= factor * a[row * m + k];
            }
        }
        row += 1;
        if row == n {
            break;
        }
    }
    if singular_errors && row < n.min(m) {
        // a free column with no pivot means the augmented system or the
        // matrix is singular
        return Err(domain_error(
            "err-domain-matrix-is-singular",
            "the matrix is singular",
            vec![],
        ));
    }
    Ok(a)
}

/// Dispatch a builtin function call. User-defined functions are resolved by
/// the caller; everything here is the scientific function library (the
/// calculator's function keys).
fn call_builtin(name: &str, args: Vec<Value>) -> Result<Value, EpherError> {
    match name {
        // The quaternion family (ADR-0085). `quaternion(w, x, y, z)` is
        // the constructor, scalar first (the MATLAB/Octave spelling);
        // the q-prefixed helpers are the rotation tooling the ADR
        // settles: parts, axis/angle, rotation, matrix bridge, slerp,
        // and the algebra helpers. Rotation happens by name only:
        // `q * list` stays a type error.
        "quaternion" => {
            let [w, x, y, z] = args.as_slice() else {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-quaternion-expects-4-real-numbers",
                    "quaternion expects 4 real numbers (w, x, y, z), got {got}",
                    vec![("got", args.len().to_string())],
                )));
            };
            Ok(Value::Quaternion {
                w: real_component("w", w)?,
                x: real_component("x", x)?,
                y: real_component("y", y)?,
                z: real_component("z", z)?,
            })
        }
        "qw" | "qx" | "qy" | "qz" => {
            let q = one_quaternion(name, &args)?;
            Ok(Value::Float(match name {
                "qw" => q.w,
                "qx" => q.x,
                "qy" => q.y,
                _ => q.z,
            }))
        }
        "qaxis" => match args.as_slice() {
            // Two arguments build: a unit quaternion for `angle` radians
            // about `axis` (the axis normalizes). One argument extracts.
            [axis, angle] => {
                let v = vector_of(name, axis)?;
                let angle = one_float(name, std::slice::from_ref(angle))?;
                let q = Quaternion::axis_angle(v, angle).ok_or_else(|| {
                    domain_error(
                        "err-domain-needs-nonzero-axis",
                        "{name} needs a nonzero axis",
                        vec![("name", name.to_string())],
                    )
                })?;
                Ok(quaternion_value(q))
            }
            _ => {
                let q = one_quaternion(name, &args)?;
                let axis = q.axis().ok_or_else(|| {
                    domain_error(
                        "err-domain-qaxis-no-axis",
                        "qaxis of a real quaternion: it names no axis",
                        vec![],
                    )
                })?;
                Ok(Value::List(axis.iter().map(|c| Value::Float(*c)).collect()))
            }
        },
        "qangle" => {
            let q = one_quaternion(name, &args)?;
            let angle = q.angle().ok_or_else(|| {
                domain_error(
                    "err-domain-qangle-of-zero",
                    "qangle of the zero quaternion is undefined",
                    vec![],
                )
            })?;
            Ok(Value::Float(angle))
        }
        "qrot" => {
            let [q, v] = args.as_slice() else {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-qrot-expects-q-v-got-arguments",
                    "qrot expects (q, v), got {got} argument(s)",
                    vec![("got", args.len().to_string())],
                )));
            };
            let q = as_quaternion(q).ok_or_else(|| {
                EpherError::Type(KeyedMessage::new(
                    "err-type-qrot-expects-a-quaternion-got",
                    "qrot expects a quaternion, got {q}",
                    vec![("q", q.to_string())],
                ))
            })?;
            let v = vector_of(name, v)?;
            let turned = q.rotate(v).ok_or_else(|| {
                domain_error(
                    "err-domain-qrot-by-zero",
                    "qrot by the zero quaternion is undefined",
                    vec![],
                )
            })?;
            Ok(Value::List(
                turned.iter().map(|c| Value::Float(*c)).collect(),
            ))
        }
        "q2m" => {
            let q = one_quaternion(name, &args)?;
            let m = q.to_matrix().ok_or_else(|| {
                domain_error(
                    "err-domain-q2m-of-zero",
                    "q2m of the zero quaternion is undefined",
                    vec![],
                )
            })?;
            Ok(Value::Matrix {
                rows: 3,
                cols: 3,
                data: m.iter().flat_map(|row| row.iter().copied()).collect(),
            })
        }
        "m2q" => {
            let [value] = args.as_slice() else {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-m2q-expects-1-matrix-got-arguments",
                    "m2q expects 1 matrix, got {got} argument(s)",
                    vec![("got", args.len().to_string())],
                )));
            };
            let Value::Matrix { rows, cols, data } = value else {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-m2q-expects-a-matrix-got",
                    "m2q expects a matrix, got {value}",
                    vec![("value", value.to_string())],
                )));
            };
            if (*rows, *cols) != (3, 3) {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-m2q-expects-a-3x3-rotation-matrix",
                    "m2q expects a 3x3 rotation matrix, got {rows}x{cols}",
                    vec![("rows", rows.to_string()), ("cols", cols.to_string())],
                )));
            }
            Ok(quaternion_value(Quaternion::from_matrix([
                [data[0], data[1], data[2]],
                [data[3], data[4], data[5]],
                [data[6], data[7], data[8]],
            ])))
        }
        "qslerp" => {
            let [a, b, t] = args.as_slice() else {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-qslerp-expects-q1-q2-t-got-arguments",
                    "qslerp expects (q1, q2, t), got {got} argument(s)",
                    vec![("got", args.len().to_string())],
                )));
            };
            let a = as_quaternion(a).ok_or_else(|| {
                EpherError::Type(KeyedMessage::new(
                    "err-type-qslerp-expects-quaternions-got",
                    "qslerp expects quaternions, got {got}",
                    vec![("got", a.to_string())],
                ))
            })?;
            let b = as_quaternion(b).ok_or_else(|| {
                EpherError::Type(KeyedMessage::new(
                    "err-type-qslerp-expects-quaternions-got",
                    "qslerp expects quaternions, got {got}",
                    vec![("got", b.to_string())],
                ))
            })?;
            let t = one_float(name, std::slice::from_ref(t))?;
            let q = a.slerp(b, t).ok_or_else(|| {
                domain_error(
                    "err-domain-qslerp-nonzero",
                    "qslerp needs two nonzero quaternions",
                    vec![],
                )
            })?;
            Ok(quaternion_value(q))
        }
        "qconj" => Ok(quaternion_value(one_quaternion(name, &args)?.conj())),
        "qnorm" => Ok(Value::Float(one_quaternion(name, &args)?.norm())),
        "qunit" => {
            let q = one_quaternion(name, &args)?;
            let unit = q.unit().ok_or_else(|| {
                domain_error(
                    "err-domain-qunit-of-zero",
                    "qunit of the zero quaternion is undefined",
                    vec![],
                )
            })?;
            Ok(quaternion_value(unit))
        }
        "qinv" => {
            let q = one_quaternion(name, &args)?;
            Ok(quaternion_value(q.inv().ok_or(EpherError::ZeroDivision)?))
        }
        // The transcendental family extends to the complex plane
        // (ADR-0043): a complex argument computes in complex, and a real
        // argument outside the real domain falls back to the principal
        // complex result - sqrt(-1) is i, ln(-1) is i*pi, asin(2) is
        // complex. real_or_complex applies both rules from one helper.
        "sin" => real_or_complex(name, &args, |x| Ok(x.sin()), |z| z.sin()),
        "cos" => real_or_complex(name, &args, |x| Ok(x.cos()), |z| z.cos()),
        "tan" => real_or_complex(name, &args, |x| Ok(x.tan()), |z| z.tan()),
        "asin" => real_or_complex(
            name,
            &args,
            |x| {
                if x < -1.0 || x > 1.0 {
                    Err(domain_error(
                        "err-domain-asin-range",
                        "asin of {x} outside -1..1",
                        vec![("x", x.to_string())],
                    ))
                } else {
                    Ok(x.asin())
                }
            },
            |z| z.asin(),
        ),
        "acos" => real_or_complex(
            name,
            &args,
            |x| {
                if x < -1.0 || x > 1.0 {
                    Err(domain_error(
                        "err-domain-acos-range",
                        "acos of {x} outside -1..1",
                        vec![("x", x.to_string())],
                    ))
                } else {
                    Ok(x.acos())
                }
            },
            |z| z.acos(),
        ),
        "atan" => real_or_complex(name, &args, |x| Ok(x.atan()), |z| z.atan()),
        "sinh" => real_or_complex(name, &args, |x| Ok(x.sinh()), |z| z.sinh()),
        "cosh" => real_or_complex(name, &args, |x| Ok(x.cosh()), |z| z.cosh()),
        "tanh" => real_or_complex(name, &args, |x| Ok(x.tanh()), |z| z.tanh()),
        "asinh" => real_or_complex(name, &args, |x| Ok(x.asinh()), |z| z.asinh()),
        "acosh" => real_or_complex(
            name,
            &args,
            |x| {
                if x < 1.0 {
                    Err(domain_error(
                        "err-domain-acosh-below-1",
                        "acosh of {x} below 1",
                        vec![("x", x.to_string())],
                    ))
                } else {
                    Ok(x.acosh())
                }
            },
            |z| z.acosh(),
        ),
        "atanh" => real_or_complex(
            name,
            &args,
            |x| {
                if x <= -1.0 || x >= 1.0 {
                    Err(domain_error(
                        "err-domain-atanh-range",
                        "atanh of {x} outside -1..1",
                        vec![("x", x.to_string())],
                    ))
                } else {
                    Ok(x.atanh())
                }
            },
            |z| z.atanh(),
        ),
        "deg" => Ok(Value::Float(one_float(name, &args)?.to_degrees())),
        "rad" => Ok(Value::Float(one_float(name, &args)?.to_radians())),
        // Base conversion (ADR-0022): one integer in, a prefixed string
        // out, `bin(10)` is `0b1010`, `oct(10)` is `0o12`, `hex(255)` is
        // `0xff`. Prefixes match the literal syntax, so the answer can be
        // fed straight back in. Only whole numbers convert; negatives keep
        // their sign on the prefix (`-0b101`), like Python's bin().
        "bin" | "oct" | "hex" => {
            let radix: u32 = match name {
                "bin" => 2,
                "oct" => 8,
                _ => 16,
            };
            let prefix = match name {
                "bin" => "0b",
                "oct" => "0o",
                _ => "0x",
            };
            let v = one_arg(name, &args)?;
            let n = value_to_bigint(name, v)?;
            let spelled = n.to_str_radix(radix);
            let out = match spelled.strip_prefix('-') {
                Some(digits) => format!("-{prefix}{digits}"),
                None => format!("{prefix}{spelled}"),
            };
            Ok(Value::Str(out))
        }
        "atan2" => {
            let (y, x) = two_floats(name, &args)?;
            Ok(Value::Float(y.atan2(x)))
        }
        "exp" => quaternion_or_real_complex(
            name,
            &args,
            |q| Ok(q.exp()),
            || real_or_complex(name, &args, |x| Ok(x.exp()), |z| z.exp()),
        ),
        "ln" => quaternion_or_real_complex(
            name,
            &args,
            |q| {
                q.ln().ok_or_else(|| {
                    domain_error(
                        "err-domain-ln-of-zero-quaternion",
                        "ln of the zero quaternion",
                        vec![],
                    )
                })
            },
            || {
                real_or_complex(
                    name,
                    &args,
                    |x| {
                        if x <= 0.0 {
                            Err(domain_error(
                                "err-domain-ln-non-positive",
                                "ln of non-positive number {x}",
                                vec![("x", x.to_string())],
                            ))
                        } else {
                            Ok(x.ln())
                        }
                    },
                    |z| z.ln(),
                )
            },
        ),
        // calculator convention: log is base 10 (the LOG key), ln is natural
        "log" => quaternion_or_real_complex(
            name,
            &args,
            |q| {
                let ln = q.ln().ok_or_else(|| {
                    domain_error(
                        "err-domain-log-of-zero-quaternion",
                        "log of the zero quaternion",
                        vec![],
                    )
                })?;
                Ok(ln.scale(1.0 / std::f64::consts::LN_10))
            },
            || {
                real_or_complex(
                    name,
                    &args,
                    |x| {
                        if x <= 0.0 {
                            Err(domain_error(
                                "err-domain-log-non-positive",
                                "log of non-positive number {x}",
                                vec![("x", x.to_string())],
                            ))
                        } else {
                            Ok(x.log10())
                        }
                    },
                    |z| z.ln() / std::f64::consts::LN_10,
                )
            },
        ),
        "log2" => real_or_complex(
            name,
            &args,
            |x| {
                if x <= 0.0 {
                    Err(domain_error(
                        "err-domain-log2-non-positive",
                        "log2 of non-positive number {x}",
                        vec![("x", x.to_string())],
                    ))
                } else {
                    Ok(x.log2())
                }
            },
            |z| z.ln() / std::f64::consts::LN_2,
        ),
        "logb" => {
            let (base, x) = two_floats(name, &args)?;
            if x <= 0.0 {
                return Err(domain_error(
                    "err-domain-logb-non-positive",
                    "logb of non-positive number {x}",
                    vec![("x", x.to_string())],
                ));
            }
            if base <= 0.0 || base == 1.0 {
                return Err(domain_error(
                    "err-domain-logb-base",
                    "logb base {base} must be positive and not 1",
                    vec![("base", base.to_string())],
                ));
            }
            Ok(Value::Float(x.log(base)))
        }
        "cbrt" => real_or_complex(
            name,
            &args,
            |x| Ok(x.cbrt()),
            // num_complex has no cbrt; the principal branch is powc(1/3)
            |z| z.powc(Complex::new(1.0 / 3.0, 0.0)),
        ),
        "root" => {
            // root(n, x): the real nth root; odd roots of negatives are negative
            let (n, x) = two_floats(name, &args)?;
            if n == 0.0 || n.fract() != 0.0 {
                return Err(domain_error(
                    "err-domain-root-order",
                    "root order {n} must be a non-zero integer",
                    vec![("n", n.to_string())],
                ));
            }
            if x < 0.0 && n % 2.0 == 0.0 {
                return Err(domain_error(
                    "err-domain-even-root-negative",
                    "even root of negative number {x}",
                    vec![("x", x.to_string())],
                ));
            }
            if x < 0.0 {
                Ok(Value::Float(-((-x).powf(1.0 / n))))
            } else {
                Ok(Value::Float(x.powf(1.0 / n)))
            }
        }
        "hypot" => {
            let (a, b) = two_floats(name, &args)?;
            Ok(Value::Float(a.hypot(b)))
        }
        // abs is the magnitude: a complex's distance from the origin
        // (ADR-0043) and a quaternion's norm (ADR-0085), so it always
        // returns a plain number.
        "abs" => {
            let v = one_arg(name, &args)?;
            match v {
                Value::Float(x) => Ok(Value::Float(x.abs())),
                Value::Complex(c) => Ok(Value::Float(c.norm())),
                Value::Quaternion { w, x, y, z } => {
                    Ok(Value::Float(Quaternion::new(*w, *x, *y, *z).norm()))
                }
                _ => Err(EpherError::Type(KeyedMessage::new(
                    "err-type-expects-a-number-got",
                    "{name} expects a number, got {got}",
                    vec![("name", name.to_string()), ("got", v.to_string())],
                ))),
            }
        }
        // Complex parts (ADR-0043): re/im/arg read the rectangular and
        // polar coordinates, conj mirrors across the real axis. On a
        // plain number re/arg/conj pass it through and im is 0.
        "re" | "im" | "arg" => {
            let v = one_arg(name, &args)?;
            // A quaternion's parts (ADR-0085): the scalar is `re`, the
            // vector part is `im` as a 3-list. `arg` has no quaternion
            // reading; the axis/angle pair is the named spelling.
            if let Value::Quaternion { w, x, y, z } = v {
                return match name {
                    "re" => Ok(Value::Float(*w)),
                    "im" => Ok(Value::List(vec![
                        Value::Float(*x),
                        Value::Float(*y),
                        Value::Float(*z),
                    ])),
                    _ => Err(EpherError::Type(KeyedMessage::new(
                        "err-type-expects-a-number-got",
                        "{name} expects a number, got {got}",
                        vec![("name", name.to_string()), ("got", v.to_string())],
                    ))),
                };
            }
            let c = match v {
                Value::Float(x) => Complex::new(*x, 0.0),
                Value::Complex(c) => *c,
                _ => {
                    return Err(EpherError::Type(KeyedMessage::new(
                        "err-type-expects-a-number-got",
                        "{name} expects a number, got {got}",
                        vec![("name", name.to_string()), ("got", v.to_string())],
                    )))
                }
            };
            Ok(Value::Float(match name {
                "re" => c.re,
                "im" => c.im,
                _ => c.arg(),
            }))
        }
        "conj" => {
            let v = one_arg(name, &args)?;
            match v {
                Value::Float(x) => Ok(Value::Float(*x)),
                Value::Complex(c) => Ok(Value::Complex(c.conj())),
                Value::Quaternion { w, x, y, z } => {
                    Ok(quaternion_value(Quaternion::new(*w, *x, *y, *z).conj()))
                }
                _ => Err(EpherError::Type(KeyedMessage::new(
                    "err-type-expects-a-number-got",
                    "{name} expects a number, got {got}",
                    vec![("name", name.to_string()), ("got", v.to_string())],
                ))),
            }
        }
        // Exact fractions (ADR-0043): exact(x) reconstructs the rational
        // behind a float (continued fractions, denominator up to 1000,
        // half a display unit of relative tolerance) - exact(0.3333333333333333)
        // is 1/3. Irrationals pass through unchanged: no convergent is
        // good enough, so pi stays decimal.
        "exact" => {
            let v = one_arg(name, &args)?;
            match v {
                Value::Float(x) => Ok(match reconstruct_fraction(*x, 1000, 5e-13) {
                    Some(r) => Value::Rational(r),
                    None => Value::Float(*x),
                }),
                other => Ok(other.clone()),
            }
        }
        // Display verbs (ADR-0043): scientific and engineering notation,
        // and thin-space thousands grouping - 1 234 567.89. All three
        // return display strings, like bin/oct/hex.
        "scientific" => {
            let v = one_arg(name, &args)?;
            let x = numeric_as_float(name, v)?;
            Ok(Value::Str(format!("{x:e}")))
        }
        "engineering" => {
            let v = one_arg(name, &args)?;
            let x = numeric_as_float(name, v)?;
            Ok(Value::Str(engineering_str(x)))
        }
        "grouped" => {
            let v = one_arg(name, &args)?;
            let x = numeric_as_float(name, v)?;
            Ok(Value::Str(grouped_str(&format!("{x}"))))
        }
        "floor" => Ok(Value::Float(one_float(name, &args)?.floor())),
        "ceil" => Ok(Value::Float(one_float(name, &args)?.ceil())),
        "trunc" => Ok(Value::Float(one_float(name, &args)?.trunc())),
        // half away from zero, like a calculator
        "round" => Ok(Value::Float(one_float(name, &args)?.round())),
        "sign" => {
            let x = one_float(name, &args)?;
            Ok(Value::Float(if x > 0.0 {
                1.0
            } else if x < 0.0 {
                -1.0
            } else {
                0.0
            }))
        }
        "sqrt" => match one_arg(name, &args)? {
            Value::Quantity { value, dims, .. } => {
                if *value < 0.0 {
                    return Err(domain_error(
                        "err-domain-sqrt-negative",
                        "sqrt of negative number {x}",
                        vec![("x", value.to_string())],
                    ));
                }
                if dims.iter().any(|e| e % 2 != 0) {
                    return Err(dimension_error(
                        "err-dimension-cannot-sqrt",
                        "cannot take the square root of {v}: the dimensions do not divide evenly",
                        vec![("v", quantity_display(*value, *dims, None))],
                    ));
                }
                let half = dims.map(|e| e / 2);
                Ok(finish_quantity(value.sqrt(), half, None))
            }
            // The quaternion root (ADR-0085): exp(ln q / 2), so the root
            // of a negative real is a quaternion (`sqrt(-4)` as a
            // quaternion is `2i`). The value stays a quaternion; a
            // plain `sqrt(-4)` keeps answering the complex 2i.
            Value::Quaternion { w, x, y, z } => {
                let q = Quaternion::new(*w, *x, *y, *z);
                let root = if q.norm_sqr() == 0.0 {
                    Quaternion::real(0.0)
                } else {
                    q.sqrt().expect("nonzero")
                };
                Ok(quaternion_value(root))
            }
            _ => real_or_complex(
                name,
                &args,
                |x| {
                    if x < 0.0 {
                        Err(domain_error(
                            "err-domain-sqrt-negative",
                            "sqrt of negative number {x}",
                            vec![("x", x.to_string())],
                        ))
                    } else {
                        Ok(x.sqrt())
                    }
                },
                |z| z.sqrt(),
            ),
        },
        "min" => {
            let xs = any_floats(name, &args)?;
            Ok(Value::Float(
                xs.iter().cloned().fold(f64::INFINITY, f64::min),
            ))
        }
        "max" => {
            let xs = any_floats(name, &args)?;
            Ok(Value::Float(
                xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
            ))
        }
        "frac" => {
            let [n, d] = args.as_slice() else {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-frac-expects-2-arguments-got",
                    "frac expects 2 arguments, got {got}",
                    vec![("got", args.len().to_string())],
                )));
            };
            match (n, d) {
                (Value::Float(n), Value::Float(d)) => {
                    let (Some(n), Some(d)) = (float_to_int(*n), float_to_int(*d)) else {
                        return Err(EpherError::Type(KeyedMessage::new(
                            "err-type-frac-expects-integer-arguments-got-and",
                            "frac expects integer arguments, got {n} and {d}",
                            vec![("n", format!("{:?}", n)), ("d", format!("{:?}", d))],
                        )));
                    };
                    if d == 0 {
                        return Err(EpherError::ZeroDivision);
                    }
                    Ok(Value::Rational(BigRational::new(
                        BigInt::from(n),
                        BigInt::from(d),
                    )))
                }
                _ => Err(EpherError::Type(KeyedMessage::new(
                    "err-type-frac-expects-numbers-got-and",
                    "frac expects numbers, got {n} and {d}",
                    vec![("n", format!("{:?}", n)), ("d", format!("{:?}", d))],
                ))),
            }
        }
        "fact" => {
            let n = integer_arg(name, &args)?;
            Ok(Value::Float(factorial_value(n)?))
        }
        "ncr" | "npr" => {
            let (n, r) = integer_pair(name, &args)?;
            if n < 0 || r < 0 || r > n {
                return Err(domain_error(
                    "err-domain-needs-r-in-0-n",
                    "{name} needs 0 <= r <= n, got n = {n}, r = {r}",
                    vec![
                        ("name", name.to_string()),
                        ("n", n.to_string()),
                        ("r", r.to_string()),
                    ],
                ));
            }
            // keep r small for ncr: C(n, r) == C(n, n-r)
            let r = if name == "ncr" { r.min(n - r) } else { r };
            let mut acc = 1.0;
            for i in 0..r {
                if name == "ncr" {
                    // C(n, i+1) = C(n, i) * (n-i) / (i+1) - integral at
                    // every step, so tiny rounding only for huge results
                    acc = acc * ((n - i) as f64) / ((i + 1) as f64);
                } else {
                    acc *= (n - i) as f64;
                    if !acc.is_finite() {
                        return Err(domain_error(
                            "err-domain-npr-overflows",
                            "npr of {n} and {r} overflows",
                            vec![("n", n.to_string()), ("r", r.to_string())],
                        ));
                    }
                }
            }
            Ok(Value::Float(acc))
        }
        "gcd" | "lcm" => {
            let (a, b) = integer_pair(name, &args)?;
            let (a, b) = (a.abs(), b.abs());
            let mut x = a;
            let mut y = b;
            while y != 0 {
                let t = y;
                y = x % y;
                x = t;
            }
            let gcd = x;
            if name == "gcd" {
                Ok(Value::Float(gcd as f64))
            } else if gcd == 0 {
                Ok(Value::Float(0.0))
            } else {
                Ok(Value::Float(((a / gcd) * b) as f64))
            }
        }
        "mod" => {
            let (a, b) = integer_pair(name, &args)?;
            if b == 0 {
                return Err(EpherError::ZeroDivision);
            }
            // truncated remainder, the sign of the dividend (calculator MOD)
            Ok(Value::Float((a % b) as f64))
        }
        // Number theory (ADR-0042): primes and exact-integer helpers on the
        // integers f64 reaches exactly (|n| < 2^53; i64 throughout, u64
        // Miller-Rabin). `factors` follows the bin/oct/hex precedent: a
        // display Str, good for reading, not for further arithmetic.
        "isprime" => {
            let n = integer_arg(name, &args)?;
            Ok(Value::Bool(n >= 2 && is_prime_u64(n as u64)))
        }
        "nextprime" => {
            let n = integer_arg(name, &args)?;
            let mut candidate = n.max(1) + 1;
            while !is_prime_u64(candidate as u64) {
                candidate += 1;
            }
            Ok(Value::Float(candidate as f64))
        }
        "prevprime" => {
            let n = integer_arg(name, &args)?;
            if n <= 2 {
                return Err(domain_error(
                    "err-domain-no-prime-below",
                    "no prime below {n}",
                    vec![("n", n.to_string())],
                ));
            }
            let mut candidate = n - 1;
            while !is_prime_u64(candidate as u64) {
                candidate -= 1;
            }
            Ok(Value::Float(candidate as f64))
        }
        "modpow" => {
            let [b, e, m] = args.as_slice() else {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-modpow-expects-3-arguments-got",
                    "modpow expects 3 arguments, got {got}",
                    vec![("got", args.len().to_string())],
                )));
            };
            let (b, e, m) = match (b, e, m) {
                (Value::Float(b), Value::Float(e), Value::Float(m)) => {
                    let (Some(b), Some(e), Some(m)) =
                        (float_to_int(*b), float_to_int(*e), float_to_int(*m))
                    else {
                        return Err(EpherError::Type(KeyedMessage::new(
                            "err-type-modpow-expects-integers-got",
                            "modpow expects integers, got {b}, {e}, {m}",
                            vec![
                                ("b", format!("{:?}", b)),
                                ("e", format!("{:?}", e)),
                                ("m", format!("{:?}", m)),
                            ],
                        )));
                    };
                    (b, e, m)
                }
                _ => {
                    return Err(EpherError::Type(KeyedMessage::new(
                        "err-type-modpow-expects-numbers-got",
                        "modpow expects numbers, got {b}, {e}, {m}",
                        vec![
                            ("b", format!("{:?}", b)),
                            ("e", format!("{:?}", e)),
                            ("m", format!("{:?}", m)),
                        ],
                    )))
                }
            };
            if m == 0 {
                return Err(EpherError::ZeroDivision);
            }
            if e < 0 {
                return Err(domain_error(
                    "err-domain-modpow-exponent",
                    "modpow exponent {e} must be >= 0",
                    vec![("e", e.to_string())],
                ));
            }
            // exact via big integers: modpow(2, 100, 1000000007) is exact,
            // not a rounded float - the whole point of modular powers
            let result = BigInt::from(b).modpow(&BigInt::from(e), &BigInt::from(m.abs()));
            Ok(Value::Big(BigDecimal::from(result)))
        }
        "totient" => {
            let n = integer_arg(name, &args)?;
            if n <= 0 {
                return Err(domain_error(
                    "err-domain-totient-positive",
                    "totient of {n} must be a positive integer",
                    vec![("n", n.to_string())],
                ));
            }
            let phi = prime_factorization(n as u64)
                .iter()
                .fold(1u64, |acc, (p, k)| acc * (p - 1) * p.pow(k - 1));
            Ok(Value::Float(phi as f64))
        }
        "ndivisors" => {
            let n = integer_arg(name, &args)?;
            if n <= 0 {
                return Err(domain_error(
                    "err-domain-ndivisors-positive",
                    "ndivisors of {n} must be a positive integer",
                    vec![("n", n.to_string())],
                ));
            }
            let count = prime_factorization(n as u64)
                .iter()
                .fold(1u64, |acc, (_, k)| acc * u64::from(k + 1));
            Ok(Value::Float(count as f64))
        }
        "factors" => {
            let n = integer_arg(name, &args)?;
            if n <= 0 {
                return Err(domain_error(
                    "err-domain-factors-positive",
                    "factors of {n} must be a positive integer",
                    vec![("n", n.to_string())],
                ));
            }
            let spelled = prime_factorization(n as u64)
                .iter()
                .map(|(p, k)| {
                    if *k == 1 {
                        p.to_string()
                    } else {
                        format!("{p}^{k}")
                    }
                })
                .collect::<Vec<_>>()
                .join(" * ");
            Ok(Value::Str(if spelled.is_empty() {
                "1".to_string()
            } else {
                spelled
            }))
        }
        // statistics family: population variance (divide by n), like a
        // calculator's 1-Var Stats
        "sum" | "product" | "mean" | "variance" | "stdev" => {
            let xs = any_floats(name, &args)?;
            match name {
                "sum" => Ok(Value::Float(xs.iter().sum())),
                "product" => Ok(Value::Float(xs.iter().product())),
                "mean" => Ok(Value::Float(xs.iter().sum::<f64>() / xs.len() as f64)),
                "variance" => {
                    let mean = xs.iter().sum::<f64>() / xs.len() as f64;
                    Ok(Value::Float(
                        xs.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / xs.len() as f64,
                    ))
                }
                _ => {
                    let mean = xs.iter().sum::<f64>() / xs.len() as f64;
                    Ok(Value::Float(
                        (xs.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / xs.len() as f64)
                            .sqrt(),
                    ))
                }
            }
        }
        "median" => {
            let mut xs = any_floats(name, &args)?;
            xs.sort_by(|a, b| a.partial_cmp(b).expect("floats are comparable"));
            let n = xs.len();
            let mid = n / 2;
            Ok(Value::Float(if n % 2 == 1 {
                xs[mid]
            } else {
                (xs[mid - 1] + xs[mid]) / 2.0
            }))
        }
        // List shape and ordering (ADR-0044).
        "len" => {
            match one_arg(name, &args)? {
                Value::List(items) => Ok(Value::Float(items.len() as f64)),
                // String length (ADR-0054): characters, not bytes.
                Value::Str(s) => Ok(Value::Float(s.chars().count() as f64)),
                other => Err(EpherError::Type(KeyedMessage::new(
                    "err-type-len-expects-a-list-or-string-got",
                    "len expects a list or string, got {other}",
                    vec![("other", format!("{:?}", other))],
                ))),
            }
        }
        // Strings in, strings out (ADR-0054): `str` spells one value
        // the way the answer panel would; `print` joins its arguments
        // with spaces; the line a loop collects.
        "str" => {
            let [v] = args.as_slice() else {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-str-expects-1-argument-got",
                    "str expects 1 argument, got {got}",
                    vec![("got", args.len().to_string())],
                )));
            };
            Ok(Value::Str(format_value(v, &DisplayPrefs::default())))
        }
        "print" => Ok(Value::Str(
            args.iter()
                .map(|v| format_value(v, &DisplayPrefs::default()))
                .collect::<Vec<_>>()
                .join(" "),
        )),
        // The string library (ADR-0064): case, trimming, slicing,
        // splitting, joining, searching, replacing, and fixed-decimal
        // spelling; the pieces report-writing scripts reach for.
        "upper" | "lower" | "trim" => {
            let s = one_string(name, &args)?;
            match name {
                "upper" => Ok(Value::Str(s.to_uppercase())),
                "lower" => Ok(Value::Str(s.to_lowercase())),
                _ => Ok(Value::Str(s.trim().to_string())),
            }
        }
        // substr(s, start[, len]), 1-based like every index in epher.
        // Without a length the rest of the string; a start past the end
        // is an empty string; a length that runs past the end clamps.
        "substr" => match args.as_slice() {
            [s, Value::Float(start)] => {
                let s = one_string("substr", std::slice::from_ref(s))?;
                Ok(Value::Str(substr_chars(&s, *start, f64::INFINITY)?))
            }
            [s, Value::Float(start), Value::Float(len)] => {
                let s = one_string("substr", std::slice::from_ref(s))?;
                Ok(Value::Str(substr_chars(&s, *start, *len)?))
            }
            other => Err(EpherError::Type(KeyedMessage::new(
                "err-type-substr-expects-a-string-a-start-and-an-optional-length",
                "substr expects a string, a start, and an optional length, got {got} argument(s)",
                vec![("got", other.len().to_string())],
            ))),
        },
        "split" => {
            let [s, sep] = args.as_slice() else {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-split-expects-2-arguments-got",
                    "split expects 2 arguments, got {got}",
                    vec![("got", args.len().to_string())],
                )));
            };
            let s = one_string("split", std::slice::from_ref(s))?;
            let sep = one_string("split", std::slice::from_ref(sep))?;
            if sep.is_empty() {
                return Err(domain_error(
                    "err-domain-split-nonempty-separator",
                    "split needs a non-empty separator",
                    vec![],
                ));
            }
            Ok(Value::List(
                s.split(sep.as_str())
                    .map(|part| Value::Str(part.to_string()))
                    .collect(),
            ))
        }
        // join(list, sep) spells each element the way print would, so
        // numbers and strings join alike.
        "join" => match args.as_slice() {
            [items, sep] => {
                let Value::List(items) = items else {
                    return Err(EpherError::Type(KeyedMessage::new(
                        "err-type-join-expects-a-list-got",
                        "join expects a list, got {value}",
                        vec![(
                            "value",
                            format_value(items, &DisplayPrefs::default()).to_string(),
                        )],
                    )));
                };
                let sep = one_string("join", std::slice::from_ref(sep))?;
                let parts: Vec<String> = items
                    .iter()
                    .map(|v| match v {
                        Value::Str(s) => s.clone(),
                        other => format_value(other, &DisplayPrefs::default()),
                    })
                    .collect();
                Ok(Value::Str(parts.join(&sep)))
            }
            other => Err(EpherError::Type(KeyedMessage::new(
                "err-type-join-expects-2-arguments-got",
                "join expects 2 arguments, got {got}",
                vec![("got", other.len().to_string())],
            ))),
        },
        "find" => {
            let [s, sub] = args.as_slice() else {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-find-expects-2-arguments-got",
                    "find expects 2 arguments, got {got}",
                    vec![("got", args.len().to_string())],
                )));
            };
            let s = one_string("find", std::slice::from_ref(s))?;
            let sub = one_string("find", std::slice::from_ref(sub))?;
            if sub.is_empty() {
                return Err(domain_error(
                    "err-domain-find-nonempty-text",
                    "find needs a non-empty text to search for",
                    vec![],
                ));
            }
            Ok(Value::Float(
                s.find(sub.as_str())
                    .map(|byte| s[..byte].chars().count() as f64 + 1.0)
                    .unwrap_or(0.0),
            ))
        }
        "replace" => {
            let [v1, v2, v3] = args.as_slice() else {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-replace-expects-3-arguments-got",
                    "replace expects 3 arguments, got {got}",
                    vec![("got", args.len().to_string())],
                )));
            };
            let s = one_string("replace", std::slice::from_ref(v1))?;
            let old = one_string("replace", std::slice::from_ref(v2))?;
            let new = one_string("replace", std::slice::from_ref(v3))?;
            if old.is_empty() {
                return Err(domain_error(
                    "err-domain-replace-nonempty-text",
                    "replace needs a non-empty text to replace",
                    vec![],
                ));
            }
            Ok(Value::Str(s.replace(old.as_str(), new.as_str())))
        }
        // fixed(x, digits), the value as text with exactly that many
        // decimal places, the way a report wants 3.10 to keep its zero.
        "fixed" => match args.as_slice() {
            [x, Value::Float(digits)] => {
                let value = one_float("fixed", std::slice::from_ref(x))?;
                if *digits < 0.0 || digits.fract() != 0.0 || *digits > 15.0 {
                    return Err(domain_error(
                        "err-domain-fixed-digits-range",
                        "fixed expects a whole number of digits from 0 to 15, got {digits}",
                        vec![("digits", digits.to_string())],
                    ));
                }
                Ok(Value::Str(format!("{value:.*}", *digits as usize)))
            }
            other => Err(EpherError::Type(KeyedMessage::new(
                "err-type-fixed-expects-a-number-and-a-digit-count",
                "fixed expects a number and a number of digits, got {got} argument(s)",
                vec![("got", other.len().to_string())],
            ))),
        },
        "sort" => {
            let mut xs = any_floats(name, &args)?;
            xs.sort_by(|a, b| a.partial_cmp(b).expect("floats are comparable"));
            Ok(Value::List(xs.into_iter().map(Value::Float).collect()))
        }
        "mode" => {
            let xs = any_floats(name, &args)?;
            if xs.is_empty() {
                return Err(domain_error(
                    "err-domain-mode-empty-list",
                    "mode of an empty list",
                    vec![],
                ));
            }
            let mut counts = std::collections::HashMap::<u64, (f64, usize)>::new();
            for x in &xs {
                let bits = x.to_bits();
                let entry = counts.entry(bits).or_insert((*x, 0));
                entry.1 += 1;
            }
            // Most frequent; the smallest value wins ties.
            let best = counts
                .values()
                .max_by(|a, b| {
                    a.1.cmp(&b.1)
                        .then_with(|| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal))
                })
                .map(|(v, _)| *v)
                .expect("counts is non-empty");
            Ok(Value::Float(best))
        }
        "range" => {
            let xs = any_floats(name, &args)?;
            if xs.is_empty() {
                return Err(domain_error(
                    "err-domain-range-empty-list",
                    "range of an empty list",
                    vec![],
                ));
            }
            let (lo, hi) = xs
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| {
                    (lo.min(*x), hi.max(*x))
                });
            Ok(Value::Float(hi - lo))
        }
        "quartile" => {
            let (list, k) = match args.as_slice() {
                [Value::List(items), Value::Float(k)] => (items.clone(), *k),
                _ => {
                    return Err(EpherError::Type(KeyedMessage::new(
                        "err-type-expects-a-list-and-a-whole-number-1-3-got",
                        "{name} expects a list and a whole number 1..3, got {got} argument(s)",
                        vec![("name", name.to_string()), ("got", args.len().to_string())],
                    )))
                }
            };
            let k = float_to_int(k).ok_or_else(|| {
                EpherError::Type(KeyedMessage::new(
                    "err-type-expects-a-whole-number-1-3-got",
                    "{name} expects a whole number 1..3, got {k}",
                    vec![("name", name.to_string()), ("k", k.to_string())],
                ))
            })?;
            if !(1..=3).contains(&k) || list.is_empty() {
                return Err(domain_error(
                    "err-domain-needs-list-and-k",
                    "{name} needs a non-empty list and k in 1..3",
                    vec![("name", name.to_string())],
                ));
            }
            let mut xs: Vec<f64> = Vec::with_capacity(list.len());
            for item in &list {
                match item {
                    Value::Float(x) => xs.push(*x),
                    other => {
                        return Err(EpherError::Type(KeyedMessage::new(
                            "err-type-expects-numbers-got",
                            "{name} expects numbers, got {got}",
                            vec![("name", name.to_string()), ("got", format!("{:?}", other))],
                        )))
                    }
                }
            }
            xs.sort_by(|a, b| a.partial_cmp(b).expect("floats are comparable"));
            Ok(Value::Float(quartile_sorted(&xs, k as u32)))
        }
        "linreg" => {
            let (xs, ys) = match args.as_slice() {
                [Value::List(a), Value::List(b)] if a.len() == b.len() => {
                    let to = |items: &[Value]| -> Result<Vec<f64>, EpherError> {
                        let mut out = Vec::with_capacity(items.len());
                        for item in items {
                            match item {
                                Value::Float(x) => out.push(*x),
                                other => {
                                    return Err(EpherError::Type(KeyedMessage::new(
                                        "err-type-expects-numbers-got",
                                        "{name} expects numbers, got {got}",
                                        vec![
                                            ("name", name.to_string()),
                                            ("got", format!("{:?}", other)),
                                        ],
                                    )))
                                }
                            }
                        }
                        Ok(out)
                    };
                    (to(a)?, to(b)?)
                }
                _ => {
                    return Err(EpherError::Type(KeyedMessage::new(
                        "err-type-expects-two-same-length-lists-got-arguments",
                        "{name} expects two same-length lists, got {got} argument(s)",
                        vec![("name", name.to_string()), ("got", args.len().to_string())],
                    )))
                }
            };
            if xs.is_empty() {
                return Err(domain_error(
                    "err-domain-linear-fit-needs-2-points",
                    "linear fit needs at least 2 points",
                    vec![],
                ));
            }
            let (a, b, r) = linear_fit(&xs, &ys)?;
            Ok(Value::Str(format!(
                "y = {}*x + {} (r = {})",
                stat_str(a),
                stat_str(b),
                stat_str(r)
            )))
        }
        // The regression family (ADR-0054): the models TI and NumWorks
        // fit on a list pair, each reporting its r and drawing an
        // overlay through `scatter xs, ys, <model>`.
        "quadreg" | "expreg" | "powreg" | "logreg" => {
            let (xs, ys) = reg_pair(name, &args)?;
            let kind = match name {
                "quadreg" => FitKind::Quadratic,
                "expreg" => FitKind::Exponential,
                "powreg" => FitKind::Power,
                _ => FitKind::Logarithmic,
            };
            Ok(Value::Str(fit_regression(kind, &xs, &ys)?.caption()))
        }
        // Probability distributions (ADR-0044): the normal family takes
        // one or three arguments (1-argument forms are the standard
        // normal); the others take their textbook parameters.
        "normpdf" | "normcdf" | "invnorm" => {
            let (x, mu, sigma) = match args.as_slice() {
                [Value::Float(x)] => (*x, 0.0, 1.0),
                [Value::Float(x), Value::Float(mu), Value::Float(sigma)] => (*x, *mu, *sigma),
                _ => {
                    return Err(EpherError::Type(KeyedMessage::new(
                        "err-type-expects-1-or-3-numbers-got-arguments",
                        "{name} expects 1 or 3 numbers, got {got} argument(s)",
                        vec![("name", name.to_string()), ("got", args.len().to_string())],
                    )))
                }
            };
            if sigma <= 0.0 {
                return Err(domain_error(
                    "err-domain-needs-sigma",
                    "{name} needs sigma > 0, got {sigma}",
                    vec![("name", name.to_string()), ("sigma", sigma.to_string())],
                ));
            }
            match name {
                "normpdf" => Ok(Value::Float(norm_pdf((x - mu) / sigma) / sigma)),
                "normcdf" => Ok(Value::Float(norm_cdf((x - mu) / sigma))),
                _ => {
                    let p = prob_arg(name, x)?;
                    Ok(Value::Float(mu + sigma * inv_norm(p)))
                }
            }
        }
        "tpdf" | "tcdf" | "invt" => {
            let (x, df) = two_floats(name, &args)?;
            if df <= 0.0 {
                return Err(domain_error(
                    "err-domain-needs-df",
                    "{name} needs df > 0, got {df}",
                    vec![("name", name.to_string()), ("df", df.to_string())],
                ));
            }
            match name {
                "tpdf" => Ok(Value::Float(t_pdf(x, df))),
                "tcdf" => Ok(Value::Float(t_cdf(x, df))),
                _ => {
                    let p = prob_arg(name, x)?;
                    Ok(Value::Float(invert_cdf(
                        |t| t_cdf(t, df),
                        |t| t_survivor(t, df),
                        |t| t_pdf(t, df),
                        p,
                        -100.0,
                        100.0,
                    )))
                }
            }
        }
        "chi2pdf" | "chi2cdf" | "invchi2" => {
            let (x, df) = two_floats(name, &args)?;
            if df <= 0.0 {
                return Err(domain_error(
                    "err-domain-needs-df",
                    "{name} needs df > 0, got {df}",
                    vec![("name", name.to_string()), ("df", df.to_string())],
                ));
            }
            match name {
                "chi2pdf" => {
                    if x < 0.0 {
                        return Err(domain_error(
                            "err-domain-of-a-negative-x",
                            "{name} of a negative x",
                            vec![("name", name.to_string())],
                        ));
                    }
                    Ok(Value::Float(chi2_pdf(x, df)))
                }
                "chi2cdf" => {
                    if x < 0.0 {
                        return Err(domain_error(
                            "err-domain-of-a-negative-x",
                            "{name} of a negative x",
                            vec![("name", name.to_string())],
                        ));
                    }
                    Ok(Value::Float(chi2_cdf(x, df)))
                }
                _ => {
                    let p = prob_arg(name, x)?;
                    Ok(Value::Float(invert_cdf(
                        |v| chi2_cdf(v, df),
                        |v| regularized_gamma_q(df / 2.0, v / 2.0),
                        |v| chi2_pdf(v, df),
                        p,
                        0.0,
                        (df + 40.0 * (2.0 * df).sqrt()).max(16.0),
                    )))
                }
            }
        }
        "binompdf" | "binomcdf" => {
            let (k, n, p) = three_floats(name, &args)?;
            let k = count_arg(name, k)?;
            let n = count_arg(name, n)?;
            let p = prob_arg(name, p)?;
            if n < 0 {
                return Err(domain_error(
                    "err-domain-needs-n-non-negative",
                    "{name} needs n >= 0, got {n}",
                    vec![("name", name.to_string()), ("n", n.to_string())],
                ));
            }
            if name == "binompdf" {
                Ok(Value::Float(binom_pdf(k, n, p)))
            } else {
                let mut acc = 0.0;
                for i in 0..=k {
                    acc += binom_pdf(i, n, p);
                }
                Ok(Value::Float(acc.min(1.0)))
            }
        }
        "poissonpdf" | "poissoncdf" => {
            let (k, lambda) = two_floats(name, &args)?;
            let k = count_arg(name, k)?;
            if lambda < 0.0 {
                return Err(domain_error(
                    "err-domain-needs-lambda",
                    "{name} needs lambda >= 0, got {lambda}",
                    vec![("name", name.to_string()), ("lambda", lambda.to_string())],
                ));
            }
            if name == "poissonpdf" {
                Ok(Value::Float(poisson_pdf(k, lambda)))
            } else {
                let mut acc = 0.0;
                for i in 0..=k {
                    acc += poisson_pdf(i, lambda);
                }
                Ok(Value::Float(acc.min(1.0)))
            }
        }
        // Hypothesis tests and confidence intervals (ADR-0044): data
        // lists in, display strings out.
        // Matrices (ADR-0049): the NumWorks floor, det, inv, transpose,
        // trace, dim, ref, rref.
        "det" => {
            let (n, data) = square_matrix(name, one_arg(name, &args)?)?;
            Ok(Value::Float(det_value(n, data)?))
        }
        "trace" => {
            let (n, data) = square_matrix(name, one_arg(name, &args)?)?;
            Ok(Value::Float((0..n).map(|i| data[i * n + i]).sum()))
        }
        "transpose" => {
            let (rows, cols, data) = matrix_arg(name, &args)?;
            let mut out = vec![0.0; rows * cols];
            for r in 0..rows {
                for c in 0..cols {
                    out[c * rows + r] = data[r * cols + c];
                }
            }
            Ok(Value::Matrix {
                rows: cols,
                cols: rows,
                data: out,
            })
        }
        "dim" => {
            let (rows, cols, _) = matrix_arg(name, &args)?;
            Ok(Value::List(vec![
                Value::Float(rows as f64),
                Value::Float(cols as f64),
            ]))
        }
        "ref" | "rref" => {
            let (rows, cols, data) = matrix_arg(name, &args)?;
            // rref eliminates above and below every pivot; ref stops
            // after the forward pass (upper echelon).
            Ok(Value::Matrix {
                rows,
                cols,
                data: gauss_jordan(rows, cols, data, matches!(name, "rref"), false)?,
            })
        }
        "inv" => {
            let (n, data) = square_matrix(name, one_arg(name, &args)?)?;
            let mut aug = vec![0.0; n * 2 * n];
            for r in 0..n {
                for c in 0..n {
                    aug[r * (2 * n) + c] = data[r * n + c];
                }
                aug[r * (2 * n) + n + r] = 1.0;
            }
            let out = gauss_jordan(n, 2 * n, aug, true, true)?;
            let mut inv = vec![0.0; n * n];
            for r in 0..n {
                for c in 0..n {
                    inv[r * n + c] = out[r * (2 * n) + n + c];
                }
            }
            Ok(Value::Matrix {
                rows: n,
                cols: n,
                data: inv,
            })
        }
        // Finance (ADR-0050): the TVM solver, NPV/IRR, amortization.
        "tvm_n" | "tvm_i" | "tvm_pv" | "tvm_pmt" | "tvm_fv" => eval_tvm(name, &args),
        "npv" => {
            let (rate, flows) = finance_rate_and_flows(name, &args)?;
            let mut total = 0.0;
            for (k, c) in flows.iter().enumerate() {
                total += c / (1.0 + rate).powi(k as i32);
            }
            Ok(Value::Float(total))
        }
        "irr" => {
            let flows = finance_flows(name, &args)?;
            // The rate where npv is zero, by bisection over the same
            // range the TVM rate solver uses.
            let f = |r: f64| -> f64 {
                let mut total = 0.0;
                for (k, c) in flows.iter().enumerate() {
                    total += c / (1.0 + r).powi(k as i32);
                }
                total
            };
            let (lo, hi) = (-0.999_999, 1.0);
            Ok(Value::Float(bisect_rate(name, f, lo, hi)?))
        }
        "amort" => {
            let (p, r, n, k) = four_floats(name, &args)?;
            if n <= 0.0 || n.fract() != 0.0 {
                return Err(domain_error(
                    "err-domain-amort-periods",
                    "amort needs a whole number of periods, got {n}",
                    vec![("n", n.to_string())],
                ));
            }
            if k < 0.0 || k > n {
                return Err(domain_error(
                    "err-domain-amort-period-range",
                    "amort's period k must be between 0 and {n}, got {k}",
                    vec![("n", n.to_string()), ("k", k.to_string())],
                ));
            }
            let balance = if r == 0.0 {
                p * (1.0 - k / n)
            } else {
                let g = (1.0 + r).powf(n);
                let pmt = -p * r * g / (g - 1.0);
                let gk = (1.0 + r).powf(k);
                p * gk + pmt * (gk - 1.0) / r
            };
            Ok(Value::Float(balance))
        }
        "simple_interest" => {
            let (p, r, t) = three_floats(name, &args)?;
            Ok(Value::Float(p * r * t))
        }
        "compound_interest" => {
            let (p, r, n) = three_floats(name, &args)?;
            Ok(Value::Float(p * (1.0 + r).powf(n) - p))
        }
        "ztest" => {
            let (data, mu0, sigma) = match args.as_slice() {
                [_d, Value::Float(mu0), Value::Float(sigma)] => {
                    (data_list(name, &args, 0)?, *mu0, *sigma)
                }
                _ => {
                    return Err(EpherError::Type(KeyedMessage::new(
                        "err-type-expects-a-data-list-a-mean-and-sigma",
                        "{name} expects a data list, a mean, and sigma, got {got} argument(s)",
                        vec![("name", name.to_string()), ("got", args.len().to_string())],
                    )))
                }
            };
            if data.len() < 2 {
                return Err(domain_error(
                    "err-domain-ztest-needs-points",
                    "ztest needs at least 2 data points",
                    vec![],
                ));
            }
            if sigma <= 0.0 {
                return Err(domain_error(
                    "err-domain-ztest-needs-sigma",
                    "ztest needs sigma > 0, got {sigma}",
                    vec![("sigma", sigma.to_string())],
                ));
            }
            let (mean, _) = sample_mean_std(&data);
            let z = (mean - mu0) / (sigma / (data.len() as f64).sqrt());
            Ok(Value::Str(format!(
                "z = {}, p = {}",
                stat_str(z),
                stat_str(z_two_sided(z))
            )))
        }
        "ttest" => {
            let (data, mu0) = match args.as_slice() {
                [_d, Value::Float(mu0)] => (data_list(name, &args, 0)?, *mu0),
                _ => {
                    return Err(EpherError::Type(KeyedMessage::new(
                        "err-type-expects-a-data-list-and-a-mean-got",
                        "{name} expects a data list and a mean, got {got} argument(s)",
                        vec![("name", name.to_string()), ("got", args.len().to_string())],
                    )))
                }
            };
            if data.len() < 2 {
                return Err(domain_error(
                    "err-domain-ttest-needs-points",
                    "ttest needs at least 2 data points",
                    vec![],
                ));
            }
            let n = data.len() as f64;
            let (mean, sd) = sample_mean_std(&data);
            let t = (mean - mu0) / (sd / n.sqrt());
            let p = if sd == 0.0 {
                // a degenerate sample: every value equal; the statistic
                // is 0 (when mu0 matches) or infinite
                if mean == mu0 {
                    1.0
                } else {
                    0.0
                }
            } else {
                t_two_sided(t, n - 1.0)
            };
            Ok(Value::Str(format!(
                "t = {}, p = {}",
                stat_str(t),
                stat_str(p)
            )))
        }
        "ttestpaired" => {
            // Paired t (ADR-0054): the one-sample t of the differences,
            // tested against 0, the classroom "before and after" test:
            let (a, b) = reg_pair(name, &args)?;
            if a.len() < 2 {
                return Err(domain_error(
                    "err-domain-ttestpaired-needs-pairs",
                    "ttestpaired needs at least 2 pairs",
                    vec![],
                ));
            }
            let diffs: Vec<f64> = a.iter().zip(b.iter()).map(|(x, y)| x - y).collect();
            let n = diffs.len() as f64;
            let (mean, sd) = sample_mean_std(&diffs);
            let t = (mean) / (sd / n.sqrt());
            let p = if sd == 0.0 {
                if mean == 0.0 {
                    1.0
                } else {
                    0.0
                }
            } else {
                t_two_sided(t, n - 1.0)
            };
            Ok(Value::Str(format!(
                "t = {}, p = {}",
                stat_str(t),
                stat_str(p)
            )))
        }
        "anova" => {
            // One-way ANOVA (ADR-0054): F and its p over 2+ groups,
            // unequal group lengths welcome. The F CDF runs on the
            // incomplete beta the t family's tail work already relies
            // on (puruspe's betai behind the clamping wrapper).
            if args.len() < 2 {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-anova-needs-at-least-two-lists-got",
                    "anova needs at least two lists, got {got}",
                    vec![("got", args.len().to_string())],
                )));
            }
            let mut groups = Vec::with_capacity(args.len());
            for i in 0..args.len() {
                groups.push(data_list(name, &args, i)?);
            }
            if groups.iter().any(|g| g.is_empty()) {
                return Err(domain_error(
                    "err-domain-anova-groups",
                    "anova needs non-empty groups",
                    vec![],
                ));
            }
            let k = groups.len() as f64;
            let n_total: f64 = groups.iter().map(|g| g.len()).sum::<usize>() as f64;
            if n_total <= k {
                return Err(domain_error(
                    "err-domain-anova-more-points",
                    "anova needs more data points than groups",
                    vec![],
                ));
            }
            let grand = groups.iter().flat_map(|g| g.iter().copied()).sum::<f64>() / n_total;
            let ssb: f64 = groups
                .iter()
                .map(|g| {
                    let m = g.iter().sum::<f64>() / g.len() as f64;
                    g.len() as f64 * (m - grand) * (m - grand)
                })
                .sum();
            let ssw: f64 = groups
                .iter()
                .map(|g| {
                    let m = g.iter().sum::<f64>() / g.len() as f64;
                    g.iter().map(|x| (x - m) * (x - m)).sum::<f64>()
                })
                .sum();
            let df1 = k - 1.0;
            let df2 = n_total - k;
            let (f_stat, p) = if ssw == 0.0 {
                // every value in every group identical: no within-group
                // variance, so the F statistic is degenerate
                if ssb == 0.0 {
                    (0.0, 1.0)
                } else {
                    (f64::INFINITY, 0.0)
                }
            } else {
                let f = (ssb / df1) / (ssw / df2);
                (f, (1.0 - f_cdf(f, df1, df2)).max(0.0))
            };
            Ok(Value::Str(format!(
                "F = {}, p = {}",
                stat_str(f_stat),
                stat_str(p)
            )))
        }
        "zinterval" => {
            let (data, sigma, level) = match args.as_slice() {
                [_d, Value::Float(sigma), Value::Float(level)] => {
                    (data_list(name, &args, 0)?, *sigma, *level)
                }
                _ => {
                    return Err(EpherError::Type(KeyedMessage::new(
                        "err-type-expects-a-data-list-sigma-and-a-level",
                        "{name} expects a data list, sigma, and a level, got {got} argument(s)",
                        vec![("name", name.to_string()), ("got", args.len().to_string())],
                    )))
                }
            };
            if data.is_empty() {
                return Err(domain_error(
                    "err-domain-zinterval-data",
                    "zinterval needs data",
                    vec![],
                ));
            }
            if sigma <= 0.0 {
                return Err(domain_error(
                    "err-domain-needs-sigma",
                    "{name} needs sigma > 0, got {sigma}",
                    vec![("name", name.to_string()), ("sigma", sigma.to_string())],
                ));
            }
            let level = prob_arg(name, level)?;
            let mean = data.iter().sum::<f64>() / data.len() as f64;
            let z = inv_norm(0.5 + level / 2.0);
            let hw = z * sigma / (data.len() as f64).sqrt();
            Ok(Value::Str(interval_str(mean - hw, mean + hw)))
        }
        "tinterval" => {
            let (data, level) = match args.as_slice() {
                [_d, Value::Float(level)] => (data_list(name, &args, 0)?, *level),
                _ => {
                    return Err(EpherError::Type(KeyedMessage::new(
                        "err-type-expects-a-data-list-and-a-level-got",
                        "{name} expects a data list and a level, got {got} argument(s)",
                        vec![("name", name.to_string()), ("got", args.len().to_string())],
                    )))
                }
            };
            if data.len() < 2 {
                return Err(domain_error(
                    "err-domain-tinterval-needs-points",
                    "tinterval needs at least 2 data points",
                    vec![],
                ));
            }
            let level = prob_arg(name, level)?;
            let n = data.len() as f64;
            let (mean, sd) = sample_mean_std(&data);
            let t = invert_cdf(
                |v| t_cdf(v, n - 1.0),
                |v| t_survivor(v, n - 1.0),
                |v| t_pdf(v, n - 1.0),
                0.5 + level / 2.0,
                -100.0,
                100.0,
            );
            let hw = t * sd / n.sqrt();
            Ok(Value::Str(interval_str(mean - hw, mean + hw)))
        }
        "chisq_gof" => {
            let (observed, expected) = match args.as_slice() {
                [Value::List(a), Value::List(b)] if a.len() == b.len() && !a.is_empty() => {
                    (data_list(name, &args, 0)?, data_list(name, &args, 1)?)
                }
                _ => {
                    return Err(EpherError::Type(KeyedMessage::new(
                        "err-type-expects-two-same-length-non-empty-lists-got",
                        "{name} expects two same-length non-empty lists, got {got} argument(s)",
                        vec![("name", name.to_string()), ("got", args.len().to_string())],
                    )))
                }
            };
            let mut chi2 = 0.0;
            for (o, e) in observed.iter().zip(expected.iter()) {
                if *e <= 0.0 {
                    return Err(domain_error(
                        "err-domain-expected-counts-positive",
                        "expected counts must be positive, got {e}",
                        vec![("e", e.to_string())],
                    ));
                }
                chi2 += (o - e) * (o - e) / e;
            }
            let df = observed.len() as f64 - 1.0;
            Ok(Value::Str(format!(
                "chi2 = {}, p = {}",
                stat_str(chi2),
                stat_str((1.0 - chi2_cdf(chi2, df)).max(0.0))
            )))
        }
        "dec" => {
            let [x] = args.as_slice() else {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-dec-expects-1-argument-got",
                    "dec expects 1 argument, got {got}",
                    vec![("got", args.len().to_string())],
                )));
            };
            match x {
                Value::Float(n) => float_to_decimal(*n).map(Value::Decimal).ok_or_else(|| {
                    EpherError::Type(KeyedMessage::new(
                        "err-type-cannot-convert-decimal",
                        "cannot convert {value} to a decimal",
                        vec![("value", n.to_string())],
                    ))
                }),
                other => Err(EpherError::Type(KeyedMessage::new(
                    "err-type-dec-expects-a-number-got",
                    "dec expects a number, got {other}",
                    vec![("other", format!("{:?}", other))],
                ))),
            }
        }
        "big" => {
            let [x] = args.as_slice() else {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-big-expects-1-argument-got",
                    "big expects 1 argument, got {got}",
                    vec![("got", args.len().to_string())],
                )));
            };
            match x {
                Value::Float(n) => float_to_big(*n).map(Value::Big).ok_or_else(|| {
                    EpherError::Type(KeyedMessage::new(
                        "err-type-cannot-convert-big",
                        "cannot convert {value} to big",
                        vec![("value", n.to_string())],
                    ))
                }),
                other => Err(EpherError::Type(KeyedMessage::new(
                    "err-type-big-expects-a-number-got",
                    "big expects a number, got {other}",
                    vec![("other", format!("{:?}", other))],
                ))),
            }
        }
        _ => match astro::call(name, args) {
            Some(result) => result,
            None => Err(EpherError::UnknownName(name.to_string())),
        },
    }
}

/// Execute a script's statements in order against a mutable [`Env`], returning
/// the last statement's value (the script seam).
pub fn run(script: &[Statement], env: &mut Env) -> Result<Option<Value>, EpherError> {
    let mut steps = STEP_LIMIT;
    run_inner(script, env, &mut steps)
}

/// Run a script and collect every statement's value, the one-shot CLI's
/// view of a script (each result prints on its own line, like piped mode
/// without the `=` prefix). `run` returns only the last value; interactive
/// surfaces keep that display.
pub fn run_all(script: &[Statement], env: &mut Env) -> Result<Vec<Value>, EpherError> {
    let mut steps = STEP_LIMIT;
    let mut values = Vec::new();
    for stmt in script {
        // Every statement sets `ans` as it runs, so the next statement can
        // read the previous answer (one-shot: `epher "2 + 3; ans * 2"`).
        if let Some(v) = stmt_value(stmt, env, &mut steps)? {
            values.push(v);
        }
    }
    Ok(values)
}

/// Maximum statement executions per `run`, protects against runaway loops.
const STEP_LIMIT: u64 = 100_000;

/// One statement's fate in an evaluation trace (ADR-0066): where it sat
/// in the source and what it produced. `display` is the calculator's
/// own rendering of the value (empty for statements that produce no
/// value, like a `def`); `error` is set only on the statement that
/// ended the pass.
pub struct StatementOutcome {
    pub span: Span,
    pub display: Option<String>,
    pub error: Option<EpherError>,
}

/// Evaluate a whole document statement by statement, recording each
/// statement's span and what it produced: the evaluation trace
/// (ADR-0066), the data behind inline results and ranged diagnostics. The pass is fail-fast: the
/// first statement that errors ends it, and earlier outcomes stand.
/// The step budget is one per document, exactly like `run`. Unlike
/// `submit`, nothing enters the session's history.
pub fn evaluation_trace(session: &mut Session, text: &str) -> Vec<StatementOutcome> {
    let stmts = match parse_script_with_spans(text) {
        Ok(stmts) => stmts,
        Err(e) => {
            return vec![StatementOutcome {
                span: e.span,
                display: None,
                error: Some(e.error),
            }];
        }
    };
    let mut outcomes = Vec::new();
    let mut steps = STEP_LIMIT;
    for stmt in stmts {
        let mut outcome = StatementOutcome {
            span: stmt.span,
            display: None,
            error: None,
        };
        match stmt_value(&stmt.node, &mut session.env, &mut steps) {
            Ok(Some(value)) => {
                outcome.display = Some(format_value(&value, &session.display));
            }
            Ok(None) => {}
            Err(error) => {
                outcome.error = Some(error);
                outcomes.push(outcome);
                break;
            }
        }
        // Definitions record their source for hover and completion,
        // the same bookkeeping `submit` does for interactive lines.
        match &stmt.node {
            Statement::FunctionDef(name, _, _) => {
                session.defs.insert(
                    name.clone(),
                    text[stmt.span.start..stmt.span.end].to_string(),
                );
            }
            Statement::Const(name, _) => {
                session.consts.insert(
                    name.clone(),
                    text[stmt.span.start..stmt.span.end].to_string(),
                );
            }
            _ => {}
        }
        outcomes.push(outcome);
    }
    outcomes
}

fn consume_step(steps: &mut u64) -> Result<(), EpherError> {
    if *steps == 0 {
        return Err(EpherError::StepLimit);
    }
    *steps -= 1;
    Ok(())
}

/// How a statement's execution ended (ADR-0064). `Normal` carries the
/// statement's value, if it produced one; the other three are the
/// control-flow jumps a body can request, leave the loop, next pass,
/// and leave the function with this value.
enum Flow {
    Normal(Option<Value>),
    Break,
    Continue,
    Return(Value),
}

/// Execute one statement and return its value, rejecting control-flow
/// jumps: at the top level of a script there is no enclosing loop or
/// function to jump out of, and the error says so.
fn stmt_value(
    stmt: &Statement,
    env: &mut Env,
    steps: &mut u64,
) -> Result<Option<Value>, EpherError> {
    match stmt_flow(stmt, env, steps)? {
        Flow::Normal(v) => Ok(v),
        Flow::Return(_) => Err(EpherError::Type(KeyedMessage::new(
            "err-type-return-outside-a-function",
            "return outside a function",
            vec![],
        ))),
        Flow::Break => Err(EpherError::Type(KeyedMessage::new(
            "err-type-break-outside-a-loop",
            "break outside a loop",
            vec![],
        ))),
        Flow::Continue => Err(EpherError::Type(KeyedMessage::new(
            "err-type-continue-outside-a-loop",
            "continue outside a loop",
            vec![],
        ))),
    }
}

/// Execute one statement, following the control-flow jumps a body can
/// request. Every value-producing statement records its result as the
/// variable `ans`, the previous answer, like a pocket calculator's
/// `Ans` (the keypads carry an `ans` key). Statements that produce no
/// value (definitions, `while`) leave `ans` untouched, and so do errors.
/// `ans` is an ordinary variable: it lives in the session's environment
/// and is not persisted.
fn stmt_flow(stmt: &Statement, env: &mut Env, steps: &mut u64) -> Result<Flow, EpherError> {
    consume_step(steps)?;
    let flow = match stmt {
        Statement::Expr(expr) => Flow::Normal(Some(eval(expr, env)?)),
        Statement::Assign(name, expr) => Flow::Normal(Some(assign(env, name, expr)?)),
        // Defining a constant is machinery, like `def` (ADR-0080): the
        // binding is made and the transcript stays silent, so a script's
        // knobs do not echo as answers. `ans` is untouched (a knob is
        // not a result); reading the name still yields its value.
        Statement::Const(name, expr) => {
            define_constant(env, name, expr)?;
            Flow::Normal(None)
        }
        Statement::FunctionDef(name, params, body) => {
            define_function(env, name, params, body)?;
            // a definition produces no value
            Flow::Normal(None)
        }
        // `share` only means something to a script scope (the Session
        // promotes the names when it sees the statement); against a bare
        // environment it is a polite no-op.
        Statement::Share(_) => Flow::Normal(None),
        Statement::While(cond, body) => run_while(cond, body, env, steps)?,
        Statement::For(var, iterable, body) => run_for(var, iterable, body, env, steps)?,
        Statement::Solve(equation) => Flow::Normal(Some(solve_statement(equation, env)?)),
        Statement::Block(stmts) => run_block(stmts, env, steps)?,
        Statement::If(cond, then_stmt, else_stmt) => match eval(cond, env)? {
            Value::Bool(true) => stmt_flow(then_stmt, env, steps)?,
            // No `else` and the condition is false: nothing happened,
            // which is how a `for` loop filters.
            Value::Bool(false) => match else_stmt {
                Some(s) => stmt_flow(s, env, steps)?,
                None => Flow::Normal(None),
            },
            other => {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-if-condition-must-be-a-boolean-got",
                    "if condition must be a boolean, got {other}",
                    vec![("other", format!("{:?}", other))],
                )));
            }
        },
        Statement::Return(expr) => Flow::Return(eval(expr, env)?),
        Statement::Break => Flow::Break,
        Statement::Continue => Flow::Continue,
        Statement::Destructure(names, expr) => {
            let value = eval(expr, env)?;
            let Value::List(items) = &value else {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-destructuring-needs-a-list-to-take-apart-got",
                    "destructuring needs a list to take apart, got {value}; try {a, b} = {1, 2}",
                    vec![(
                        "value",
                        format_value(&value, &DisplayPrefs::default()).to_string(),
                    )],
                )));
            };
            if items.len() != names.len() {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-the-pattern-has-names-but-the-list-holds",
                    "the pattern has {want} name(s) but the list holds {got} value(s)",
                    vec![
                        ("want", names.len().to_string()),
                        ("got", items.len().to_string()),
                    ],
                )));
            }
            for (name, item) in names.iter().zip(items) {
                if name == "_" {
                    continue;
                }
                if let Some(e) = reserved_name(name) {
                    return Err(e);
                }
                if env.constant(name).is_some() {
                    return Err(EpherError::AssignToConstant(name.clone()));
                }
                if env.function(name).is_some() {
                    return Err(EpherError::AssignToFunction(name.clone()));
                }
                env.set(name.clone(), item.clone());
            }
            Flow::Normal(Some(value))
        }
    };
    if let Flow::Normal(Some(v)) = &flow {
        env.set("ans", v.clone());
    }
    Ok(flow)
}

/// Run a `do ... end` block's statements in order (ADR-0064); the block's
/// value is its last statement's. A jump, `break`, `continue`,
/// `return`: ends the block and propagates to whatever can honor it.
fn run_block(stmts: &[Statement], env: &mut Env, steps: &mut u64) -> Result<Flow, EpherError> {
    let mut last = Flow::Normal(None);
    for stmt in stmts {
        last = stmt_flow(stmt, env, steps)?;
        if !matches!(last, Flow::Normal(_)) {
            return Ok(last);
        }
    }
    Ok(last)
}

fn run_inner(
    script: &[Statement],
    env: &mut Env,
    steps: &mut u64,
) -> Result<Option<Value>, EpherError> {
    let mut result = None;
    for stmt in script {
        let value = stmt_value(stmt, env, steps)?;
        if value.is_some() {
            result = value;
        }
    }
    Ok(result)
}

/// The reserved unit names (ADR-0065, extended by ADR-0085): `i` is the
/// imaginary unit, `j` and `k` are the quaternion units, so no binding
/// form may take them. `None` for every other name.
fn reserved_name(name: &str) -> Option<EpherError> {
    match name {
        "i" => Some(EpherError::ImaginaryReserved),
        "j" | "k" => Some(EpherError::QuaternionUnitReserved(name.to_string())),
        _ => None,
    }
}

/// Assign to a variable, refusing to rebind a constant (ADR-0012).
fn assign(env: &mut Env, name: &str, expr: &Expression) -> Result<Value, EpherError> {
    if env.constant(name).is_some() {
        return Err(EpherError::AssignToConstant(name.to_string()));
    }
    // A name is one thing (ADR-0012 amendment): a variable, a constant,
    // or a function, never two. Assigning over a function would leave
    // `f` reading as a value while `f(x)` still calls.
    if env.function(name).is_some() {
        return Err(EpherError::AssignToFunction(name.to_string()));
    }
    // The imaginary and quaternion units are the reserved names
    // (ADR-0065, extended by ADR-0085): a bare `i = 5` once persisted
    // through the shared store and turned `3+4i` into `23` on every
    // frontend, and a stored `k` would turn `3k` into a product.
    if let Some(e) = reserved_name(name) {
        return Err(e);
    }
    let value = eval(expr, env)?;
    env.set(name.to_string(), value.clone());
    Ok(value)
}

/// Define a constant, refusing to take a variable's or a function's
/// name; a name is either a variable, a constant, or a function, never
/// two of those (ADR-0012). Re-declaring a constant THIS environment
/// defined is an error only when the value changes: examples with
/// `const` lines get pasted and re-pasted, and the slider and animation
/// paths rewrite constants the same way. A constant inherited from the
/// session library (a shared name, or store replay) is not this
/// environment's own: a script shadows it for the run instead of
/// erroring, the same courtesy a `for` loop's variable gets (ADR-0063)
/// — re-running an example must not depend on what the session kept.
fn define_constant(env: &mut Env, name: &str, expr: &Expression) -> Result<Value, EpherError> {
    if env.constant(name).is_some() {
        if !env.defines(name) {
            // inherited: shadow it locally for this run
            let value = eval(expr, env)?;
            env.set_constant(name.to_string(), value.clone());
            return Ok(value);
        }
        let value = eval(expr, env)?;
        if env.constant(name) == Some(&value) {
            return Ok(value);
        }
        return Err(EpherError::ConstantAlreadyDefined(name.to_string()));
    }
    if env.get(name).is_some() {
        return Err(EpherError::ConstantNameTaken(name.to_string(), "variable"));
    }
    if env.function(name).is_some() {
        return Err(EpherError::ConstantNameTaken(name.to_string(), "function"));
    }
    if let Some(e) = reserved_name(name) {
        return Err(e);
    }
    let value = eval(expr, env)?;
    env.set_constant(name.to_string(), value.clone());
    Ok(value)
}

/// Define a function under the same rules `define_constant` gives
/// constants (ADR-0012 amendment): a name is one thing, re-defining a
/// function this environment defined errors unless the definition is
/// the same AST, and an inherited function is shadowed for the run
/// instead of erroring. A definition produces no value, so the
/// signature returns `()`.
fn define_function(
    env: &mut Env,
    name: &str,
    params: &[String],
    body: &FunctionBody,
) -> Result<(), EpherError> {
    let function = Function {
        params: params.to_vec(),
        body: body.clone(),
    };
    if let Some(current) = env.function(name) {
        if !env.defines(name) {
            // inherited: shadow it locally for this run
            env.set_function(name.to_string(), function);
            return Ok(());
        }
        if *current == function {
            return Ok(());
        }
        return Err(EpherError::FunctionAlreadyDefined(name.to_string()));
    }
    if env.get(name).is_some() {
        return Err(EpherError::FunctionNameTaken(name.to_string(), "variable"));
    }
    if env.constant(name).is_some() {
        return Err(EpherError::FunctionNameTaken(name.to_string(), "constant"));
    }
    env.set_function(name.to_string(), function);
    Ok(())
}

/// Drive a while loop: evaluate the condition, run the body while it's
/// true. `break` leaves the loop, `continue` starts the next pass, and
/// `return` propagates out to the enclosing function.
fn run_while(
    cond: &Expression,
    body: &Statement,
    env: &mut Env,
    steps: &mut u64,
) -> Result<Flow, EpherError> {
    loop {
        match eval(cond, env)? {
            Value::Bool(true) => match stmt_flow(body, env, steps)? {
                Flow::Normal(_) | Flow::Continue => {}
                Flow::Break => break,
                ret @ Flow::Return(_) => return Ok(ret),
            },
            Value::Bool(false) => break,
            other => {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-while-condition-must-be-a-boolean-got",
                    "while condition must be a boolean, got {other}",
                    vec![("other", format!("{:?}", other))],
                )));
            }
        }
    }
    Ok(Flow::Normal(None))
}

/// The most iterations a `for` loop may run (ADR-0054): the same
/// runaway guard spirit as the table's 1000 points, sized larger
/// because each iteration does real work the step budget also counts.
const MAX_FOR_ITERATIONS: i64 = 100_000;

/// Run a `for` loop (ADR-0054, amended by ADR-0063): bind the loop variable for each
/// element, collect the body's values (statements with no value, such
/// as a definition or a nested `while`, contribute nothing), and return the
/// collected list. The loop variable is scoped to the loop: afterwards
/// the name reverts to the binding it had before (usually none), so a
/// loop over `i` never leaves an `i` behind to shadow the imaginary
/// unit. Assignments to OTHER names inside the body persist as any
/// script statement's do, which is how accumulators work.
fn run_for(
    var: &str,
    iterable: &ForIterable,
    body: &Statement,
    env: &mut Env,
    steps: &mut u64,
) -> Result<Flow, EpherError> {
    let items: Vec<Value> = match iterable {
        ForIterable::Items(expr) => match eval(expr, env)? {
            Value::List(items) => items,
            other => {
                return Err(EpherError::Type(
                    KeyedMessage::new(
                        "err-type-for-needs-a-list-or-a-range-got",
                        "for needs a list or a range, got {other}; try `for i in 1 to 5 do ...` or `for x in d do ...`",
                        vec![("other", format!("{:?}", other))],
                    )))
            }
        },
        ForIterable::Range { start, end, step } => {
            let Value::Float(start) = eval(start, env)? else {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-the-range-start-must-be-a-number",
                    "the range start must be a number",
                    vec![],
                )));
            };
            let Value::Float(end) = eval(end, env)? else {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-the-range-end-must-be-a-number",
                    "the range end must be a number",
                    vec![],
                )));
            };
            let step = match step {
                Some(expr) => match eval(expr, env)? {
                    Value::Float(s) => s,
                    other => {
                        return Err(EpherError::Type(
                            KeyedMessage::new(
                                "err-type-the-step-must-be-a-number-got",
                                "the step must be a number, got {other}",
                                vec![("other", format!("{:?}", other))],
                            )))
                    }
                },
                None => 1.0,
            };
            if step == 0.0 || !step.is_finite() {
                return Err(domain_error(
                    "err-domain-step-nonzero",
                    "the step must be a nonzero number, got {step}",
                    vec![("step", step.to_string())],
                ));
            }
            // Index-based so values never accumulate float drift: the
            // k-th value is computed directly from k. A range that runs
            // backwards against its step is simply empty.
            let count = (((end - start) / step) + 1e-9).floor() + 1.0;
            let count = count.max(0.0);
            if count > MAX_FOR_ITERATIONS as f64 {
                return Err(domain_error(
                    "err-domain-for-iteration-limit",
                    "for runs at most {max} iterations, got {count}",
                    vec![
                        ("max", MAX_FOR_ITERATIONS.to_string()),
                        ("count", format!("{count:.0}")),
                    ],
                ));
            }
            (0..count as i64)
                .map(|k| Value::Float(start + k as f64 * step))
                .collect()
        }
    };
    let mut collected = Vec::with_capacity(items.len());
    // The control variable is the loop's own (ADR-0063): whatever `var`
    // meant before the loop is restored afterwards, and a name that was
    // unbound stays unbound (and never reaches the session store).
    let prior = env.get(var).cloned();
    for item in items {
        env.set(var.to_string(), item);
        match stmt_flow(body, env, steps)? {
            Flow::Normal(Some(value)) => collected.push(value),
            // A body that produces no value (a definition, an `if`
            // without `else` that was false) contributes nothing; that
            // is how a `for` loop filters.
            Flow::Normal(None) | Flow::Continue => {}
            // `break` stops the loop; the list so far is the loop's
            // value. `return` leaves for the enclosing function, but
            // restores the loop variable on the way out.
            Flow::Break => break,
            ret @ Flow::Return(_) => {
                match prior {
                    Some(value) => env.set(var.to_string(), value),
                    None => env.remove(var),
                }
                return Ok(ret);
            }
        }
    }
    match prior {
        Some(value) => env.set(var.to_string(), value),
        None => env.remove(var),
    }
    Ok(Flow::Normal(Some(Value::List(collected))))
}

/// The most history entries a session keeps (ADR-0096): bash's default
/// `HISTSIZE`. The oldest entries are dropped past it, on write, in
/// `Session`, so every surface inherits the ceiling and the store file
/// never grows past it. A constant, not a setting.
pub const HISTORY_MAX: usize = 1_000;

/// One history entry (ADR-0097): what the user typed and what came
/// back, as two fields. The string a list shows (`2 + 2  = 4`) is
/// derived by [`HistoryEntry::display`] and never stored, so recall
/// reads `expr` directly and nothing has to undo a format: the REPL bug
/// of the ADR-0086 amendment (a recalled transcript line put back
/// through the parser, answer and all) is unrepresentable rather than
/// fixed.
///
/// The stored form is an object, `{"expr": "...", "out": "..."}`, with
/// `out` omitted when absent. A plain string is an entry written before
/// this ADR (its display spelling); the type reads both, parsing a
/// legacy string once, at the load door, by the old stripper's markers
/// ([`HistoryEntry::from_legacy`]). After the next save the file holds
/// objects and the legacy form never returns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HistoryEntry {
    /// The line exactly as typed, newlines intact: runnable verbatim.
    pub expr: String,
    /// The answer as the surface showed it, keeping its leading `= `,
    /// `error: `, or `warning: ` (the result-pane tiers of ADR-0079 key
    /// on that prefix). `None` for a line that produced no answer: a
    /// `graph`, `def`, or `const` line, a table, or a multi-line script
    /// recorded before ADR-0097.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub out: Option<String>,
}

/// The two spellings the store may hold (ADR-0097): a record, or a
/// display string written before the ADR. Untagged, so either reads.
#[derive(Deserialize)]
#[serde(untagged)]
enum HistoryEntryRepr {
    Record {
        expr: String,
        #[serde(default)]
        out: Option<String>,
    },
    Legacy(String),
}

impl<'de> Deserialize<'de> for HistoryEntry {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(match HistoryEntryRepr::deserialize(d)? {
            HistoryEntryRepr::Record { expr, out } => HistoryEntry { expr, out },
            HistoryEntryRepr::Legacy(line) => HistoryEntry::from_legacy(line),
        })
    }
}

/// What came back for a history entry (ADR-0097): derived from the
/// answer's prefix, never stored, so it cannot disagree with the
/// result-pane tiers (ADR-0079), which key on the same prefix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryKind {
    /// No answer: a `graph`, `def`, or `const` line, a table.
    Silent,
    /// An answer (`= …`).
    Answer,
    /// A failure (`error: …`).
    Error,
    /// A warning (`warning: …`).
    Warning,
}

impl HistoryEntry {
    /// An entry from its two parts. The frontends record through
    /// [`Session::record`] and [`Session::record_with_output`] instead;
    /// this is for code that already holds both halves.
    pub fn new(expr: impl Into<String>, out: Option<String>) -> Self {
        HistoryEntry {
            expr: expr.into(),
            out,
        }
    }

    /// A display string written before ADR-0097, parsed into a record.
    /// This is the legacy door: every load path (`persist::history`, the
    /// desktop `init`, the PWA's localStorage restore, and the `From`
    /// impls on `String` and `&str`) goes through here, once per legacy
    /// entry, and never again once the next save has written records.
    /// The old stripper's edges are kept for those entries: a multi-line
    /// entry stays whole and answerless, and an answer that itself
    /// contains a marker is cut where the stripper would have cut it.
    pub fn from_legacy(line: impl Into<String>) -> Self {
        let line = line.into();
        let (expr, out) = split_legacy(&line);
        HistoryEntry {
            expr: expr.to_string(),
            out: out.map(str::to_string),
        }
    }

    /// The one spelling of a list row: `expr`, two spaces, `out`; `expr`
    /// alone when `out` is `None`. The list renderers call this, so rows
    /// read exactly as they did when the string was the entry.
    pub fn display(&self) -> String {
        match &self.out {
            Some(out) => format!("{}  {}", self.expr, out),
            None => self.expr.clone(),
        }
    }

    /// What came back, read off the answer's prefix ([`HistoryKind`]).
    pub fn kind(&self) -> HistoryKind {
        match self.out.as_deref() {
            None => HistoryKind::Silent,
            Some(out) if out.starts_with("error:") => HistoryKind::Error,
            Some(out) if out.starts_with("warning:") => HistoryKind::Warning,
            Some(_) => HistoryKind::Answer,
        }
    }
}

/// A `String` is a legacy display string (ADR-0097); the parse happens
/// here, once, on the way into a session.
impl From<String> for HistoryEntry {
    fn from(line: String) -> Self {
        HistoryEntry::from_legacy(line)
    }
}

/// A `&str` is a legacy display string (ADR-0097), the spelling a seed or
/// a test writes; see [`HistoryEntry::from_legacy`].
impl From<&str> for HistoryEntry {
    fn from(line: &str) -> Self {
        HistoryEntry::from_legacy(line)
    }
}

/// An entry equals the string that spells it, its [`HistoryEntry::display`]:
/// the form the list shows and the form the store held before ADR-0097,
/// so a history assertion reads as a transcript. (Struct equality, the
/// derived `PartialEq`, compares `expr` and `out`; the ADR-0096 collapse
/// rule uses that one.)
impl PartialEq<str> for HistoryEntry {
    fn eq(&self, other: &str) -> bool {
        self.display() == other
    }
}

impl PartialEq<&str> for HistoryEntry {
    fn eq(&self, other: &&str) -> bool {
        self.display() == *other
    }
}

impl PartialEq<String> for HistoryEntry {
    fn eq(&self, other: &String) -> bool {
        self.display() == other.as_str()
    }
}

/// The legacy parse, the old `history_expression` (ADR-0031, ADR-0097):
/// a display string becomes `(expr, Some(answer))` at the last answer
/// marker, with the answer keeping its prefix so `display()` reproduces
/// the string exactly; a multi-line entry (ADR-0027 amendment) was
/// recorded without an answer, and the scan must not fire inside one (an
/// assignment line like `y  =  x + 5` contains the marker). Runs once
/// per legacy entry, at the load door; nothing on the recall path calls
/// it.
fn split_legacy(entry: &str) -> (&str, Option<&str>) {
    if entry.contains('\n') {
        return (entry, None);
    }
    for suffix in ["  = ", "  error:", "  warning:"] {
        if let Some(pos) = entry.rfind(suffix) {
            return (&entry[..pos], Some(&entry[pos + 2..]));
        }
    }
    (entry, None)
}

/// The error line renderer (ADR-0098): boxed at the `set_error_renderer`
/// entry point, shared as an `Arc` inside `Session` so sessions stay
/// `Clone`.
type ErrorRenderer = Box<dyn Fn(&EpherError) -> String>;
type SharedErrorRenderer = Arc<dyn Fn(&EpherError) -> String>;

/// An interactive session: a persistent [`Env`] plus history, the shared
/// "submit a line" logic for the CLI REPL, TUI, and web frontends, so it
/// exists once. Also records the source of each `def` and `const` line so
/// frontends can save user-defined functions and constants.
#[derive(Clone, Default)]
pub struct Session {
    env: Env,
    history: Vec<HistoryEntry>,
    defs: HashMap<String, String>,
    consts: HashMap<String, String>,
    last_line: Option<String>,
    /// The open script scope, if any (ADR-0012 amendment): a
    /// multi-statement submission runs against its own child of the
    /// session environment, and only `ans` (bindings merge wholesale)
    /// and `share`d names cross back. `None` between submissions.
    script: Option<ScriptScope>,
    /// Result rendering (ADR-0043): exact fractions, notation, and
    /// separators. Interactive frontends set this from their settings;
    /// the CLI keeps the default.
    display: DisplayPrefs,
    /// Error line rendering (ADR-0098): the frontend-owned renderer for
    /// evaluation errors, installed through a Localizer by interactive
    /// frontends. `None` (the CLI, logs, piping) keeps the English
    /// Display line. Shared as an `Arc` so `Session` stays `Clone`.
    /// Holding a Localizer makes the renderer (and with it the session)
    /// single-threaded, like every frontend that installs one.
    error_renderer: Option<SharedErrorRenderer>,
}

impl std::fmt::Debug for Session {
    // The renderer is an opaque closure, so Debug never lists fields;
    // nothing consumes the output.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Session").finish_non_exhaustive()
    }
}

/// One open script scope: the child environment the script's statements
/// run against, plus the source lines of the definitions the script
/// made, so `share` can promote the source alongside the value (what
/// `save` and the next startup replay persist).
#[derive(Debug, Clone)]
struct ScriptScope {
    env: Env,
    defs: HashMap<String, String>,
    consts: HashMap<String, String>,
}

impl Session {
    pub fn new() -> Self {
        let session = Self::default();
        // Interactive sessions seed the generator from the clock
        // (ADR-0045); `Session::default()` and `evaluate()` keep the
        // fixed seed so tests and scripted runs are deterministic. The
        // clock read is the same wasm-safe one `now()` uses (ADR-0037).
        let nanos = (astro::now_unix_seconds() * 1e9) as u64;
        session.env.rng.set(nanos ^ 0x9E37_79B9_7F4A_7C15);
        session
    }

    /// A session pre-seeded with history (e.g. loaded from the store).
    /// This is the load door every read path goes through (ADR-0097): a
    /// seed of records passes as is, a seed of legacy display strings
    /// (a store or a localStorage written before the ADR) is parsed here,
    /// once, through [`HistoryEntry::from_legacy`]. The seed is trimmed
    /// to [`HISTORY_MAX`] (ADR-0096): a store written before the cap
    /// existed may hold more, and nothing is lost that the cap would not
    /// have dropped on the next push anyway.
    pub fn with_history<I, T>(history: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<HistoryEntry>,
    {
        let mut history: Vec<HistoryEntry> = history.into_iter().map(Into::into).collect();
        if history.len() > HISTORY_MAX {
            let excess = history.len() - HISTORY_MAX;
            history.drain(..excess);
        }
        Self {
            history,
            ..Self::default()
        }
    }

    /// Record one entry in the history under the two rules of ADR-0096,
    /// the only door every push goes through (submit, submit_all, record,
    /// restore):
    /// - **Consecutive repeats collapse.** An entry equal to the last one
    ///   is not appended again: the existing entry simply stays, which is
    ///   the same recency position a move-to-end would give it, and the
    ///   list stays a transcript of *what the user did*, not how many
    ///   times. The comparison is the whole record, both `expr` and `out`
    ///   (ADR-0097), so `2 + 2  = 4` twice collapses but `2 + 2  = 4` then
    ///   `2 + 2  = 5` (after a definition changed) does not. Non-adjacent
    ///   repeats stay.
    /// - **The cap.** Past [`HISTORY_MAX`] entries the oldest is dropped.
    fn push_history(&mut self, entry: HistoryEntry) {
        if self.history.last() == Some(&entry) {
            return;
        }
        self.history.push(entry);
        let excess = self.history.len().saturating_sub(HISTORY_MAX);
        if excess > 0 {
            self.history.drain(..excess);
        }
    }

    /// The session's result display preferences (ADR-0043).
    pub fn set_display(&mut self, prefs: DisplayPrefs) {
        self.display = prefs;
    }

    /// Read the session's result display preferences, the exact-fraction
    /// toggle, notation, and separators (the table's exact cells follow
    /// the same preference, ADR-0044).
    pub fn display(&self) -> DisplayPrefs {
        self.display
    }

    /// Install the user-facing error line renderer (ADR-0098). The
    /// renderer receives the error and returns the complete line the
    /// user reads. Interactive frontends install one built on their
    /// Localizer and reinstall it whenever the language changes; `None`
    /// restores the default, the English Display line that logs, the
    /// CLI, and piped output read.
    pub fn set_error_renderer(&mut self, renderer: Option<ErrorRenderer>) {
        self.error_renderer = renderer.map(Arc::from);
    }

    /// The `error: ...` line for one failed submission (ADR-0098): the
    /// installed renderer owns the whole line when one is installed,
    /// otherwise Display, which spells `error: <English message>`.
    fn render_error(&self, e: &EpherError) -> String {
        match &self.error_renderer {
            Some(render) => render(e),
            None => format!("error: {e}"),
        }
    }

    /// Submit a script line: run it against the environment, record it in
    /// history, and return the display string (`= value`, `error: ...`, or
    /// empty for a line that produced no value, like a bare `def`). An empty
    /// line does nothing.
    pub fn submit(&mut self, line: &str) -> String {
        let line = line.trim().to_string();
        if line.is_empty() {
            return String::new();
        }
        let output = match parse_script(&line) {
            Ok(script) => {
                let out = match run(&script, self.env_active_mut()) {
                    Ok(Some(value)) => format!("= {}", format_value(&value, &self.display)),
                    Ok(None) => String::new(),
                    Err(e) => self.render_error(&e),
                };
                self.after_script_run(&script, &line, out)
            }
            Err(e) => self.render_error(&e),
        };
        if output.is_empty() {
            self.record(&line);
        } else {
            self.record_with_output(&line, &output);
        }
        self.last_line = Some(line.clone());
        if !self.in_script() {
            if let Some(name) = def_name(&line) {
                self.defs.insert(name, line.clone());
            }
            if let Some(name) = const_name(&line) {
                self.consts.insert(name, line);
            }
        }
        output
    }

    /// The last interactive line submitted (for `save script`).
    /// data (functions/scripts) into the environment.
    pub fn submit_quiet(&mut self, line: &str) -> String {
        let line = line.trim().to_string();
        if line.is_empty() {
            return String::new();
        }
        let output = match parse_script(&line) {
            Ok(script) => {
                let out = match run(&script, self.env_active_mut()) {
                    Ok(Some(value)) => format!("= {}", format_value(&value, &self.display)),
                    Ok(None) => String::new(),
                    Err(e) => self.render_error(&e),
                };
                self.after_script_run(&script, &line, out)
            }
            Err(e) => self.render_error(&e),
        };
        if !self.in_script() {
            if let Some(name) = def_name(&line) {
                self.defs.insert(name, line.clone());
            }
            if let Some(name) = const_name(&line) {
                self.consts.insert(name, line);
            }
        }
        output
    }

    /// Submit a script line and return every answer it produced, in
    /// order, one per line (`= 10\n= 15\n= 25`), a script's whole
    /// transcript, not only its final value (ADR-0052). The line is
    /// recorded in history exactly like [`Session::submit`] (the line
    /// with its last answer appended). Statements that produce no value
    /// (`def`, `while`, `graph`) contribute nothing, and an error stops
    /// the run, exactly as one-shot scripts do.
    pub fn submit_all(&mut self, line: &str) -> String {
        let line = line.trim().to_string();
        if line.is_empty() {
            return String::new();
        }
        let joined = match parse_script(&line) {
            Ok(script) => {
                let outputs = match run_all(&script, self.env_active_mut()) {
                    Ok(values) => values
                        .iter()
                        .map(|v| format!("= {}", format_value(v, &self.display)))
                        .collect::<Vec<_>>(),
                    Err(e) => vec![self.render_error(&e)],
                };
                let joined = outputs.join("\n");
                self.after_script_run(&script, &line, joined)
            }
            Err(e) => self.render_error(&e),
        };
        if joined.is_empty() {
            self.record(&line);
        } else {
            self.record_with_output(&line, joined.lines().last().unwrap_or_default());
        }
        self.last_line = Some(line.clone());
        if !self.in_script() {
            if let Some(name) = def_name(&line) {
                self.defs.insert(name, line.clone());
            }
            if let Some(name) = const_name(&line) {
                self.consts.insert(name, line);
            }
        }
        joined
    }

    /// The transcript, oldest first: one [`HistoryEntry`] per submitted
    /// line, what was typed and what came back (ADR-0097). A list
    /// renderer shows each entry's [`HistoryEntry::display`]; recall
    /// reads `expr`.
    pub fn history(&self) -> &[HistoryEntry] {
        &self.history
    }

    /// The history as recallable expressions, oldest first: every
    /// entry's `expr`, multi-line scripts joined with `; ` so each comes
    /// back as one line that re-runs as recorded. This is the REPL's
    /// seed (ADR-0086): its editor is one row, so the join is the
    /// editor's choice. There is nothing to strip any more (ADR-0097):
    /// the expression is a field, not a string to be undone, so a
    /// frontend cannot forget the strip the way the REPL once did.
    pub fn history_expressions(&self) -> impl Iterator<Item = String> + '_ {
        self.history
            .iter()
            .map(|entry| entry.expr.replace('\n', "; "))
    }

    /// Record a submitted line in the history without evaluating it, for
    /// frontend-dispatched commands (`graph x^2`, `graph3d …`, and their
    /// `clear`) whose output is rendered rather than computed here. The
    /// command belongs in the same history as every other submitted line,
    /// as an entry with no answer.
    pub fn record(&mut self, line: &str) {
        let line = line.trim().to_string();
        if !line.is_empty() {
            self.push_history(HistoryEntry {
                expr: line,
                out: None,
            });
        }
    }

    /// Record a line with its answer: the one door an entry with an
    /// answer goes through, the two halves kept apart (ADR-0097). Every
    /// frontend that assembles a multi-statement entry itself (the TUI,
    /// the desktop app, the PWA) records through here, so the answer's
    /// spelling (`= …`, `error: …`, `warning: …`, the prefix the
    /// result-pane tiers key on) lives in one place. An empty answer
    /// records the bare line, like `record`.
    pub fn record_with_output(&mut self, line: &str, output: &str) {
        let line = line.trim();
        if output.is_empty() {
            self.record(line);
        } else {
            self.push_history(HistoryEntry {
                expr: line.to_string(),
                out: Some(output.to_string()),
            });
        }
    }

    /// Mark a multi-statement line as the most recent script line, so
    /// `save script` persists the whole script the user entered (with its
    /// `;` separators), not just the last statement.
    pub fn set_last_line(&mut self, line: &str) {
        self.last_line = Some(line.trim().to_string());
    }

    /// Empty the history list (the clear-history control in every frontend).
    /// The environment keeps its definitions and constants.
    pub fn clear_history(&mut self) {
        self.history.clear();
    }

    /// Put cleared entries back (ADR-0094's one-slot restore): the
    /// entries return in their original order, the clear's undo, so a
    /// second Ctrl+L in the TUI brings whole sessions of work back. The
    /// cap and the repeat rule (ADR-0096) apply here too, so a restore
    /// cannot exceed the ceiling. Records come back as they were; a
    /// legacy display string is parsed at the door, like a seed.
    pub fn restore_history<I, T>(&mut self, entries: I)
    where
        I: IntoIterator<Item = T>,
        T: Into<HistoryEntry>,
    {
        for entry in entries {
            self.push_history(entry.into());
        }
    }

    /// The environment, for frontends that need it (e.g. graphing).
    /// While a script scope is open this is the scope's environment, so
    /// a `graph` piece inside a submitted script sees the script's own
    /// definitions (ADR-0012 amendment).
    pub fn env(&self) -> &Env {
        self.env_active()
    }

    /// Open a script scope (ADR-0012 amendment): subsequent submissions
    /// run against a child of the session environment, and when the
    /// scope ends only `ans` and `share`d names cross back. A scope
    /// left open is finished first, so nesting submits degrade to
    /// sequential scripts instead of corrupting state.
    pub fn begin_script(&mut self) {
        if self.script.is_some() {
            self.end_script();
        }
        self.script = Some(ScriptScope {
            env: self.env.script_child(),
            defs: HashMap::new(),
            consts: HashMap::new(),
        });
    }

    /// Close the script scope: the script's variable bindings (its own
    /// writes to the scratchpad, `ans` included) merge back into the
    /// session; its constants and functions evaporate unless a `share`
    /// statement promoted them while it ran. The generator and word
    /// size are the session's own again: what a script seeded or set
    /// stays inside it.
    pub fn end_script(&mut self) {
        if let Some(scope) = self.script.take() {
            let bindings = scope.env.bindings().clone();
            self.env.set_bindings(bindings);
        }
    }

    /// Whether a script scope is open.
    pub fn in_script(&self) -> bool {
        self.script.is_some()
    }

    /// The environment statements currently run against: the script
    /// scope's when one is open, the session's otherwise.
    fn env_active(&self) -> &Env {
        match &self.script {
            Some(scope) => &scope.env,
            None => &self.env,
        }
    }

    fn env_active_mut(&mut self) -> &mut Env {
        match &mut self.script {
            Some(scope) => &mut scope.env,
            None => &mut self.env,
        }
    }

    /// Bookkeeping after a run against the active environment: inside a
    /// script scope, record definition sources for `share` promotion
    /// and process the run's `share` statements; outside, nothing (the
    /// callers keep their own session-level source recording).
    fn after_script_run(&mut self, script: &[Statement], source: &str, output: String) -> String {
        let Some(scope) = self.script.as_mut() else {
            return output;
        };
        for stmt in script {
            match stmt {
                Statement::FunctionDef(name, _, _) => {
                    scope.defs.insert(name.clone(), source.to_string());
                }
                Statement::Const(name, _) => {
                    scope.consts.insert(name.clone(), source.to_string());
                }
                _ => {}
            }
        }
        let mut promoted = output;
        for stmt in script {
            if let Statement::Share(names) = stmt {
                for name in names {
                    if let Err(e) = self.promote_from_script(name) {
                        promoted = format!("error: {e}");
                    }
                }
            }
        }
        promoted
    }

    /// Promote one name from the open script scope into the session
    /// (the `share` statement's meaning, ADR-0012 amendment). The value
    /// crosses in the kind it has; crossing over a session definition
    /// of the same kind overwrites it (the slider path already rewrites
    /// constants in place, ADR-0014), while crossing kinds is the same
    /// error it would be to define the name directly.
    fn promote_from_script(&mut self, name: &str) -> Result<(), EpherError> {
        let Some(scope) = self.script.as_ref() else {
            return Err(EpherError::UnknownName(name.to_string()));
        };
        if let Some(value) = scope.env.constant(name).cloned() {
            if self.env.get(name).is_some() {
                return Err(EpherError::ConstantNameTaken(name.to_string(), "variable"));
            }
            if self.env.function(name).is_some() {
                return Err(EpherError::ConstantNameTaken(name.to_string(), "function"));
            }
            self.env.set_constant(name.to_string(), value);
            if let Some(source) = scope.consts.get(name) {
                self.consts.insert(name.to_string(), source.clone());
            }
            return Ok(());
        }
        if let Some(function) = scope.env.function(name).cloned() {
            if self.env.get(name).is_some() {
                return Err(EpherError::FunctionNameTaken(name.to_string(), "variable"));
            }
            if self.env.constant(name).is_some() {
                return Err(EpherError::FunctionNameTaken(name.to_string(), "constant"));
            }
            self.env.set_function(name.to_string(), function);
            if let Some(source) = scope.defs.get(name) {
                self.defs.insert(name.to_string(), source.clone());
            }
            return Ok(());
        }
        if let Some(value) = scope.env.get(name).cloned() {
            if self.env.constant(name).is_some() {
                return Err(EpherError::AssignToConstant(name.to_string()));
            }
            if self.env.function(name).is_some() {
                return Err(EpherError::AssignToFunction(name.to_string()));
            }
            self.env.set(name.to_string(), value);
            return Ok(());
        }
        Err(EpherError::UnknownName(name.to_string()))
    }

    /// Submit a whole composed entry (an input box, a REPL line, a
    /// piped line): when it holds more than one statement it is a
    /// script and runs inside a scope (ADR-0012 amendment); a single
    /// statement stays interactive, against the session itself.
    pub fn submit_entry(&mut self, text: &str) -> String {
        let multi = parse_script(text).map(|s| s.len() > 1).unwrap_or(false);
        if multi {
            self.begin_script();
        }
        let out = self.submit_all(text);
        if multi {
            self.end_script();
        }
        out
    }

    /// Start the session over: definitions, sources, and the generator
    /// state are forgotten; the history (the transcript) is kept. The
    /// escape hatch the definition errors name.
    pub fn reset(&mut self) {
        self.end_script();
        self.env = Env::default();
        let nanos = (astro::now_unix_seconds() * 1e9) as u64;
        self.env.rng.set(nanos ^ 0x9E37_79B9_7F4A_7C15);
        self.defs.clear();
        self.consts.clear();
    }

    /// Redefine a constant's value and its source text in one step, the
    /// slider seam (ADR-0014): a UI control adjusts `const a = 2` to a new
    /// number, and the updated source is what `save a` persists.
    pub fn set_constant(&mut self, name: impl Into<String>, value: Value, source: String) {
        let name = name.into();
        self.env.set_constant(name.clone(), value);
        self.consts.insert(name, source);
    }

    /// The source text of every `def` line submitted this session, by name.
    pub fn def_sources(&self) -> &HashMap<String, String> {
        &self.defs
    }

    /// The source text of every `const` line submitted this session, by name.
    pub fn const_sources(&self) -> &HashMap<String, String> {
        &self.consts
    }

    /// The last interactive line submitted (used by `save script`).
    pub fn last_line(&self) -> Option<&str> {
        self.last_line.as_deref()
    }

    /// The session's variable bindings (user assignments plus `ans`), for
    /// the shared-store snapshot every interactive frontend persists.
    /// While a script scope is open this is the scope's bindings, so a
    /// mid-script store write sees the script's own scratchpad state.
    pub fn bindings(&self) -> &ValueBindings {
        self.env_active().bindings()
    }

    /// Restore bindings saved by another frontend of the same installation
    /// (ADR-0010 amendment): each name is bound into the environment, so
    /// `ans` and every user assignment survive across CLI/REPL/TUI/GUI.
    /// A stored `i`, `j`, or `k` is dropped: the units are reserved
    /// (ADR-0065, extended by ADR-0085), and old stores may still carry
    /// one from before.
    pub fn restore_bindings(&mut self, bindings: &ValueBindings) {
        for (name, value) in bindings {
            if reserved_name(name).is_some() {
                continue;
            }
            self.env.set(name.clone(), value.clone());
        }
    }

    /// The environment, mutable, for frontends evaluating statements
    /// directly against a shared session (the CLI one-shot path). The
    /// active environment: a script scope's when one is open.
    pub fn env_mut(&mut self) -> &mut Env {
        self.env_active_mut()
    }
}

/// The name defined by a `def name(...) = ...` line, if any.
fn def_name(line: &str) -> Option<String> {
    let rest = line.trim().strip_prefix("def")?.trim_start();
    let name: String = rest
        .chars()
        .take_while(|c| c.is_alphabetic() || *c == '_')
        .collect();
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

/// The name defined by a `const name = ...` line, if any. The `const` must
/// stand alone as a word (so a variable named `const_tax` still parses as an
/// assignment).
fn const_name(line: &str) -> Option<String> {
    let rest = line.trim().strip_prefix("const")?;
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    let name: String = rest
        .trim_start()
        .chars()
        .take_while(|c| c.is_alphabetic() || *c == '_')
        .collect();
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

/// A binary arithmetic operator, dispatched per number layer (ADR-0005).
#[derive(Debug, Clone, Copy, PartialEq)]
enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
}

/// Apply a binary op to two [`Value`]s, promoting to a common number layer
/// (Float → Rational → Decimal → Big) when operands differ (ADR-0005).
fn binop(lhs: Value, rhs: Value, op: BinOp) -> Result<Value, EpherError> {
    // Quaternion arithmetic (ADR-0085): floats and complex values
    // promote into the four-part algebra; every other numeric layer is a
    // type error, ADR-0043's precedent line. The branch leads so a
    // refused mix reports both sides in their own spelling, not as a
    // Debug dump from whichever family's message came first.
    if matches!(&lhs, Value::Quaternion { .. }) || matches!(&rhs, Value::Quaternion { .. }) {
        return quaternion_binop(lhs, rhs, op);
    }
    // Quantity arithmetic (ADR-0046): dimensions compose for `*` and
    // `/`, must match for `+` and `-`, and a plain number pairs with a
    // quantity as a dimensionless value.
    if matches!(&lhs, Value::Quantity { .. }) || matches!(&rhs, Value::Quantity { .. }) {
        return quantity_binop(lhs, rhs, op);
    }
    // Matrix arithmetic (ADR-0049): elementwise + and -, the matrix
    // product for *, and scaling by plain numbers.
    if matches!(&lhs, Value::Matrix { .. }) || matches!(&rhs, Value::Matrix { .. }) {
        return matrix_binop(lhs, rhs, op);
    }
    // Elementwise list arithmetic (ADR-0044): `{1,2,3} * 2`, `2 /
    // {1,2,3}`, `{1,2} + {3,4}`. Lists of different lengths are a
    // type error; a scalar is any plain number.
    if matches!(&lhs, Value::List(_)) || matches!(&rhs, Value::List(_)) {
        return list_binop(lhs, rhs, op);
    }
    // String arithmetic (ADR-0054): `+` concatenates, and that is the
    // whole of it; there is no string subtraction, and mixing a string
    // with a number is a type error (use `str` or `print`).
    if matches!(&lhs, Value::Str(_)) || matches!(&rhs, Value::Str(_)) {
        if let (Value::Str(a), Value::Str(b), BinOp::Add) = (&lhs, &rhs, op) {
            return Ok(Value::Str(format!("{a}{b}")));
        }
        return Err(EpherError::Type(KeyedMessage::new(
            "err-type-strings-only-support-concatenation",
            "strings only support + (concatenation)",
            vec![],
        )));
    }
    match (&lhs, &rhs) {
        (Value::Float(a), Value::Float(b)) => Ok(Value::Float(float_binop(op, *a, *b)?)),
        (Value::Rational(a), Value::Rational(b)) => {
            Ok(Value::Rational(rational_binop(op, a.clone(), b.clone())?))
        }
        (Value::Float(a), Value::Rational(b)) => {
            let a = BigRational::from_float(*a).ok_or_else(|| {
                EpherError::Type(KeyedMessage::new(
                    "err-type-cannot-promote-rational",
                    "cannot promote {value} to a rational",
                    vec![("value", a.to_string())],
                ))
            })?;
            Ok(Value::Rational(rational_binop(op, a, b.clone())?))
        }
        (Value::Rational(a), Value::Float(b)) => {
            let b = BigRational::from_float(*b).ok_or_else(|| {
                EpherError::Type(KeyedMessage::new(
                    "err-type-cannot-promote-rational",
                    "cannot promote {value} to a rational",
                    vec![("value", b.to_string())],
                ))
            })?;
            Ok(Value::Rational(rational_binop(op, a.clone(), b)?))
        }
        (Value::Decimal(a), Value::Decimal(b)) => Ok(Value::Decimal(decimal_binop(op, *a, *b)?)),
        (Value::Float(a), Value::Decimal(b)) => {
            let a = float_to_decimal(*a).ok_or_else(|| {
                EpherError::Type(KeyedMessage::new(
                    "err-type-cannot-promote-decimal",
                    "cannot promote {value} to a decimal",
                    vec![("value", a.to_string())],
                ))
            })?;
            Ok(Value::Decimal(decimal_binop(op, a, *b)?))
        }
        (Value::Decimal(a), Value::Float(b)) => {
            let b = float_to_decimal(*b).ok_or_else(|| {
                EpherError::Type(KeyedMessage::new(
                    "err-type-cannot-promote-decimal",
                    "cannot promote {value} to a decimal",
                    vec![("value", b.to_string())],
                ))
            })?;
            Ok(Value::Decimal(decimal_binop(op, *a, b)?))
        }
        (Value::Big(a), Value::Big(b)) => Ok(Value::Big(big_binop(op, a.clone(), b.clone())?)),
        (Value::Float(a), Value::Big(b)) => {
            let a = float_to_big(*a).ok_or_else(|| {
                EpherError::Type(KeyedMessage::new(
                    "err-type-cannot-promote-big",
                    "cannot promote {value} to big",
                    vec![("value", a.to_string())],
                ))
            })?;
            Ok(Value::Big(big_binop(op, a, b.clone())?))
        }
        (Value::Big(a), Value::Float(b)) => {
            let b = float_to_big(*b).ok_or_else(|| {
                EpherError::Type(KeyedMessage::new(
                    "err-type-cannot-promote-big",
                    "cannot promote {value} to big",
                    vec![("value", b.to_string())],
                ))
            })?;
            Ok(Value::Big(big_binop(op, a.clone(), b)?))
        }
        // Complex arithmetic (ADR-0043): floats promote to complex, the
        // exact variants do not (combining them is a type error).
        (Value::Complex(a), Value::Complex(b)) => Ok(Value::Complex(complex_binop(op, *a, *b)?)),
        (Value::Complex(a), Value::Float(b)) => Ok(Value::Complex(complex_binop(
            op,
            *a,
            Complex::new(*b, 0.0),
        )?)),
        (Value::Float(a), Value::Complex(b)) => Ok(Value::Complex(complex_binop(
            op,
            Complex::new(*a, 0.0),
            *b,
        )?)),
        _ => Err(EpherError::Type(KeyedMessage::new(
            "err-type-cannot-combine-two-values",
            "cannot combine {lhs} and {rhs}",
            vec![("lhs", format!("{:?}", lhs)), ("rhs", format!("{:?}", rhs))],
        ))),
    }
}

/// A numeric value as f64 for cross-type comparisons (ADR-0047):
/// rationals, decimals, and big integers convert lossily, which is the
/// honest float-vs-exact comparison.
fn numeric_f64(v: &Value) -> Result<f64, EpherError> {
    use num_traits::ToPrimitive;
    // All four arms share one key: the value's own repr fills the
    // placeholder, so Display reads exactly as the old prose did.
    let incomparable = |value: String| {
        EpherError::Type(KeyedMessage::new(
            "err-type-cannot-compare",
            "cannot compare {value}",
            vec![("value", value)],
        ))
    };
    match v {
        Value::Float(x) => Ok(*x),
        Value::Rational(r) => r.to_f64().ok_or_else(|| incomparable(v.to_string())),
        Value::Decimal(d) => d.to_f64().ok_or_else(|| incomparable(v.to_string())),
        Value::Big(b) => b.to_f64().ok_or_else(|| incomparable(v.to_string())),
        other => Err(incomparable(format!("{other:?}"))),
    }
}

/// Matrix arithmetic (ADR-0049): `+`/`-` are elementwise with matching
/// shapes, `*` is the matrix product, a plain number scales (or, for
/// division, divides) elementwise, and `^` is the whole-number matrix
/// power (n = 0 gives the identity, so powers need square matrices).
fn matrix_binop(lhs: Value, rhs: Value, op: BinOp) -> Result<Value, EpherError> {
    let as_matrix = |v: Value| -> Result<(usize, usize, Vec<f64>), EpherError> {
        match v {
            Value::Matrix { rows, cols, data } => Ok((rows, cols, data)),
            other => Err(EpherError::Type(KeyedMessage::new(
                "err-type-cannot-combine-a-matrix-with-other",
                "cannot combine a matrix with {other}",
                vec![("other", format!("{:?}", other))],
            ))),
        }
    };
    let as_scalar = |v: &Value| -> Result<f64, EpherError> {
        match v {
            Value::Float(x) => Ok(*x),
            other => Err(EpherError::Type(KeyedMessage::new(
                "err-type-a-matrix-only-scales-by-a-number-got",
                "a matrix only scales by a number, got {other}",
                vec![("other", format!("{:?}", other))],
            ))),
        }
    };
    match (&lhs, &rhs) {
        (Value::Matrix { .. }, Value::Matrix { .. }) => {
            let (ra, ca, a) = as_matrix(lhs)?;
            let (rb, cb, b) = as_matrix(rhs)?;
            match op {
                BinOp::Add | BinOp::Sub => {
                    if ra != rb || ca != cb {
                        return Err(EpherError::Type(KeyedMessage::new(
                            "err-type-matrix-shapes-must-match",
                            "matrix shapes must match: {ra}x{ca} and {rb}x{cb}",
                            vec![
                                ("ra", ra.to_string()),
                                ("ca", ca.to_string()),
                                ("rb", rb.to_string()),
                                ("cb", cb.to_string()),
                            ],
                        )));
                    }
                    let data = a
                        .iter()
                        .zip(&b)
                        .map(|(x, y)| {
                            if matches!(op, BinOp::Add) {
                                x + y
                            } else {
                                x - y
                            }
                        })
                        .collect();
                    Ok(Value::Matrix {
                        rows: ra,
                        cols: ca,
                        data,
                    })
                }
                BinOp::Mul => {
                    if ca != rb {
                        return Err(EpherError::Type(KeyedMessage::new(
                            "err-type-matrix-product-needs-matching-inner-dimensions",
                            "matrix product needs {ca} columns in A and {rb} rows in B",
                            vec![("ca", ca.to_string()), ("rb", rb.to_string())],
                        )));
                    }
                    let mut data = vec![0.0; ra * cb];
                    for i in 0..ra {
                        for k in 0..ca {
                            let aik = a[i * ca + k];
                            for j in 0..cb {
                                data[i * cb + j] += aik * b[k * cb + j];
                            }
                        }
                    }
                    Ok(Value::Matrix {
                        rows: ra,
                        cols: cb,
                        data,
                    })
                }
                BinOp::Div => Err(EpherError::Type(KeyedMessage::new(
                    "err-type-cannot-divide-by-a-matrix",
                    "cannot divide by a matrix; multiply by inv(M) instead",
                    vec![],
                ))),
                BinOp::Pow => Err(EpherError::Type(KeyedMessage::new(
                    "err-type-matrix-power-needs-one-matrix-and-a-whole-number",
                    "a matrix power needs one matrix and a whole number",
                    vec![],
                ))),
            }
        }
        (Value::Matrix { rows, cols, data }, Value::Float(_)) => {
            let s = as_scalar(&rhs)?;
            match op {
                BinOp::Mul => Ok(Value::Matrix {
                    rows: *rows,
                    cols: *cols,
                    data: data.iter().map(|x| x * s).collect(),
                }),
                BinOp::Div => Ok(Value::Matrix {
                    rows: *rows,
                    cols: *cols,
                    data: data.iter().map(|x| x / s).collect(),
                }),
                BinOp::Pow => {
                    // The whole-number matrix power (ADR-0049): n = 0 is
                    // the identity, so powers need square matrices.
                    if rows != cols {
                        return Err(EpherError::Type(KeyedMessage::new(
                            "err-type-the-matrix-power-needs-a-square-matrix-got",
                            "the matrix power needs a square matrix, got {rows}x{cols}",
                            vec![("rows", rows.to_string()), ("cols", cols.to_string())],
                        )));
                    }
                    if s.fract() != 0.0 || !s.is_finite() || s < 0.0 || s > 1024.0 {
                        return Err(EpherError::Type(KeyedMessage::new(
                            "err-type-the-matrix-power-needs-a-whole-number-up-to-1024",
                            "the matrix power needs a whole number 0..=1024, got {s}",
                            vec![("s", s.to_string())],
                        )));
                    }
                    let n = s as usize;
                    let mut result = identity_matrix(*rows);
                    let mut base = data.clone();
                    let mut e = n;
                    while e > 0 {
                        if e % 2 == 1 {
                            result = matrix_product(&result, &base, *rows);
                        }
                        e /= 2;
                        if e > 0 {
                            base = matrix_product(&base, &base, *rows);
                        }
                    }
                    Ok(Value::Matrix {
                        rows: *rows,
                        cols: *cols,
                        data: result,
                    })
                }
                BinOp::Add | BinOp::Sub => Err(EpherError::Type(KeyedMessage::new(
                    "err-type-matrix-and-number-only-multiply-divide-or-power",
                    "a matrix and a number only multiply, divide, or power, not {op}",
                    vec![("op", format!("{:?}", op))],
                ))),
            }
        }
        (Value::Float(_), Value::Matrix { rows, cols, data }) => {
            let s = as_scalar(&lhs)?;
            match op {
                BinOp::Mul => Ok(Value::Matrix {
                    rows: *rows,
                    cols: *cols,
                    data: data.iter().map(|x| s * x).collect(),
                }),
                BinOp::Add | BinOp::Sub | BinOp::Div | BinOp::Pow => {
                    Err(EpherError::Type(KeyedMessage::new(
                        "err-type-matrix-only-scales-by-a-number-on-its-left",
                        "a matrix only scales by a number on its left for *",
                        vec![],
                    )))
                }
            }
        }
        _ => Err(EpherError::Type(KeyedMessage::new(
            "err-type-cannot-combine-a-matrix-with-that",
            "cannot combine a matrix with that",
            vec![],
        ))),
    }
}

/// The n×n identity matrix (ADR-0049), for the matrix power's n = 0.
fn identity_matrix(n: usize) -> Vec<f64> {
    let mut out = vec![0.0; n * n];
    for i in 0..n {
        out[i * n + i] = 1.0;
    }
    out
}

/// The product of two square matrices of size n (ADR-0049).
fn matrix_product(a: &[f64], b: &[f64], n: usize) -> Vec<f64> {
    let mut out = vec![0.0; n * n];
    for i in 0..n {
        for k in 0..n {
            let aik = a[i * n + k];
            for j in 0..n {
                out[i * n + j] += aik * b[k * n + j];
            }
        }
    }
    out
}

/// The unpacked quantity: SI value, dimensions, and the named unit
/// when the quantity carried one.
type QuantityParts = (f64, Dims, Option<(String, f64)>);

/// A float or a quantity unified for the ADR-0046 arithmetic rules:
/// a plain number is a dimensionless quantity.
fn as_quantity(v: Value) -> Result<QuantityParts, EpherError> {
    match v {
        Value::Float(x) => Ok((x, [0; 7], None)),
        Value::Quantity { value, dims, unit } => Ok((value, dims, unit)),
        other => Err(EpherError::Type(KeyedMessage::new(
            "err-type-cannot-combine-quantities-with-other",
            "cannot combine quantities with {other}",
            vec![("other", format!("{:?}", other))],
        ))),
    }
}

/// Dimension-aware arithmetic (ADR-0046): `+`/`-` need matching dims
/// (a dimensionless side folds into the other), `*`/`/` compose them,
/// and a power raises the value and scales the dims; a non-whole
/// exponent on a dimensioned quantity is an error. Dimensionless
/// results collapse back to plain floats.
fn quantity_binop(lhs: Value, rhs: Value, op: BinOp) -> Result<Value, EpherError> {
    let (a, da, ua) = as_quantity(lhs)?;
    let (b, db, ub) = as_quantity(rhs)?;
    let zero = [0i8; 7];
    match op {
        BinOp::Add | BinOp::Sub => {
            // The dims must match exactly: a plain number is
            // dimensionless, so adding one to a dimensioned quantity
            // is a dimension error too (ADR-0046).
            if da != db {
                return Err(dimension_error(
                    "err-dimension-cannot-add-or-subtract",
                    "cannot {op} {a} and {b}",
                    vec![
                        (
                            "op",
                            (if matches!(op, BinOp::Add) {
                                "add"
                            } else {
                                "subtract"
                            })
                            .to_string(),
                        ),
                        ("a", quantity_display(a, da, ua)),
                        ("b", quantity_display(b, db, ub)),
                    ],
                ));
            }
            let v = if matches!(op, BinOp::Add) {
                a + b
            } else {
                a - b
            };
            Ok(finish_quantity(v, da, merge_unit(ua, ub)))
        }
        BinOp::Mul => Ok(finish_quantity(a * b, add_dims(da, db)?, None)),
        BinOp::Div => {
            if b == 0.0 {
                return Err(EpherError::ZeroDivision);
            }
            Ok(finish_quantity(a / b, sub_dims(da, db)?, None))
        }
        BinOp::Pow => {
            if db != zero {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-cannot-raise-to-a-quantity",
                    "cannot raise to a quantity ({quantity})",
                    vec![("quantity", quantity_display(b, db, ub).to_string())],
                )));
            }
            if da != zero && (b.fract() != 0.0 || b.abs() > 127.0 || !b.is_finite()) {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-quantity-only-raised-to-a-whole-number-power",
                    "a quantity can only be raised to a whole-number power, got {b}",
                    vec![("b", b.to_string())],
                )));
            }
            let dims = if da == zero {
                zero
            } else {
                scale_dims(da, b as i8)?
            };
            Ok(finish_quantity(a.powf(b), dims, None))
        }
    }
}

fn add_dims(a: Dims, b: Dims) -> Result<Dims, EpherError> {
    let mut out = [0i8; 7];
    for i in 0..7 {
        let v = a[i] as i16 + b[i] as i16;
        if !(-127..=127).contains(&v) {
            return Err(dimension_error(
                "err-dimension-overflow",
                "the dimensions overflow",
                vec![],
            ));
        }
        out[i] = v as i8;
    }
    Ok(out)
}

fn sub_dims(a: Dims, b: Dims) -> Result<Dims, EpherError> {
    let mut out = [0i8; 7];
    for i in 0..7 {
        let v = a[i] as i16 - b[i] as i16;
        if !(-127..=127).contains(&v) {
            return Err(dimension_error(
                "err-dimension-overflow",
                "the dimensions overflow",
                vec![],
            ));
        }
        out[i] = v as i8;
    }
    Ok(out)
}

fn scale_dims(a: Dims, e: i8) -> Result<Dims, EpherError> {
    let mut out = [0i8; 7];
    for i in 0..7 {
        let v = a[i] as i16 * e as i16;
        if !(-127..=127).contains(&v) {
            return Err(dimension_error(
                "err-dimension-overflow",
                "the dimensions overflow",
                vec![],
            ));
        }
        out[i] = v as i8;
    }
    Ok(out)
}

/// Two display units survive `+`/`-` only when they are identical.
fn merge_unit(a: Option<(String, f64)>, b: Option<(String, f64)>) -> Option<(String, f64)> {
    match (a, b) {
        (Some((sa, fa)), Some((sb, fb))) if sa == sb && fa == fb => Some((sa, fa)),
        _ => None,
    }
}

/// A dimensionless result is a plain float again; otherwise keep the
/// quantity (and its display unit).
fn finish_quantity(v: f64, dims: Dims, unit: Option<(String, f64)>) -> Value {
    if dims == [0; 7] {
        Value::Float(v)
    } else {
        Value::Quantity {
            value: v,
            dims,
            unit,
        }
    }
}

fn dimension_error(
    key: &'static str,
    english: &str,
    args: Vec<(&'static str, String)>,
) -> EpherError {
    EpherError::Dimension(KeyedMessage::new(key, english, args))
}

/// The plain display of a quantity: the value in its display unit (or
/// the SI composition), without the result-formatting preferences,
/// used in dimension errors.
fn quantity_display(value: f64, dims: Dims, unit: Option<(String, f64)>) -> String {
    if dims == [0; 7] {
        return format!("{value}");
    }
    match unit {
        Some((name, factor)) => format!("{} {name}", value / factor),
        None => format!("{value} {}", si_unit_str(dims)),
    }
}

/// Elementwise list arithmetic (ADR-0044): a list paired with a scalar
/// applies the scalar to every element; two lists must have the same
/// length. The elementwise results stay floats.
fn list_binop(lhs: Value, rhs: Value, op: BinOp) -> Result<Value, EpherError> {
    let scalar = |v: &Value| -> Result<f64, EpherError> {
        match v {
            Value::Float(x) => Ok(*x),
            Value::Rational(r) => r.to_f64().ok_or_else(|| {
                EpherError::Type(KeyedMessage::new(
                    "err-type-cannot-use-as-a-list-scalar",
                    "cannot use {v} as a list scalar",
                    vec![("v", v.to_string())],
                ))
            }),
            Value::Decimal(d) => d.to_f64().ok_or_else(|| {
                EpherError::Type(KeyedMessage::new(
                    "err-type-cannot-use-as-a-list-scalar",
                    "cannot use {v} as a list scalar",
                    vec![("v", v.to_string())],
                ))
            }),
            Value::Big(b) => b.to_f64().ok_or_else(|| {
                EpherError::Type(KeyedMessage::new(
                    "err-type-cannot-use-as-a-list-scalar",
                    "cannot use {v} as a list scalar",
                    vec![("v", v.to_string())],
                ))
            }),
            other => Err(EpherError::Type(KeyedMessage::new(
                "err-type-cannot-combine-a-list-with-other",
                "cannot combine a list with {other}",
                vec![("other", format!("{:?}", other))],
            ))),
        }
    };
    let apply = |a: f64, b: f64| float_binop(op, a, b);
    match (&lhs, &rhs) {
        (Value::List(a), Value::List(b)) => {
            if a.len() != b.len() {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-lists-have-different-lengths",
                    "lists have different lengths: {left} and {right}",
                    vec![
                        ("left", a.len().to_string()),
                        ("right", b.len().to_string()),
                    ],
                )));
            }
            let mut out = Vec::with_capacity(a.len());
            for (x, y) in a.iter().zip(b.iter()) {
                let (Value::Float(x), Value::Float(y)) = (x, y) else {
                    return Err(EpherError::Type(KeyedMessage::new(
                        "err-type-cannot-combine-two-values-elementwise",
                        "cannot combine {x} and {y} elementwise",
                        vec![("x", format!("{:?}", x)), ("y", format!("{:?}", y))],
                    )));
                };
                out.push(Value::Float(apply(*x, *y)?));
            }
            Ok(Value::List(out))
        }
        (Value::List(a), other) => {
            let s = scalar(other)?;
            let mut out = Vec::with_capacity(a.len());
            for v in a {
                let Value::Float(x) = v else {
                    return Err(EpherError::Type(KeyedMessage::new(
                        "err-type-cannot-combine-elementwise",
                        "cannot combine {v} elementwise",
                        vec![("v", format!("{:?}", v))],
                    )));
                };
                out.push(Value::Float(apply(*x, s)?));
            }
            Ok(Value::List(out))
        }
        (other, Value::List(b)) => {
            let s = scalar(other)?;
            let mut out = Vec::with_capacity(b.len());
            for v in b {
                let Value::Float(x) = v else {
                    return Err(EpherError::Type(KeyedMessage::new(
                        "err-type-cannot-combine-elementwise",
                        "cannot combine {v} elementwise",
                        vec![("v", format!("{:?}", v))],
                    )));
                };
                out.push(Value::Float(apply(s, *x)?));
            }
            Ok(Value::List(out))
        }
        _ => Err(EpherError::Type(KeyedMessage::new(
            "err-type-cannot-combine-two-values",
            "cannot combine {lhs} and {rhs}",
            vec![("lhs", format!("{:?}", lhs)), ("rhs", format!("{:?}", rhs))],
        ))),
    }
}

fn complex_binop(op: BinOp, a: Complex<f64>, b: Complex<f64>) -> Result<Complex<f64>, EpherError> {
    match op {
        BinOp::Add => Ok(a + b),
        BinOp::Sub => Ok(a - b),
        BinOp::Mul => Ok(a * b),
        BinOp::Div => {
            if b.norm_sqr() == 0.0 {
                Err(EpherError::ZeroDivision)
            } else {
                Ok(a / b)
            }
        }
        BinOp::Pow => {
            // An integer power multiplies out exactly instead of going
            // through exp/ln (ADR-0043): i^2 is exactly -1, and
            // repeated squaring keeps the tiny powc noise away.
            if b.im == 0.0 && b.re.is_finite() && b.re.fract() == 0.0 && b.re.abs() < 1e9 {
                let mut base = a;
                let mut n = b.re as i64;
                if n < 0 {
                    if base.norm_sqr() == 0.0 {
                        return Err(EpherError::ZeroDivision);
                    }
                    base = base.inv();
                    n = -n;
                }
                let mut acc = Complex::new(1.0, 0.0);
                while n > 0 {
                    if n & 1 == 1 {
                        acc *= base;
                    }
                    base *= base;
                    n >>= 1;
                }
                Ok(acc)
            } else {
                Ok(a.powc(b))
            }
        }
    }
}

/// One operand of a quaternion operation: a quaternion as itself, a
/// plain number as its real embedding, a complex value as `w + xi`
/// (ADR-0085's promotion tower: floats and complex values promote, the
/// exact layers and quantities do not).
fn as_quaternion(v: &Value) -> Option<Quaternion> {
    match v {
        Value::Quaternion { w, x, y, z } => Some(Quaternion::new(*w, *x, *y, *z)),
        Value::Float(x) => Some(Quaternion::real(*x)),
        Value::Complex(c) => Some(Quaternion::new(c.re, c.im, 0.0, 0.0)),
        _ => None,
    }
}

fn quaternion_binop(lhs: Value, rhs: Value, op: BinOp) -> Result<Value, EpherError> {
    let (Some(a), Some(b)) = (as_quaternion(&lhs), as_quaternion(&rhs)) else {
        return Err(EpherError::Type(
            KeyedMessage::new(
                "err-type-cannot-combine-quaternion-with",
                "cannot combine {lhs} and {rhs}: quaternions pair with numbers, complex values, and other quaternions",
                vec![("lhs", lhs.to_string()), ("rhs", rhs.to_string())],
            )));
    };
    let value = match op {
        BinOp::Add => a + b,
        BinOp::Sub => a - b,
        BinOp::Mul => a * b,
        BinOp::Div => a * b.inv().ok_or(EpherError::ZeroDivision)?,
        BinOp::Pow => {
            // A whole real exponent multiplies out exactly, like the
            // complex rule (ADR-0043): k^2 is exactly -1. Anything else
            // goes through exp/log.
            if b.is_real() && b.w.is_finite() && b.w.fract() == 0.0 && b.w.abs() < 1e9 {
                let mut base = a;
                let mut n = b.w as i64;
                if n < 0 {
                    base = base.inv().ok_or(EpherError::ZeroDivision)?;
                    n = -n;
                }
                let mut acc = Quaternion::real(1.0);
                while n > 0 {
                    if n & 1 == 1 {
                        acc = acc * base;
                    }
                    base = base * base;
                    n >>= 1;
                }
                acc
            } else {
                a.pow(b).ok_or_else(|| {
                    domain_error(
                        "err-domain-zero-quaternion-power",
                        "cannot raise the zero quaternion to a power",
                        vec![],
                    )
                })?
            }
        }
    };
    Ok(Value::Quaternion {
        w: value.w,
        x: value.x,
        y: value.y,
        z: value.z,
    })
}

fn float_binop(op: BinOp, a: f64, b: f64) -> Result<f64, EpherError> {
    match op {
        BinOp::Add => Ok(a + b),
        BinOp::Sub => Ok(a - b),
        BinOp::Mul => Ok(a * b),
        BinOp::Div => {
            if b == 0.0 {
                Err(EpherError::ZeroDivision)
            } else {
                Ok(a / b)
            }
        }
        BinOp::Pow => {
            let r = a.powf(b);
            if r.is_nan() {
                // powf's only NaN case: negative base, non-integer
                // exponent. The real odd root exists - point at it.
                return Err(EpherError::Domain(KeyedMessage::new(
                    "err-domain-negative-base-power",
                    "power of a negative base with a non-integer exponent; use root(n, x) for real roots",
                    vec![],
                )));
            }
            Ok(r)
        }
    }
}

fn rational_binop(op: BinOp, a: BigRational, b: BigRational) -> Result<BigRational, EpherError> {
    match op {
        BinOp::Add => Ok(a + b),
        BinOp::Sub => Ok(a - b),
        BinOp::Mul => Ok(a * b),
        BinOp::Div => {
            if b == BigRational::from_integer(0.into()) {
                Err(EpherError::ZeroDivision)
            } else {
                Ok(a / b)
            }
        }
        BinOp::Pow => {
            // exact for an integer exponent (negative exponents give the
            // reciprocal); a fractional exponent has no exact rational
            // answer in general, so the layer refuses rather than guess
            if !b.is_integer() {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-rational-exponentiation-needs-an-integer-exponent",
                    "rational exponentiation needs an integer exponent; work in floats for fractional powers",
                    vec![],
                )));
            }
            let exp = b.numer().to_i32().ok_or_else(|| {
                EpherError::Type(KeyedMessage::new(
                    "err-type-rational-exponent-too-large",
                    "rational exponent too large",
                    vec![],
                ))
            })?;
            Ok(a.pow(exp))
        }
    }
}

fn decimal_binop(op: BinOp, a: Decimal, b: Decimal) -> Result<Decimal, EpherError> {
    match op {
        BinOp::Add => a.checked_add(b).ok_or_else(|| {
            EpherError::Type(KeyedMessage::new(
                "err-type-decimal-overflow",
                "decimal overflow",
                vec![],
            ))
        }),
        BinOp::Sub => a.checked_sub(b).ok_or_else(|| {
            EpherError::Type(KeyedMessage::new(
                "err-type-decimal-overflow",
                "decimal overflow",
                vec![],
            ))
        }),
        BinOp::Mul => a.checked_mul(b).ok_or_else(|| {
            EpherError::Type(KeyedMessage::new(
                "err-type-decimal-overflow",
                "decimal overflow",
                vec![],
            ))
        }),
        BinOp::Div => {
            if b.is_zero() {
                Err(EpherError::ZeroDivision)
            } else {
                a.checked_div(b).ok_or_else(|| {
                    EpherError::Type(KeyedMessage::new(
                        "err-type-decimal-division-error",
                        "decimal division error",
                        vec![],
                    ))
                })
            }
        }
        BinOp::Pow => {
            // exact for an integer exponent; fractional exponents refuse,
            // mirroring the other exact layers (ADR-0005)
            let Some(exp) = b.to_i64() else {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-decimal-exponentiation-needs-an-integer-exponent",
                    "decimal exponentiation needs an integer exponent; work in floats for fractional powers",
                    vec![],
                )));
            };
            // to_i64 truncates, so integrality is checked separately
            if b != b.trunc() {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-decimal-exponentiation-needs-an-integer-exponent",
                    "decimal exponentiation needs an integer exponent; work in floats for fractional powers",
                    vec![],
                )));
            }
            if exp.unsigned_abs() > 100_000 {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-decimal-exponent-too-large",
                    "decimal exponent too large",
                    vec![],
                )));
            }
            let (base, times) = if exp < 0 {
                (Decimal::ONE, exp.unsigned_abs())
            } else {
                (a, exp as u64)
            };
            let mut acc = Decimal::ONE;
            for _ in 0..times {
                acc = acc.checked_mul(base).ok_or_else(|| {
                    EpherError::Type(KeyedMessage::new(
                        "err-type-decimal-overflow",
                        "decimal overflow",
                        vec![],
                    ))
                })?;
            }
            if exp < 0 {
                Decimal::ONE.checked_div(acc).ok_or_else(|| {
                    EpherError::Type(KeyedMessage::new(
                        "err-type-decimal-division-error",
                        "decimal division error",
                        vec![],
                    ))
                })
            } else {
                Ok(acc)
            }
        }
    }
}

/// Convert a float to its clean decimal representation (the shortest
/// round-trip string form), rejecting non-finite values.
fn float_to_decimal(n: f64) -> Option<Decimal> {
    n.to_string().parse().ok()
}

/// Convert a float to its clean decimal representation (shortest round-trip
/// string form), rejecting non-finite values.
fn float_to_big(n: f64) -> Option<BigDecimal> {
    n.to_string().parse().ok()
}

fn big_binop(op: BinOp, a: BigDecimal, b: BigDecimal) -> Result<BigDecimal, EpherError> {
    match op {
        BinOp::Add => Ok(a + b),
        BinOp::Sub => Ok(a - b),
        BinOp::Mul => Ok(a * b),
        BinOp::Div => {
            if b.is_zero() {
                Err(EpherError::ZeroDivision)
            } else {
                Ok(a / b)
            }
        }
        BinOp::Pow => {
            // exact for an integer exponent (the crate's powi handles
            // negative exponents through the division context); a
            // fractional exponent refuses, mirroring the other layers
            let Some(exp) = b.to_i64() else {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-big-exponentiation-needs-an-integer-exponent",
                    "big exponentiation needs an integer exponent; work in floats for fractional powers",
                    vec![],
                )));
            };
            // to_i64 truncates, so integrality is checked separately
            if b.fractional_digit_count() > 0 {
                return Err(EpherError::Type(KeyedMessage::new(
                    "err-type-big-exponentiation-needs-an-integer-exponent",
                    "big exponentiation needs an integer exponent; work in floats for fractional powers",
                    vec![],
                )));
            }
            // normalized() strips the context's trailing zeros on negative
            // exponents (2^-10 is exactly 0.0009765625, not 100 digits of it)
            Ok(a.powi(exp).normalized())
        }
    }
}
