// The Prism grammar for epher, beside the TextMate grammar in this
// directory. It mirrors clients/shared/epher.tmLanguage.json (scope
// source.epher) category for category, and needs no build step: it
// imports nothing, so a host passes it to Prism itself.
//
// When epher.tmLanguage.json changes, re-check here: the keyword lists
// (control, including the for-loop stride step, declaration, word
// operators, solve, the statement commands), the escape set, the
// number forms (decimal, scientific, based 0b/0o/0x, imaginary i/j/k,
// leading-dot decimal), the unit rule and its exclusions, and the call
// adjacency.
//
// Prism applies token types in definition order over the whole text,
// where TextMate takes the leftmost match. Comments and strings are
// therefore greedy and first: a comment marker inside a string stays
// string content, and a quote inside a comment stays comment content.

// The number forms the unit rule and the number rule share. The
// trailing boundary is added by each rule: a unit follows at once.
const BASED = String.raw`0[bBoOxX][0-9a-fA-F]+`;
const DECIMAL = String.raw`\d+(?:\.\d+)?(?:[eE][+-]?\d+)?|\.\d+`;
const NUMBER_FORMS = String.raw`(?:${BASED}|${DECIMAL})[ijk]?`;

// The unit rule reads the number before the unit, so the number must
// be maximal and must start at a number, not inside one: without the
// guards the regex gives back digits and reads the tail as a unit
// (1e-3 as 1 and unit e, 0x1f as 0x1 and unit f) or starts at the 1
// inside 0x1f. A based number keeps every hex digit, a decimal keeps
// an exponent before a following unit can form, and the boundary
// group rejects a preceding word character or dot.
const UNIT_NUMBER = String.raw`(?:${BASED}(?![0-9a-fA-F])|(?!0[bBoOxX])${DECIMAL})(?![eE][+-]?\d)[ijk]?`;

// Words that are never a unit: the keywords and the imaginary units.
// This is the TextMate grammar's exclusion list.
const UNIT_EXCLUSIONS = String.raw`and|or|not|xor|if|then|else|for|to|in|do|while|end|return|break|continue|step|def|const|share|solve|i|j|k`;

const grammar = {
  // TextMate: comment.block, comment.line.double-slash,
  // comment.line.number-sign. Greedy so a comment found inside a
  // string is undone when the string token is built below.
  comment: [
    { pattern: /\/\*[\s\S]*?\*\//, greedy: true },
    { pattern: /\/\/.*/, greedy: true },
    { pattern: /#.*/, greedy: true },
  ],

  // string.quoted.double with constant.character.escape: the five
  // escapes the language defines. An unknown backslash is left plain
  // but does not end the string, the usual Prism approximation.
  string: {
    pattern: /"(?:[^"\\]|\\.)*"/,
    greedy: true,
    inside: { escape: /\\[ntr\\"]/ },
  },

  // The name being defined, with or without a parameter list. Prism
  // has no captures, so the whole match is one def-name token whose
  // inside gives the TextMate captures: the keyword and the function.
  'def-name': {
    pattern: /\bdef[ \t]+[A-Za-z_]\w*/,
    inside: {
      keyword: /\bdef\b/,
      function: /[A-Za-z_]\w*/,
    },
  },

  // keyword.control, keyword.declaration, keyword.other (solve) and
  // the statement commands. Statement commands (graph, graph3d,
  // solar3d, save, table) are not grammar keywords, but a line opening
  // with one is a shell-level statement, so the conservative grammar
  // colours it like a keyword. The language server's statement-start
  // rule is the exact one; line start is the grammar's approximation.
  // The statement pattern is greedy so ^ means a real line start, not
  // the start of the plain text left after an earlier token.
  keyword: [
    /\b(?:if|then|else|for|to|in|do|while|end|return|break|continue|step)\b/,
    /\b(?:def|const|share)\b/,
    /\bsolve\b/,
    {
      pattern: /(^[ \t]*)(?:graph3d|solar3d|graph|save|table)\b/m,
      lookbehind: true,
      greedy: true,
    },
  ],

  // variable.other.unit: the m in 2 m, the h in 3.5h. A word after a
  // number with only blanks between, never a keyword and never an
  // imaginary unit, and never across a newline. This is the baseline
  // spelling; the language server's unit tokens are the exact rule.
  // lookbehind drops the number, which the rule below then colours.
  unit: {
    pattern: new RegExp(
      `((?:^|[^\\w.])${UNIT_NUMBER}[ \\t]*)(?!(?:${UNIT_EXCLUSIONS})\\b)([A-Za-z_]\\w*)\\b`,
    ),
    lookbehind: true,
  },

  // constant.numeric: decimal, scientific, based (0b/0o/0x),
  // imaginary (i, j, k), and a leading-dot decimal.
  number: new RegExp(`${NUMBER_FORMS}\\b`),

  // entity.name.function: a name followed by a paren is a call; the
  // parser reads the same adjacency.
  function: /\b[A-Za-z_]\w*(?=[ \t]*\()/,

  // keyword.operator.word, then keyword.operator. Multi-character
  // operators lead so they win over their first character.
  operator: [
    /\b(?:and|or|not|xor)\b/,
    /<<|>>|<=|>=|==|!=|->|[-+*\/^%<>=!&|~]/,
  ],

  // punctuation.separator and meta.bracket. Bracket tokens carry the
  // punctuation alias so a stock Prism theme colours them.
  punctuation: /[,;:]/,
  bracket: { pattern: /[()\[\]{}]/, alias: 'punctuation' },
};

export default grammar;
