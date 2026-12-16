# 8. Financial & Time-Value of Money

`fullstack` includes standard Time-Value of Money (TVM) functions and cash-flow analysis (`npv`, `irr`) using standard banking sign conventions.

## Cash-Flow Sign Convention

Money **flowing in** to you (receiving a loan principal, withdrawing a future balance) is **positive** (`+`). Money **flowing out** of your pocket (making a deposit, paying a monthly mortgage payment) is **negative** (`-`).

All four TVM functions solve the ordinary-annuity equation:

\\[PV (1 + r)^n + PMT \frac{(1 + r)^n - 1}{r} + FV = 0\\]

where `r` is the **periodic** interest rate (e.g., for 6% APR compounded monthly, use `0.06 12 /`).

## TVM Functions (`pmt`, `pv`, `fv`, `nper`)

| Command | Stack Signature | Solves For |
| :--- | :--- | :--- |
| `pmt` | `rate nper pv fv -> pmt` | Periodic payment |
| `pv` | `rate nper pmt fv -> pv` | Present value |
| `fv` | `rate nper pmt pv -> fv` | Future value |
| `nper` | `rate pmt pv fv -> nper` | Number of periods |

### Monthly Mortgage Payment

What is the monthly payment on a $300,000 30-year mortgage at 6% APR?

- Periodic rate: `0.06 12 /`
- Number of months: `30 12 *` (360)
- Present value (loan received): `300000`
- Future value (paid off): `0`

```fscalc
0.06 12 /  360  300000  0  pmt  2 fix
# => -1798.65
```

The result is negative (`-1798.65`) because it is a cash outflow each month.

### Retirement Savings Growth (`fv`)

If you start with $10,000 (`-10000` outflow) and contribute $500/month (`-500` outflow) for 20 years at 7% annual return compounded monthly:

```fscalc
0.07 12 /  240  -500  -10000  fv  2 fix
# => 300850.72
```

### Present Value of an Annuity (`pv`)

How much is $1,000/month for 10 years worth today at a 5% annual discount rate?

```fscalc
0.05 12 /  120  1000  0  pv  2 fix
# => -94281.35
```

### Payoff Time (`nper`)

How many months to pay off a $5,000 credit card balance at 18% APR if you pay $150/month?

```fscalc
0.18 12 /  -150  5000  0  nper  2 fix
# => 46.56
```

## Net Present Value (`npv`) & Internal Rate of Return (`irr`)

Pass a `[ ... ]` list of periodic cash flows starting at \\(t = 0\\) (initial investment is typically negative):

- **`npv`** (`cfs rate -> npv`): computes \\(\sum_{t=0}^{n} \frac{CF_t}{(1 + r)^t}\\)
- **`irr`** (`cfs -> rate`): solves for the discount rate \\(r\\) where \\(\text{NPV}(r) = 0\\)

```fscalc
# Invest $10,000 today; receive $3,000, $4,000, $5,000 over the next 3 years.
# At an 8% discount rate:
[-10000, 3000, 4000, 5000] 0.08 npv 2 fix
# => 176.29

# Internal rate of return:
[-10000, 3000, 4000, 5000] irr 4 fix
# => 0.0890
```

At an 8% hurdle rate the NPV is positive ($176.29), and the project's IRR is ~8.90%.
