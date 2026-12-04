# A mortgage overpayment tracker, in epher

[moc.torky.co.uk](https://moc.torky.co.uk/) is a mortgage **overpayment
tracker**: a web page that answers one question — *what happens if I pay a
bit more than the bank asks for each month?* You give it your loan, add any
one-off or regular overpayments, and it draws your balance falling over time
and adds up the interest you save.

This page rebuilds that idea with **epher**, using the website's own example
loan. Every `epher` code block below is live: if you open this file in an
epher editor (VS Code, JetBrains, Visual Studio, Vim, Emacs, … — anything
with the epher extension), the results pane runs all of the blocks together
as one script, in order, top to bottom. Nothing here is a picture of code —
it *is* the code.

## The example loan

The website ships with this sample, so we use exactly the same numbers:

| Input | Value |
|---|---|
| Balance owed at the start | £245,000 |
| Start date | October 2026 |
| Interest rate | 4.75% a year |
| Regular monthly payment | £1,450 |
| Original term | 25 years |
| One-off overpayment | £3,000 in January 2027 |
| Regular overpayment | £200 a month, from November 2026 |

epher works with plain numbers, so we count **months** instead of reading
dates. Month 1 is October 2026, the month the loan starts:

| Calendar date | Month number |
|---|---|
| Oct 2026 | 1 |
| Nov 2026 | 2 |
| Dec 2026 | 3 |
| Jan 2027 | 4 |

## 1. The loan facts

These are the website's input boxes. They are `const` values — the knobs of
the whole page. Change them and every block below follows along, because all
the blocks run as one script.

```epher
const principal = 245000   // what you owe at the start
const rate = 4.75%         // the yearly rate; 4.75% means 0.0475
const payment = 1450       // what you pay each month
const years = 25           // the original term
const mrate = rate / 12    // the monthly rate (a fraction, e.g. 0.0039583)
const months = years * 12  // the term in months
const extra = 200          // regular overpayment, from month 2 (Nov 2026)
const lump = 3000          // one-off overpayment, in month 4 (Jan 2027)
```

Nothing prints here — `const` definitions are silent. The `4.75%` spelling
is epher's percent operator: it just means "divided by 100".

## 2. What does the bank actually ask for?

The £1,450 payment is a choice. The *minimum* the loan needs is answered by
one of epher's **TVM functions** (TVM = time value of money, the standard
finance family on every graphing calculator):

```epher
print("minimum monthly payment:", tvm_pmt(months, mrate, -principal, 0))
```

You should see about **£1,396.79** — so £1,450 is already £53 a month above
the bare minimum.

A note on the minus sign: TVM follows the calculator convention that money
flowing *to you* is negative and money flowing *away from you* is positive.
The £245,000 arrived in your pocket, so it enters as `-principal`; the
answer comes back positive because it is money you pay out.

## 3. The balance, month by month

The website redraws a balance curve every time you edit an input. The maths
behind it is one line: each month the balance grows by the interest and
shrinks by the payment. After `k` months at only the regular payment:

```epher
def bal_base(k) = principal * (1 + mrate) ^ k - payment * ((1 + mrate) ^ k - 1) / mrate
```

The plan with overpayments needs one extra idea. Your monthly total changes
twice — the £200 starts in month 2, and the £3,000 lands in month 4. Each
time the monthly amount changes, the balance simply continues on a new
"footing", like a fresh mini-loan of whatever is left. So we record the
balance at each footing and define one function that picks the right leg:

```epher
const b1 = principal * (1 + mrate) - payment                        // after month 1 (£1,450 only)
const b3 = b1 * (1 + mrate) ^ 2 - (payment + extra) * ((1 + mrate) ^ 2 - 1) / mrate   // after month 3
const b4 = b3 * (1 + mrate) - (payment + extra + lump)              // after month 4, lump paid
def bal_op(k) = if k <= 1 then bal_base(k) else if k <= 3 then b1 * (1 + mrate) ^ (k - 1) - (payment + extra) * ((1 + mrate) ^ (k - 1) - 1) / mrate else if k <= 4 then b3 * (1 + mrate) ^ (k - 3) - (payment + extra + lump) * ((1 + mrate) ^ (k - 3) - 1) / mrate else b4 * (1 + mrate) ^ (k - 4) - (payment + extra) * ((1 + mrate) ^ (k - 4) - 1) / mrate
```

Try it: where are you after one year on each plan?

```epher
print("balance after 12 months, without overpayments:", bal_base(12))
print("balance after 12 months, with overpayments:   ", bal_op(12))
```

You should see about **£239,110** without the overpayments and **£233,770**
with them — the overpayments have already pulled you **£5,340** ahead after
one year.

## 4. When will it be paid off?

This is the website's headline stat — the payoff date and the green "sooner"
chip. The TVM solver answers it directly: ask `tvm_n` (n for *number of
payments*) how long each plan runs.

```epher
const n_base = tvm_n(mrate, -principal, payment, 0)
const n_op = 4 + tvm_n(mrate, -bal_op(4), payment + extra, 0)
print("payoff, without overpayments: month", n_base)
print("payoff, with overpayments:    month", n_op)
print("months sooner:", n_base - n_op)
```

The answers are about **279.7** and **220.3** months — fractions are fine,
the last payment is simply a bit smaller than the rest. In calendar terms:

- **Without overpayments:** month 280, January 2050.
- **With overpayments:** month 221, February 2045.
- **59 months sooner** — the website would print "4 years 11 months sooner".

(Why `4 +` in the second line? Month 4 is where the payment settled at
£1,650, so we solve the remaining mini-loan from that footing.)

## 5. The three summary cards

The website shows three cards: opening balance, payoff date, interest
saved. We have the first two; the interest needs a little counting — total
paid minus what you borrowed. The trick from the last section applies: full
payments plus one smaller final payment.

```epher
const full_base = ceil(n_base)
const last_base = bal_base(full_base - 1) * (1 + mrate)
const interest_base = (full_base - 1) * payment + last_base - principal

const full_op = ceil(n_op)
const last_op = bal_op(full_op - 1) * (1 + mrate)
const paid_op = payment + 2 * (payment + extra) + (payment + extra + lump) + (full_op - 5) * (payment + extra) + last_op
const interest_op = paid_op - principal

print("total interest, without overpayments:", interest_base)
print("total interest, with overpayments:   ", interest_op)
print("interest saved:", interest_base - interest_op)
```

You should see about **£160,616** of interest on the plain plan, **£121,268**
with the overpayments — so the £200 a month and the one £3,000 lump save
about **£39,348**. That is the website's third card.

## 6. The picture

The website's chart draws both plans as lines. Two `graph` statements do it;
the second overlays the first. The `max(..., 0)` keeps each line resting at
zero after its loan is done, just like the website's chart.

```epher
graph max(bal_base(x), 0) from 0 to 285
graph max(bal_op(x), 0) from 0 to 285
```

The horizontal axis is months since October 2026. You should see the
with-overpayments curve dive below the baseline and reach the floor five
years earlier — the picture behind the "59 months sooner" chip.

## 7. The table view

The website's ledger collapses into one row per year. epher's `table`
statement prints exactly that: x is years since October 2026, y is the
balance still owed on the plain plan (`approx` asks for decimals, not
fractions).

```epher
table max(bal_base(x * 12), 0) from 0 to 23 points 24 approx
```

And the website's green "ahead" column — how much less you owe because you
overpaid — is just the gap between the two plans, year by year. We stop at
year 18, the last full year before the overpayment plan clears:

```epher
table max(bal_base(x * 12), 0) - max(bal_op(x * 12), 0) from 0 to 18 points 19 approx
```

Read it as "by the end of year 12, the balance is about £43,600 lower than
it would have been" — and the gap keeps widening until February 2045, when
the overpayment plan reaches zero.

## 8. The first-year ledger

The website also lists one row per month: interest, what you paid, the
balance, and how far ahead you are. Same idea, epher style — a helper `def`
per column, then a `for` loop that collects twelve rows:

```epher
def cents(x) = floor(x * 100 + 0.5) / 100        // round to the penny for display
def ledger_interest(k) = bal_op(k - 1) * mrate             // interest charged in month k
def ledger_paid(k) = bal_op(k - 1) * (1 + mrate) - bal_op(k)   // total paid in month k
def row_op(k) = {k, cents(ledger_interest(k)), cents(ledger_paid(k)), cents(bal_op(k)), cents(bal_base(k)), cents(bal_base(k) - bal_op(k))}
for k in 1 to 12 do row_op(k)
```

(The helpers are called `ledger_interest` and `ledger_paid` rather than
`interest_op` and `paid_op` because section 5 already used those names for
the loan-wide totals — one script, one name per thing.)

Each row is `{month, interest, paid, balance, baseline, ahead}`. Spot the
two overpayments in the `paid` column: £1,450 in month 1, £1,650 from month
2, and £4,650 in month 4 (the £3,000 lump). The `ahead` column starts at 0
and grows every month after — that is the whole point of the website.

## 9. Check the machine yourself

Everything above used closed-form formulas. The website actually works more
humbly: it walks the months one at a time, adding interest and subtracting
payments. That walk is three lines of epher too — one box `{balance,
interest so far, month}` updated once per month by a `while` loop:

```epher
def sched(m) = if m == 4 then payment + extra + lump else if m >= 2 then payment + extra else payment
v = {principal, 0, 0}
while v[1] > 0 do v = {max(v[1] * (1 + mrate) - sched(v[3] + 1), 0), v[2] + v[1] * mrate, v[3] + 1}
print("the walk pays off in month", v[3], "with total interest", v[2])
```

The total interest that comes out — about £121,268 — matches section 5 to
the penny, which is the proof that the formulas and the footings in sections
3–5 describe the same machine the website runs. (The first line of output
just echoes the starting box `{245000, 0, 0}`.)

## Where the notebook and the website differ

Two honest differences, neither of them big:

- **Interest timing.** The website charges interest *per day*
  (balance × rate ÷ 365 × days in the month); epher's finance functions use
  the standard *monthly* convention. The two agree to within a few pounds a
  month — and can occasionally shift the payoff by a month.
- **Dates.** The website stores real dates; this notebook counts months from
  the start. The mapping table near the top is the translation.

And some website features need nothing from epher at all: the loan tabs and
the export/share links exist to move one loan between devices — but this
file *is* the portable record. Copy it, edit the knobs in section 1, and the
whole page recalculates.

## Cheat sheet: website feature → epher keyword

| On the website | In this notebook |
|---|---|
| Input boxes | `const` knobs (section 1) |
| Payoff date and the "sooner" chip | `tvm_n` (section 4) |
| Minimum payment (behind the scenes) | `tvm_pmt` (section 2) |
| Balance chart, both lines | `graph` (section 6) |
| Year rows of the ledger | `table` (section 7) |
| Month rows of the ledger | `for` loop + `def` columns (section 8) |
| The site's own month-by-month maths | `while` walk (section 9) |
| Interest saved card | totals from `bal_base`/`bal_op` (section 5) |
| One-off and regular overpayment lists | the `lump` and `extra` consts |
| Loan tabs, export/share links | not needed — the file is the record |
