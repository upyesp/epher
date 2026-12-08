// Tokenizes one representative snippet per category and asserts the
// token names against the shared TextMate grammar
// (epher.tmLanguage.json beside this file). The expectations below are
// written from that grammar, not from the tokenizer's output.
import test from 'node:test';
import assert from 'node:assert/strict';
import Prism from 'prismjs';
import grammar from './epher.prism.js';

Prism.languages.epher = grammar;

// Every token, in source order, as [type, text]. A container token
// (a string with escapes, `def name`) is listed before its children.
function flatten(node, out = []) {
  if (typeof node === 'string') {
    return out;
  }
  if (Array.isArray(node)) {
    for (const child of node) {
      flatten(child, out);
    }
    return out;
  }
  out.push([node.type, textOf(node)]);
  if (Array.isArray(node.content)) {
    flatten(node.content, out);
  }
  return out;
}

function textOf(node) {
  if (typeof node === 'string') {
    return node;
  }
  if (typeof node.content === 'string') {
    return node.content;
  }
  return node.content.map(textOf).join('');
}

function tokensOf(source, type) {
  return flatten(Prism.tokenize(source, Prism.languages.epher))
    .filter(([tokenType]) => tokenType === type)
    .map(([, text]) => text);
}

test('comments: block, double slash and hash', () => {
  const source = '// line\n# hash\n/* block */\n/* "not a string" */';

  assert.deepEqual(tokensOf(source, 'comment'), [
    '// line',
    '# hash',
    '/* block */',
    '/* "not a string" */',
  ]);
  // The quote inside the block comment is a comment, as in TextMate.
  assert.deepEqual(tokensOf(source, 'string'), []);
});

test('strings: double quoted, with escapes, and not a comment source', () => {
  const source = 's = "a\\tb\\"c"  // tail';

  assert.deepEqual(tokensOf(source, 'string'), ['"a\\tb\\"c"']);
  assert.deepEqual(tokensOf(source, 'escape'), ['\\t', '\\"']);
  assert.deepEqual(tokensOf(source, 'comment'), ['// tail']);

  // A comment marker inside a string stays string content.
  assert.deepEqual(tokensOf('"http://x # y"', 'string'), ['"http://x # y"']);
  assert.deepEqual(tokensOf('"http://x # y"', 'comment'), []);
});

test('def name: the name being defined is a function', () => {
  const source = 'def area(r) = 3.14 * r * r';

  assert.deepEqual(tokensOf(source, 'def-name'), ['def area']);
  assert.deepEqual(tokensOf(source, 'function'), ['area']);
  assert.deepEqual(tokensOf(source, 'keyword'), ['def']);
});

test('keywords: control, including the for-loop stride step', () => {
  const source =
    'if a then b else c for d to e in f step 2 do g while h end\nreturn i\nbreak\ncontinue';

  assert.deepEqual(tokensOf(source, 'keyword'), [
    'if',
    'then',
    'else',
    'for',
    'to',
    'in',
    'step',
    'do',
    'while',
    'end',
    'return',
    'break',
    'continue',
  ]);
});

test('keywords: step is a control keyword and never a unit', () => {
  const source = 'for i in 1 to 5 step 2 do f';

  assert.deepEqual(tokensOf(source, 'keyword'), ['for', 'in', 'to', 'step', 'do']);
  assert.deepEqual(tokensOf(source, 'unit'), []);
});

test('keywords: declaration', () => {
  const source = 'def f(x) = x\nconst y = 2\nshare a, b';

  assert.deepEqual(tokensOf(source, 'keyword'), ['def', 'const', 'share']);
});

test('keywords: word operators are operators', () => {
  const source = 'a and b or not c xor d';

  assert.deepEqual(tokensOf(source, 'operator'), ['and', 'or', 'not', 'xor']);
  assert.deepEqual(tokensOf(source, 'keyword'), []);
});

test('keywords: solve', () => {
  assert.deepEqual(tokensOf('solve x = 2', 'keyword'), ['solve']);
});

test('keywords: statement commands colour at line start only', () => {
  const source = 'graph a\ngraph3d b\nsolar3d c\nsave "x"\ntable d';

  assert.deepEqual(tokensOf(source, 'keyword'), [
    'graph',
    'graph3d',
    'solar3d',
    'save',
    'table',
  ]);
  // A leading indent is not part of the token.
  assert.deepEqual(tokensOf('  save "x"', 'keyword'), ['save']);
  // The same word mid-statement is an ordinary name, the TextMate
  // grammar's line-start approximation. A token before it on the line
  // does not open a new line, so it stays a name too.
  assert.deepEqual(tokensOf('a = graph', 'keyword'), []);
  assert.deepEqual(tokensOf('x = 1 /* c */ save y', 'keyword'), []);
  assert.deepEqual(tokensOf('x = 1 /* c */\nsave y', 'keyword'), ['save']);
});

test('numbers: decimal, scientific, based, imaginary and leading dot', () => {
  const source =
    'a = 42 + 3.5 + 1e-3 + 0x1f + 0b1010 + 0o17 + 2i + 3j + 4k + .5';

  assert.deepEqual(tokensOf(source, 'number'), [
    '42',
    '3.5',
    '1e-3',
    '0x1f',
    '0b1010',
    '0o17',
    '2i',
    '3j',
    '4k',
    '.5',
  ]);
});

test('units: a word after a number, never a keyword or i, j, k', () => {
  const source = 'a = 2 m\nb = 3.5h\nc = 0x1F kg\nd = 2i s\ne = 2 and 3';

  assert.deepEqual(tokensOf(source, 'unit'), ['m', 'h', 'kg', 's']);
  assert.deepEqual(tokensOf(source, 'number'), [
    '2',
    '3.5',
    '0x1F',
    '2i',
    '2',
    '3',
  ]);
  assert.deepEqual(tokensOf(source, 'operator'), ['=', '=', '=', '=', '=', 'and']);
});

test('calls: a name followed by a paren, and a plain name is not a call', () => {
  assert.deepEqual(tokensOf('area(3) + sin (x)', 'function'), ['area', 'sin']);

  assert.deepEqual(tokensOf('result = 1', 'function'), []);
  assert.deepEqual(tokensOf('result = 1\nf = area', 'function'), []);
});

test('operators: symbolic', () => {
  const source =
    'a + b - c * d / e ^ f % g < h > i <= j >= k == l != m -> n << o >> p & q | r ~ s ! t';

  assert.deepEqual(tokensOf(source, 'operator'), [
    '+',
    '-',
    '*',
    '/',
    '^',
    '%',
    '<',
    '>',
    '<=',
    '>=',
    '==',
    '!=',
    '->',
    '<<',
    '>>',
    '&',
    '|',
    '~',
    '!',
  ]);
});

test('punctuation and brackets', () => {
  const source = 'f(x, [y], {z}); a : b';

  assert.deepEqual(tokensOf(source, 'punctuation'), [',', ',', ';', ':']);
  assert.deepEqual(tokensOf(source, 'bracket'), ['(', '[', ']', '{', '}', ')']);
});
