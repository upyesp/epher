# epher user guide

Welcome! epher is a programmable, scriptable calculator. The language it
runs is also called epher, and it is the same everywhere: in the calculator,
on the command line, in your code editor, and inside a markdown note. You can
use it for a quick calculation, or build up your own functions and small
programs. Everything is available in eight languages.

This guide is for complete beginners. It starts with the simplest possible
calculation and builds up to the full power of the language. Every example
shows what you type and what epher answers.

There are six ways to use epher. Pick whichever suits you:

| Version | What it is | Best when |
|---|---|---|
| **Command line** (CLI) | Text commands in a terminal | You live in a terminal and like scripts |
| **REPL** | An interactive `epher` session at the `epher>` prompt | You want quick back-and-forth without leaving the terminal |
| **Terminal UI** (TUI) | A full-screen program inside the terminal | You want a terminal app with graphs and history on screen |
| **Desktop app** | A normal desktop program with its own window | You want a regular application |
| **Web app** (PWA) | Runs in your browser, installable, works offline | You want the fastest start; no installation |
| **Editor** | The epher extension in your code editor or notes app: the language, live as you type | You write scripts as files, or keep calculations in markdown notes |

The desktop app, the command line, the REPL, and the terminal UI are one
program: a single download installs the `epher` command, which does all
four. The web app is the exception: it needs no download at all. The editor
is the other exception: the epher extension brings its own copy of the
language, so you do not need to install the calculator.

All six versions understand exactly the same language. Learn it once, use it
anywhere.

## 1. The epher language

This chapter teaches the language shared by every version of epher. In the web
app or desktop app, type an expression and press **Enter** (or click the
**=** button). In the CLI, start the session with `epher repl` and type after
the `epher>` prompt. In the TUI (`epher tui`), just type and press **Enter**. In the CLI you can also write
`epher "expression"` to evaluate one expression directly. In an editor, type it
into a `.epher` file and the answer appears beside the line (chapter 6).

### 1.1 Your first calculation

Type this:

```epher
2 + 3 * 4
```

epher answers:

```text
14
```

Multiplication is done before addition, exactly like in mathematics. That
rule is called *operator precedence*.

### 1.2 Order of operations

The full precedence order, from strongest to weakest:

1. `!` factorial and `%` percent (both postfix)
2. `^` power
3. `*` and `/` multiplication and division
4. `+` and `-` addition and subtraction

Use parentheses to change the order:

```epher
(2 + 3) * 4
```

```text
20
```

The `^` operator computes powers, and it works right-to-left:

```epher
2 ^ 10
```

```text
1024
```

```epher
2 ^ 3 ^ 2
```

```text
512
```

(`2 ^ 3 ^ 2` means `2 ^ (3 ^ 2)`, which is `2 ^ 9` = 512.)

Powers can be fractional. `2 ^ 0.5` is the square root of 2:

```epher
2 ^ 0.5
```

```text
1.41421356237
```

Subtraction and division work left-to-right:

```epher
10 - 3 - 2
```

```text
5
```

The `%` sign is a postfix operator that means "divided by 100": `5%` is
0.05. It never looks at the operators around it, so `200 + 10%` is
200.1. To increase 200 by 10%, spell the multiplication:

```epher
200 * (1 + 10%)
```

```text
220
```

### 1.3 The special numbers pi, e, tau and phi

The famous constants are built in:

```epher
pi
```

```text
3.14159265359
```

```epher
2 * pi
```

```text
6.28318530718
```

```epher
e
```

```text
2.71828182846
```

Two more: `tau` is a full turn (2 pi), and `phi` is the golden ratio:

```epher
tau
```

```text
6.28318530718
```

```epher
phi
```

```text
1.61803398875
```

### 1.4 Comparing and logic

You can compare numbers. The result is either `true` or `false`:

| Comparison | Meaning |
|---|---|
| `a > b` | a is greater than b |
| `a < b` | a is less than b |
| `a >= b` | a is greater than or equal to b |
| `a <= b` | a is less than or equal to b |
| `a == b` | a equals b (note the double `=`) |
| `a != b` | a does not equal b |

```epher
3 > 2
```

```text
true
```

```epher
1 != 2
```

```text
true
```

Combine comparisons with `and`, `or` and `not`:

```epher
3 > 2 and 2 < 3
```

```text
true
```

```epher
not 3 > 2
```

```text
false
```

### 1.5 Variables

Give a name to a value with a single `=`:

```epher
x = 5
```

```text
5
```

epher repeats the value back to you. From now on, `x` can be used anywhere:

```epher
x ^ 2
```

```text
25
```

You can change a variable whenever you like. It keeps its value until you
change it:

```epher
x = x + 1
```

```text
6
```

> Names can contain letters and underscores, like `radius` or `my_total`.
> They cannot contain spaces or start with a number.

Three names are reserved: `i`, `j` and `k`, the imaginary and quaternion units (sections 1.18 and 1.30).

The special variable `ans` always holds the previous answer, like the
`Ans` key on a pocket calculator, handy for chained calculations:

```epher
2 + 3
ans * 2
```

```text
5
10
```

One list can fill several names at once, `{a, b} = list` takes a list
apart, left to right (section 1.11 shows functions that hand back more
than one answer this way):

```epher
{a, b} = {10, 20}; a + b
```

```text
{10, 20}
30
```

A position you do not want is written `_`:

```epher
{x, _} = {7, 8}; x
```

```text
{7, 8}
7
```

### 1.6 Constants: names that never change

A *constant* is a name for a value that never changes, like the built-in
`pi`, but chosen by you. Define one with `const`:

```epher
const tax = 0.2
```

Defining a constant prints nothing - a knob is machinery, like a `def`,
not an answer. The binding is real all the same.

Use it anywhere a number can go:

```epher
100 * (1 + tax)
```

```text
120
```

The value is fixed: changing it with `=` is an error,

```epher
tax = 0.25
```

```text
error: cannot assign to constant tax
```

and so is redefining it with a different value:

```epher
const tax = 0.25
```

```text
error: constant already defined: tax
```

Constants are different from variables in one more way: like `pi`, they
work inside your own functions.

```epher
const g = 9.81
```

```epher
def weight(m) = m * g
```

```epher
weight(80)
```

```text
784.8
```

Save a constant for future sessions with `save tax`, exactly like a
function (chapter 4.4).

> A variable and a constant cannot share a name: after
> `const tax = 0.2`, `tax = ...` is always an error. Pick a fresh name or
> start a new session.

### 1.7 Strings and print

A string is text in double quotes: `"hello"`. Strings concatenate with `+`, compare with `==` and `!=`, order with `<` and `>` (dictionary order), count with `len`, and index 1-based like lists:

```epher
"hello" + " " + "world"
len("hello")
"hello"[1]
"abc" == "abd"
"apple" < "banana"
```

```text
hello world
5
h
false
true
```

A backslash inside a string starts an **escape**: `\n` is a new line, `\t`
a tab, and `\\` and `\"` are the backslash and the quote themselves, so a
string can contain a double quote:

```epher
s = "say \"hi\""
len("a\nb")
```

```text
say "hi"
3
```

**str(x)** spells one value the way the answer panel would, and **print(a, b, …)** joins its arguments with spaces into one line:

```epher
print("x =", 42)
```

```text
x = 42
```

A small library covers the rest of report writing. **upper** and **lower**
change case, **trim** strips spaces from the ends, **substr** takes a piece
(1-based, like every index), **find** reports where a text appears (0 when
it does not), **replace** swaps every copy of one text for another,
**split** breaks a text into a list at a separator, **join** glues a list
into one text, and **fixed** spells a number with exactly as many decimal
places as you ask, the zero a report wants, kept:

```epher
upper("hello")
substr("2026-09-17", 1, 4)
find("hello world", "world")
replace("2026-09-17", "-", "/")
split("a,b,c", ",")
join({1, 2, 3}, "-")
fixed(3.1, 2)
```

```text
HELLO
2026
7
2026/09/17
{a, b, c}
1-2-3
3.10
```

### 1.8 Decisions with if

`if` chooses between two values:

```epher
if 3 > 2 then 10 else 20
```

```text
10
```

The shape is always `if condition then value_if_true else value_if_false`.
The `else` part is required.

A more useful example with a variable:

```epher
price = 100
if price > 50 then 2 else 1
```

```text
100
2
```

> An `if` can compare strings too (section 1.7): both branches just have
> to be values of the same kind: numbers with numbers, strings with strings.

### 1.9 Loops with while

`while` repeats a statement as long as a condition holds:

```epher
x = 0; while x < 5 do x = x + 1; x
```

```text
0
5
```

Read that script as: *start x at 0; while x is less than 5, add 1 to x; then
show x.* The result is 5 because the loop ran five times.

> **Safety net:** epher stops any loop after 100,000 steps and shows
> `error: step limit exceeded`. That protects you from loops that would
> never end. If you see it, your condition probably never became false.

A loop can also be left on purpose: the next section adds `break` and
`continue`, and a function adds `return` (section 1.11).

### 1.10 Loops with for

`for` repeats a statement once per value, collecting the body's values into a list: over a range `start to end` (inclusive) with an optional `step`, or over the elements of a list:

```epher
for k in 1 to 5 do k^2
for x in {2, 3, 4} do 10*x
for k in 0 to 1 step 0.5 do k
```

```text
{1, 4, 9, 16, 25}
{20, 30, 40}
{0, 0.5, 1}
```

The loop variable is scoped to the loop: afterwards the name means
what it meant before, while assignments to other names inside the
body persist. With print, a loop writes readable lines:

```epher
for k in 1 to 3 do print("line", k)
```

```text
{line 1, line 2, line 3}
```

The same 100,000-step safety net bounds a for loop as a while.

**Leaving a loop early.** `break` stops the loop on the spot; the values
collected so far are the loop's answer. `continue` skips the rest of the
pass and moves to the next value. Both are statements, so they sit behind
an `if`:

```epher
for k in 1 to 6 do if mod(k, 2) == 1 then k
for k in 1 to 10 do if k == 4 then break else k
total = 0
for k in 1 to 6 do if mod(k, 2) == 0 then continue else total = total + k
total
```

```text
{1, 3, 5}
{1, 2, 3}
0
{1, 4, 9}
9
```

Read the middle one as: for k from 1 to 10, if k is 4 stop; otherwise hand
back k. The loop's answer is the values it saw before it stopped. The last
pair shows `continue` counting: the for line's collected list is the
running total - 1, then 4, then 9 - and the even passes were skipped, so
they added nothing. The final `total`, 9, is the sum of the odd values. An
`if` without an `else` contributes nothing when its condition is false,
which is how the first loop keeps only the odd values, and how a loop can
*filter* a list as well as transform it.


### 1.11 Your own functions with def

A function is a calculation with a name and parameters:

```epher
def f(x) = x ^ 2
```

Then use it:

```epher
f(7)
```

```text
49
```

Functions can take several parameters:

```epher
def area(w, h) = w * h
area(3, 4)
```

```text
12
```

You can also define a function with no parameters:

```epher
def answer() = 42
answer()
```

```text
42
```

**A body with several steps.** When one expression is not enough, give the
function a `do … end` body. The statements run one after another in order,
and the last one's value is the answer:

```epher
def hyp(a, b) do
  c = a ^ 2 + b ^ 2
  sqrt(c)
end
hyp(3, 4)
```

```text
5
```

The intermediate name `c` lives inside the call; it is not visible outside,
and two calls do not see each other's `c`.

**return: answer now.** `return value` answers immediately and skips the
rest of the body, the natural shape for a choice with an early exit:

```epher
def grade(s) do
  if s >= 90 then return "A"
  if s >= 80 then return "B"
  "C"
end
grade(95); grade(85); grade(40)
```

```text
A
B
C
```

`return` also leaves a loop that is searching, the moment it finds:

```epher
def firstsq(xs) do
  for x in xs do
    if x ^ 0.5 == floor(x ^ 0.5) then return x
  0
end
firstsq({3, 5, 9, 11}); firstsq({3, 5, 7})
```

```text
9
0
```

One rule keeps the blocks readable: the `end` always closes the function's
do, an `if`, `for`, or `while` takes no `end`. A body that ends without an
answer (say, every path returned nothing) is an error, not a silence:
epher says so and names the function.

> **More than one answer?** Give back a list, and name it in one move
> with the destructuring from section 1.5:
> `{mean, sd} = {4, 1.6}`.

### 1.12 Recursion: a function that calls itself

The most famous example is the Fibonacci numbers:

```epher
def fib(n) = if n <= 1 then n else fib(n - 1) + fib(n - 2)
```

```epher
fib(10)
```

```text
55
```

`fib(10)` is the 10th Fibonacci number. The function calls itself with
smaller arguments until it reaches `n <= 1`. This works because the
`if ... then ... else ...` form only calculates the branch it needs.

> A function's body is one expression after `=`, or a `do … end` block
> of several statements with `return` for early exits (section 1.11).
> Combine several calculations in a script instead (next section) when
> no function is needed.

### 1.13 Scripts: several statements at once

A *script* is several statements joined with `;` or with newlines,
which mean exactly the same thing, executed one after another:

```epher
x = 10; y = x + 5; x + y
```

```text
10
15
25
```

Scripts are how you build small programs: set up variables, loop, and show a
final result.

A script is also **self-contained**: the constants and functions it
defines are its own, and they are forgotten when the script ends; its
variables and `ans` stay. That is what lets you run example after
example: a script that opens with `const tax = 0.25` runs the same way
the tenth time as the first, whatever earlier scripts defined. If you
want a script's constant or function to stay in the session, end with
`share`:

```epher
const tax = 0.2
total = 100 * (1 + tax)
share tax        # the session keeps tax; total stays with the script
```

Newlines and `;` are the same separator, and you can mix them freely. The
**Copy** button above a multi-line example copies the whole script, and you
can paste it straight into epher: the entry field on the web app and the
desktop app, the terminal UI, and `epher repl` all run each line in order,
exactly as if you had typed them one by one. Joining several statements with
`;` on one line works everywhere too, including the one-shot command line
(section 4.1).

A script can also live in a file with the `.epher` file type: the editor
extension runs one live, with each answer beside its line (chapter 6), and the
command line runs one by name (section 4.2).


Scripts can carry **comments** - notes for you that epher skips, written the PHP way. `//` or `#` comments to the end of the line, and `/* ... */` comments out a block. A note about one statement sits at its end, after `//`, never inside the statement:

```epher
// a small script with notes
r = 3 # radius in metres
area = pi * r ^ 2 // pi r squared
area
```

A block comment may also span several lines. A script file or a pasted
program arrives as one whole program, so its block comments may span
lines:

```epher
/* the area of a circle
of radius 3 */
pi * 3 ^ 2
```

Input that arrives line by line - typing into the REPL or the terminal
UI, or a piped script - takes one line at a time, so there a block
comment opens and closes on the same line.
### 1.14 Exact results: frac, dec and big

Normally epher calculates with decimal numbers like a pocket
calculator, and results round to twelve significant digits the way a
pocket calculator shows them: `0.1 + 0.2` is `0.3`, never
`0.30000000000000004`. Exact fractions are on by default; a result
with a good small-denominator fraction whose decimal keeps repeating
shows as one. `1 / 3` displays as `1/3` without asking:

```epher
1 / 3
```

```text
1/3
```

With **exact fractions off** in the Results settings (chapter 2.2) the
same division shows `0.333333333333`. **frac(n, d)** makes an exact
fraction that stays exact through calculations:

```epher
frac(1, 3)
```

```text
1/3
```

Fractions stay exact through calculations:

```epher
frac(1, 3) * 3
```

```text
1
```

**dec(x)** makes an exact decimal. `0.1 + 0.2` shows `0.3` either way,
the difference is arithmetic:

```epher
0.1 * 3 - 0.3
dec(0.1) * 3 - dec(0.3)
```

```text
0.0000000000000000555111512313
0.0
```

The float result carries the tiny rounding error every computer makes
with decimal numbers; `dec()` keeps the arithmetic exact.

**big(x)** makes an exact whole number, for values too large for a pocket
calculator:

```epher
big(10 ^ 20)
```

```text
100000000000000000000
```

**Number bases** write integers the way the math community spells them:
`0b` for binary, `0o` for octal, `0x` for hex (the prefix changes the
spelling, never the value):

```epher
0b1010 + 0xFF
```

```text
265
```

Convert back with **bin(x)**, **oct(x)** and **hex(x)**. These give the
prefixed spelling of a whole number, ready to feed straight back in:

```epher
hex(255)
bin(10)
```

```text
0xff
0b1010
```

**exact(x)** reconstructs the exact fraction behind a decimal result:
any value with a good small-denominator fraction shows it. This is the
same reconstruction the apps use for their default display, so `1 / 3`
usually shows as `1/3` without asking:

```epher
exact(0.3333333333333333)
exact(0.30000000000000004)
```

```text
1/3
3/10
```

An irrational value like `pi` has no good fraction, so `exact()` leaves
it alone.

The display verbs spell a number in other notations. **scientific(x)**
uses one digit before the exponent, **engineering(x)** uses exponents in
steps of three (the mantissa stays between 1 and 1000), and
**grouped(x)** inserts thin-space thousands separators:

```epher
scientific(12345)
engineering(12345)
engineering(0.5)
grouped(1234567.89)
```

```text
1.2345e4
12.345e3
500e-3
1 234 567.89
```

The web app and TUI also offer these as display settings (see
chapter 2.2 and 5.2): exact fractions on or off, Auto/Scientific/
Engineering notation, and thousands separators. The settings only change
how results are shown; the values stay decimal numbers underneath.

### 1.15 Built-in functions

epher has the functions of a scientific calculator, grouped by family.

Trigonometry works in radians. Use `deg` and `rad` to convert:

| Function | Meaning | Example | Result |
|---|---|---|---|
| `sin(x)`, `cos(x)`, `tan(x)` | trigonometric functions | `sin(pi / 2)` | `1` |
| `asin(x)`, `acos(x)`, `atan(x)` | inverse trigonometric | `atan(1)` | `0.7853981633974483` |
| `atan2(y, x)` | angle of the point (x, y) | `atan2(1, 1)` | `0.7853981633974483` |
| `deg(x)` | radians → degrees | `deg(pi)` | `180` |
| `rad(x)` | degrees → radians | `rad(180)` | `3.14159265359` |
| `sinh(x)`, `cosh(x)`, `tanh(x)` | hyperbolic functions | `sinh(1)` | `1.1752011936438014` |
| `asinh(x)`, `acosh(x)`, `atanh(x)` | inverse hyperbolic | `acosh(1)` | `0` |

Powers, roots and logarithms (on a calculator `log` is base 10):

| Function | Meaning | Example | Result |
|---|---|---|---|
| `sqrt(x)` | square root | `sqrt(16)` | `4` |
| `cbrt(x)` | cube root | `cbrt(-27)` | `-3` |
| `root(n, x)` | nth root | `root(3, 8)` | `2` |
| `exp(x)` | e to the power x | `exp(1)` | `2.71828182846` |
| `ln(x)` | natural logarithm | `ln(e)` | `1` |
| `log(x)` | base-10 logarithm | `log(100)` | `2` |
| `log2(x)` | base-2 logarithm | `log2(8)` | `3` |
| `logb(b, x)` | logarithm in base b | `logb(2, 8)` | `3` |
| `hypot(a, b)` | hypotenuse | `hypot(3, 4)` | `5` |
| `5!` (also `fact(n)`) | factorial | `5!` | `120` |

Rounding, signs and whole numbers:

| Function | Meaning | Example | Result |
|---|---|---|---|
| `abs(x)` | absolute value | `abs(-3)` | `3` |
| `floor(x)` / `ceil(x)` | round down / up | `floor(2.7)` | `2` |
| `round(x)` | nearest, half away from zero | `round(2.5)` | `3` |
| `trunc(x)` | drop the fraction | `trunc(-2.9)` | `-2` |
| `sign(x)` | -1, 0 or 1 | `sign(-5)` | `-1` |
| `ncr(n, r)` | combinations | `ncr(52, 5)` | `2598960` |
| `npr(n, r)` | permutations | `npr(5, 2)` | `20` |
| `gcd(a, b)` / `lcm(a, b)` | common divisors and multiples | `gcd(12, 18)` | `6` |
| `mod(a, b)` | remainder | `mod(7, 3)` | `1` |

Primes and divisors work on whole numbers:

| Function | Meaning | Example | Result |
|---|---|---|---|
| `isprime(n)` | true when n is prime | `isprime(97)` | `true` |
| `nextprime(n)` / `prevprime(n)` | nearest primes | `nextprime(10)` | `11` |
| `factors(n)` | prime factorization | `factors(360)` | `2^3 * 3^2 * 5` |
| `totient(n)` | Euler's totient | `totient(12)` | `4` |
| `ndivisors(n)` | how many divisors | `ndivisors(360)` | `24` |
| `modpow(b, e, m)` | b to the e, mod m, exactly | `modpow(2, 10, 1000)` | `24` |

Statistics take any number of arguments:

| Function | Meaning | Example | Result |
|---|---|---|---|
| `sum(...)` / `product(...)` | totals | `sum(1, 2, 3)` | `6` |
| `mean(...)` | average | `mean(1, 2, 3)` | `2` |
| `median(...)` | middle value | `median(1, 2, 3, 4)` | `2.5` |
| `min(...)` / `max(...)` | smallest / largest | `max(4, 1, 3)` | `4` |
| `variance(...)` / `stdev(...)` | spread of the values | `stdev(2, 4)` | `1` |

The exact layers from section 1.14 stay:

| Function | Meaning | Example | Result |
|---|---|---|---|
| `frac(n, d)` | exact fraction | `frac(1, 3)` | `1/3` |
| `dec(x)` | exact decimal | `dec(0.1)` | `0.1` |
| `big(x)` | exact whole number | `big(10 ^ 20)` | `100000000000000000000` |
| Binary, octal, hex | `0b…`, `0o…`, `0x…` | `0xFF + 0b1` |
| Base spelling | `bin(x)`, `oct(x)`, `hex(x)` | `hex(255)` |
| `bin(x)` / `oct(x)` / `hex(x)` | prefixed spelling in base 2 / 8 / 16 | `hex(255)` | `0xff` |

They combine like everything else:

```epher
min(sqrt(16), 5)
```

```text
4
```

The physical constants use SI units, like the astronomy ones in section
1.29:

| Name | Meaning | Value |
|---|---|---|
| `G` | Newton's gravitational constant | 6.6743e-11 |
| `gamma` | Euler-Mascheroni constant | 0.577215664902 |
| `q_e` | elementary charge | 1.602176634e-19 |
| `ev` | electronvolt, in joules | 1.602176634e-19 |
| `eps_0` | vacuum permittivity | 8.8541878128e-12 |
| `mu_0` | vacuum permeability | 1.25663706212e-6 |
| `z_0` | impedance of free space | 376.730313668 |
| `m_e` | mass of the electron | 9.1093837139e-31 |
| `m_p` | mass of the proton | 1.67262192595e-27 |
| `m_n` | mass of the neutron | 1.67492750056e-27 |
| `m_u` | atomic mass unit | 1.66053906892e-27 |
| `a_0` | Bohr radius | 5.29177210544e-11 |
| `alpha` | fine-structure constant | 0.0072973525643 |
| `r_inf` | Rydberg constant | 10973731.568160 |
| `mu_b` | Bohr magneton | 9.2740100783e-24 |
| `n_a` | Avogadro constant | 6.02214076e23 |
| `faraday` | Faraday constant, C/mol | 96485.33212 |
| `r_gas` | molar gas constant | 8.31446261815 |
| `atm` | standard atmosphere, in pascals | 101325 |
| `wien` | Wien wavelength constant | 0.002897771955 |
| `phi_0` | magnetic flux quantum | 2.067833848e-15 |
| `m_P` | Planck mass | 2.176434e-8 |
| `l_P` | Planck length | 1.616255e-35 |
| `t_P` | Planck time | 5.391247e-44 |
| `r_e` | classical electron radius | 2.8179403205e-15 |
| `lambda_c` | Compton wavelength | 2.42631023867e-12 |
| `mu_n` | nuclear magneton | 5.050783699e-27 |

### 1.16 Reading errors

When something goes wrong, epher tells you instead of guessing:

```epher
1 / 0
```

```text
error: division by zero
```

```epher
sqrt(-4)
```

```text
2i
```

```epher
unknown_name
```

```text
error: unknown name: unknown_name
```

```epher
foo(1)
```

```text
error: unknown name: foo
```

The last example is important: epher tells you exactly which name it does
not know, so you can fix your expression.

### 1.17 Quick reference

| What | Syntax | Example |
|---|---|---|
| Add, subtract, multiply, divide | `+ - * /` | `7 / 2` |
| Power | `^` (right-to-left) | `2 ^ 10` |
| Factorial | `!` (postfix) | `5!` |
| Percent | `%` (postfix) | `200 * (1 + 10%)` |
| Parentheses | `( )` | `(2 + 3) * 4` |
| Constants | `pi`, `e`, `tau`, `phi` | `2 * pi` |
| Scientific notation | `2.5e-3` | `6.02e23` |
| Compare | `> < >= <= == !=` | `3 >= 2` |
| Logic | `and or not` | `a > 1 and a < 10` |
| Variable | `name = value` | `x = 5` |
| Constant | `const name = value` | `const tax = 0.2` |
| Decision | `if c then a else b` | `if x > 0 then 1 else -1` |
| Choose statements | `if c then stmt [else stmt]` | `if k == 4 then break` |
| Loop | `while c do statement` | `while x < 5 do x = x + 1` |
| For loop | `for k in a to b step s do stmt` | `for k in 1 to 5 do k^2` |
| Leave / skip a loop | `break`, `continue` | `if k == 4 then break` |
| Function | `def name(params) = expr` or `do … end` | `def f(x) = x ^ 2` |
| Answer now | `return value` | `if ok then return x` |
| Several names | `{a, b} = list` (`_` skips) | `{m, sd} = stats(d)` |
| Strings | `"..."`, `+` joins, `s[k]`, `==`, `<` | `"a" + "b"` |
| String library | `upper` `lower` `trim` `substr` `split` `join` `find` `replace` `fixed` | `split("a,b", ",")` |
| Print | `print(a, b, ...)` | `print("x =", 42)` |
| Script | statements joined with `;` or newlines | `x = 1; x + 1` |
| Exact fraction | `frac(n, d)` | `frac(1, 3)` |
| Exact decimal | `dec(x)` | `dec(0.1) + dec(0.2)` |
| Exact whole number | `big(x)` | `big(10 ^ 20)` |
| Reconstruct a fraction | `exact(x)` | `exact(0.3333333333333333)` |
| Scientific, engineering, grouped | `scientific(x)` `engineering(x)` `grouped(x)` | `engineering(12345)` |
| Imaginary unit | `i`, or a literal `4i` | `sqrt(-1)` |
| Complex parts | `re(z)` `im(z)` `arg(z)` `conj(z)` `abs(z)` | `re(3 + 4i)` |
| Solve an equation | `solve lhs == rhs` | `solve x^2 == 9` |
| Numeric derivative | `derivative(expr, x)` | `derivative(x^2, 3)` |
| Definite integral | `integral(expr, a, b)` | `integral(x^2, 0, 3)` |
| Binary, octal, hex | `0b…`, `0o…`, `0x…` | `0xFF + 0b1` |
| Base spelling | `bin(x)`, `oct(x)`, `hex(x)` | `hex(255)` |
| Primes | `isprime(n)`, `factors(n)`, … | `factors(360)` |
| List literal | `{…}` | `{1, 2, 3}` |
| List element | `list[k]` (1-based) | `{5, 6}[2]` |
| List statistics | `mean(list)`, `median(list)`, … | `stdev(d)` |
| List shape | `len(s)`, `sort(s)`, `mode(s)`, `range(s)`, `quartile(s, k)` | `quartile(d, 1)` |
| Linear regression | `linreg(xs, ys)` | `linreg(x, y)` |
| Regression family | `quadreg` `expreg` `powreg` `logreg` | `quadreg(xs, ys)` |
| Normal family | `normpdf` `normcdf` `invnorm` | `invnorm(0.975)` |
| t family | `tpdf` `tcdf` `invt` | `invt(0.975, 10)` |
| Chi-squared family | `chi2pdf` `chi2cdf` `invchi2` | `chi2cdf(3.84, 1)` |
| Discrete families | `binompdf` `binomcdf` `poissonpdf` `poissoncdf` | `binomcdf(2, 10, 0.5)` |
| Tests and intervals | `ztest` `ttest` `zinterval` `tinterval` `chisq_gof` | `tinterval(d, 0.95)` |
| ANOVA and paired t | `anova(lists...)`, `ttestpaired(a, b)` | `anova(g1, g2, g3)` |
| Data plots | `graph scatter(xs, ys)` `histogram(data)` `boxplot(data)` | `graph boxplot(d)` |
| Random numbers | `random()`, `random(a, b)`, `randint(a, b)`, `randseed(n)` | `randint(1, 6)` |
| Normal draws | `randn(mu, sigma)` | `randn(0, 1)` |
| Constants browser | Help → Constants: every builtin constant, grouped | Help → Constants |
| Quantity | `5 m`, `60 mile/hr`, `1 km` | `2 m^2` |
| Convert | `expr in unit` or `expr -> unit` | `72 km/hr in m/s` |
| Prefixes | `k M G T m µ n p` scale any unit | `5 km`, `3 MPa`, `1 GHz` |
| Bitwise and, or | `a & b`, `a \| b` | `0xFF & 0x0F` |
| Bitwise xor | `a xor b` | `5 xor 3` |
| Bitwise not | `~a` | `~0` |
| Shifts | `a << n`, `a >> n` | `1 << 8` |
| Word size | `bits(n)` for 8, 16, 32, 64 | `bits(8)` |
| Implicit relation | `graph lhs == rhs` | `graph x^2 + y^2 == 1` |
| Matrix literal | `[[1, 2], [3, 4]]` | `[[1, 2], [3, 4]] * [[5, 6], [7, 8]]` |
| Matrix functions | `det` `inv` `transpose` `trace` `dim` `ref` `rref` | `rref([[2, 1, 5], [1, -1, 1]])` |
| TVM solver | `tvm_n` `tvm_i` `tvm_pv` `tvm_pmt` `tvm_fv` | `tvm_pmt(360, 0.08/12, -100000, 0)` |
| NPV and IRR | `npv(rate, flows)` `irr(flows)` | `irr({-100, 60, 60})` |
| Amortization | `amort(p, r, n, k)` | `amort(1000, 0.01, 12, 6)` |
| Interest | `simple_interest` `compound_interest` | `compound_interest(1000, 0.05, 2)` |

### 1.18 Complex numbers

epher calculates with complex numbers automatically. The imaginary
unit is **i**, exactly like `pi`:

```epher
i ^ 2
sqrt(-1)
```

```text
-1
i
```

Unlike every other built-in name, `i` cannot be reused: `i = 5` is refused, so the imaginary unit can never be shadowed - not by an assignment, not by an old saved session. `j` and `k`, the other two quaternion units (section 1.30), follow the same rule.

Write a complex number with the `i` suffix, no multiplication sign
needed: `3 + 4i` is one literal, `2.5i` works, and so do the based
literals (`0xFFi`). The usual arithmetic extends: add, subtract,
multiply, divide, and powers all work, and `i` follows the normal
precedence (`i ^ 2` binds like any power).

The real functions extend too. Given a complex argument they compute in
the complex plane; given a real argument outside their real domain they
return the principal complex result instead of an error:

```epher
ln(-1)
asin(2)
exp(i * pi)
```

```text
3.14159265359i
1.57079632679-1.31695789692i
-1+0.000000000000000122464679915i
```

(`exp(i * pi)` is exactly `-1`; the last digits are the noise of
`sin(pi)` in the computer's arithmetic.)

Four functions read a complex number's parts, and `abs()` is its
magnitude:

```epher
re(3 + 4i)
im(3 + 4i)
arg(-1)
conj(3 - 4i)
abs(3 + 4i)
```

```text
3
4
3.14159265359
3+4i
5
```

Integer-only functions (`fact`, `gcd`, `floor`, `isprime`, ...) reject
complex arguments with a type error.

### 1.19 Solving equations

**solve** finds the roots of an equation in one variable. The equation
uses `==`:

```epher
solve x^2 == 5*x + 6
```

```text
x = -1, x = 6
```

Polynomial equations (built from `+ - * ^` and constants) give every
root, real and complex:

```epher
solve x^2 == -1
solve x^2 + 2*x + 5 == 0
solve (x - 1)^2 == 0
```

```text
x = -i, x = i
x = -1-2i, x = -1+2i
x = 1
```

The variable solved for is `x` when it appears, otherwise the single
other variable. Constants and bound variables act as parameters:

```epher
const kk = 3
solve kk*x == 12
```

```text
x = 4
```

Any other equation is scanned numerically over -100..100: roots are
found by bracketing sign changes, so `solve sin(x) == 0.5` lists every
root in that range. Two honest limitations: a root where the function
only touches zero (like `x^2 == 0` through the numeric path) can be
missed, and equations in several unbound variables are an error.

### 1.20 Calculus: derivative and integral

**derivative(expr, p)** is the numeric derivative of `expr` at `p`. The
first argument stays an expression, and its free variable is the one
differentiated:

```epher
derivative(x^2, 3)
derivative(sin(t), 0)
```

```text
6
1
```

Because the argument stays an expression, the derivative is graphable:
`graph derivative(x^3 - x, x)` plots the slope curve.

**integral(expr, a, b)** is the definite integral from `a` to `b`,
computed by adaptive Simpson quadrature:

```epher
integral(x^2, 0, 3)
integral(sin(x), 0, pi)
```

```text
9
2
```

`integral(x^2, 3, 0)` is `-9` (the signed integral), and a graphable
upper bound works: `graph integral(x^2, 0, x)`.

Both are numeric; the expressions must be real-valued over the range,
and an expression in several variables is an error.

### 1.21 Data: lists, statistics, and regression

A list is a column of numbers in braces: `{1, 2, 3}`. Elements are
expressions, the empty list `{}` is allowed, and a list binds to a name
like any value:

```epher
d = {12, 15, 14, 16, 13, 15, 14, 17}
d[2]
len(d)
```

```text
{12, 15, 14, 16, 13, 15, 14, 17}
15
8
```

`list[k]` is the k-th element, 1-based like a calculator expects; an
out-of-range index is an error. The bracket binds tighter than `^`, so
`d[2]^2` is `(d[2])^2`.

Arithmetic over a list is elementwise, with a plain number broadcast to
every element:

```epher
{1, 2, 3} * 2
{1, 2, 3} + 10
```

```text
{2, 4, 6}
{11, 12, 13}
```

Two lists must have the same length for `+ - * / ^`. `==` and `!=`
compare whole lists; ordering comparisons reject them.

The statistics functions take a list as their one argument (they keep
their variadic form too, `mean(1, 2, 3)` still works): `sum product
mean median mode variance stdev min max range`. The new shape
functions are `len(list)`, `sort(list)` (ascending copy), `mode(list)`
(most frequent value, smallest on ties), `range(list)` (max minus
min), and `quartile(list, k)` for k in 1..3 (TI-style median of
halves):

```epher
mean(d)
median(d)
quartile(d, 1)
```

```text
14.5
14.5
13.5
```

**linreg(xs, ys)** fits the least-squares line through two same-length
lists and reports it with the correlation r:

```epher
linreg({1, 2, 3, 4}, {2.1, 4.2, 5.8, 8.1})
```

```text
y = 1.96*x + 0.15 (r = 0.9979)
```

The fitted line is a display, like solve's roots; the picture of the
fit lives on the scatter plot (section 1.23).

The rest of the regression family fits the models calculators grow into: **quadreg** fits `y = a*x^2 + b*x + c` (at least 3 points), **expreg** fits `y = a*e^(b*x)` (y > 0), **powreg** fits `y = a*x^b` (x and y > 0), and **logreg** fits `y = a + b*ln(x)` (x > 0). Each reports the model with its r:

```epher
quadreg({1, 2, 3, 4}, {1, 4.1, 8.9, 16.2})
expreg({1, 2, 3}, {2.7, 7.4, 20.1})
```

```text
y = 1.05*x^2 + -0.21*x + 0.2 (r = 0.9999)
y = 0.9911*e^(1.0037*x) (r = 1)
```

The r of a transformed fit is the correlation of the linearized pair: the same number TI and NumWorks report. Every model can also draw itself over a scatter: `graph scatter(xs, ys, quadreg)` (or expreg, powreg, logreg) plots the points with that model's curve.

### 1.22 Distributions and hypothesis tests

The probability functions cover the standard normal, Student's t,
chi-squared, binomial, and Poisson families. The normal family takes
one or three arguments, one argument is the standard normal:

```epher
normcdf(1.96)
invnorm(0.975)
normcdf(12, 10, 2)
```

```text
0.975002104852
1.95996398454
0.841344746069
```

`normpdf(x[, mu, sigma])`, `normcdf(x[, mu, sigma])`, `invnorm(p[,
mu, sigma])`; `tpdf(x, df)`, `tcdf(x, df)`, `invt(p, df)`;
`chi2pdf(x, df)`, `chi2cdf(x, df)`, `invchi2(p, df)`;
`binompdf(k, n, p)`, `binomcdf(k, n, p)`; `poissonpdf(k, lambda)`,
`poissoncdf(k, lambda)`. The `inv*` functions answer the reverse
question: `invt(0.975, 10)` is the t value with 97.5% of the mass
below it.

The tests take a data list and report the statistic and the two-sided
p-value as a display string; the intervals report `(lo, hi)` at the
level you name:

```epher
d = {12, 15, 14, 16, 13, 15, 14, 17}
ttest(d, 14)
tinterval(d, 0.95)
ztest(d, 14, 1.5)
chisq_gof({20, 30, 25, 25}, {25, 25, 25, 25})
```

```text
{12, 15, 14, 16, 13, 15, 14, 17}
t = 0.8819, p = 0.4071
(13.1594, 15.8406)
z = 0.9428, p = 0.3458
chi2 = 2, p = 0.5724
```

`ttest(data, mu0)` and `tinterval(data, level)` use the sample
standard deviation (n−1); `ztest(data, mu0, sigma)` and
`zinterval(data, sigma, level)` need the known sigma.
`chisq_gof(observed, expected)` is the goodness-of-fit test with k−1
degrees of freedom. The results are display strings, so they are
readable and copy-pasteable, but arithmetic cannot touch them.

Two more tests share the same shape. **anova(list1, list2, …)** is one-way analysis of variance over two or more groups (unequal lengths are fine) and reports F with its p-value:

```epher
anova({1, 2, 3}, {4, 5, 6}, {7, 8, 9})
```

```text
F = 27, p = 0.001
```

**ttestpaired(a, b)** is the paired t-test: it takes the differences of two same-length lists and tests them against 0, the classroom "before and after" test:

```epher
ttestpaired({80, 85, 90}, {82, 84, 91})
```

```text
t = -0.7559, p = 0.5286
```

### 1.23 Data plots

The graph family takes lists too: a scatter, a histogram, and a
box-and-whisker plot. A data plot owns the pane like a solar system
does, the newest command wins, and `graph clear` empties it.

```epher
x = {1, 2, 3, 4, 5}
y = {2.1, 4.2, 5.8, 8.1, 9.9}
graph scatter(x, y)
```

```epher
graph histogram({1, 2, 2, 3, 3, 3, 4, 5})
```

```epher
graph boxplot({1, 2, 2, 3, 3, 3, 9})
```

**scatter(xs, ys)** plots the points and, with two or more points,
draws the least-squares fit line, captioned `y = a*x + b (r = …)` in
the legend. **histogram(data[, bins])** draws a frequency histogram;
the bin count is optional (Sturges' rule by default) and must be a
whole number between 1 and 50. **boxplot(data)** draws the
box-and-whisker: min, Q1, median, Q3, max, with whiskers to the
extremes. The plot window opens fitting the data (the `from a to b`
domain keywords still do not apply), and once it is drawn the picture
zooms exactly like a curve plot: the mouse wheel, a pinch, and the
zoom slider all work, and the export saves what the pane shows.

An optional third word chooses the model: `graph scatter(xs, ys, quadreg)` (or expreg, powreg, logreg) draws that fit instead of the line.
### 1.24 Random numbers

`random()` draws a uniform random number in `[0, 1)`, `random(a, b)`
one in `[a, b)`, and `randint(a, b)` a whole number from the closed
range `[a, b]`, a dice roll:

```epher
randseed(7)
randint(1, 6)
```

```text
7
3
```

The sequence is reproducible: `randseed(n)` re-seeds the generator
with `n` and reports it, so the same seed replays the same draws in
every session and every frontend.

**randn(mu, sigma)** draws from the normal distribution with mean mu and standard deviation sigma (Desmos calls it randomNormal, TI calls it randNorm):

```epher
randseed(7)
randn(0, 1)
```

```text
7
1.36499229746
```

The same seed replays the same draws, exactly like the uniform ones.

### 1.25 Units and conversion

A number followed by a unit becomes a *quantity*: the value in SI
units plus its dimensions. The unit table covers the SI base and
derived units (`m`, `s`, `kg`, `A`, `K`, `mol`, `cd`, `Hz`, `N`, `Pa`,
`J`, `W`, `C`, `V`, `F`, `ohm`, `S`, `Wb`, `T`, `H`, `lm`, `lx`, `Bq`,
`Gy`, `Sv`), the everyday units (`min`, `hr`, `d`, `yr`, `L`, `t`,
`bar`, `atm`, `torr`, `psi`, `eV`, `mile`, `yd`, `ft`, `inch`, `nmi`,
`lb`, `oz`, `gal`, `qt`, `pt`, `mph`, `knot`), and the astronomy
suffixes from section 1.29. Compound units chain: `60 mile/hr` and
`5 m/s^2` are single units.

```epher
60 mile/hr
```

```text
60 mile/hr
```

The SI prefixes scale any of them: `k M G T m µ n p` are kilo, mega,
giga, tera, milli, micro, nano, pico, `5 km`, `3 MPa`, `1 GHz` all
work, and `2 kg` is the kilogram itself.

The dimensions are checked: adding or comparing quantities with
different units errors instead of mixing metres and seconds:

```epher
5 m + 3 s
```

```text
error: dimension error: cannot add 5 m and 3 s
```

Arithmetic composes the dimensions: `5 m * 3 m` is `15 m^2`,
`(3 m)^2` is `9 m^2`, `sqrt(4 m^2)` is `2 m`, and a whole expression
whose dimensions cancel is an ordinary number again (`5 m / 5 m` is
`1`). Results prefer the exact derived name when the dimensions match
one, `5 kg * 3 m / 1 s^2` answers `15 N`.

**Conversion.** `expr in unit` (or `expr -> unit`) shows a quantity in
the named unit; the dimensions must match. `in` binds loosest of the
operators, so `5 m + 3 m in km` converts the whole sum:

```epher
72 km/hr in m/s
```

```text
20 m/s
```

```epher
2 m^2 in cm^2
```

```text
20000 cm^2
```

Temperature scales (Celsius, Fahrenheit) are not units here, kelvins
are, and `K` works like any other.

### 1.26 Bitwise operations

The base literals from section 1.15 are made for it: `0b101`, `0o17`,
`0xFF`. The bitwise operators work on whole numbers and answer with
exact integers:

```epher
0xFF & 0x0F
```

```text
15
```

| Operator | Meaning |
|---|---|
| `a & b` | bitwise and |
| `a \| b` | bitwise or |
| `a xor b` | bitwise exclusive or |
| `~a` | bitwise not (two's complement) |
| `a << n` | shift left (multiply by 2^n) |
| `a >> n` | shift right, arithmetic (divide by 2^n, rounding down) |

The results are exact `big` integers, so `1 << 60` keeps every digit.
The working word size is 64 bits by default: results are read as
signed two's complement, so `~0` is -1 and `1 << 100` wraps to 0.
`bits(n)` changes the word size to 8, 16, 32, or 64, and `bits()`
reports it:

```epher
bits(8)
~0
```

```text
8
-1
```

Shifts by a negative amount reverse the direction (`8 << -1` is `4`).
The boolean `and` and `or` keep their meanings; `&` and `|` are the
bitwise spellings.

### 1.27 Implicit relations

An equation in two unknowns plots as a curve: the graph family samples
the relation with marching squares and draws its zero contour. The
circle, the parabola, and the vertical line are all one command each:

```epher
graph x^2 + y^2 == 1
```

```epher
graph y == x^2
```

```epher
graph x == 2
```

The relation is sampled over the square from `from a to b` (or the
default window), so `graph x^2 + y^2 == 1 from -2 to 2` fits the
circle's window. Everything a curve can do applies: the legend
captions the equation, sliders animate its constants, and the picture
zooms, pans, and exports like any other plot. The inequality fills
(`y < …`, `y > …`) stay curves with shading; a relation has no points
of interest.

### 1.28 Matrices

A matrix is a grid of numbers, spelled as rows of lists: `[[1, 2],
[3, 4]]` is the 2×2 matrix. `+` and `-` are elementwise (matching
shapes), `*` is the matrix product, a number scales elementwise, and
`^` is the whole-number matrix power (`A ^ 0` is the identity, so
powers need square matrices). `M[2][1]` is the element at row 2,
column 1, rows index like lists, 1-based.

```epher
[[1, 2], [3, 4]] * [[5, 6], [7, 8]]
```

```text
[[19, 22], [43, 50]]
```

The matrix functions cover the classroom floor: `det(M)` (square
only), `inv(M)` (singular matrices are an error), `transpose(M)`,
`trace(M)` (square), `dim(M)` (the `{rows, cols}` list), and `ref(M)`
with `rref(M)` for row reduction. Linear systems solve through rref
on the augmented matrix:

```epher
rref([[2, 1, 5], [1, -1, 1]])
```

```text
[[1, 0, 2], [0, 1, 1]]
```

The rows read `x = 2`, `y = 1`, the last column of the reduced
augmented matrix. Exact fractions display inside matrices like lists,
so `inv([[1, 2], [3, 4]])` shows `[[-2, 1], [3/2, -1/2]]`.

### 1.29 Astronomy and the solar system

epher speaks astronomy: unit suffixes, physical constants, calendar and time
functions, and a live ephemeris for the Sun, the Moon, the planets and Pluto.
Everything works offline.

**Units that speak astronomy.** Write a number followed by a unit suffix and
epher converts it to SI units on the spot:

| Suffix | Unit | Converts to |
|---|---|---|
| `AU` or `au` | astronomical unit | metres |
| `pc` | parsec | metres |
| `ly` | light year | metres |
| `deg` | degree | radians |
| `arcmin`, `arcsec` | arcminute, arcsecond | radians |
| `min`, `hr`, `d`, `yr` | minute, hour, day, Julian year | seconds |
| `Jy` | jansky | W m-2 Hz-1 |

```epher
3.2 AU in m
```

```text
478713186240 m
```

```epher
sin(30 deg)
```

```text
0.5
```

One worked example per suffix, to copy from:

| Suffix | Try | Result |
|---|---|---|
| `AU`, `au` | `1 au in km` | `149597870.7 km` |
| `pc` | `pc / au` | `206264.806247` (au per parsec) |
| `ly` | `ly / au` | `63241.0770843` (au per light year) |
| `deg` | `90 deg in rad` | `1.57079632679` |
| `arcmin` | `sin(1 arcmin)` | `0.000290888204563` |
| `arcsec` | `sin(1 arcsec)` | `0.00000484813681108` |
| `min` | `1 min in s` | `60 s` |
| `hr` | `1 hr in min` | `60 min` |
| `d` | `1 d in hr` | `24 hr` |
| `yr` | `1 yr in d` | `365.25 d` |
| `Jy` | `mag2jy(0) Jy` | `3631 Jy` |

The suffixes are part of the grammar, so no user constant can change what
`3.2 AU` means, and `h` stays Planck's constant: hours are written `hr`.
Functions return counts in natural units; a suffix converts a count to SI,
so `mag2jy(20)` is a jansky count and `mag2jy(20) Jy` is the same flux in
watts per square metre hertz.

**Astronomy constants.** `au`, `pc`, `ly`, `c`, `g`, `h`, `h_bar`, `k_b`,
`sigma_sb`, `m_sun`, `r_sun`, `l_sun`, `m_earth`, `r_earth`, `m_moon`, `r_moon` work like `pi`,
and you can shadow them with your own constants. One example per constant,
to copy from:

| Constant | Quantity | Try | Result |
|---|---|---|---|
| `au` | astronomical unit | `1 au in km` | `149597870.7 km` |
| `pc` | parsec | `pc / au` | `206264.806247` |
| `ly` | light year | `ly / au` | `63241.0770843` |
| `c` | speed of light (m/s) | `c / 1000` | `299792.458` (km/s) |
| `g` | standard gravity (m/s²) | `g` | `9.80665` |
| `h` | Planck constant (J·s) | `h` | `0.000000000000000000000000000000000662607015` |
| `h_bar` | reduced Planck constant | `h_bar` | `0.000000000000000000000000000000000105457181765` |
| `k_b` | Boltzmann constant (J/K) | `k_b` | `0.00000000000001380649` |
| `sigma_sb` | Stefan-Boltzmann constant | `sigma_sb * 5772 ^ 4` | `12902411456/205` (the Sun's surface flux, about 62.9 MW/m²) |
| `m_sun` | solar mass (kg) | `m_sun / m_earth` | `332954.355179` |
| `r_sun` | solar radius (m) | `r_sun / r_earth` | `109.197928112` |
| `l_sun` | solar luminosity (W) | `l_sun / (4 * pi * (1 au) ^ 2)` | `1361.16646541` (the solar constant) |
| `m_earth` | Earth mass (kg) | `m_earth / m_moon` | `81.342958322` |
| `r_earth` | Earth radius (m) | `r_earth / r_moon` | `3.66697363877` |
| `m_moon` | lunar mass (kg) | `m_moon / m_earth` | `0.0122936271391` |
| `r_moon` | lunar radius (m) | `r_earth / r_moon` | `3.66697363877` |

**Dates and time.** `jd(y, m, d [, hr])` and `mjd(...)` turn a calendar date
into a Julian Date, `now()` reads the current instant (the value here is
from this writing; yours will differ):

```epher
jd(2000, 1, 1, 12)
```

```text
2451545
```

```epher
mjd(2000, 1, 1, 12)
```

```text
51544.5
```

`delta_t(jd)` is the TT - UT1 correction, and `lst(jd, lon)` is the local
sidereal time in hours for a longitude in degrees east:

```epher
delta_t(jd(2026, 1, 1))
```

```text
69.1
```

```epher
lst(jd(2026, 6, 21), 0)
```

```text
17.9472349955
```

**Reading a Julian Date back.** A Julian Date is just a day count, so it
needs translating before it reads as a date. The community's standard
conversion (Meeus, "Astronomical Algorithms", ch. 7; the IAU SOFA
`jd2cal` routine) turns a JD into the **Gregorian calendar date** and the
**UT clock time**; the notation is the **ISO 8601** date-time that JPL
Horizons and astropy print. epher has all three forms as built-ins:
`date(jd)` gives the `{year, month, day}`, `time(jd)` gives the
`{hour, minute, second}` clock in UT, and `iso(jd)` spells the whole
instant as `YYYY-MM-DDTHH:MM:SS` text:

```epher
iso(jd(2000, 1, 1, 12))
```

```text
2000-01-01T12:00:00
```

```epher
date(jd(2000, 1, 1, 12))
```

```text
{2000, 1, 1}
```

```epher
time(jd(2000, 1, 1, 12))
```

```text
{12, 0, 0}
```

The three are the exact inverse of `jd()`: `jd(date(j) ...)` of what
`date()` returns is the original JD again. The calendar switch of
1582-10-15 is handled: JDs from `2299160.5` onward read as Gregorian
calendar dates, earlier ones as Julian calendar dates, and `iso(0)` is
the epoch itself, `-4712-01-01T12:00:00`. `time()` rounds to the nearest
second; `iso()` lets a half-second carry into the next day so the
date-time stays true to the instant. JDs below `0` are outside the
calendar's range and raise a domain error.

**Hours, minutes and seconds.** `hms2deg(h, m, s)` converts right ascension
to degrees, `dms2deg(d, m, s)` converts a sexagesimal angle, and
`deg2hms(x)` / `deg2dms(x)` spell an angle back as text:

```epher
deg2hms(90)
```

```text
6h 0m 0s
```

```epher
hms2deg(6, 42, 14)
```

```text
12067/120
```

```epher
dms2deg(-23, 26, 0)
```

```text
-703/30
```

```epher
deg2dms(-23.4333)
```

```text
-23° 26' 0"
```

**The sky, quantified.** Give each accessor a body number: Mercury 1,
Venus 2, Mars 4, Jupiter 5, Saturn 6, Uranus 7, Neptune 8, Pluto 9,
Sun 10, Moon 11 (Earth is 3, the observer, never a target).

| Function | Meaning |
|---|---|
| `ra(b, jd)`, `decl(b, jd)` | geocentric right ascension and declination (degrees) |
| `dist(b, jd)` | distance in AU |
| `alt(b, jd, lat, lon)`, `az(b, jd, lat, lon)` | topocentric altitude and azimuth (degrees, true) |
| `rise(b, jd, lat, lon)`, `set(...)`, `transit(...)` | events of that local solar day, as Julian Dates |
| `mag(b, jd)` | apparent magnitude |
| `phase(b, jd)`, `illum(b, jd)` | phase angle (degrees) and illuminated fraction |
| `diam(b, jd)` | angular diameter (degrees) |
| `satx(5, s, jd)`, `saty(5, s, jd)`, `satz(5, s, jd)` | a moon of Jupiter (s 1-4: Io, Europa, Ganymede, Callisto) or Saturn (s 1-8: Mimas, Enceladus, Tethys, Dione, Rhea, Titan, Hyperion, Iapetus), in the planet's radii (x west, y north, z toward you) |
| `satsep(5, s, jd)` | the moon's separation from the planet's centre, in arcseconds |
| `satphen(5, s, jd)` | the moon's state: 0 visible, 1 transit, 2 occulted, 3 in eclipse, 4 shadow transit |

```epher
decl(10, jd(2000, 6, 21, 1.8))
```

```text
23.437882351
```

The remaining accessors at work, one example each (dates use Greenwich,
51.4779 N, 0 E):

```epher
ra(10, jd(2000, 1, 1, 12))
```

```text
281.278205832
```

```epher
dist(4, jd(2026, 6, 1))
```

```text
2.18405254195
```

```epher
alt(10, jd(2026, 6, 21, 11.97), 51.4779, 0)
```

```text
61.950168
```

```epher
az(10, jd(2026, 6, 21, 11.97), 51.4779, 0)
```

```text
178.2365282
```

```epher
mag(11, jd(2026, 6, 21))
```

```text
-9.66497374724
```

```epher
phase(11, jd(2026, 6, 21))
```

```text
100.83
```

```epher
illum(11, jd(2026, 6, 21))
```

```text
0.4061
```

```epher
diam(11, jd(2026, 6, 21))
```

```text
0.519678138889
```

The rise, set, and transit functions answer in Julian Dates; read them
back with `iso()` (above):

```epher
iso(rise(10, jd(2026, 6, 21), 51.4779, 0))
```

```text
2026-06-21T03:42:47
```

```epher
iso(transit(10, jd(2026, 6, 21), 51.4779, 0))
```

```text
2026-06-21T12:01:49
```

```epher
iso(set(10, jd(2026, 6, 21), 51.4779, 0))
```

```text
2026-06-21T20:20:50
```

Latitudes and longitudes are degrees, east positive. Positions are
geocentric unless an observer is given. Pluto rides an approximate
orbit that is honest to about an arcminute, far below the accuracy of
the other bodies; eclipses and conjunction searches are not included.

**Optics and light.** `kepler(M, e)` solves Kepler's equation,
`airmass(alt)` is the sec(z) airmass, `dawes(d)` is the resolving power of
a d-millimetre aperture in arcseconds, and `dist_mod(mu)` turns a distance
modulus into parsecs; `mag2jy(m)` and `jy2mag(f)` convert magnitude and
density:

```epher
kepler(0.3, 0.1)
```

```text
0.333333124406
```

```epher
airmass(30)
```

```text
2
```

```epher
dawes(100)
```

```text
1.16
```

```epher
dist_mod(10)
```

```text
1000
```

```epher
mag2jy(0)
```

```text
3631
```

```epher
jy2mag(363.1)
```

```text
2.5
```

**Seasons.** `march_equinox(year)`, `june_solstice(year)`,
`september_equinox(year)` and `december_solstice(year)` return the Julian
Date of each season boundary:

```epher
march_equinox(2000)
```

```text
1012520636/413
```

```epher
june_solstice(2000)
```

```text
2451716.57464
```

```epher
september_equinox(2000)
```

```text
2451810.22761
```

```epher
iso(december_solstice(2000))
```

```text
2000-12-21T13:37:50
```

**The solar system in 3D.** The `solar3d` command draws the whole system:
the Sun and the nine planets (Mercury to Neptune, and Pluto), every orbit
as a curve, every planet as a dot, with a fading trail showing where it
just was and which way it is moving. The Moon is not drawn: at this
scale it sits on Earth to within a pixel. The line under the title
names the instant you are looking at, as a UTC date and time with the
Julian Date beside it (`2020-07-01 00:00 UTC · JD 2459031.5`), and
follows the time knob as it moves:

```epher
solar3d jd(2020, 7, 1)
```

Every solar pane has a time knob. If the time is a constant you can
tune, the knob is that constant: give the time as `const t = now();
solar3d t` and press the play button to watch the planets move. A
literal time such as `solar3d jd(2020, 7, 1)` or `solar3d now()` gets a
knob of its own, labelled `t`, bound to the drawn instant: drag it or
play it and the scene moves, while your expression stays in the history
exactly as typed. The knob's value reads as the same date and Julian
Date, and its track stays still while you drag (a drag moves the date
in proportion to the pointer; the track re-centres only when the pane
changes: a new expression, a legend toggle, a preset, a sweep change,
or the start of play). The **Sweep** control under the time knob
chooses what one play cycle covers: **Inner** is one orbit of Mars,
**Giants** one of Jupiter, **All** the outermost orbit on screen, so
you can watch the inner planets travel with the whole system still in
view. It starts at **All** and shows which band is in force, and a
fresh solar expression or **Clear graph** sets it back to **All**.

The Sun is always shown and has no checkbox; it is drawn last, so the
planets never cover it. Uncheck a planet in the legend to hide its
orbit, trail and dot (the frame refits to what is left, and an **All**
sweep follows), or use the **Show** buttons beside the legend:
**Inner** shows Mercury to Mars, **Giants** Jupiter to Neptune, **All**
every planet including Pluto. The dots keep their size at every zoom
(planets 4 pixels across, the Sun 6), so zooming in opens the orbits
instead of enlarging the planets. Drag or use the arrow keys to orbit,
`clear` to empty, and `solar3d save file.svg` to export what the pane
shows, hidden planets left out, in the TUI as in the apps. The line
under the plot says the same things in short: drag to orbit, scroll or
pinch to zoom, arrow keys to orbit, uncheck a planet to hide it, the
sweep picks what one play cycle covers, and the play button runs the
time knob.

The ephemeris is computed by the solar-ephemeris crate
(github.com/Protonmatter/sol), validated against JPL Horizons; thank you to
its author. Accuracy is arcsecond-class for the Sun, Moon and planets over
roughly 5000 years around the present.

**Rotations: quaternions.** A quaternion is a four-part number that carries
a turn. epher gives quaternions their complete treatment in section 1.30:
the algebra, the exponential map, rotation matrices, slerp, and the
reserved names `j` and `k`. The astronomy part of the story is the
horizon: `qeq2hor` below turns an equatorial unit vector into the
observer's frame, so one quaternion carries a star from right ascension
and declination to altitude and azimuth.

**The horizon as a rotation.** `qeq2hor(jd, lat, lon)` answers the
quaternion that turns an equatorial unit vector into the observer's
horizon frame, whose axes are east, north and up. A star is a unit
vector built from its `ra` and `decl`; rotate it and read the altitude
and azimuth back, and they match `alt`/`az` (to the arcsecond for a star
or planet; for the Moon use `alt`/`az` themselves, because its parallax
is nearly a degree):

```epher
const t = 2460000.5
sun = {cos(decl(10, t) deg) * cos(ra(10, t) deg), cos(decl(10, t) deg) * sin(ra(10, t) deg), sin(decl(10, t) deg)}
h = qrot(qeq2hor(t, 51.5, -0.12), sun)
deg(asin(h[3])) - alt(10, t, 51.5, -0.12)
deg(atan2(h[1], h[2])) + 360 - az(10, t, 51.5, -0.12)
```

```text
{0.914303104842, -0.371610460864, -0.161107100565}
{-0.0585591573677, 0.670732553317, -0.739383978058}
0.00165243764796
-0.00000103645606941
```

The two differences are arcsecond-scale; the Sun's own parallax (8.8
arcseconds) is the larger term, which is why a star agrees to rounding.
Constants and functions in this section are in the [reference](../../reference/#9-built-in-constants).


### 1.30 Quaternions

A quaternion is a four-part number, written `w + xi + yj + zk` with the
scalar part first. It extends the complex numbers (section 1.18): where
a complex value has the one unit `i`, a quaternion has three, `i`, `j`
and `k`, so the four-term sum is one literal:

```epher
1 + 2i + 3j + 4k
```

```text
1 + 2i + 3j + 4k
```

`quaternion(w, x, y, z)` spells the same value, parts in order:

```epher
quaternion(1, 2, 3, 4)
```

```text
1 + 2i + 3j + 4k
```

The parts come back out with `re`, `im`, `qw`, `qx`, `qy` and `qz`:

```epher
re(1 + 2i + 3j + 4k)
im(1 + 2i + 3j + 4k)
qx(1 + 2i + 3j + 4k)
```

```text
1
{2, 3, 4}
2
```

The display stays short where it can: a quaternion with no vector part
prints as a plain number, and one with no scalar part prints without it.

```epher
qw(1 + 2i + 3j + 4k)
ln(qaxis({0, 0, 1}, 90 deg))
```

```text
1
0.785398163397k
```

(The logarithm is explained below.)

**The algebra.** Multiplication is Hamilton's: each unit squares to -1,
and different units anticommute, `i * j = k` while `j * i = -k`:

```epher
i * j
j * i
k * k
```

```text
k
-k
-1
```

Real numbers and complex values take part directly; the answer is a
quaternion. Quantities, lists, matrices and the exact number types do
not promote into quaternion arithmetic.

```epher
2 * (1 + 2i + 3j + 4k)
(1 + 2i) * quaternion(0, 0, 0, 1)
```

```text
2 + 4i + 6j + 8k
-2j + k
```

One habit to learn: the units bind to their number like algebra, so in
the literal `4k * q` the multiplication happens before the `+` chain.
Only the `4k` part meets `q`:

```epher
1 + 2i + 3j + 4k * quaternion(2, 0, 0, 1)
(1 + 2i + 3j + 4k) * quaternion(2, 0, 0, 1)
```

```text
-3 + 2i + 3j + 8k
-2 + 7i + 4j + 9k
```

Parenthesize the whole literal when you mean the whole product. This is
the same rule Python uses for its complex literals.

The rest of the toolkit is the conjugate, the magnitude, the unit
quaternion, the inverse, and division (which multiplies by the inverse):

```epher
conj(1 + 2i + 3j + 4k)
abs(1 + 2i + 3j + 4k)
qunit(quaternion(1, 2, 3, 4))
quaternion(1, 2, 3, 4) * qinv(quaternion(1, 2, 3, 4))
(1 + 2i + 3j + 4k) / quaternion(1, 2, 3, 4)
```

```text
1 - 2i - 3j - 4k
5.47722557505
0.182574185835 + 0.36514837167i + 0.547722557505j + 0.73029674334k
1 - 0.0000000000000000277555756156k
1 - 0.0000000000000000277555756156k
```

`q * qinv(q)` is 1 up to float rounding, because the inverse divides by
the squared magnitude. Equality compares part by part; there is no
ordering on quaternions, and `q == 3` is a type error, not false.

```epher
qz = qaxis({0, 0, 1}, 90 deg)
qz == qaxis({0, 0, 1}, 90 deg)
qz == qaxis({0, 0, 1}, 91 deg)
```

```text
0.707106781187 + 0.707106781187k
true
false
```

**Quaternions carry turns.** A unit quaternion encodes a rotation by an
angle about an axis. `qaxis(axis, angle)` builds the turn: the axis is a
3-element list, the angle is in radians, and `90 deg` converts degrees.
`qrot(q, v)` turns the 3-element vector `v` by `q`; `q * {1, 0, 0}` is
refused, because rotation happens by name:

```epher
qz = qaxis({0, 0, 1}, 90 deg)
qrot(qz, {1, 0, 0})
deg(qangle(qz))
qaxis(qz)
```

```text
0.707106781187 + 0.707106781187k
{0.000000000000000222044604925, 1, 0}
90
{0, 0, 1}
```

The tiny first coordinate is float rounding, not a wrong answer:
`cos(45 deg)` is not an exact binary fraction.

Multiplying quaternions composes turns, rightmost first: in
`qrot(p * q, v)`, `q` turns `v`, then `p` turns the result:

```epher
qz = qaxis({0, 0, 1}, 90 deg)
qx = qaxis({1, 0, 0}, 90 deg)
qrot(qz * qx, {1, 0, 0})
qrot(qz * qx, {0, 0, 1})
```

```text
0.707106781187 + 0.707106781187k
0.707106781187 + 0.707106781187i
{0.000000000000000222044604925, 1, 0}
{1, -0.000000000000000222044604925, 0.000000000000000222044604925}
```

`{1, 0, 0}` is untouched by the turn about `x` and lands on `y`;
`{0, 0, 1}` is turned to `-y` by the `x` turn and then to `x` by the
`z` turn.

Every rotation has two names: `q` and `-q` are the same turn. `qangle`
answers an angle in `0..2pi`, so the two names read as `t` and
`2pi - t`:

```epher
qz = qaxis({0, 0, 1}, 90 deg)
deg(qangle(qz))
deg(qangle(-qz))
```

```text
0.707106781187 + 0.707106781187k
90
270
```

`q2m` and `m2q` bridge to the 3x3 rotation matrix. The bridge follows
SPICE's convention, and `m2q` always answers the representative whose
scalar part is not negative:

```epher
q3 = qaxis({1, 1, 1}, 120 deg)
q2m(q3)
m2q(q2m(q3))
```

```text
0.5 + 0.5i + 0.5j + 0.5k
[[0, -0.000000000000000111022302463, 1], [1, 0, -0.000000000000000111022302463], [-0.000000000000000111022302463, 1, 0]]
0.5 + 0.5i + 0.5j + 0.5k
```

A 120-degree turn about the diagonal carries `x` to `y` to `z`, which is
why the matrix is a permutation of the identity (up to rounding).

**Exponentials, logarithms and powers.** For a unit quaternion, `exp`
and `ln` are the rotation map: `exp(u * a)` is the quaternion
`cos(a) + u * sin(a)`, and `ln` goes the other way, answering the axis
`u` times the encoded angle. `exp(quaternion(0, 0, 0, pi / 2))` is a
quarter-turn encoding, `k`, and `ln` of a 90-degree turn answers the
axis times 45 degrees:

```epher
exp(quaternion(0, 0, 0, pi / 2))
ln(qaxis({0, 0, 1}, 90 deg))
exp(ln(qaxis({0, 0, 1}, 90 deg)))
```

```text
0.0000000000000000612323399574 + k
0.785398163397k
0.707106781187 + 0.707106781187k
```

`sqrt` halves the turn, `^` with a whole number repeats it, and `exp(ln(q))`
round-trips exactly:

```epher
sqrt(qaxis({0, 0, 1}, 90 deg))
q30 = qaxis({0, 0, 1}, 30 deg)
q30 ^ 3
```

```text
0.923879532511 + 0.382683432365k
0.965925826289 + 0.258819045103k
0.707106781187 + 0.707106781187k
```

The square root of the 90-degree turn is the 45-degree turn, and cubing
the 30-degree turn gives the 90-degree turn.

`log` stays base-10, even on quaternions: it is `ln(q)` divided by
`ln(10)`, part by part. Use `ln` for the rotation map and `log` when you
want the decimal logarithm:

```epher
log(qaxis({0, 0, 1}, 90 deg))
```

```text
0.34109408846k
```

The trigonometric family (`sin`, `cos`, and friends) refuses quaternions.

**Interpolation: qslerp.** `qslerp(q1, q2, t)` walks the shortest path
between two turns on the sphere of unit quaternions: `t = 0` answers
`q1`, `t = 1` answers `q2`, and values outside `[0, 1]` keep walking
along the same great circle:

```epher
qslerp(quaternion(1, 0, 0, 0), qaxis({0, 0, 1}, 90 deg), 0.5)
qslerp(qaxis({0, 0, 1}, 30 deg), qaxis({0, 0, 1}, 90 deg), 0.5)
qslerp(qaxis({0, 0, 1}, 30 deg), qaxis({0, 0, 1}, 90 deg), 1.2)
```

```text
0.923879532511 + 0.382683432365k
0.866025403784 + 0.5k
0.62932039105 + 0.777145961457k
```

The first is the half-way turn, 45 degrees about `z`; the second is the
60-degree turn between 30 and 90; the third walks 20 percent past the
90-degree endpoint, to 108 degrees.

The names `i`, `j` and `k` are reserved and can never be reassigned
(section 1.5). A function parameter named `k` is still yours: the
reservation protects the units, not your vocabulary.

Quaternions earn their keep in the astronomy section: `qeq2hor`
(section 1.29) builds the equatorial-to-horizon turn, so a single
rotation carries a star from right ascension and declination to
altitude and azimuth.

### 1.31 Finance

epher speaks money as well as it speaks astronomy: a time-value-of-money
solver, loan amortization, interest, and cash-flow analysis, all working
offline. Everything in this section returns plain numbers, not currency
strings, so the answers are currency-agnostic and flow straight back
into arithmetic. Rates are always per period as a fraction: `0.08/12` is
an 8% annual rate billed monthly, and `0.01` is 1% (the `%` postfix from
1.2 works too: `6 * 100%` is 0.06).

**The sign convention.** The solver follows the calculator standard
(TI): money you pay out is negative, money you receive is positive. For
a loan you took, the payout is negative and the payments are positive;
for a savings plan, the deposits are negative and the nest egg you
collect is positive. A consistent set of five fields makes the balance
zero:

```text
pv*(1+r)^n + pmt*(1+r*begin)*((1+r)^n - 1)/r + fv = 0
```

Mixing the signs up (both the loan and the payments negative) reads as
"the money never balances", and the solver answers with a domain error
rather than a nonsense number.

**The five fields in plain words.** The letters come from the
calculator tradition, so they are worth spelling out once. A period
is one step of the problem: a month for a monthly loan, a year for a
yearly one. The rate is written `r` throughout this guide, never
`i` - `i` is the imaginary unit (1.18):

| Field | Plain words |
|---|---|
| `n` | the number of periods: how many payments or compounding steps there are. A 30-year loan billed monthly runs n = 360. |
| `r` | the interest rate per period, as a fraction (0.01 is 1%). An 8% annual rate billed monthly is r = 0.08/12. |
| `pv` | the present value: what the loan or lump is worth today - the amount borrowed, or the price paid now. |
| `pmt` | the payment: the fixed amount that changes hands every period. |
| `fv` | the future value: the balance when the last period is done. 0 for a loan paid off; the savings goal for a plan. |
| `begin` | 0 when payments fall at the end of each period (the default), 1 at the beginning (rent, most salaries). |

**The time-value-of-money solver.** Five functions answer one field
with the other four given. Each name says which field it answers:

| Function | Answers |
|---|---|
| `tvm_pmt(n, r, pv, fv)` | the payment |
| `tvm_n(r, pv, pmt, fv)` | the number of periods |
| `tvm_i(n, pv, pmt, fv)` | the per-period rate (the one name keeping the old letter; the rate itself is always `r`) |
| `tvm_pv(n, r, pmt, fv)` | the present value |
| `tvm_fv(n, r, pv, pmt)` | the future value |

The classic 8% mortgage: 360 monthly payments of 733.76 against a
100,000 loan:

```epher
tvm_pmt(360, 0.08/12, -100000, 0)
```

```text
733.764573879
```

The lifetime interest is the payments times their count minus the
loan:

```epher
tvm_pmt(360, 0.08/12, -100000, 0) * 360 - 100000
```

```text
164155.246597
```

`tvm_i` reads the rate back out of a quoted payment (just under 8%/12,
because 733.76 is rounded):

```epher
tvm_i(360, -100000, 733.76, 0)
```

```text
0.00666661199068
```

`tvm_n` answers "how long". Paying 900 a month instead of the minimum:

```epher
tvm_n(0.08/12, -100000, 900, 0)
```

```text
203.163223431
```

About 203 months instead of 360. And the bank's own quote checks out:
a 100,000 loan at 5% quoting 536.82 a month really is 30 years:

```epher
tvm_n(0.05/12, 100000, -536.82, 0)
```

```text
360.002521488
```

(Note the signs flipped: here the loan is money received, so it is
positive and the payments are negative.)

`tvm_fv` grows a savings plan: 200 a month for 40 years at 6%:

```epher
tvm_fv(480, 0.06/12, 0, -200)
```

```text
398298.146866
```

`tvm_pv` prices a stream of payments: what a fund must hold today to
pay 1,500 a month for 20 years at 5%:

```epher
tvm_pv(240, 0.05/12, 1500, 0)
```

```text
-227287.969611
```

The answer is negative because buying the fund is money out today. The
other direction, how much to put aside each month to reach a goal,
asks `tvm_pmt` with the goal as `fv`: 50,000 in ten years at 5% costs
322 a month:

```epher
tvm_pmt(120, 0.05/12, 0, -50000)
```

```text
321.994242862
```

Every one of the five takes an optional last argument `begin`: 0 means
payments fall at the end of each period (the default), 1 at the
beginning (an annuity due, rent, most salaries). Beginning-of-period
payments earn interest one period longer, so the mortgage payment is a
little lower:

```epher
tvm_pmt(360, 0.08/12, -100000, 0, 1)
```

```text
728.90520584
```

The rate search caps at 100% per period and the term search at ten
million periods; a problem outside those ranges (or a sign pattern
that never balances) reports a domain error naming what it tried.

**Amortization.** `amort(p, r, n, k)` is the remaining balance once k
of a loan's payments have been made: `p` is the principal (the amount
borrowed), `r` the per-period rate, `n` the loan's full number of
payments, `k` how many are done. A fresh loan (k = 0) shows the
principal, a paid-off one (k = n) zero:

```epher
amort(100000, 0.08/12, 360, 120)
```

```text
87724.7039064
```

After ten years of the 8% mortgage, 87,725 still owed. A loop (1.10)
turns that into the amortization schedule, one line every five years:

```epher
for k in 0 to 360 step 60 do amort(100000, 0.08/12, 360, k)
```

```text
{100000, 95069.8567174, 87724.7039064, 76781.5595143, 60477.9628062, 36188.1192209, 0}
```

**Interest.** `simple_interest(p, r, t)` is `p*r*t` and
`compound_interest(p, r, n)` is `p*(1+r)^n - p`; `p` is the
principal, `r` the rate (a year's rate in the first, a per-period
rate in the second), `t` the years and `n` the periods. Both answer
the interest earned, not the balance:

```epher
simple_interest(1000, 0.05, 2)
```

```text
100
```

```epher
compound_interest(1000, 0.05, 2)
```

```text
102.5
```

The balance itself is plain arithmetic, which is the point of plain
numbers:

```epher
1000 * 1.05 ^ 2
```

```text
1102.5
```

Two everyday rates built the same way. The effective annual rate of a
6% nominal rate compounded monthly, and the rule of 72's doubling
time at 6%:

```epher
(1 + 0.06/12) ^ 12 - 1
```

```text
0.0616778118645
```

```epher
72 / (6 * 100%)
```

```text
12
```

**Cash-flow analysis.** `npv(r, flows)` discounts a cash-flow list at
the rate `r` per period: `flows[1]` is the outlay today, the rest
arrive one period apart. `irr(flows)` finds the rate where the net
present value is zero. Pay 100 today, receive 60 in each of the next
two years:

```epher
npv(0.1, {-100, 60, 60})
```

```text
500/121
```

```epher
irr({-100, 60, 60})
```

```text
0.130662386292
```

The investment earns 13.07%. (`500/121` is epher's exact-fraction
display, 1.14, showing the value whose decimal repeats; `dec(500/121)`
spells it as 4.13223140496.) The decision rule: take the project when
`npv` at your hurdle rate is positive, that is, when `irr` beats the
hurdle. At a 15% hurdle this one fails:

```epher
npv(0.15, {-100, 60, 60})
```

```text
-1300/529
```

A flow list whose entries never change sign has no meaningful rate;
`irr` reports a domain error for those.

**Everyday one-liners.** The compound annual growth rate of an
investment that went 1,000 → 2,400 in five years, and the real return
of a 7% nominal return against 2% inflation (the exact-fraction display
again; `dec(5/102)` is 0.0490196078431):

```epher
(2400/1000) ^ (1/5) - 1
```

```text
0.191357898167
```

```epher
1.07 / 1.02 - 1
```

```text
5/102
```

The script collection ships 42 ready-made finance scripts building on
these ten functions, four folders: interest, investing, loans, and
savings, each with a transcript verified against the engine
(scripts.html lists them with one-line summaries).
## 2. The web app (PWA)

### 2.1 Opening it

The web app lives at:

```text
https://epher.org/pwa/
```

No installation is needed. It works in any modern browser on a computer,
phone, or tablet.

This guide is also built into the app: open **Help → In-app user guide**
in the menu bar (tap **☰** on a phone) to read it inside the app, in
the app's current language. **Help → Constants** opens the constants browser: every
builtin constant in groups (Math, Astronomy, Physics, Chemistry), each
with its value and a short description; tap one to insert its name into
the entry field, and the search box narrows the list. Tap any example in
the guide to load it into the entry field.

### 2.2 Your first calculation

1. Click the text field (it is already focused when the page loads).
2. Type an expression, for example `2 + 3 * 4`.
3. Press **Enter** or click the **=** button.

The result appears in large text below the field. Everything from chapter 1
works here, including variables, functions, and scripts. A short single
answer stays on that line. A longer answer - a script's transcript with
several answers, a table, a long number - appears in the result pane, the
pane that also shows graphs, with one answer per line; on a phone the
pane slides into view on its own. A copy icon sits just left of the answer: press it and the answer's values land on the clipboard, one per line; the result pane's long answers copy the same way. The pane itself reads well too: a script's setup echoes sit dimmed beneath the labeled results, the final labeled line carries the answer's weight, matrices render as aligned grids, verdicts wear a check, and a Short numbers toggle shows values at six significant digits with the full value on hover - copying always sends the values verbatim.

While you type a name, a suggestion list appears beneath the field: the
arrows move the highlight, **Enter** or **Tab** accepts, **Esc** closes,
and a click accepts without leaving the keyboard. Each suggestion carries
a short description of the function or constant. **F1** shows the same
description for the word under the cursor in the hint bar above the
keypad. If the first thing you type into an empty field is an operator
(`+ - * / ^ % !`), epher inserts `ans` for you, so the line continues
from the previous answer.

The on-screen keypad types for you, exactly as if you had pressed the
keys. Its banks cover the whole language: `123` digits and operators,
`trig`, `ƒ` functions, `nΣ` numbers and statistics, `data` matrices,
lists, and strings (the bank that types `[[1, 2], [3, 4]]`, `{1, 2,
3}`, and `"text"`), `0x` conversions and bases, `dist` regression and
distribution families, `$` finance, `π∇` constants and graph commands,
and `☉` astronomy (the one bank that scrolls). Every function in this
guide is on a key somewhere. Turn on **key hints** (the **?** button)
to caption every key, or rest on a key to read what it does.

The **Settings** menu (the gear icon, or **☰ → Settings** on a phone)
holds three groups. **Theme** and **Language** do what their names
say. **Results** shapes how answers are shown: exact fractions (on by
default, so `1 / 3` displays as `1/3`), the notation (Auto,
Scientific, or Engineering), and thousands separators. These are
display settings only; the values underneath stay ordinary numbers.

### 2.3 History

Every calculation is added to the history list beneath the result, so you
can scroll back and see what you did. Newest entries appear at the top, and
the trash icon to the left of the **History** heading empties it (in the
terminal, Ctrl+L, or a click on the same icon). The history is kept while
the page is open. Running the same line again in a row does not add a second
copy, and the list keeps the most recent 1,000 lines. To empty it from the
keyboard on any surface, type `clear history`; your functions, constants,
and variables stay (that is what `reset` forgets, and `reset` keeps the
history).

Each entry sits between thin rules: a single-line expression is one row,
and a multi-line script is one entry showing all of its lines. Click an
entry to load it back into the entry field and run it again.

With the entry field empty, the arrow keys walk the history: **↓**
loads the newest entry, **↓** again the one before it, and **↑** steps
back toward the newest. The highlighted row in the list shows where you
are, and **↑** from the newest entry returns the field to empty. The
walk ends as soon as you edit the text, and the arrows go back to
moving the cursor.

### 2.4 Graphing

Type `graph` followed by an expression and press **Enter**:

```epher
graph x ^ 2
```

epher draws the curve y = f(x) from x = −10 to x = 10 beneath the input,
on a grid with labelled axes. You can graph any expression, including
your own functions:

```epher
def f(x) = x ^ 3
graph f(x)
```

Every `graph` line adds another curve to the same plot, each with its own
colour, and a legend naming them. The curves are all solid, so the
legend and the captions are what tell them apart without colour. `graph clear` empties
the plot, and a **Clear graph** button at the top of the graph pane does
the same for curves and 3D surfaces together. The TUI keeps the command in
its **Graph** menu.

At the top of the graph pane, beside **Clear graph**, **Copy SVG**, and
**Save PNG**, the toolbar can hide the list of points of interest and
the highlighted points drawn on the plot itself. Directly above every
plot sits a strip of icon-labelled sliders, the words in each one's
tooltip: line thickness (0 to 4 in steps of 0.1 for 2D curves, 0 to
0.4 in steps of 0.05 for 3D plots, with 0.2 the default - only the kind
in view is shown, and each kind remembers its own value), plus zoom on
every plot and, on 3D and solar plots, the horizontal and vertical
rotation speeds. Pressing a slider's icon resets that slider to its
default. Every legend entry has a checkbox, checked by default:
unchecking a curve, a 3D surface, a space curve, or a solar planet hides
it from the plot, its points of interest, and the SVG export (the Sun is
the one entry without a checkbox: it is always shown).

```epher
graph x ^ 2
graph x ^ 3
```

Points where the expression has no value (a division by zero, for
example) are skipped, leaving a gap in the curve. A jump that is
really a vertical asymptote is never drawn as a connecting line.

#### 2.4.1 What you can plot

A domain of your choice:

```epher
graph sin(x) from 0 to 2*pi
```

Parametric curves, with t running from 0 to 2π:

```epher
graph param 2*cos(t), 3*sin(t)
```

Polar curves:

```epher
graph polar 1 + cos(theta)
```

Regions: `y <` shades the area below the curve, `y >` shades above:

```epher
graph y < x ^ 2
```
#### 2.4.2 Reading the plot

**Trace:** move the pointer over the plot, or focus it and press the
arrow keys. The nearest point on a curve is marked, with its
coordinates announced beneath the plot.

**Points of interest:** after every graph command epher finds the roots
and turning points of each curve and the intersections between curves,
marks them on the plot, and lists them beneath it:

```text
root (-1, 0)   minimum (0, 0)   root (1, 0)
```

**Tables:** the `table` command prints a table of values (rows where the
expression has no value are blank). An optional `derivative <expr>`
clause adds a third column, the numeric derivative of that expression
at each x:

```epher
table x ^ 2 from -2 to 2 points 5 derivative x ^ 2
```

```text
         x           y          y'
        -2           4          -4
        -1           1          -2
         0           0           0
         1           1           2
         2           4           4
```

Table cells follow the Results settings: with exact fractions on (the
default), a value that is a simple fraction shows as one, `table x / 3
from 0 to 1 points 4` lists `1/3` instead of `0.333`.

```epher
table x ^ 2 from -2 to 2 points 5
```

```text
         x           y
        -2           4
        -1           1
         0           0
         1           1
         2           4
```

Two more clauses cover the rest of the work. `values <list>` takes the x column from a data list instead of an even grid: hand it your data and see it transformed:

```epher
d = {1, 2, 3, 4, 5}
table x ^ 2 values d
```

```text
         x           y
         1           1
         2           4
         3           9
         4          16
         5          25
```

And `exact` / `approx` force the cell display for one table: `exact` shows simple fractions wherever they fit, `approx` shows decimals; each overrides the Results settings for that one command.

#### 2.4.3 Sliders and export

Define a constant, use it in a graph, and a slider appears beneath the
plot. Drag it (or move it with the arrow keys) and every curve redraws:

```epher
const a = 1
graph a * x ^ 2
```

Every plot zooms the same way: scroll the mouse wheel over it (or
pinch on a touch screen) to zoom in and out, and the zoom slider above
the plot moves with you. Data plots - scatter, histogram, and
box-and-whisker - zoom exactly like curves.

**Copy SVG** copies the current plot as a self-contained SVG image for
pasting into documents. The colours are baked in and the background is
transparent, so it sits on any page, slide, or document. **Save PNG**
saves the same picture as a bitmap at twice its size, so curves stay
crisp, with the same transparent background; the desktop app asks where
to put it, the browser app saves it to your downloads (or asks, where
the browser offers to). The slider rows and any animated constants sit
directly beneath the plot, above the points-of-interest list. An
animated slider is a real control: grab its indicator and drag it to a
new value (grabbing stops the animation first), or nudge it with the
arrow keys while it is focused.

#### 2.4.4 3D surfaces

`graph3d` plots a surface z = f(x, y) over a square domain (−5 to 5, or
your `from a to b`):

```epher
graph3d x ^ 2 - y ^ 2
```

Mesh lines nearer to you are drawn stronger, so the shape reads in depth.
Several `graph3d` lines overlay, like curves, and `graph3d clear` empties
the plot. The pane shows one kind at a time: drawing a surface clears
the 2D curves, and drawing a curve clears the surfaces. Each plot
keeps its full size. Rotate the view by dragging, or focus the plot and use the arrow
keys. The terminal UI draws the same surface as an ASCII wireframe, with
the arrow keys rotating it.

Space curves plot with `param`: `graph3d param cos(t), sin(t), t` draws a helix over the t range you give (`from 0 to 6.28318`), or 0 to 2pi by default. Same pane, same rotation, zoom, and animation.
#### 2.4.5 Animation

Every slider has a play button. It steps its constant through the
slider's range and loops around: the indicator travels the full track
and returns to the start when it reaches the end. This is the standard
way calculators animate: you animate a parameter, and everything that
uses it moves. Press the button again to pause.

A "time" variable is just a constant you animate:

```epher
const t = 0
graph sin(x - t)
```

Playing t's slider makes the wave travel. 3D surfaces animate the same
way. Define a constant first, then play its slider:

```epher
const a = 1
graph3d sin(a * (x ^ 2 + y ^ 2)) from -3 to 3
```

In the terminal UI, the space bar starts and stops the animation.

### 2.5 Installing it and using it offline

The web app is a *progressive web app*: after one visit it works fully
offline, and you can install it like a normal app.

- **Chrome, Edge, or Android:** click the install icon in the address bar
  (or *Install app* in the browser menu), then confirm.
- **iPhone / iPad (Safari):** tap **Share** → **Add to Home Screen**.
- **Other browsers:** look for *Install* or *Add to Home Screen* in the menu.

Once installed, launch it from your home screen or app list. It opens
instantly, even with no internet connection.

### 2.6 What the web app does not do

The web app keeps your work to the current session: it evaluates
expressions, graphs them (section 2.4), and keeps a history. The **save**,
**save script**, and **language** commands work in the desktop, command
line, and terminal versions (chapters 3, 4, and 5). In the web app they
answer with a note that saving works there. Your recent activity is
remembered - the history, your variables and functions, and the last
answer survive closing the app, kept in this browser only.

## 3. The desktop app

The desktop app is a normal window around the same web app. Everything in
chapter 2 applies; the difference is only how you install and start it.

### 3.1 Installing

Download one installer for your system from the epher website:

- **Windows:** run `epher-windows-x86_64.exe`. The installer puts `epher` on
  your PATH. Open a new CMD or PowerShell window and `epher "2 + 2"` works.
  Because the build is not signed, choose *More info* → *Run anyway* on the
  first launch.
- **macOS:** open `epher-macos-aarch64.dmg` and drag epher into Applications.
  Because the build is not signed, macOS may block the first launch: allow
  the app via *Open Anyway* in System Settings → *Privacy & Security*.
- **Linux (Debian/Ubuntu):** the `.deb` package

```sh
sudo apt install ./epher-linux-x86_64.deb
```

- **Linux (Fedora/RHEL):** the `.rpm` package

```sh
sudo dnf install ./epher-linux-x86_64.rpm
```

- **Linux (any distro, including Arch):** the AppImage. Make it executable
  and run it:

```sh
chmod +x epher-linux-x86_64.AppImage
./epher-linux-x86_64.AppImage
```

**Or install from a repository or store**: updates then arrive with your
package manager. On Debian/Ubuntu:

```sh
curl -fsSL https://epher.org/apt/KEY.gpg | sudo tee /etc/apt/keyrings/epher.gpg >/dev/null
curl -fsSL https://epher.org/epher.sources | sudo tee /etc/apt/sources.list.d/epher.sources >/dev/null
sudo apt update && sudo apt install epher
```

On Fedora:

```sh
curl -fsSL https://epher.org/epher.repo | sudo tee /etc/yum.repos.d/epher.repo >/dev/null
sudo dnf install epher
```

ARM64 builds of the `.deb`, `.rpm`, and AppImage are on the download page.

Every installer contains the *whole* epher: the desktop app, the command
line (chapter 4), and the terminal UI (chapter 5), as the single `epher`
command. On Linux, the package puts `epher` in `/usr/bin`.

### 3.2 Using it

Launch epher like any other application. You get a window with the same
interface as the web app: type an expression, press **Enter** or click
**=**, and read the result. Graphing works here too. `graph x ^ 2` draws
in the window (chapter 2.4). The window can be window. The menu bar
includes **Help → In-app user guide**, the same guide as this page, with
tap-to-load examples.

You can also open it from a terminal: a bare `epher` (or `epher gui`) starts
the desktop app. On macOS, use the **Install the epher command** button inside
the app to put `epher` on your terminal PATH.

### 3.3 Storage: one store with the CLI and TUI

The desktop app shares its storage with the command line and terminal
versions. Functions, constants, scripts, history, and the language preference live in
one place, `~/.epher` on your computer (or `EPHER_STORE_DIR`, chapter
4.6), and everything saved in one version is available in the others:

```text
def area(w, h) = w * h
save area
```

Define `area` in the desktop app, `save` it, close the window. Then open
the CLI and `area(3, 4)` just works. It works the other way too: functions
and scripts you saved in the CLI or TUI are already there when the desktop
window opens, including variables set by saved scripts. The `save`,
`save script`, and `language` commands from chapter 4 work exactly the
same here.

Commands you type in the CLI, the REPL, the TUI, or the desktop app
all join the same history, and the session travels too: variables
you assign and the `ans` value follow you from one version to the
next. The shared store is live: while two versions are open at once,
a change in one is reflected in the other immediately (the desktop
app and the TUI watch the store and refresh in place).

> The web app in the browser is the one version that does not use this
> storage. It keeps each session to itself (chapter 2.6).

## 4. The command line (CLI)

The CLI is the text side of the same `epher` program as the desktop app.
It has three modes: one-shot evaluation, piped scripts, and an interactive
session for longer work.

For help at any time, run `epher --help` (all commands, with
examples) or `epher help` (the full manual; on Linux packages this is the
`man epher` page).

Every installer carries the whole script collection with it - the same
scripts the website's Scripts page browses - and installs it beside the
program. The terminal commands you can copy on the website, in the
scripts' README, and below all point at that installed folder, so they
work as soon as epher is installed:

```sh
# Debian, Ubuntu, Fedora (deb, rpm)
epher /usr/lib/epher/scripts/astronomy/moon/full-moons.epher

# Windows (PowerShell)
epher "$env:LOCALAPPDATA\epher\scripts\astronomy\moon\full-moons.epher"

# macOS
epher /Applications/epher.app/Contents/Resources/scripts/astronomy/moon/full-moons.epher
```

### 4.1 One-shot calculations

Give the expression as an argument:

```sh
epher "2 + 3 * 4"
```

```text
14
```

You can do anything from chapter 1 that is a single expression:

```sh
epher "if 3 > 2 then 10 else 20"
```

```text
10
```

An expression that starts with a minus sign works directly:

```sh
epher "-2 + 5"
```

```text
3
```

One-shot mode is for scripts, from a single expression up to a whole
program. Each statement's value prints on its own line:

```sh
epher "x = 10; x + 5"
```

```text
10
15
```

Statements joined with newlines work the same way inside the argument.
Anything from chapter 1 is available: variables, functions, loops,
everything. The lines share one session, like a piped script
(section 4.2).

### 4.2 Piped scripts

`epher -` reads expressions from standard input, one line at a time, the way
scripting languages are used in pipelines:

```sh
# Linux and macOS (bash, zsh)
printf "x = 3\nx * 10\n" | epher -

# Windows PowerShell
"x = 3`nx * 10" | epher -
```

```text
= 3
= 30
```

Everything from chapter 1 works, and the lines share one session: a function
defined on an early line is available later, and `save` writes to the same
store as always. Errors print and the script keeps going. A line may join
several statements with `;`. Newlines and `;` mean the same thing
everywhere in epher.


A file works the same way: `epher plots/sine.epher` runs every line of the file in order and prints each result. The argument is treated as a file when it names an existing file and contains a `.`, `/` or `\` - so `epher x` still evaluates the name `x`. Give script files the `.epher` file type: that is the kind of file the epher editor extension opens with live answers (chapter 6), and every script that ships with epher uses it.
### 4.3 The interactive session (REPL)

Start it with `epher repl`:

```sh
epher repl
```

> A bare `epher` with no arguments opens the desktop app (chapter 3).

epher prints its prompt and waits:

```text
epher>
```

Now type anything from chapter 1, one line at a time. Variables keep their
values between lines:

```text
epher> x = 5
= 5
epher> x ^ 2
= 25
```

The prompt edits like a shell: the left and right arrows move inside the
line, up and down walk through earlier lines (the sessions share one
history, so lines from yesterday are one up-press away, each recalled as
the expression you typed, ready to edit and run again), Ctrl-C
abandons the current line for a fresh prompt, Ctrl-L clears the history,
and Ctrl-D ends the session.

The `table` command (section 2.4.2) prints a table of values here too:

```text
epher> table x ^ 2 from -2 to 2 points 5
         x           y
        -2           4
        -1           1
         0           0
         1           1
         2           4
```

`graph` lines plot here too: the curves build up across lines, and
`graph save plot.svg` writes the same SVG image the web app's
**Copy SVG** button yields. `graph3d save file.svg` saves a 3D surface
the same way. The same graph lines work in one-shot and piped scripts:
`epher "graph sin(x); graph save plot.svg"` is a complete plot in one
command.

Each answer is shown as `= result`. To leave, type `quit` (or `exit`):

```text
epher> quit
```

Your history is remembered: the next time you run `epher repl`, the previous
session's lines are still there. `clear history` empties it (Ctrl-L does
the same) without touching your saved functions, constants, or variables.


The `load` command runs a script - a file path, or the name of a script you saved with `save script` - line by line, exactly as if you had typed it:

```text
epher> load plots/sine.epher
epher> load my_setup
```
### 4.4 Saving functions, constants and scripts

Define a function, then save it:

```text
epher> def fib(n) = if n <= 1 then n else fib(n - 1) + fib(n - 2)
epher> save fib
saved fib
```

The `save fib` command stores the function on disk. Next time you start the
session, `fib` is already defined:

```text
epher> fib(10)
= 55
```

Constants save the same way. `save` on the constant's name:

```text
epher> const tax = 0.2
epher> save tax
saved tax
```

To save a whole script (the last line you typed) use `save script`:

```text
epher> x = 0; while x < 5 do x = x + 1; x
= 5
epher> save script count_to_five
saved script count_to_five
```

Saved scripts run automatically when epher starts, so anything they define is
ready for you.


You can also load a saved script on demand with `load count_to_five`, or keep it as a plain file and run `load count_to_five.epher`; `epher count_to_five.epher` runs it straight from the command line (section 4.2).
### 4.5 Changing the interface language

The interface language is chosen from the languages you set on your device.
To override it, type `language` followed by one of: `en`, `zh-CN`, `hi`,
`es`, `fr`, `ar`, `de`, `pt`:

```text
epher> language fr
language set to fr
```

The choice is remembered for next time. Note: the language you *type*, the
expression language, is always the same, in any interface language.

### 4.6 Where your data lives

Functions, scripts, history, and your language choice are stored in one
folder on your computer:

```text
~/.epher
```

Delete that folder to start completely fresh. To use a different location,
set the environment variable `EPHER_STORE_DIR` before starting epher:

```sh
EPHER_STORE_DIR=/tmp/my-epher epher repl
```

## 5. The terminal UI (TUI)

The TUI is a full-screen version of the interactive session, inside your
terminal. It is part of the same `epher` program. Start it with:

```sh
epher tui
```

### 5.1 The screen

The screen is divided into panels:

- **Expression**: the input box (top). Shift+Enter starts a new line,
  and the arrow keys or a mouse click move the cursor inside the text.
- The current **result** right below it.
- **History**: every line you entered, with its answer.
- **Graph**: the plot from the `graph` command (bottom).
- A hint line shows the keyboard shortcuts.

### 5.2 Keys

| Key | Action |
|---|---|
| Type | add to the expression at the cursor |
| **Enter** | evaluate the whole script (a multi-line entry runs as one history item) |
| **Shift+Enter** | start a new line |
| **← → ↑ ↓** | move the cursor inside the text; with the input empty, **↓** recalls the newest history line and **↑ ↓** then walk the list (the highlighted row shows where you are; **↑** from the newest empties the input again) |
| **Esc** | clear the input line |
| **F1** | describe the function under the cursor (in the answer line) |
| **Ctrl+C** | quit |
| **q** | quit (when the input is empty) |
| **← →** / **Shift+↑ ↓** | rotate the 3D view (when the input is empty) |
| **Space** | start/stop the animation (when the input is empty) |
| **F9** | open the menus (File, Edit, Graph, Settings, Help) |
| **Tab** | focus the always-visible keypad (or history, from the keypad); switch its banks (**Esc** returns focus to typing) |
| **Mouse** | click menus and popup items, keypad cells and bank tabs, and history lines (loads the expression); drag the graph panel to orbit (3D) or pan (2D), the wheel zooms, a double-click resets the view |
| **Ctrl+L** | clear the history |

The **Help** menu opens the in-app guide, the keypad key help, and a
constants browser: the builtin constants in groups, arrows choose a
row, **Enter** inserts its name into the expression at the cursor, and
**Esc** closes.

The keypad's banks hold every function, constant, and command the
language supports, in the web keypad's tab order: **trig**, **fn**,
**num**, **data**, **dist**, **fin**, **0x**, **var**, and **astro**
(the digits bank is **123**). The
0x bank holds the exactness and base conversions (`frac`, `dec`,
`big`, `bin`, `oct`, `hex`) and the factorial `!`. Arrow keys
move the highlight, **Enter** inserts the token, and **Tab** cycles
the banks. An operator typed into an empty line (or inserted from the
keypad) adds `ans` first, so the line continues from the previous
answer.

The **Settings** menu offers the same result display choices as the
web app (exact fractions, notation, thousands separators), next to the
theme and language rows.

### 5.3 Graphing

Type `graph` followed by an expression, and press **Enter**:

```epher
graph x ^ 2
```

epher samples the curve from x = −10 to x = 10 and draws it as an ASCII
plot in the Graph panel; the legend above the plot names what is plotted.

`graph clear` empties the plot, and the **Graph** menu does the same; the
**Help** menu opens this guide inside the TUI (arrow keys scroll, **Esc**
closes). The **Settings** menu can hide the points of
interest listed under the plot.

You can graph any expression, including your own functions. First define
one, then graph it:

```epher
def f(x) = x ^ 3
graph f(x)
```

Every `graph` line adds a curve to the plot, drawn with its own symbol
(`o`, `x`, `+`, `*`); `graph clear` empties the plot. The same grammar as
the web app applies: a domain (`graph sin(x) from 0 to 2*pi`), parametric
curves (`graph param 2*cos(t), 3*sin(t)`), polar curves
(`graph polar 1 + cos(theta)`), and regions (`graph y < x ^ 2` shades the
area below the curve).

Points where the expression has no value (for example division by zero)
are simply skipped, leaving a gap in the plot. After every graph command
the TUI lists the points of interest (roots, turning points, and
intersections) under the plot. The `table` command (section 2.4.2) works
here too.

`graph3d x ^ 2 - y ^ 2` plots a 3D surface as an ASCII wireframe.
Rotate it with ← → (and Shift+↑ ↓ for the pitch) while the input is
empty, and press the
space bar to animate a slider constant (section 2.4.5). The bottom hint
line shows the rotate and space hints only while a 3D surface or an
animatable curve is displayed, and the history hint while the input is
empty and the history has a line.

`graph save plot.svg` writes the current plot as the same SVG image the
web app's **Copy SVG** button yields; `graph3d save file.svg` saves the
3D wireframe from the angle you are looking at.

### 5.4 Saving and persistence

The TUI shares its storage with the CLI: everything saved in one is
available in the other. Functions, scripts, history, and the language
preference live in `~/.epher` (chapter 4.6), and the same `save`,
`save script`, and `language` commands work here.

## 6. In your editor and notes

The epher extension brings the language into the editor you already write
in: VS Code, VSCodium, Cursor, the JetBrains IDEs, Visual Studio, Neovim,
Vim, Emacs, Sublime Text, Zed, Eclipse, and the note app Obsidian. You write
a script in a file, and each statement's answer appears beside it while you
type. There is no epher to install and nothing to press first: the editor is
the calculator.

### 6.1 What it is

Install the extension (next section) and open a file whose name ends in
`.epher`, for example `triangle.epher`. That ending is the *file type*, and
it is how the editor knows the file is epher. Type anything from chapter 1,
line by line, and the answers appear as you go:

```epher
a = 3
b = 4
sqrt(a ^ 2 + b ^ 2)
```

```text
3
4
5
```

epher writes each of these three answers at the end of its own line: `= 3`
after the first, `= 4` after the second, `= 5` after the third. Five things
work as you type:

- **Answers beside the lines.** Each statement's value sits at the end of
  the line that produced it, and changes the moment the line changes.
- **Mistakes underlined.** A syntax error is underlined at the exact token,
  and a wrong calculation shows the same message the calculator shows
  (section 1.16).
- **Hover for a signature.** Rest on a name to see what it expects: a
  built-in function or constant shows its signature and a short
  description, your own function shows its definition, and your own
  constant its current value.
- **Completion and snippets.** While you type a name, a list offers the
  built-in functions and constants, your own definitions, the keywords, and
  snippets for the common shapes: `def`, `for`, `if`, `while`, `solve`, a
  list, a matrix.
- **Units colored as units.** In `2 m` the `m` is a unit, not a variable,
  and it is colored that way.

### 6.2 Installing

Install the extension for your editor the way you install any extension.
The editors fall into three groups, by where the engine comes from:

| Editors | What you install | After that |
|---|---|---|
| VS Code, VSCodium, Cursor, Visual Studio, Obsidian | The extension or plugin, from its marketplace or directory | Nothing: the engine is inside the extension, and it works offline |
| JetBrains IDEs, Sublime Text, Zed | The extension, the way your editor installs extensions | The extension downloads the language server once, the first time you open an epher file; after that everything is local |
| Neovim, Vim, Emacs, Eclipse | The language server, `epher-lsp`, once, then the ready-made configuration | Diagnostics, answers, hover, and completion follow |

The *language server* is the small program that understands epher; the
extension is its window in the editor. The step-by-step instructions for
each editor, in every language, are on the IDE page of the website:

```text
https://epher.org/ide.html
```

### 6.3 Writing a script file

A `.epher` file is a script (section 1.13): its statements run one after
another from the top, and newlines and `;` mean the same thing as in the
calculator. Three things are different from the calculator's entry field.

**The whole file is one script, and it runs again on every change.** Add a
line, and every answer in the file updates, because epher runs the file
again from the top. A name defined on line 3 is known on line 30, and never
before line 3:

```epher
def hyp(a, b) = sqrt(a ^ 2 + b ^ 2)
hyp(3, 4)
hyp(5, 12)
```

```text
5
13
```

**A file is self-contained.** It starts with a clean sheet: the functions,
constants and variables you saved in the calculator are not in it, and
nothing you type in a file is saved to the calculator (section 6.6 says
why). Everything a file needs, it must define itself.

**Comments and layout are yours.** Keep notes the way section 1.13 shows,
with `//` or `#` to the end of a line, or `/* ... */` around a block that
may span several lines. A `do ... end` body may span lines too, and you may
indent it as you like: epher reads the structure, not the spaces.

### 6.4 Running the whole script

The answer beside a line is short: one value. A long answer, a table, a
graph, or the whole transcript belongs in the **results pane**, and the
pane opens when you run the script. Run a loan schedule like the one in
section 1.31, and a list of seven balances lands beside one line:

```epher
// a 1,000 loan at 1% a month over a year: the balance after each payment
for k in 0 to 6 do amort(1000, 0.01, 12, k)
```

```text
{1000, 921.151211322, 841.513934757, 761.080285426, 679.842299602, 597.791933919, 514.92106458}
```

Running is one command in every editor:

| Editors | How to run |
|---|---|
| VS Code, VSCodium, Cursor | **Run script** above the first line (the play icon), **Ctrl+Enter** (**Cmd+Enter** on macOS), **F5**, or the command palette |
| JetBrains IDEs, Visual Studio | The **Tools** menu, then **Run Epher Script** |
| Neovim, Vim | `:EpherRun` |
| Emacs, Sublime Text | `C-c C-c` in Emacs; **LSP-epher: Run Script** in Sublime Text's command palette |
| Zed | The `epher: run current file` task, which needs the `epher` command (chapter 4) on your PATH |
| Eclipse | No run command yet; the answers beside the lines still work |

The pane shows the transcript the way the calculator's result pane shows it
(section 2.2): setup lines dimmed, the answer emphasized, matrices as
grids, and every error on the line that caused it. Choose a result to jump
to its line. Every graph the script draws is drawn in the pane as a
picture: curves, 3D surfaces, data plots, and the solar system. In VS Code,
the JetBrains IDEs and Visual Studio the graphs are drawn inside the pane;
in Neovim, Vim, Emacs and Sublime Text each graph is written as an SVG
file and opened with your system's image viewer.

F5 in VS Code is just another way to run: epher has nothing to pause or
step through, so there are no breakpoints.

### 6.5 epher code blocks in markdown notes

Markdown is the plain-text format of README files, wikis, and note apps
such as Obsidian: a `.md` file. In markdown you mark a block as code with a
*fence*, three backticks on their own line before and after it, and the
word after the first fence names the language. An *epher code block* is a
fence whose word is `epher`, and in the editor it gets everything a
`.epher` file gets, right inside the note:

````markdown
# A note on circles

The area of a circle of radius 3:

```epher
pi * 3 ^ 2
```
````

The block is colored like epher, a mistake is underlined at its token, and
`= 28.2743338823` appears at the end of the line.

**All the epher code blocks in one file are one script.** epher reads them
in order from the top, as if the prose were not there. So a later block can
use a name that an earlier block defined, which is how a note flows:

````markdown
```epher
radius = 5
```

The circumference is two pi times the radius:

```epher
2 * pi * radius
```
````

The first block shows `= 5` and the second `= 31.4159265359`.

**Running a note.** Run the file the way you run a script (previous
section). Every block runs, in order, and the results pane lists each
answer with the line of the note it came from, so a mistake points at the
line that caused it.

Epher code blocks work as soon as you open the file in VS Code, VSCodium,
Cursor, the JetBrains IDEs, Visual Studio, Neovim and Eclipse. In Vim,
Sublime Text and Emacs you turn markdown on first (one line; the IDE page
shows it). Zed cannot attach the language to markdown files, so there the
blocks stay ordinary code blocks.

**Obsidian.** The note app Obsidian has its own epher plugin, and it needs
no Run command at all. In Reading view, every epher code block shows its
values beside its statements and draws its graphs under the line that made
them, and a mistake points at its line. It works on phones and tablets
too, because the engine is inside the plugin. Install it from Obsidian's
community plugins: search for epher.

### 6.6 What the editor does not do

- **It does not see your saved work.** Every file, and every note, starts
  with a clean sheet: the functions, constants and scripts you saved in the
  calculator (chapters 3 to 5) are not available in the editor. And nothing
  goes the other way: `save`, `save script`, `language` and `theme` typed in
  a file are skipped without a message, and a run is not added to the
  calculator's history. Everything a script needs, it must define itself;
  then it runs the same way in the editor, in the calculator, and from the
  command line.
- **It does not step through a script.** There are no breakpoints, because
  there is nothing to pause.
- **A note runs as a whole.** There is no way to run a single code block on
  its own, and `epher note.md` does not run the blocks from the command
  line.
- **Zed has no markdown features.** Epher code blocks in a note are
  ordinary code blocks there, and running a `.epher` file uses the `epher`
  command, which Zed's run task needs on your PATH.

## 7. Your data and privacy

- The **installed epher program** (desktop app, CLI, and TUI) stores
  functions, scripts, history, and the language choice locally in `~/.epher`
  (or `EPHER_STORE_DIR`). Nothing leaves your computer.
- The **web app** keeps nothing on disk: history lasts only while the page
  is open. The web app can work offline because the page itself is stored by
  your browser.
- The **editor extension and the Obsidian plugin** calculate on your device
  and send nothing. The JetBrains IDEs, Sublime Text and Zed download the
  language server from epher's GitHub releases once, the first time you open
  an epher file; after that everything is local. The others carry the engine
  inside the extension, or use the server you installed yourself.

All six versions run the calculation entirely on your device. Nothing is
sent anywhere.

