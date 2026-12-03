//! The keypad model (ADR-0016, ADR-0100): the banks, the keys in
//! order, what a press inserts, the hint key each key speaks, and the
//! grid the frontends paint.
//!
//! This is data, not drawing. The web paints a CSS grid over it, the TUI
//! a ratatui panel, the native apps their own buttons; each asks this
//! module what the keys are. Labels are the language tokens themselves
//! (ADR-0007): the scripting language is never localized.

/// The keypad grid's columns (ADR-0016): five on every frontend. The
/// rows are ragged where a bank runs short; the widest row fixes the
/// grid width.
pub const KEYPAD_COLUMNS: usize = 5;

/// The bank tab's height in key rows (ADR-0016, ADR-0039): every bank
/// paints five rows and scrolls the rest inside them, so switching banks
/// never moves the panels below.
pub const KEYPAD_VISIBLE_ROWS: usize = 5;

/// The marker on the unit-suffix keys (ADR-0016 amendment): `pc·`
/// inserts a leading space, `pc` inserts the constant, and the marker
/// is what keeps the two keys legible side by side.
pub const SUFFIX_MARKER: char = '·';

/// What a press inserts into the entry (ADR-0016). The keypad is a
/// second spelling of typed input; the language is untouched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Insert {
    /// The token as typed: a digit, an operator, a constant, a command
    /// with its separating space, or a newline.
    Text(&'static str),
    /// `name(`, with the caret left inside the paren because the next
    /// characters are the arguments.
    Call(&'static str),
    /// Run the entry's submit path.
    Submit,
    /// Empty the entry.
    Clear,
    /// Delete the character before the caret.
    Backspace,
}

/// What kind of key this is: the web's button classes, the native apps'
/// button styles. It is the key's role in the bank, not a colour:
/// frontends decide how to paint it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyKind {
    Digit,
    Operator,
    Function,
    Action,
    Equals,
}

/// One keypad key.
#[derive(Debug, Clone, Copy)]
pub struct KeypadKey {
    /// What the key shows. A unit-suffix key carries the marker (see
    /// [`SUFFIX_MARKER`]).
    pub label: &'static str,
    /// What a press inserts.
    pub insert: Insert,
    /// The FTL key of the key's meaning (ADR-0039), `None` for the
    /// self-evident digit keys.
    pub hint: Option<&'static str>,
    /// The key's role, for the frontend's own styling.
    pub kind: KeyKind,
    /// The grid cells the key covers: two for the digits bank's `=`,
    /// one for everything else.
    pub span: u8,
}

impl KeypadKey {
    /// The label as written in the language: the unit-suffix marker
    /// dropped. The web painted its suffix keys this way before the
    /// marker existed and keeps doing so until the parity pass
    /// (ADR-0099).
    pub fn plain_label(&self) -> &'static str {
        self.label.trim_end_matches(SUFFIX_MARKER)
    }
}

/// One bank: a keypad tab and its keys, row by row.
#[derive(Debug, Clone, Copy)]
pub struct KeypadBank {
    /// The bank's name in the ADRs and in a terminal's narrow tab
    /// strip: `123`, `trig`, `fn`, `num`, `data`, `dist`, `fin`, `0x`,
    /// `var`, `astro`. Short and ASCII where the glyph is not.
    pub name: &'static str,
    /// The tab's HTML id on the web (`keypad-tab-<id>`), stable enough
    /// for the tablist's `aria-controls` and the frontends' tests.
    pub id: &'static str,
    /// The tab's text: the language's own glyphs or words.
    pub label: &'static str,
    /// The FTL key naming the bank to a screen reader (`keypad-tab-*`).
    pub i18n: &'static str,
    /// The keys, in reading order; rows may be ragged.
    pub keys: &'static [&'static [KeypadKey]],
}

const fn k(
    label: &'static str,
    insert: Insert,
    hint: Option<&'static str>,
    kind: KeyKind,
) -> KeypadKey {
    KeypadKey {
        label,
        insert,
        hint,
        kind,
        span: 1,
    }
}

const fn spanning(key: KeypadKey) -> KeypadKey {
    KeypadKey { span: 2, ..key }
}

/// Every function, constant and command the language supports, in the
/// banks the frontends paint (ADR-0016, ADR-0019, ADR-0024, ADR-0037,
/// ADR-0055). The digits bank is frozen: any change to it needs the
/// project owner's explicit approval (ADR-0042 amendment).
static BANKS: &[KeypadBank] = &[
    KeypadBank {
        name: "123",
        id: "digits",
        label: "123",
        i18n: "keypad-tab-digits",
        keys: &[
            &[
                k("C", Insert::Clear, Some("key-hint-clear"), KeyKind::Action),
                k(
                    "⌫",
                    Insert::Backspace,
                    Some("key-hint-backspace"),
                    KeyKind::Action,
                ),
                k(
                    "(",
                    Insert::Text("("),
                    Some("key-hint-lpar"),
                    KeyKind::Operator,
                ),
                k(
                    ")",
                    Insert::Text(")"),
                    Some("key-hint-rpar"),
                    KeyKind::Operator,
                ),
                k(
                    "÷",
                    Insert::Text("/"),
                    Some("key-hint-div"),
                    KeyKind::Operator,
                ),
            ],
            &[
                k("7", Insert::Text("7"), None, KeyKind::Digit),
                k("8", Insert::Text("8"), None, KeyKind::Digit),
                k("9", Insert::Text("9"), None, KeyKind::Digit),
                k(
                    "×",
                    Insert::Text("*"),
                    Some("key-hint-mul"),
                    KeyKind::Operator,
                ),
                k(
                    "−",
                    Insert::Text("-"),
                    Some("key-hint-sub"),
                    KeyKind::Operator,
                ),
            ],
            &[
                k("4", Insert::Text("4"), None, KeyKind::Digit),
                k("5", Insert::Text("5"), None, KeyKind::Digit),
                k("6", Insert::Text("6"), None, KeyKind::Digit),
                k(
                    "+",
                    Insert::Text("+"),
                    Some("key-hint-add"),
                    KeyKind::Operator,
                ),
                k(
                    "^",
                    Insert::Text("^"),
                    Some("key-hint-pow"),
                    KeyKind::Operator,
                ),
            ],
            &[
                k("1", Insert::Text("1"), None, KeyKind::Digit),
                k("2", Insert::Text("2"), None, KeyKind::Digit),
                k("3", Insert::Text("3"), None, KeyKind::Digit),
                k(
                    ";",
                    Insert::Text(";"),
                    Some("key-hint-semi"),
                    KeyKind::Operator,
                ),
                k(
                    ",",
                    Insert::Text(","),
                    Some("key-hint-comma"),
                    KeyKind::Operator,
                ),
            ],
            &[
                k("0", Insert::Text("0"), None, KeyKind::Digit),
                k(".", Insert::Text("."), None, KeyKind::Digit),
                k(
                    "⏎",
                    Insert::Text("\n"),
                    Some("key-hint-newline"),
                    KeyKind::Operator,
                ),
                spanning(k(
                    "=",
                    Insert::Submit,
                    Some("key-hint-equals"),
                    KeyKind::Equals,
                )),
            ],
        ],
    },
    KeypadBank {
        name: "trig",
        id: "trig",
        label: "trig",
        i18n: "keypad-tab-trig",
        keys: &[
            &[
                k(
                    "sin",
                    Insert::Call("sin"),
                    Some("key-hint-sin"),
                    KeyKind::Function,
                ),
                k(
                    "cos",
                    Insert::Call("cos"),
                    Some("key-hint-cos"),
                    KeyKind::Function,
                ),
                k(
                    "tan",
                    Insert::Call("tan"),
                    Some("key-hint-tan"),
                    KeyKind::Function,
                ),
                k(
                    "asin",
                    Insert::Call("asin"),
                    Some("key-hint-asin"),
                    KeyKind::Function,
                ),
                k(
                    "acos",
                    Insert::Call("acos"),
                    Some("key-hint-acos"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "atan",
                    Insert::Call("atan"),
                    Some("key-hint-atan"),
                    KeyKind::Function,
                ),
                k(
                    "sinh",
                    Insert::Call("sinh"),
                    Some("key-hint-sinh"),
                    KeyKind::Function,
                ),
                k(
                    "cosh",
                    Insert::Call("cosh"),
                    Some("key-hint-cosh"),
                    KeyKind::Function,
                ),
                k(
                    "tanh",
                    Insert::Call("tanh"),
                    Some("key-hint-tanh"),
                    KeyKind::Function,
                ),
                k(
                    "asinh",
                    Insert::Call("asinh"),
                    Some("key-hint-asinh"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "acosh",
                    Insert::Call("acosh"),
                    Some("key-hint-acosh"),
                    KeyKind::Function,
                ),
                k(
                    "atanh",
                    Insert::Call("atanh"),
                    Some("key-hint-atanh"),
                    KeyKind::Function,
                ),
                k(
                    "deg",
                    Insert::Call("deg"),
                    Some("key-hint-deg"),
                    KeyKind::Function,
                ),
                k(
                    "rad",
                    Insert::Call("rad"),
                    Some("key-hint-rad"),
                    KeyKind::Function,
                ),
                k(
                    "atan2",
                    Insert::Call("atan2"),
                    Some("key-hint-atan2"),
                    KeyKind::Function,
                ),
            ],
        ],
    },
    KeypadBank {
        name: "fn",
        id: "func",
        label: "ƒ",
        i18n: "keypad-tab-func",
        keys: &[
            &[
                k(
                    "ln",
                    Insert::Call("ln"),
                    Some("key-hint-ln"),
                    KeyKind::Function,
                ),
                k(
                    "log",
                    Insert::Call("log"),
                    Some("key-hint-log"),
                    KeyKind::Function,
                ),
                k(
                    "log2",
                    Insert::Call("log2"),
                    Some("key-hint-log2"),
                    KeyKind::Function,
                ),
                k(
                    "logb",
                    Insert::Call("logb"),
                    Some("key-hint-logb"),
                    KeyKind::Function,
                ),
                k(
                    "exp",
                    Insert::Call("exp"),
                    Some("key-hint-exp"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "sqrt",
                    Insert::Call("sqrt"),
                    Some("key-hint-sqrt"),
                    KeyKind::Function,
                ),
                k(
                    "cbrt",
                    Insert::Call("cbrt"),
                    Some("key-hint-cbrt"),
                    KeyKind::Function,
                ),
                k(
                    "root",
                    Insert::Call("root"),
                    Some("key-hint-root"),
                    KeyKind::Function,
                ),
                k(
                    "hypot",
                    Insert::Call("hypot"),
                    Some("key-hint-hypot"),
                    KeyKind::Function,
                ),
                k(
                    "abs",
                    Insert::Call("abs"),
                    Some("key-hint-abs"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "floor",
                    Insert::Call("floor"),
                    Some("key-hint-floor"),
                    KeyKind::Function,
                ),
                k(
                    "ceil",
                    Insert::Call("ceil"),
                    Some("key-hint-ceil"),
                    KeyKind::Function,
                ),
                k(
                    "round",
                    Insert::Call("round"),
                    Some("key-hint-round"),
                    KeyKind::Function,
                ),
                k(
                    "trunc",
                    Insert::Call("trunc"),
                    Some("key-hint-trunc"),
                    KeyKind::Function,
                ),
                k(
                    "sign",
                    Insert::Call("sign"),
                    Some("key-hint-sign"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "min",
                    Insert::Call("min"),
                    Some("key-hint-min"),
                    KeyKind::Function,
                ),
                k(
                    "max",
                    Insert::Call("max"),
                    Some("key-hint-max"),
                    KeyKind::Function,
                ),
                k(
                    "re",
                    Insert::Call("re"),
                    Some("key-hint-re"),
                    KeyKind::Function,
                ),
                k(
                    "im",
                    Insert::Call("im"),
                    Some("key-hint-im"),
                    KeyKind::Function,
                ),
                k(
                    "arg",
                    Insert::Call("arg"),
                    Some("key-hint-arg"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "conj",
                    Insert::Call("conj"),
                    Some("key-hint-conj"),
                    KeyKind::Function,
                ),
                k(
                    "derivative",
                    Insert::Call("derivative"),
                    Some("key-hint-derivative"),
                    KeyKind::Function,
                ),
                k(
                    "integral",
                    Insert::Call("integral"),
                    Some("key-hint-integral"),
                    KeyKind::Function,
                ),
            ],
        ],
    },
    KeypadBank {
        name: "num",
        id: "num",
        label: "nΣ",
        i18n: "keypad-tab-num",
        keys: &[
            &[
                k(
                    "gcd",
                    Insert::Call("gcd"),
                    Some("key-hint-gcd"),
                    KeyKind::Function,
                ),
                k(
                    "lcm",
                    Insert::Call("lcm"),
                    Some("key-hint-lcm"),
                    KeyKind::Function,
                ),
                k(
                    "mod",
                    Insert::Call("mod"),
                    Some("key-hint-mod"),
                    KeyKind::Function,
                ),
                k(
                    "fact",
                    Insert::Call("fact"),
                    Some("key-hint-fact"),
                    KeyKind::Function,
                ),
                k(
                    "ncr",
                    Insert::Call("ncr"),
                    Some("key-hint-ncr"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "npr",
                    Insert::Call("npr"),
                    Some("key-hint-npr"),
                    KeyKind::Function,
                ),
                k(
                    "sum",
                    Insert::Call("sum"),
                    Some("key-hint-sum"),
                    KeyKind::Function,
                ),
                k(
                    "product",
                    Insert::Call("product"),
                    Some("key-hint-product"),
                    KeyKind::Function,
                ),
                k(
                    "mean",
                    Insert::Call("mean"),
                    Some("key-hint-mean"),
                    KeyKind::Function,
                ),
                k(
                    "median",
                    Insert::Call("median"),
                    Some("key-hint-median"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "variance",
                    Insert::Call("variance"),
                    Some("key-hint-variance"),
                    KeyKind::Function,
                ),
                k(
                    "stdev",
                    Insert::Call("stdev"),
                    Some("key-hint-stdev"),
                    KeyKind::Function,
                ),
                k(
                    "%",
                    Insert::Text("%"),
                    Some("key-hint-percent"),
                    KeyKind::Operator,
                ),
                k(
                    "randint",
                    Insert::Call("randint"),
                    Some("key-hint-randint"),
                    KeyKind::Function,
                ),
                k(
                    "random",
                    Insert::Call("random"),
                    Some("key-hint-random"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "randseed",
                    Insert::Call("randseed"),
                    Some("key-hint-randseed"),
                    KeyKind::Function,
                ),
                k(
                    "randn",
                    Insert::Call("randn"),
                    Some("key-hint-randn"),
                    KeyKind::Function,
                ),
            ],
        ],
    },
    KeypadBank {
        name: "data",
        id: "data",
        label: "data",
        i18n: "keypad-tab-data",
        keys: &[
            &[
                k(
                    "[",
                    Insert::Text("["),
                    Some("key-hint-lsqb"),
                    KeyKind::Operator,
                ),
                k(
                    "]",
                    Insert::Text("]"),
                    Some("key-hint-rsqb"),
                    KeyKind::Operator,
                ),
                k(
                    "{",
                    Insert::Text("{"),
                    Some("key-hint-lbrace"),
                    KeyKind::Operator,
                ),
                k(
                    "}",
                    Insert::Text("}"),
                    Some("key-hint-rbrace"),
                    KeyKind::Operator,
                ),
                k(
                    "\"",
                    Insert::Text("\""),
                    Some("key-hint-quote"),
                    KeyKind::Operator,
                ),
            ],
            &[
                k(
                    "det",
                    Insert::Call("det"),
                    Some("key-hint-det"),
                    KeyKind::Function,
                ),
                k(
                    "inv",
                    Insert::Call("inv"),
                    Some("key-hint-inv"),
                    KeyKind::Function,
                ),
                k(
                    "transpose",
                    Insert::Call("transpose"),
                    Some("key-hint-transpose"),
                    KeyKind::Function,
                ),
                k(
                    "rref",
                    Insert::Call("rref"),
                    Some("key-hint-rref"),
                    KeyKind::Function,
                ),
                k(
                    "dim",
                    Insert::Call("dim"),
                    Some("key-hint-dim"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "str",
                    Insert::Call("str"),
                    Some("key-hint-str"),
                    KeyKind::Function,
                ),
                k(
                    "len",
                    Insert::Call("len"),
                    Some("key-hint-len"),
                    KeyKind::Function,
                ),
                k(
                    "upper",
                    Insert::Call("upper"),
                    Some("key-hint-upper"),
                    KeyKind::Function,
                ),
                k(
                    "lower",
                    Insert::Call("lower"),
                    Some("key-hint-lower"),
                    KeyKind::Function,
                ),
                k(
                    "trim",
                    Insert::Call("trim"),
                    Some("key-hint-trim"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "substr",
                    Insert::Call("substr"),
                    Some("key-hint-substr"),
                    KeyKind::Function,
                ),
                k(
                    "split",
                    Insert::Call("split"),
                    Some("key-hint-split"),
                    KeyKind::Function,
                ),
                k(
                    "join",
                    Insert::Call("join"),
                    Some("key-hint-join"),
                    KeyKind::Function,
                ),
                k(
                    "find",
                    Insert::Call("find"),
                    Some("key-hint-find"),
                    KeyKind::Function,
                ),
                k(
                    "replace",
                    Insert::Call("replace"),
                    Some("key-hint-replace"),
                    KeyKind::Function,
                ),
            ],
            &[k(
                "fixed",
                Insert::Call("fixed"),
                Some("key-hint-fixed"),
                KeyKind::Function,
            )],
        ],
    },
    KeypadBank {
        name: "dist",
        id: "dist",
        label: "dist",
        i18n: "keypad-tab-dist",
        keys: &[
            &[
                k(
                    "linreg",
                    Insert::Call("linreg"),
                    Some("key-hint-linreg"),
                    KeyKind::Function,
                ),
                k(
                    "quadreg",
                    Insert::Call("quadreg"),
                    Some("key-hint-quadreg"),
                    KeyKind::Function,
                ),
                k(
                    "expreg",
                    Insert::Call("expreg"),
                    Some("key-hint-expreg"),
                    KeyKind::Function,
                ),
                k(
                    "powreg",
                    Insert::Call("powreg"),
                    Some("key-hint-powreg"),
                    KeyKind::Function,
                ),
                k(
                    "logreg",
                    Insert::Call("logreg"),
                    Some("key-hint-logreg"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "anova",
                    Insert::Call("anova"),
                    Some("key-hint-anova"),
                    KeyKind::Function,
                ),
                k(
                    "ttestpaired",
                    Insert::Call("ttestpaired"),
                    Some("key-hint-ttestpaired"),
                    KeyKind::Function,
                ),
                k(
                    "normcdf",
                    Insert::Call("normcdf"),
                    Some("key-hint-normcdf"),
                    KeyKind::Function,
                ),
                k(
                    "normpdf",
                    Insert::Call("normpdf"),
                    Some("key-hint-normpdf"),
                    KeyKind::Function,
                ),
                k(
                    "invnorm",
                    Insert::Call("invnorm"),
                    Some("key-hint-invnorm"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "tcdf",
                    Insert::Call("tcdf"),
                    Some("key-hint-tcdf"),
                    KeyKind::Function,
                ),
                k(
                    "tpdf",
                    Insert::Call("tpdf"),
                    Some("key-hint-tpdf"),
                    KeyKind::Function,
                ),
                k(
                    "invt",
                    Insert::Call("invt"),
                    Some("key-hint-invt"),
                    KeyKind::Function,
                ),
                k(
                    "ttest",
                    Insert::Call("ttest"),
                    Some("key-hint-ttest"),
                    KeyKind::Function,
                ),
                k(
                    "tinterval",
                    Insert::Call("tinterval"),
                    Some("key-hint-tinterval"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "ztest",
                    Insert::Call("ztest"),
                    Some("key-hint-ztest"),
                    KeyKind::Function,
                ),
                k(
                    "zinterval",
                    Insert::Call("zinterval"),
                    Some("key-hint-zinterval"),
                    KeyKind::Function,
                ),
                k(
                    "binomcdf",
                    Insert::Call("binomcdf"),
                    Some("key-hint-binomcdf"),
                    KeyKind::Function,
                ),
                k(
                    "binompdf",
                    Insert::Call("binompdf"),
                    Some("key-hint-binompdf"),
                    KeyKind::Function,
                ),
                k(
                    "poissoncdf",
                    Insert::Call("poissoncdf"),
                    Some("key-hint-poissoncdf"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "poissonpdf",
                    Insert::Call("poissonpdf"),
                    Some("key-hint-poissonpdf"),
                    KeyKind::Function,
                ),
                k(
                    "chi2cdf",
                    Insert::Call("chi2cdf"),
                    Some("key-hint-chi2cdf"),
                    KeyKind::Function,
                ),
                k(
                    "chi2pdf",
                    Insert::Call("chi2pdf"),
                    Some("key-hint-chi2pdf"),
                    KeyKind::Function,
                ),
                k(
                    "invchi2",
                    Insert::Call("invchi2"),
                    Some("key-hint-invchi2"),
                    KeyKind::Function,
                ),
            ],
        ],
    },
    KeypadBank {
        name: "fin",
        id: "fin",
        label: "$",
        i18n: "keypad-tab-fin",
        keys: &[
            &[
                k(
                    "tvm_n",
                    Insert::Call("tvm_n"),
                    Some("key-hint-tvm_n"),
                    KeyKind::Function,
                ),
                k(
                    "tvm_i",
                    Insert::Call("tvm_i"),
                    Some("key-hint-tvm_i"),
                    KeyKind::Function,
                ),
                k(
                    "tvm_pv",
                    Insert::Call("tvm_pv"),
                    Some("key-hint-tvm_pv"),
                    KeyKind::Function,
                ),
                k(
                    "tvm_pmt",
                    Insert::Call("tvm_pmt"),
                    Some("key-hint-tvm_pmt"),
                    KeyKind::Function,
                ),
                k(
                    "tvm_fv",
                    Insert::Call("tvm_fv"),
                    Some("key-hint-tvm_fv"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "npv",
                    Insert::Call("npv"),
                    Some("key-hint-npv"),
                    KeyKind::Function,
                ),
                k(
                    "irr",
                    Insert::Call("irr"),
                    Some("key-hint-irr"),
                    KeyKind::Function,
                ),
                k(
                    "amort",
                    Insert::Call("amort"),
                    Some("key-hint-amort"),
                    KeyKind::Function,
                ),
                k(
                    "compound_interest",
                    Insert::Call("compound_interest"),
                    Some("key-hint-compound_interest"),
                    KeyKind::Function,
                ),
                k(
                    "simple_interest",
                    Insert::Call("simple_interest"),
                    Some("key-hint-simple_interest"),
                    KeyKind::Function,
                ),
            ],
        ],
    },
    KeypadBank {
        name: "0x",
        id: "conv",
        label: "0x",
        i18n: "keypad-tab-conv",
        keys: &[
            &[
                k(
                    "frac",
                    Insert::Call("frac"),
                    Some("key-hint-frac"),
                    KeyKind::Function,
                ),
                k(
                    "dec",
                    Insert::Call("dec"),
                    Some("key-hint-dec"),
                    KeyKind::Function,
                ),
                k(
                    "big",
                    Insert::Call("big"),
                    Some("key-hint-big"),
                    KeyKind::Function,
                ),
                k(
                    "bin",
                    Insert::Call("bin"),
                    Some("key-hint-bin"),
                    KeyKind::Function,
                ),
                k(
                    "oct",
                    Insert::Call("oct"),
                    Some("key-hint-oct"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "hex",
                    Insert::Call("hex"),
                    Some("key-hint-hex"),
                    KeyKind::Function,
                ),
                k(
                    "!",
                    Insert::Text("!"),
                    Some("key-hint-fact"),
                    KeyKind::Function,
                ),
            ],
        ],
    },
    KeypadBank {
        name: "var",
        id: "const",
        label: "π∇",
        i18n: "keypad-tab-const",
        keys: &[
            &[
                k(
                    "pi",
                    Insert::Text("pi"),
                    Some("key-hint-pi"),
                    KeyKind::Function,
                ),
                k(
                    "e",
                    Insert::Text("e"),
                    Some("key-hint-e"),
                    KeyKind::Function,
                ),
                k(
                    "tau",
                    Insert::Text("tau"),
                    Some("key-hint-tau"),
                    KeyKind::Function,
                ),
                k(
                    "phi",
                    Insert::Text("phi"),
                    Some("key-hint-phi"),
                    KeyKind::Function,
                ),
                k(
                    "x",
                    Insert::Text("x"),
                    Some("key-hint-x"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "t",
                    Insert::Text("t"),
                    Some("key-hint-t"),
                    KeyKind::Function,
                ),
                k(
                    "ans",
                    Insert::Text("ans"),
                    Some("key-hint-ans"),
                    KeyKind::Function,
                ),
                k(
                    "graph",
                    Insert::Text("graph "),
                    Some("key-hint-graph"),
                    KeyKind::Function,
                ),
                k(
                    "graph3d",
                    Insert::Text("graph3d "),
                    Some("key-hint-graph3d"),
                    KeyKind::Function,
                ),
                k(
                    "solar3d",
                    Insert::Text("solar3d "),
                    Some("key-hint-solar3d"),
                    KeyKind::Function,
                ),
            ],
            &[k(
                "table",
                Insert::Text("table "),
                Some("key-hint-table"),
                KeyKind::Function,
            )],
        ],
    },
    KeypadBank {
        name: "astro",
        id: "astro",
        label: "☉",
        i18n: "keypad-tab-astro",
        keys: &[
            &[
                k(
                    "jd",
                    Insert::Call("jd"),
                    Some("key-hint-jd"),
                    KeyKind::Function,
                ),
                k(
                    "mjd",
                    Insert::Call("mjd"),
                    Some("key-hint-mjd"),
                    KeyKind::Function,
                ),
                k(
                    "date",
                    Insert::Call("date"),
                    Some("key-hint-date"),
                    KeyKind::Function,
                ),
                k(
                    "time",
                    Insert::Call("time"),
                    Some("key-hint-time"),
                    KeyKind::Function,
                ),
                k(
                    "iso",
                    Insert::Call("iso"),
                    Some("key-hint-iso"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "now",
                    Insert::Call("now"),
                    Some("key-hint-now"),
                    KeyKind::Function,
                ),
                k(
                    "delta_t",
                    Insert::Call("delta_t"),
                    Some("key-hint-delta_t"),
                    KeyKind::Function,
                ),
                k(
                    "lst",
                    Insert::Call("lst"),
                    Some("key-hint-lst"),
                    KeyKind::Function,
                ),
                k(
                    "hms2deg",
                    Insert::Call("hms2deg"),
                    Some("key-hint-hms2deg"),
                    KeyKind::Function,
                ),
                k(
                    "dms2deg",
                    Insert::Call("dms2deg"),
                    Some("key-hint-dms2deg"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "deg2hms",
                    Insert::Call("deg2hms"),
                    Some("key-hint-deg2hms"),
                    KeyKind::Function,
                ),
                k(
                    "deg2dms",
                    Insert::Call("deg2dms"),
                    Some("key-hint-deg2dms"),
                    KeyKind::Function,
                ),
                k(
                    "kepler",
                    Insert::Call("kepler"),
                    Some("key-hint-kepler"),
                    KeyKind::Function,
                ),
                k(
                    "ra",
                    Insert::Call("ra"),
                    Some("key-hint-ra"),
                    KeyKind::Function,
                ),
                k(
                    "decl",
                    Insert::Call("decl"),
                    Some("key-hint-decl"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "dist",
                    Insert::Call("dist"),
                    Some("key-hint-dist"),
                    KeyKind::Function,
                ),
                k(
                    "alt",
                    Insert::Call("alt"),
                    Some("key-hint-alt"),
                    KeyKind::Function,
                ),
                k(
                    "az",
                    Insert::Call("az"),
                    Some("key-hint-az"),
                    KeyKind::Function,
                ),
                k(
                    "rise",
                    Insert::Call("rise"),
                    Some("key-hint-rise"),
                    KeyKind::Function,
                ),
                k(
                    "set",
                    Insert::Call("set"),
                    Some("key-hint-set"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "transit",
                    Insert::Call("transit"),
                    Some("key-hint-transit"),
                    KeyKind::Function,
                ),
                k(
                    "mag",
                    Insert::Call("mag"),
                    Some("key-hint-mag"),
                    KeyKind::Function,
                ),
                k(
                    "phase",
                    Insert::Call("phase"),
                    Some("key-hint-phase"),
                    KeyKind::Function,
                ),
                k(
                    "illum",
                    Insert::Call("illum"),
                    Some("key-hint-illum"),
                    KeyKind::Function,
                ),
                k(
                    "diam",
                    Insert::Call("diam"),
                    Some("key-hint-diam"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "airmass",
                    Insert::Call("airmass"),
                    Some("key-hint-airmass"),
                    KeyKind::Function,
                ),
                k(
                    "dawes",
                    Insert::Call("dawes"),
                    Some("key-hint-dawes"),
                    KeyKind::Function,
                ),
                k(
                    "dist_mod",
                    Insert::Call("dist_mod"),
                    Some("key-hint-dist_mod"),
                    KeyKind::Function,
                ),
                k(
                    "mag2jy",
                    Insert::Call("mag2jy"),
                    Some("key-hint-mag2jy"),
                    KeyKind::Function,
                ),
                k(
                    "jy2mag",
                    Insert::Call("jy2mag"),
                    Some("key-hint-jy2mag"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "march_equinox",
                    Insert::Call("march_equinox"),
                    Some("key-hint-march_equinox"),
                    KeyKind::Function,
                ),
                k(
                    "june_solstice",
                    Insert::Call("june_solstice"),
                    Some("key-hint-june_solstice"),
                    KeyKind::Function,
                ),
                k(
                    "september_equinox",
                    Insert::Call("september_equinox"),
                    Some("key-hint-september_equinox"),
                    KeyKind::Function,
                ),
                k(
                    "december_solstice",
                    Insert::Call("december_solstice"),
                    Some("key-hint-december_solstice"),
                    KeyKind::Function,
                ),
                k(
                    "au",
                    Insert::Text("au"),
                    Some("key-hint-au"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "pc",
                    Insert::Text("pc"),
                    Some("key-hint-pc"),
                    KeyKind::Function,
                ),
                k(
                    "ly",
                    Insert::Text("ly"),
                    Some("key-hint-ly"),
                    KeyKind::Function,
                ),
                k(
                    "c",
                    Insert::Text("c"),
                    Some("key-hint-c"),
                    KeyKind::Function,
                ),
                k(
                    "g",
                    Insert::Text("g"),
                    Some("key-hint-g"),
                    KeyKind::Function,
                ),
                k(
                    "h",
                    Insert::Text("h"),
                    Some("key-hint-h"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "h_bar",
                    Insert::Text("h_bar"),
                    Some("key-hint-h_bar"),
                    KeyKind::Function,
                ),
                k(
                    "k_b",
                    Insert::Text("k_b"),
                    Some("key-hint-k_b"),
                    KeyKind::Function,
                ),
                k(
                    "sigma_sb",
                    Insert::Text("sigma_sb"),
                    Some("key-hint-sigma_sb"),
                    KeyKind::Function,
                ),
                k(
                    "m_sun",
                    Insert::Text("m_sun"),
                    Some("key-hint-m_sun"),
                    KeyKind::Function,
                ),
                k(
                    "r_sun",
                    Insert::Text("r_sun"),
                    Some("key-hint-r_sun"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "l_sun",
                    Insert::Text("l_sun"),
                    Some("key-hint-l_sun"),
                    KeyKind::Function,
                ),
                k(
                    "m_earth",
                    Insert::Text("m_earth"),
                    Some("key-hint-m_earth"),
                    KeyKind::Function,
                ),
                k(
                    "r_earth",
                    Insert::Text("r_earth"),
                    Some("key-hint-r_earth"),
                    KeyKind::Function,
                ),
                k(
                    "AU",
                    Insert::Text(" AU"),
                    Some("key-hint-u-au"),
                    KeyKind::Function,
                ),
                k(
                    "pc·",
                    Insert::Text(" pc"),
                    Some("key-hint-u-pc"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "ly·",
                    Insert::Text(" ly"),
                    Some("key-hint-u-ly"),
                    KeyKind::Function,
                ),
                k(
                    "deg·",
                    Insert::Text(" deg"),
                    Some("key-hint-u-deg"),
                    KeyKind::Function,
                ),
                k(
                    "arcmin·",
                    Insert::Text(" arcmin"),
                    Some("key-hint-u-arcmin"),
                    KeyKind::Function,
                ),
                k(
                    "arcsec·",
                    Insert::Text(" arcsec"),
                    Some("key-hint-u-arcsec"),
                    KeyKind::Function,
                ),
                k(
                    "min·",
                    Insert::Text(" min"),
                    Some("key-hint-u-min"),
                    KeyKind::Function,
                ),
            ],
            &[
                k(
                    "hr·",
                    Insert::Text(" hr"),
                    Some("key-hint-u-hr"),
                    KeyKind::Function,
                ),
                k(
                    "d·",
                    Insert::Text(" d"),
                    Some("key-hint-u-d"),
                    KeyKind::Function,
                ),
                k(
                    "yr·",
                    Insert::Text(" yr"),
                    Some("key-hint-u-yr"),
                    KeyKind::Function,
                ),
                k(
                    "Jy",
                    Insert::Text(" Jy"),
                    Some("key-hint-u-jy"),
                    KeyKind::Function,
                ),
            ],
        ],
    },
];

/// The keypad banks, in the order every frontend paints them.
pub fn keypad_banks() -> &'static [KeypadBank] {
    BANKS
}

/// The FTL key of a keypad token's meaning (ADR-0039), found by its
/// display label: for callers that hold a label and not the key, such as
/// the TUI's public key-help surface. `None` for the self-evident digit
/// keys.
pub fn keypad_hint_key(label: &str) -> Option<&'static str> {
    BANKS
        .iter()
        .flat_map(|b| b.keys.iter())
        .flat_map(|r| r.iter())
        .find(|k| k.label == label)
        .and_then(|k| k.hint)
}
