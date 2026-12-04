# The tracker's report as tables — an extract

[moc.torky.co.uk](https://moc.torky.co.uk/) draws its mortgage report as a
chart and a long scrolling ledger. Almost every number in that report is a
relationship between *months* and *money*, which is exactly what epher's
`table` statement prints: an x column and a y column over a range. This page
is the report's financial readout, delivered table by table.

It is the companion extract to
[the full notebook](mortgage-overpayment-tracker.md), which tells the story
block by block; this one just prints the numbers. The loan is the website's
own example, and — as in the notebook — every `epher` block below is live:
opened in an epher editor, all of them run together as one script, top to
bottom.

## The loan, in seven knobs

```epher
const principal = 245000   // what you owe at the start (Oct 2026)
const rate = 4.75%         // yearly rate
const payment = 1450       // monthly payment
const years = 25           // original term
const mrate = rate / 12    // monthly rate as a fraction
const months = years * 12  // term in months
const extra = 200          // regular overpayment, from month 2 (Nov 2026)
const lump = 3000          // one-off overpayment, in month 4 (Jan 2027)
```

## The balance after k months

The one-line formula each month: interest raises the balance, the payment
lowers it. With overpayments the monthly total changes twice, and the
balance continues from each "footing" like a fresh mini-loan (the full story
is in the notebook, section 3).

```epher
def bal_base(k) = principal * (1 + mrate) ^ k - payment * ((1 + mrate) ^ k - 1) / mrate
const b1 = principal * (1 + mrate) - payment
const b3 = b1 * (1 + mrate) ^ 2 - (payment + extra) * ((1 + mrate) ^ 2 - 1) / mrate
const b4 = b3 * (1 + mrate) - (payment + extra + lump)
def bal_op(k) = if k <= 1 then bal_base(k) else if k <= 3 then b1 * (1 + mrate) ^ (k - 1) - (payment + extra) * ((1 + mrate) ^ (k - 1) - 1) / mrate else if k <= 4 then b3 * (1 + mrate) ^ (k - 3) - (payment + extra + lump) * ((1 + mrate) ^ (k - 3) - 1) / mrate else b4 * (1 + mrate) ^ (k - 4) - (payment + extra) * ((1 + mrate) ^ (k - 4) - 1) / mrate
```

## Table 1 — what you still owe, year by year (plain plan)

`table` samples an expression over a range: x is the year since October
2026, y the balance at the end of that year. `points 24` asks for every
whole year; `approx` asks for decimals instead of fractions.

```epher
table max(bal_base(x * 12), 0) from 0 to 23 points 24 approx
```

£245,000 at the top, £5,365 after year 23 — the plain plan's last few
payments land in year 24.

## Table 2 — what you still owe, year by year (with overpayments)

Same statement, different expression. We stop at year 18 because the
overpayment plan clears in month 221 (February 2045), part-way through
year 19.

```epher
table max(bal_op(x * 12), 0) from 0 to 18 points 19 approx
```

Put a finger in each table at year 12: about £152,038 still owed on the
plain plan, about £108,457 on this one.

## Table 3 — how far ahead you are

The website's green "ahead" column is simply Table 1 minus Table 2. One
subtraction makes it a table of its own; by the end of year 12 you are
about £43,581 ahead, and the gap widens until February 2045.

```epher
table max(bal_base(x * 12), 0) - max(bal_op(x * 12), 0) from 0 to 18 points 19 approx
```

## Table 4 — interest month by month, the first year

`table` can also sample at a list of points you choose (`values {…}`) —
handy for months, where the range form would give uneven steps. Here x is
the month number and y the interest charged in that month: about £970
falling to £928 as the balance it is charged on shrinks.

```epher
table bal_op(x - 1) * mrate values {1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12} approx
```

(The `- 1` is so x reads as the month itself: interest in month 1 is the
balance at month 0 times the monthly rate.)

## Tables 5 and 6 — interest paid per year

Here is the trick that turns the website's year rows into one formula.
Everything you pay in a year splits into two parts: interest, and a slice
of the debt itself. So the interest is just what you paid minus how far the
balance fell:

```epher
def int_year_base(y) = 12 * payment - (bal_base(12 * (y - 1)) - bal_base(12 * y))
def int_year_op(y) = if y == 1 then 12 * payment + 11 * extra + lump - (bal_op(0) - bal_op(12)) else 12 * (payment + extra) - (bal_op(12 * (y - 1)) - bal_op(12 * y))
```

(The `if` only handles year 1, where the three different monthly totals
— £1,450, £1,650, £4,650 — make "what you paid" need spelling out.) Both
plans, one table each; both stop a year short of their payoff, because the
payoff year has only a handful of smaller payments:

```epher
table int_year_base(x) from 1 to 23 points 23 approx
table int_year_op(x) from 1 to 18 points 18 approx
```

Reading the pair together is the whole report in two columns: year 1 costs
about £11,510 of interest on the plain plan and £11,370 with overpayments,
and the gap between the two columns widens every year — £824 of interest in
year 18 against £4,215 on the plain plan. Add each column up and you get
the website's interest cards (the last few months of each loan make up the
small remainder): about **£160,616** of interest on the plain plan,
**£121,268** with overpayments, **£39,348 saved**.

## The rest of the report

The chart (two `graph` statements), the twelve-row first-year ledger, and
the month-by-month walk that checks all of this are in
[the full notebook](mortgage-overpayment-tracker.md), sections 6 to 9.
