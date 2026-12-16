use std::collections::BTreeMap;

use crate::units::registry;

/// Category of an item in the quick-reference catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferenceKind {
    Command,
    Constant,
    Unit,
    Shortcut,
}

/// A single entry in the searchable quick-reference catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReferenceEntry {
    pub kind: ReferenceKind,
    pub category: &'static str,
    pub name: &'static str,
    pub aliases: &'static str,
    pub signature: &'static str,
    pub description: &'static str,
}

const fn entry(
    kind: ReferenceKind,
    category: &'static str,
    name: &'static str,
    aliases: &'static str,
    signature: &'static str,
    description: &'static str,
) -> ReferenceEntry {
    ReferenceEntry {
        kind,
        category,
        name,
        aliases,
        signature,
        description,
    }
}

/// Complete static catalog of commands, constants, units, and shortcuts.
pub const CATALOG: &[ReferenceEntry] = &[
    // --- Arithmetic & Math ---
    entry(
        ReferenceKind::Command,
        "Arithmetic",
        "+",
        "",
        "x y -> x+y",
        "Add scalars or compatible quantities",
    ),
    entry(
        ReferenceKind::Command,
        "Arithmetic",
        "-",
        "",
        "x y -> x-y",
        "Subtract scalars or compatible quantities",
    ),
    entry(
        ReferenceKind::Command,
        "Arithmetic",
        "*",
        "",
        "x y -> x*y",
        "Multiply scalars, attach/combine units",
    ),
    entry(
        ReferenceKind::Command,
        "Arithmetic",
        "/",
        "",
        "x y -> x/y",
        "Divide scalars, attach/combine units",
    ),
    entry(
        ReferenceKind::Command,
        "Arithmetic",
        "^",
        "**",
        "x y -> x^y",
        "Exponentiation (supports unit integer powers)",
    ),
    entry(
        ReferenceKind::Command,
        "Arithmetic",
        "%",
        "mod",
        "x y -> x%y",
        "Remainder / modulo",
    ),
    entry(
        ReferenceKind::Command,
        "Arithmetic",
        "pct",
        "",
        "x p -> x (x*p/100)",
        "Percentage of base (keeps base for + / -)",
    ),
    entry(
        ReferenceKind::Command,
        "Arithmetic",
        "pctchg",
        "%chg",
        "old new -> %",
        "Percentage change from old to new",
    ),
    entry(
        ReferenceKind::Command,
        "Arithmetic",
        "pcttot",
        "%tot",
        "tot part -> %",
        "Percentage that part is of total",
    ),
    entry(
        ReferenceKind::Command,
        "Arithmetic",
        "neg",
        "",
        "x -> -x",
        "Negate top of stack",
    ),
    entry(
        ReferenceKind::Command,
        "Arithmetic",
        "inv",
        "",
        "x -> 1/x",
        "Reciprocal (inverts units too)",
    ),
    entry(
        ReferenceKind::Command,
        "Arithmetic",
        "sqrt",
        "",
        "x -> sqrt(x)",
        "Square root (even unit dimensions supported)",
    ),
    entry(
        ReferenceKind::Command,
        "Arithmetic",
        "cbrt",
        "",
        "x -> cbrt(x)",
        "Cube root (cubic unit dimensions supported)",
    ),
    entry(
        ReferenceKind::Command,
        "Arithmetic",
        "abs",
        "",
        "x -> |x|",
        "Absolute value",
    ),
    entry(
        ReferenceKind::Command,
        "Arithmetic",
        "sign",
        "sgn",
        "x -> -1|0|1",
        "Sign of number (-1, 0, or 1)",
    ),
    entry(
        ReferenceKind::Command,
        "Arithmetic",
        "floor",
        "",
        "x -> floor(x)",
        "Round toward negative infinity",
    ),
    entry(
        ReferenceKind::Command,
        "Arithmetic",
        "ceil",
        "",
        "x -> ceil(x)",
        "Round toward positive infinity",
    ),
    entry(
        ReferenceKind::Command,
        "Arithmetic",
        "round",
        "",
        "x -> round(x)",
        "Round to nearest integer",
    ),
    entry(
        ReferenceKind::Command,
        "Arithmetic",
        "trunc",
        "",
        "x -> trunc(x)",
        "Truncate fractional part toward zero",
    ),
    entry(
        ReferenceKind::Command,
        "Arithmetic",
        "fract",
        "",
        "x -> x-trunc(x)",
        "Fractional part of number",
    ),
    entry(
        ReferenceKind::Command,
        "Arithmetic",
        "min2",
        "",
        "a b -> min(a,b)",
        "Smaller of top two scalars or compatible quantities",
    ),
    entry(
        ReferenceKind::Command,
        "Arithmetic",
        "max2",
        "",
        "a b -> max(a,b)",
        "Larger of top two scalars or compatible quantities",
    ),
    entry(
        ReferenceKind::Command,
        "Arithmetic",
        "clamp",
        "",
        "x lo hi -> clamped",
        "Clamp x to [lo, hi] (supports compatible units)",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "sin",
        "",
        "x -> sin(x)",
        "Sine (uses angle mode or explicit angle unit)",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "cos",
        "",
        "x -> cos(x)",
        "Cosine (uses angle mode or explicit angle unit)",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "tan",
        "",
        "x -> tan(x)",
        "Tangent (uses angle mode or explicit angle unit)",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "asin",
        "",
        "x -> asin(x)",
        "Inverse sine (returns angle in active mode)",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "acos",
        "",
        "x -> acos(x)",
        "Inverse cosine (returns angle in active mode)",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "atan",
        "",
        "x -> atan(x)",
        "Inverse tangent (returns angle in active mode)",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "atan2",
        "",
        "y x -> atan2(y,x)",
        "Two-argument arctangent (active angle mode)",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "hypot",
        "",
        "x y -> sqrt(x^2+y^2)",
        "Euclidean hypotenuse (supports compatible units)",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "sinh",
        "",
        "x -> sinh(x)",
        "Hyperbolic sine",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "cosh",
        "",
        "x -> cosh(x)",
        "Hyperbolic cosine",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "tanh",
        "",
        "x -> tanh(x)",
        "Hyperbolic tangent",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "asinh",
        "",
        "x -> asinh(x)",
        "Inverse hyperbolic sine",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "acosh",
        "",
        "x -> acosh(x)",
        "Inverse hyperbolic cosine (x >= 1)",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "atanh",
        "",
        "x -> atanh(x)",
        "Inverse hyperbolic tangent (|x| < 1)",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "ln",
        "",
        "x -> ln(x)",
        "Natural logarithm (base e)",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "log10",
        "log",
        "x -> log10(x)",
        "Base-10 logarithm",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "log2",
        "",
        "x -> log2(x)",
        "Base-2 logarithm",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "logn",
        "logb",
        "x b -> log_b(x)",
        "Logarithm with arbitrary base b",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "exp",
        "",
        "x -> e^x",
        "Natural exponential",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "!",
        "fact",
        "n -> n!",
        "Factorial of non-negative integer",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "comb",
        "ncr",
        "n k -> C(n,k)",
        "Binomial coefficient (n choose k)",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "perm",
        "npr",
        "n k -> P(n,k)",
        "Permutations P(n, k)",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "gcd",
        "",
        "a b -> gcd(a,b)",
        "Greatest common divisor of integers",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "lcm",
        "",
        "a b -> lcm(a,b)",
        "Least common multiple of integers",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "isprime",
        "",
        "n -> 0|1",
        "Primality test (1 if prime, 0 otherwise)",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "factor",
        "",
        "n -> p1 p2 ...",
        "Push prime factors of integer n >= 2",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "rand",
        "",
        "-> [0,1)",
        "Push uniform random number in [0, 1)",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "->hms",
        "tohms, ->dms, todms",
        "x -> H.MMSS",
        "Convert decimal hours/degrees to packed H.MMSS",
    ),
    entry(
        ReferenceKind::Command,
        "Math",
        "hms->",
        "fromhms, dms->, fromdms",
        "H.MMSS -> x",
        "Convert packed H.MMSS to decimal hours/degrees",
    ),
    // --- Bitwise ---
    entry(
        ReferenceKind::Command,
        "Bitwise",
        "&",
        "and",
        "a b -> a&b",
        "Bitwise AND on integers",
    ),
    entry(
        ReferenceKind::Command,
        "Bitwise",
        "|",
        "or",
        "a b -> a|b",
        "Bitwise OR on integers",
    ),
    entry(
        ReferenceKind::Command,
        "Bitwise",
        "xor",
        "",
        "a b -> a^b",
        "Bitwise XOR on integers",
    ),
    entry(
        ReferenceKind::Command,
        "Bitwise",
        "~",
        "not",
        "a -> !a",
        "Bitwise NOT (64-bit two's complement)",
    ),
    entry(
        ReferenceKind::Command,
        "Bitwise",
        "<<",
        "shl",
        "a n -> a<<n",
        "Bitwise left shift",
    ),
    entry(
        ReferenceKind::Command,
        "Bitwise",
        ">>",
        "shr",
        "a n -> a>>n",
        "Bitwise arithmetic right shift",
    ),
    entry(
        ReferenceKind::Command,
        "Bitwise",
        "u8",
        "",
        "a -> a&0xff",
        "Mask integer to unsigned 8-bit (0..=255)",
    ),
    entry(
        ReferenceKind::Command,
        "Bitwise",
        "u16",
        "",
        "a -> a&0xffff",
        "Mask integer to unsigned 16-bit",
    ),
    entry(
        ReferenceKind::Command,
        "Bitwise",
        "u32",
        "",
        "a -> a&0xffffffff",
        "Mask integer to unsigned 32-bit",
    ),
    entry(
        ReferenceKind::Command,
        "Bitwise",
        "u64",
        "",
        "a -> u64(a)",
        "Mask integer to unsigned 64-bit",
    ),
    entry(
        ReferenceKind::Command,
        "Bitwise",
        "i8",
        "",
        "a -> i8(a)",
        "Sign-extend low 8 bits to signed integer (-128..=127)",
    ),
    entry(
        ReferenceKind::Command,
        "Bitwise",
        "i16",
        "",
        "a -> i16(a)",
        "Sign-extend low 16 bits to signed integer",
    ),
    entry(
        ReferenceKind::Command,
        "Bitwise",
        "i32",
        "",
        "a -> i32(a)",
        "Sign-extend low 32 bits to signed integer",
    ),
    entry(
        ReferenceKind::Command,
        "Bitwise",
        "i64",
        "",
        "a -> i64(a)",
        "Sign-extend low 64 bits to signed integer",
    ),
    entry(
        ReferenceKind::Command,
        "Bitwise",
        "popcnt",
        "",
        "a -> bits",
        "Count set bits (1s) in non-negative integer",
    ),
    entry(
        ReferenceKind::Command,
        "Bitwise",
        "ctz",
        "",
        "a -> n",
        "Count trailing zero bits in non-zero integer",
    ),
    entry(
        ReferenceKind::Command,
        "Bitwise",
        "bitlen",
        "",
        "a -> n",
        "Minimum bit width to represent non-negative integer",
    ),
    entry(
        ReferenceKind::Command,
        "Bitwise",
        "bswap16",
        "",
        "a -> swap16(a)",
        "Byte-swap low 16 bits (endianness flip)",
    ),
    entry(
        ReferenceKind::Command,
        "Bitwise",
        "bswap32",
        "",
        "a -> swap32(a)",
        "Byte-swap low 32 bits (endianness flip)",
    ),
    entry(
        ReferenceKind::Command,
        "Bitwise",
        "bswap64",
        "",
        "a -> swap64(a)",
        "Byte-swap low 64 bits (endianness flip)",
    ),
    entry(
        ReferenceKind::Command,
        "Bitwise",
        "mask",
        "",
        "n -> (1<<n)-1",
        "Generate n-bit mask (e.g. `8 mask` -> `0xff`)",
    ),
    entry(
        ReferenceKind::Command,
        "Bitwise",
        "pow2",
        "",
        "n -> 1<<n",
        "Power of two / single-bit mask (e.g. `5 pow2` -> `32`)",
    ),
    // --- Stack ---
    entry(
        ReferenceKind::Command,
        "Stack",
        "dup",
        "",
        "x -> x x",
        "Duplicate top of stack (also empty Enter)",
    ),
    entry(
        ReferenceKind::Command,
        "Stack",
        "drop",
        "pop",
        "x ->",
        "Discard top of stack",
    ),
    entry(
        ReferenceKind::Command,
        "Stack",
        "swap",
        "",
        "x y -> y x",
        "Swap top two items",
    ),
    entry(
        ReferenceKind::Command,
        "Stack",
        "over",
        "",
        "x y -> x y x",
        "Copy second item to top",
    ),
    entry(
        ReferenceKind::Command,
        "Stack",
        "rot",
        "",
        "x y z -> y z x",
        "Rotate top three items",
    ),
    entry(
        ReferenceKind::Command,
        "Stack",
        "roll",
        "",
        "... n -> ...",
        "Move stack level n to top of stack",
    ),
    entry(
        ReferenceKind::Command,
        "Stack",
        "rolld",
        "",
        "... n -> ...",
        "Move top of stack down to level n",
    ),
    entry(
        ReferenceKind::Command,
        "Stack",
        "nip",
        "",
        "a b -> b",
        "Drop second item on stack",
    ),
    entry(
        ReferenceKind::Command,
        "Stack",
        "tuck",
        "",
        "a b -> b a b",
        "Copy top item beneath second item",
    ),
    entry(
        ReferenceKind::Command,
        "Stack",
        "2dup",
        "",
        "a b -> a b a b",
        "Duplicate top two items",
    ),
    entry(
        ReferenceKind::Command,
        "Stack",
        "2drop",
        "",
        "a b ->",
        "Drop top two items",
    ),
    entry(
        ReferenceKind::Command,
        "Stack",
        "dropn",
        "",
        "... n -> ...",
        "Drop top n items from stack",
    ),
    entry(
        ReferenceKind::Command,
        "Stack",
        "reverse",
        "",
        "a..z -> z..a",
        "Reverse entire stack",
    ),
    entry(
        ReferenceKind::Command,
        "Stack",
        "depth",
        "",
        "-> n",
        "Push current stack depth",
    ),
    entry(
        ReferenceKind::Command,
        "Stack",
        "pick",
        "",
        "n -> x_n",
        "Copy 1-indexed stack item to top",
    ),
    entry(
        ReferenceKind::Command,
        "Stack",
        "lastx",
        "lx",
        "-> last_x",
        "Recall top-of-stack operand consumed by last operation",
    ),
    entry(
        ReferenceKind::Command,
        "Stack",
        "eval",
        "exec",
        "{...} -> ...",
        "Execute a quoted block `{ ... }` from top of stack",
    ),
    entry(
        ReferenceKind::Command,
        "Stats",
        "sum",
        "",
        "list -> sum",
        "Sum all compatible elements in a list",
    ),
    entry(
        ReferenceKind::Command,
        "Stats",
        "mean",
        "avg",
        "list -> mean",
        "Arithmetic mean of elements in a list",
    ),
    entry(
        ReferenceKind::Command,
        "Stats",
        "smin",
        "minimum",
        "list -> min",
        "Minimum of compatible elements in a list",
    ),
    entry(
        ReferenceKind::Command,
        "Stats",
        "smax",
        "maximum max",
        "list -> max",
        "Maximum of compatible elements in a list",
    ),
    entry(
        ReferenceKind::Command,
        "Stats",
        "median",
        "med",
        "list -> med",
        "Median of compatible elements in a list",
    ),
    entry(
        ReferenceKind::Command,
        "Stats",
        "prod",
        "",
        "list -> prod",
        "Product of elements in a list (combines units)",
    ),
    entry(
        ReferenceKind::Command,
        "Stats",
        "stdev",
        "sdev",
        "list -> s",
        "Sample standard deviation (n-1) of elements in a list",
    ),
    entry(
        ReferenceKind::Command,
        "Stats",
        "pstdev",
        "pdev",
        "list -> sigma",
        "Population standard deviation (n) of elements in a list",
    ),
    entry(
        ReferenceKind::Command,
        "Stats",
        "var",
        "",
        "list -> s^2",
        "Sample variance (n-1) of elements in a list",
    ),
    entry(
        ReferenceKind::Command,
        "Stats",
        "pvar",
        "",
        "list -> sigma^2",
        "Population variance (n) of elements in a list",
    ),
    entry(
        ReferenceKind::Command,
        "Stack",
        "clear",
        "",
        "... ->",
        "Clear the entire stack",
    ),
    entry(
        ReferenceKind::Command,
        "Stack",
        "undo",
        "",
        "",
        "Undo last stack/variable change",
    ),
    entry(
        ReferenceKind::Command,
        "Stack",
        "redo",
        "",
        "",
        "Redo undone stack/variable change",
    ),
    // --- Modes & Formatting ---
    entry(
        ReferenceKind::Command,
        "Modes",
        "norm",
        "",
        "",
        "Normal decimal display (auto-sci at extremes)",
    ),
    entry(
        ReferenceKind::Command,
        "Modes",
        "fix",
        "",
        "n ->",
        "Fixed decimal places (e.g. `2 fix`, 0..=15)",
    ),
    entry(
        ReferenceKind::Command,
        "Modes",
        "sci",
        "",
        "",
        "Always scientific notation (1.23e4)",
    ),
    entry(
        ReferenceKind::Command,
        "Modes",
        "eng",
        "",
        "",
        "Engineering notation (exponent multiple of 3)",
    ),
    entry(
        ReferenceKind::Command,
        "Modes",
        "frac",
        "",
        "d ->",
        "Improper fraction snapped to 1/d grid (e.g. `16 frac`, `24 frac`)",
    ),
    entry(
        ReferenceKind::Command,
        "Modes",
        "mixed",
        "",
        "d ->",
        "Mixed fraction snapped to 1/d grid (e.g. `16 mixed`, `24 mixed`)",
    ),
    entry(
        ReferenceKind::Command,
        "Modes",
        "rat",
        "",
        "",
        "Exact improper rational fraction display (e.g. `1/3`, `340/9`)",
    ),
    entry(
        ReferenceKind::Command,
        "Modes",
        "mrat",
        "",
        "",
        "Exact mixed rational fraction display (e.g. `1/3`, `37 7/9`)",
    ),
    entry(
        ReferenceKind::Command,
        "Modes",
        "sep",
        "",
        "",
        "Toggle thousands separators (1,000,000)",
    ),
    entry(
        ReferenceKind::Command,
        "Modes",
        "dec",
        "",
        "",
        "Decimal integer display (base 10)",
    ),
    entry(
        ReferenceKind::Command,
        "Modes",
        "hex",
        "",
        "",
        "Hexadecimal integer display (0x...)",
    ),
    entry(
        ReferenceKind::Command,
        "Modes",
        "bin",
        "",
        "",
        "Binary integer display (0b...)",
    ),
    entry(
        ReferenceKind::Command,
        "Modes",
        "oct",
        "",
        "",
        "Octal integer display (0o...)",
    ),
    entry(
        ReferenceKind::Command,
        "Modes",
        "radmode",
        "",
        "",
        "Radians mode for bare trig scalars",
    ),
    entry(
        ReferenceKind::Command,
        "Modes",
        "degmode",
        "",
        "",
        "Degrees mode for bare trig scalars",
    ),
    entry(
        ReferenceKind::Command,
        "Modes",
        "gradmode",
        "",
        "",
        "Gradians mode for bare trig scalars",
    ),
    // --- Variables ---
    entry(
        ReferenceKind::Command,
        "Variables",
        "'name",
        "",
        "-> 'name",
        "Push quoted variable identifier",
    ),
    entry(
        ReferenceKind::Command,
        "Variables",
        "store",
        "sto",
        "val 'name ->",
        "Bind value to variable name",
    ),
    entry(
        ReferenceKind::Command,
        "Variables",
        "load",
        "ld",
        "'name -> val",
        "Push bound variable value (or bare name)",
    ),
    entry(
        ReferenceKind::Command,
        "Variables",
        "vars",
        "",
        "-> 'k1 'k2...",
        "Push all defined variable identifiers",
    ),
    entry(
        ReferenceKind::Command,
        "Variables",
        "del",
        "",
        "'name ->",
        "Delete variable binding",
    ),
    // --- Units ---
    entry(
        ReferenceKind::Command,
        "Units",
        "to",
        "",
        "qty unit -> qty'",
        "Convert quantity to compatible target unit",
    ),
    entry(
        ReferenceKind::Command,
        "Units",
        "scalar",
        "",
        "qty -> num",
        "Strip unit from quantity, leaving scalar",
    ),
    entry(
        ReferenceKind::Command,
        "Units",
        "simplify",
        "",
        "qty -> qty'",
        "Canonicalize to named SI derived unit + prefix",
    ),
    entry(
        ReferenceKind::Command,
        "Units",
        "si",
        "",
        "qty -> qty'",
        "Convert quantity to raw SI base units",
    ),
    // --- Numerical ---
    entry(
        ReferenceKind::Command,
        "Numerical",
        "solve",
        "",
        "a b {f} -> root",
        "Find a root of {f} bracketed in [a, b] via Brent's method",
    ),
    entry(
        ReferenceKind::Command,
        "Numerical",
        "integrate",
        "",
        "a b {f} -> area",
        "Adaptive Gauss-Kronrod quadrature of {f} over [a, b]",
    ),
    // --- Financial ---
    entry(
        ReferenceKind::Command,
        "Financial",
        "pv",
        "",
        "r n pmt fv -> pv",
        "Present value of an ordinary annuity (rate as decimal)",
    ),
    entry(
        ReferenceKind::Command,
        "Financial",
        "fv",
        "",
        "r n pmt pv -> fv",
        "Future value of an ordinary annuity (rate as decimal)",
    ),
    entry(
        ReferenceKind::Command,
        "Financial",
        "pmt",
        "",
        "r n pv fv -> pmt",
        "Periodic payment of an ordinary annuity (rate as decimal)",
    ),
    entry(
        ReferenceKind::Command,
        "Financial",
        "nper",
        "",
        "r pmt pv fv -> n",
        "Number of periods of an ordinary annuity (rate as decimal)",
    ),
    entry(
        ReferenceKind::Command,
        "Financial",
        "npv",
        "",
        "cfs r -> npv",
        "Net present value of a cash-flow list (t = 0..n) at rate r",
    ),
    entry(
        ReferenceKind::Command,
        "Financial",
        "irr",
        "",
        "cfs -> rate",
        "Internal rate of return of a cash-flow list (t = 0..n)",
    ),
    // --- Lists & Vectors ---
    entry(
        ReferenceKind::Command,
        "Lists",
        "pack",
        "",
        "x1..xn -> list",
        "Pack the entire stack into a single list",
    ),
    entry(
        ReferenceKind::Command,
        "Lists",
        "->list",
        "",
        "x1..xn n -> list",
        "Pack the top n stack items into a list",
    ),
    entry(
        ReferenceKind::Command,
        "Lists",
        "unpack",
        "",
        "list -> x1..xn",
        "Push all elements of a list onto the stack",
    ),
    entry(
        ReferenceKind::Command,
        "Lists",
        "len",
        "",
        "list -> n",
        "Number of elements in a list",
    ),
    entry(
        ReferenceKind::Command,
        "Lists",
        "nth",
        "",
        "list i -> x",
        "0-indexed element access (supports negative indices)",
    ),
    entry(
        ReferenceKind::Command,
        "Lists",
        "slice",
        "",
        "list start end -> sub",
        "Half-open [start, end) sublist (0-indexed, supports negative indices)",
    ),
    entry(
        ReferenceKind::Command,
        "Lists",
        "concat",
        "",
        "a b -> ab",
        "Concatenate two lists",
    ),
    entry(
        ReferenceKind::Command,
        "Lists",
        "append",
        "",
        "list x -> list'",
        "Append a single value to a list",
    ),
    entry(
        ReferenceKind::Command,
        "Lists",
        "lrev",
        "revlist",
        "list -> list'",
        "Reverse the elements of a list",
    ),
    entry(
        ReferenceKind::Command,
        "Lists",
        "sort",
        "",
        "list -> list'",
        "Sort a list of real scalars or compatible quantities ascending",
    ),
    entry(
        ReferenceKind::Command,
        "Lists",
        "cumsum",
        "",
        "list -> list'",
        "Cumulative (running) sums of a list",
    ),
    entry(
        ReferenceKind::Command,
        "Lists",
        "diff",
        "",
        "list -> list'",
        "First differences between adjacent list elements",
    ),
    entry(
        ReferenceKind::Command,
        "Lists",
        "range",
        "",
        "start end step -> list",
        "Generate half-open [start, end) sequence with given step",
    ),
    entry(
        ReferenceKind::Command,
        "Lists",
        "linspace",
        "",
        "start end n -> list",
        "Generate n evenly spaced values across [start, end]",
    ),
    entry(
        ReferenceKind::Command,
        "Lists",
        "repeat",
        "",
        "val n -> list",
        "Create a list repeating val n times",
    ),
    entry(
        ReferenceKind::Command,
        "Lists",
        "map",
        "",
        "list {f} -> list'",
        "Apply block {f} to each element of a list",
    ),
    entry(
        ReferenceKind::Command,
        "Lists",
        "filter",
        "",
        "list {pred} -> list'",
        "Keep list elements where block {pred} yields non-zero",
    ),
    entry(
        ReferenceKind::Command,
        "Lists",
        "fold",
        "",
        "list init {f} -> acc",
        "Left fold a list with initial accumulator and block {f}",
    ),
    entry(
        ReferenceKind::Command,
        "Lists",
        "reduce",
        "",
        "list {f} -> acc",
        "Left fold a non-empty list using its first element as initial value",
    ),
    entry(
        ReferenceKind::Command,
        "Vectors",
        "dot",
        "",
        "a b -> s",
        "Inner product of two vectors (Hermitian for complex, unit-aware)",
    ),
    entry(
        ReferenceKind::Command,
        "Vectors",
        "cross",
        "",
        "a b -> c",
        "3D cross product of two 3-element vectors (unit-aware)",
    ),
    entry(
        ReferenceKind::Command,
        "Vectors",
        "mag",
        "vnorm",
        "v -> s",
        "Euclidean magnitude of a vector (preserves units)",
    ),
    entry(
        ReferenceKind::Command,
        "Vectors",
        "normalize",
        "",
        "v -> u",
        "Unit vector v / mag(v) (dimensionless)",
    ),
    // --- Complex ---
    entry(
        ReferenceKind::Command,
        "Complex",
        "re",
        "",
        "z -> Re(z)",
        "Real part of a complex or real number",
    ),
    entry(
        ReferenceKind::Command,
        "Complex",
        "im",
        "",
        "z -> Im(z)",
        "Imaginary part of a complex or real number",
    ),
    entry(
        ReferenceKind::Command,
        "Complex",
        "conj",
        "",
        "z -> z*",
        "Complex conjugate",
    ),
    entry(
        ReferenceKind::Command,
        "Complex",
        "arg",
        "",
        "z -> angle",
        "Principal argument of z in the active angle mode",
    ),
    entry(
        ReferenceKind::Command,
        "Complex",
        "rect",
        "",
        "x y -> x+yi",
        "Construct complex number from rectangular parts",
    ),
    entry(
        ReferenceKind::Command,
        "Complex",
        "polar",
        "",
        "r theta -> z",
        "Construct complex number from polar magnitude and angle",
    ),
    // --- Constants ---
    entry(
        ReferenceKind::Constant,
        "Constants",
        "i",
        "",
        "0 + i",
        "Imaginary unit (also supports glued literals like 3i, -2.5i)",
    ),
    entry(
        ReferenceKind::Constant,
        "Constants",
        "pi",
        "π",
        "3.14159265...",
        "Circle circumference to diameter ratio",
    ),
    entry(
        ReferenceKind::Constant,
        "Constants",
        "e",
        "",
        "2.71828182...",
        "Euler's number",
    ),
    entry(
        ReferenceKind::Constant,
        "Constants",
        "c",
        "",
        "299792458 m/s",
        "Speed of light in vacuum",
    ),
    entry(
        ReferenceKind::Constant,
        "Constants",
        "g0",
        "",
        "9.80665 m/s^2",
        "Standard gravity",
    ),
    entry(
        ReferenceKind::Constant,
        "Constants",
        "Na",
        "",
        "6.02214076e23 1/mol",
        "Avogadro constant",
    ),
    entry(
        ReferenceKind::Constant,
        "Constants",
        "k_B",
        "",
        "1.380649e-23 J/K",
        "Boltzmann constant",
    ),
    entry(
        ReferenceKind::Constant,
        "Constants",
        "tau",
        "τ",
        "6.283185307179586...",
        "Circle constant (2*pi)",
    ),
    entry(
        ReferenceKind::Constant,
        "Constants",
        "phi",
        "φ",
        "1.618033988749894...",
        "Golden ratio ((1+sqrt(5))/2)",
    ),
    entry(
        ReferenceKind::Constant,
        "Constants",
        "h_P",
        "hplanck",
        "6.62607015e-34 J*s",
        "Planck constant",
    ),
    entry(
        ReferenceKind::Constant,
        "Constants",
        "hbar",
        "ℏ",
        "1.054571817...e-34 J*s",
        "Reduced Planck constant (h_P / 2*pi)",
    ),
    entry(
        ReferenceKind::Constant,
        "Constants",
        "q_e",
        "",
        "1.602176634e-19 C",
        "Elementary charge",
    ),
    entry(
        ReferenceKind::Constant,
        "Constants",
        "G",
        "",
        "6.67430e-11 m^3/(kg*s^2)",
        "Newtonian constant of gravitation",
    ),
    entry(
        ReferenceKind::Constant,
        "Constants",
        "R",
        "",
        "8.31446261815324 J/(mol*K)",
        "Molar gas constant (Na * k_B)",
    ),
    entry(
        ReferenceKind::Constant,
        "Constants",
        "eps0",
        "ε0",
        "8.8541878188e-12 F/m",
        "Vacuum electric permittivity",
    ),
    entry(
        ReferenceKind::Constant,
        "Constants",
        "mu0",
        "μ0",
        "1.25663706127e-6 H/m",
        "Vacuum magnetic permeability",
    ),
    entry(
        ReferenceKind::Constant,
        "Constants",
        "Z0",
        "",
        "376.730313412 ohm",
        "Characteristic impedance of vacuum",
    ),
    entry(
        ReferenceKind::Constant,
        "Constants",
        "k_e",
        "",
        "8.9875517923e9 N*m^2/C^2",
        "Coulomb constant",
    ),
    entry(
        ReferenceKind::Constant,
        "Constants",
        "faraday",
        "F_A",
        "96485.3321233100184 C/mol",
        "Faraday constant (Na * q_e)",
    ),
    entry(
        ReferenceKind::Constant,
        "Constants",
        "sigma_sb",
        "σ_sb",
        "5.670374419e-8 W/(m^2*K^4)",
        "Stefan-Boltzmann constant",
    ),
    entry(
        ReferenceKind::Constant,
        "Constants",
        "alpha",
        "α",
        "7.2973525643e-3",
        "Fine-structure constant",
    ),
    entry(
        ReferenceKind::Constant,
        "Constants",
        "m_e",
        "",
        "9.1093837139e-31 kg",
        "Electron mass",
    ),
    entry(
        ReferenceKind::Constant,
        "Constants",
        "m_p",
        "",
        "1.67262192595e-27 kg",
        "Proton mass",
    ),
    entry(
        ReferenceKind::Constant,
        "Constants",
        "m_n",
        "",
        "1.67492750056e-27 kg",
        "Neutron mass",
    ),
    entry(
        ReferenceKind::Constant,
        "Constants",
        "amu",
        "",
        "1.66053906892e-27 kg",
        "Atomic mass unit (Dalton)",
    ),
    entry(
        ReferenceKind::Constant,
        "Constants",
        "a0",
        "",
        "5.29177210544e-11 m",
        "Bohr radius",
    ),
    entry(
        ReferenceKind::Constant,
        "Constants",
        "atm0",
        "",
        "101325 Pa",
        "Standard atmosphere pressure",
    ),
    // --- Units Catalog ---
    entry(
        ReferenceKind::Unit,
        "Length",
        "m",
        "meter, meters, metre, metres",
        "SI prefixed (p..P, c, d)",
        "Meter (SI base length)",
    ),
    entry(
        ReferenceKind::Unit,
        "Length",
        "in",
        "inch, inches",
        "0.0254 m",
        "International inch",
    ),
    entry(
        ReferenceKind::Unit,
        "Length",
        "ft",
        "foot, feet",
        "0.3048 m",
        "International foot",
    ),
    entry(
        ReferenceKind::Unit,
        "Length",
        "yd",
        "yard, yards",
        "0.9144 m",
        "International yard",
    ),
    entry(
        ReferenceKind::Unit,
        "Length",
        "mi",
        "mile, miles",
        "1609.344 m",
        "Statute mile",
    ),
    entry(
        ReferenceKind::Unit,
        "Length",
        "nmi",
        "",
        "1852 m",
        "Nautical mile",
    ),
    entry(
        ReferenceKind::Unit,
        "Length",
        "au",
        "AU",
        "149597870700 m",
        "Astronomical unit",
    ),
    entry(
        ReferenceKind::Unit,
        "Length",
        "ly",
        "",
        "9.4607e15 m",
        "Light-year",
    ),
    entry(
        ReferenceKind::Unit,
        "Length",
        "pc",
        "parsec, parsecs",
        "3.0857e16 m",
        "Parsec",
    ),
    entry(
        ReferenceKind::Unit,
        "Length",
        "angstrom",
        "angstroms, Å",
        "1e-10 m",
        "Angstrom",
    ),
    entry(
        ReferenceKind::Unit,
        "Mass",
        "g",
        "gram, grams, kg, kilogram",
        "SI prefixed (p..P)",
        "Gram / kilogram (SI base mass)",
    ),
    entry(
        ReferenceKind::Unit,
        "Mass",
        "t",
        "tonne, tonnes",
        "1000 kg",
        "Metric tonne",
    ),
    entry(
        ReferenceKind::Unit,
        "Mass",
        "oz",
        "ounce, ounces",
        "28.3495 g",
        "Avoirdupois ounce",
    ),
    entry(
        ReferenceKind::Unit,
        "Mass",
        "lb",
        "lbs, pound, pounds",
        "0.45359237 kg",
        "Avoirdupois pound",
    ),
    entry(
        ReferenceKind::Unit,
        "Mass",
        "st",
        "stone",
        "6.35029 kg",
        "British stone",
    ),
    entry(
        ReferenceKind::Unit,
        "Mass",
        "ton",
        "tons, ton_us",
        "907.185 kg",
        "US short ton",
    ),
    entry(
        ReferenceKind::Unit,
        "Mass",
        "ton_uk",
        "longton",
        "1016.047 kg",
        "Imperial long ton",
    ),
    entry(
        ReferenceKind::Unit,
        "Time",
        "s",
        "sec, secs, second, seconds",
        "SI prefixed (p..P)",
        "Second (SI base time)",
    ),
    entry(
        ReferenceKind::Unit,
        "Time",
        "min",
        "mins, minute, minutes",
        "60 s",
        "Minute",
    ),
    entry(
        ReferenceKind::Unit,
        "Time",
        "hr",
        "hrs, h, hour, hours",
        "3600 s",
        "Hour",
    ),
    entry(
        ReferenceKind::Unit,
        "Time",
        "day",
        "d, days",
        "86400 s",
        "Day",
    ),
    entry(
        ReferenceKind::Unit,
        "Time",
        "wk",
        "week, weeks",
        "7 days",
        "Week",
    ),
    entry(
        ReferenceKind::Unit,
        "Time",
        "yr",
        "year, years",
        "365.25 days",
        "Julian year",
    ),
    entry(
        ReferenceKind::Unit,
        "Area",
        "m2",
        "sqm, cm2, km2, ft2, sqft, in2, sqin, mi2, sqmi",
        "L^2",
        "Square length units",
    ),
    entry(
        ReferenceKind::Unit,
        "Area",
        "acre",
        "acres",
        "4046.86 m^2",
        "International acre",
    ),
    entry(
        ReferenceKind::Unit,
        "Area",
        "ha",
        "hectare, hectares",
        "10000 m^2",
        "Hectare",
    ),
    entry(
        ReferenceKind::Unit,
        "Volume",
        "L",
        "l, liter, liters, litre, litres, mL, ml, cc",
        "SI prefixed (p..P, c, d)",
        "Liter (0.001 m^3)",
    ),
    entry(
        ReferenceKind::Unit,
        "Volume",
        "m3",
        "cm3, ft3, in3",
        "L^3",
        "Cubic length units",
    ),
    entry(
        ReferenceKind::Unit,
        "Volume",
        "gal",
        "gallon, gallons, gal_us",
        "3.78541 L",
        "US liquid gallon",
    ),
    entry(
        ReferenceKind::Unit,
        "Volume",
        "gal_uk",
        "impgal",
        "4.54609 L",
        "Imperial gallon",
    ),
    entry(
        ReferenceKind::Unit,
        "Volume",
        "qt",
        "quart, quarts",
        "0.94635 L",
        "US liquid quart",
    ),
    entry(
        ReferenceKind::Unit,
        "Volume",
        "pt",
        "pint, pints",
        "0.47318 L",
        "US liquid pint",
    ),
    entry(
        ReferenceKind::Unit,
        "Volume",
        "pt_uk",
        "imppt",
        "0.56826 L",
        "Imperial pint",
    ),
    entry(
        ReferenceKind::Unit,
        "Volume",
        "cup",
        "cups",
        "236.588 mL",
        "US customary cup",
    ),
    entry(
        ReferenceKind::Unit,
        "Volume",
        "floz",
        "",
        "29.5735 mL",
        "US fluid ounce",
    ),
    entry(
        ReferenceKind::Unit,
        "Volume",
        "floz_uk",
        "impfloz",
        "28.4131 mL",
        "Imperial fluid ounce",
    ),
    entry(
        ReferenceKind::Unit,
        "Volume",
        "tbsp",
        "",
        "14.7868 mL",
        "US tablespoon",
    ),
    entry(
        ReferenceKind::Unit,
        "Volume",
        "tsp",
        "",
        "4.9289 mL",
        "US teaspoon",
    ),
    entry(
        ReferenceKind::Unit,
        "Speed",
        "mph",
        "",
        "mi/hr",
        "Miles per hour",
    ),
    entry(
        ReferenceKind::Unit,
        "Speed",
        "kph",
        "",
        "km/hr",
        "Kilometers per hour",
    ),
    entry(
        ReferenceKind::Unit,
        "Speed",
        "kt",
        "knot, knots",
        "nmi/hr",
        "Nautical miles per hour",
    ),
    entry(
        ReferenceKind::Unit,
        "Temperature",
        "K",
        "kelvin",
        "SI base",
        "Kelvin (absolute temperature)",
    ),
    entry(
        ReferenceKind::Unit,
        "Temperature",
        "degC",
        "celsius",
        "affine",
        "Degrees Celsius",
    ),
    entry(
        ReferenceKind::Unit,
        "Temperature",
        "degF",
        "fahrenheit",
        "affine",
        "Degrees Fahrenheit",
    ),
    entry(
        ReferenceKind::Unit,
        "Data",
        "B",
        "byte, bytes, KiB, MiB, GiB, TiB, PiB",
        "SI & IEC prefixed",
        "Byte (SI base data)",
    ),
    entry(
        ReferenceKind::Unit,
        "Data",
        "b",
        "bit, bits, Kib, Mib, Gib, Tib, Pib",
        "SI & IEC prefixed",
        "Bit (0.125 B)",
    ),
    entry(
        ReferenceKind::Unit,
        "Data",
        "bps",
        "kbps, Mbps, Gbps",
        "b/s",
        "Bits per second",
    ),
    entry(
        ReferenceKind::Unit,
        "Angle",
        "rad",
        "radian, radians",
        "SI base",
        "Radian",
    ),
    entry(
        ReferenceKind::Unit,
        "Angle",
        "deg",
        "degree, degrees",
        "pi/180 rad",
        "Degree",
    ),
    entry(
        ReferenceKind::Unit,
        "Angle",
        "turn",
        "turns, rev",
        "2*pi rad",
        "Full revolution",
    ),
    entry(
        ReferenceKind::Unit,
        "Angle",
        "grad",
        "",
        "pi/200 rad",
        "Gradian",
    ),
    entry(
        ReferenceKind::Unit,
        "Physics",
        "Hz",
        "",
        "SI prefixed (1/s)",
        "Hertz (frequency)",
    ),
    entry(
        ReferenceKind::Unit,
        "Physics",
        "rpm",
        "",
        "1/60 Hz",
        "Revolutions per minute",
    ),
    entry(
        ReferenceKind::Unit,
        "Physics",
        "N",
        "",
        "SI prefixed (kg*m/s^2)",
        "Newton (force)",
    ),
    entry(
        ReferenceKind::Unit,
        "Physics",
        "lbf",
        "",
        "4.44822 N",
        "Pound-force",
    ),
    entry(
        ReferenceKind::Unit,
        "Physics",
        "Pa",
        "",
        "SI prefixed (N/m^2)",
        "Pascal (pressure)",
    ),
    entry(
        ReferenceKind::Unit,
        "Physics",
        "bar",
        "mbar",
        "1e5 Pa",
        "Bar (pressure)",
    ),
    entry(
        ReferenceKind::Unit,
        "Physics",
        "atm",
        "",
        "101325 Pa",
        "Standard atmosphere",
    ),
    entry(
        ReferenceKind::Unit,
        "Physics",
        "psi",
        "",
        "6894.76 Pa",
        "Pounds per square inch",
    ),
    entry(
        ReferenceKind::Unit,
        "Physics",
        "mmHg",
        "",
        "133.322 Pa",
        "Millimeters of mercury",
    ),
    entry(
        ReferenceKind::Unit,
        "Physics",
        "Torr",
        "torr",
        "101325/760 Pa",
        "Torr (pressure)",
    ),
    entry(
        ReferenceKind::Unit,
        "Physics",
        "J",
        "",
        "SI prefixed (N*m)",
        "Joule (energy)",
    ),
    entry(
        ReferenceKind::Unit,
        "Physics",
        "Nm",
        "",
        "1 N*m",
        "Newton-meter (torque / energy)",
    ),
    entry(
        ReferenceKind::Unit,
        "Physics",
        "cal",
        "kcal",
        "4.184 J",
        "Thermochemical calorie",
    ),
    entry(
        ReferenceKind::Unit,
        "Physics",
        "Wh",
        "kWh, MWh, GWh",
        "3600 J",
        "Watt-hour",
    ),
    entry(
        ReferenceKind::Unit,
        "Physics",
        "BTU",
        "btu",
        "1055.06 J",
        "British thermal unit",
    ),
    entry(
        ReferenceKind::Unit,
        "Physics",
        "eV",
        "keV, MeV, GeV",
        "SI prefixed (1.602e-19 J)",
        "Electronvolt",
    ),
    entry(
        ReferenceKind::Unit,
        "Physics",
        "W",
        "",
        "SI prefixed (J/s)",
        "Watt (power)",
    ),
    entry(
        ReferenceKind::Unit,
        "Physics",
        "hp",
        "",
        "745.7 W",
        "Mechanical horsepower",
    ),
    entry(
        ReferenceKind::Unit,
        "Electricity",
        "A",
        "",
        "SI prefixed",
        "Ampere (electric current)",
    ),
    entry(
        ReferenceKind::Unit,
        "Electricity",
        "C",
        "",
        "SI prefixed (A*s)",
        "Coulomb (electric charge)",
    ),
    entry(
        ReferenceKind::Unit,
        "Electricity",
        "V",
        "",
        "SI prefixed (W/A)",
        "Volt (electric potential)",
    ),
    entry(
        ReferenceKind::Unit,
        "Electricity",
        "ohm",
        "Ω",
        "SI prefixed (V/A)",
        "Ohm (electrical resistance)",
    ),
    entry(
        ReferenceKind::Unit,
        "Electricity",
        "S",
        "",
        "SI prefixed (A/V)",
        "Siemens (electrical conductance)",
    ),
    entry(
        ReferenceKind::Unit,
        "Electricity",
        "F",
        "",
        "SI prefixed (C/V)",
        "Farad (capacitance)",
    ),
    entry(
        ReferenceKind::Unit,
        "Electricity",
        "H",
        "",
        "SI prefixed (Wb/A)",
        "Henry (inductance)",
    ),
    entry(
        ReferenceKind::Unit,
        "Electricity",
        "Wb",
        "",
        "SI prefixed (V*s)",
        "Weber (magnetic flux)",
    ),
    entry(
        ReferenceKind::Unit,
        "Electricity",
        "T",
        "",
        "SI prefixed (Wb/m^2)",
        "Tesla (magnetic flux density)",
    ),
    entry(
        ReferenceKind::Unit,
        "SI Base",
        "mol",
        "",
        "SI prefixed",
        "Mole (amount of substance)",
    ),
    entry(
        ReferenceKind::Unit,
        "SI Base",
        "cd",
        "",
        "SI prefixed",
        "Candela (luminous intensity)",
    ),
    entry(
        ReferenceKind::Unit,
        "SI Base",
        "lm",
        "",
        "SI prefixed",
        "Lumen (luminous flux)",
    ),
    entry(
        ReferenceKind::Unit,
        "SI Base",
        "lux",
        "",
        "SI prefixed (lm/m^2)",
        "Lux (illuminance)",
    ),
    // --- Shortcuts ---
    entry(
        ReferenceKind::Shortcut,
        "Shortcuts",
        "F1",
        "Ctrl+?, help [query]",
        "",
        "Toggle quick-reference overlay",
    ),
    entry(
        ReferenceKind::Shortcut,
        "Shortcuts",
        "Enter",
        "",
        "",
        "Evaluate line (or duplicate top when empty)",
    ),
    entry(
        ReferenceKind::Shortcut,
        "Shortcuts",
        "Delete",
        "Ctrl+BackSpace",
        "",
        "Drop top of stack (when input is empty)",
    ),
    entry(
        ReferenceKind::Shortcut,
        "Shortcuts",
        "Tab",
        "",
        "",
        "Swap top two items (when input is empty)",
    ),
    entry(
        ReferenceKind::Shortcut,
        "Shortcuts",
        "Up / Down",
        "",
        "",
        "Navigate command history",
    ),
    entry(
        ReferenceKind::Shortcut,
        "Shortcuts",
        "Ctrl+Z",
        "Ctrl+Shift+Z, Ctrl+Y",
        "",
        "Undo / redo",
    ),
    entry(
        ReferenceKind::Shortcut,
        "Shortcuts",
        "Ctrl+C",
        "",
        "",
        "Copy top of stack (when no text selected)",
    ),
    entry(
        ReferenceKind::Shortcut,
        "Shortcuts",
        "Ctrl+L",
        "",
        "",
        "Clear stack",
    ),
    entry(
        ReferenceKind::Shortcut,
        "Shortcuts",
        "Esc",
        "",
        "",
        "Clear input/error or close overlay",
    ),
];

/// Parse a `help` / `?` command, returning the optional trimmed search query.
pub fn parse_help_command(input: &str) -> Option<&str> {
    let trimmed = input.trim();
    if trimmed == "?" || trimmed.eq_ignore_ascii_case("help") {
        return Some("");
    }
    if trimmed.len() > 4 && trimmed[..4].eq_ignore_ascii_case("help") {
        let rest = &trimmed[4..];
        if rest.starts_with(char::is_whitespace) {
            return Some(rest.trim());
        }
    }
    None
}

/// Return all entries in the quick-reference catalog.
pub fn all_entries() -> &'static [ReferenceEntry] {
    CATALOG
}

/// Filter catalog entries by whitespace-separated case-insensitive query terms.
///
/// Results are ordered so exact/prefix matches on `name` or `aliases` appear first.
pub fn search_entries(query: &str) -> Vec<&'static ReferenceEntry> {
    let terms: Vec<String> = query
        .split_whitespace()
        .map(str::to_ascii_lowercase)
        .collect();
    if terms.is_empty() {
        return CATALOG.iter().collect();
    }

    let mut scored: Vec<(u8, usize, &'static ReferenceEntry)> = Vec::new();
    for (idx, item) in CATALOG.iter().enumerate() {
        let name_lc = item.name.to_ascii_lowercase();
        let aliases_lc = item.aliases.to_ascii_lowercase();
        let cat_lc = item.category.to_ascii_lowercase();
        let sig_lc = item.signature.to_ascii_lowercase();
        let desc_lc = item.description.to_ascii_lowercase();

        let matches_all = terms.iter().all(|t| {
            name_lc.contains(t)
                || aliases_lc.contains(t)
                || cat_lc.contains(t)
                || sig_lc.contains(t)
                || desc_lc.contains(t)
        });
        if !matches_all {
            continue;
        }

        // Rank: 0 = exact name match, 1 = name prefix or exact alias, 2 = name/alias contains,
        // 3 = category match, 4 = signature/description match.
        let first = &terms[0];
        let rank = if name_lc == *first {
            0
        } else if name_lc.starts_with(first)
            || aliases_lc.split(',').any(|a| a.trim() == first.as_str())
        {
            1
        } else if name_lc.contains(first) || aliases_lc.contains(first) {
            2
        } else if cat_lc.contains(first) {
            3
        } else {
            4
        };
        scored.push((rank, idx, item));
    }

    scored.sort_by_key(|&(rank, idx, _)| (rank, idx));
    scored.into_iter().map(|(_, _, item)| item).collect()
}

/// Return completion candidates for a partial input token (`prefix`) using the static catalog
/// and currently bound variable names (`vars`).
///
/// Supports:
/// - Plain commands, constants, units, and variable names (`cels` -> `celsius`, `sim` -> `simplify`)
/// - Quoted variable identifiers (`'ta` -> `'tax`)
/// - Glued numeric-unit literals (`300cels` -> `300celsius`)
pub fn complete_prefix(prefix: &str, vars: &[&str]) -> Vec<String> {
    if prefix.is_empty() {
        return Vec::new();
    }

    // Quoted variable identifier: `'foo`
    if let Some(var_prefix) = prefix.strip_prefix('\'') {
        let var_lc = var_prefix.to_ascii_lowercase();
        let mut matches: Vec<(u8, usize, String)> = Vec::new();
        for &v in vars {
            if v.starts_with(var_prefix) {
                matches.push((0, v.len(), format!("'{v}")));
            } else if v.to_ascii_lowercase().starts_with(&var_lc) {
                matches.push((1, v.len(), format!("'{v}")));
            }
        }
        matches.sort_by(|a, b| (a.0, a.1, &a.2).cmp(&(b.0, b.1, &b.2)));
        matches.dedup_by(|a, b| a.2 == b.2);
        return matches.into_iter().map(|(_, _, s)| s).collect();
    }

    // Glued numeric-unit literal: e.g. `300cels` -> `("300", "cels")`
    if let Some((num_part, unit_part)) = split_glued_unit_prefix(prefix) {
        let unit_lc = unit_part.to_ascii_lowercase();
        let mut best: BTreeMap<String, u8> = BTreeMap::new();
        for name in registry::all_unit_names() {
            collect_token_matches(name, unit_part, &unit_lc, &mut best);
        }
        for item in CATALOG.iter().filter(|e| e.kind == ReferenceKind::Unit) {
            collect_token_matches(item.name, unit_part, &unit_lc, &mut best);
            for alias in item.aliases.split(',').map(str::trim) {
                collect_token_matches(alias, unit_part, &unit_lc, &mut best);
            }
        }
        let mut scored: Vec<(u8, usize, String)> = best
            .into_iter()
            .map(|(tok, rank)| (rank, tok.len(), format!("{num_part}{tok}")))
            .collect();
        scored.sort_by(|a, b| (a.0, a.1, &a.2).cmp(&(b.0, b.1, &b.2)));
        return scored.into_iter().map(|(_, _, s)| s).collect();
    }

    // Standard identifier token (commands, constants, units, variables).
    let first_ch = prefix.chars().next().unwrap_or('\0');
    if !first_ch.is_ascii_alphabetic() && first_ch != '_' {
        return Vec::new();
    }

    let prefix_lc = prefix.to_ascii_lowercase();
    let mut best: BTreeMap<String, u8> = BTreeMap::new();

    for &v in vars {
        collect_token_matches(v, prefix, &prefix_lc, &mut best);
    }
    for name in registry::all_unit_names() {
        collect_token_matches(name, prefix, &prefix_lc, &mut best);
    }
    for item in CATALOG.iter().filter(|e| e.kind != ReferenceKind::Shortcut) {
        collect_token_matches(item.name, prefix, &prefix_lc, &mut best);
        for alias in item.aliases.split(',').map(str::trim) {
            collect_token_matches(alias, prefix, &prefix_lc, &mut best);
        }
    }

    let mut scored: Vec<(u8, usize, String)> = best
        .into_iter()
        .map(|(tok, rank)| (rank, tok.len(), tok))
        .collect();
    scored.sort_by(|a, b| (a.0, a.1, &a.2).cmp(&(b.0, b.1, &b.2)));
    scored.into_iter().map(|(_, _, s)| s).collect()
}

fn collect_token_matches(
    candidate: &str,
    prefix: &str,
    prefix_lc: &str,
    best: &mut BTreeMap<String, u8>,
) {
    if candidate.is_empty() || candidate.contains(char::is_whitespace) {
        return;
    }
    let first = candidate.chars().next().unwrap_or('\0');
    if !first.is_ascii_alphabetic() && first != '_' {
        return;
    }
    let rank = if candidate.starts_with(prefix) {
        0
    } else if candidate.to_ascii_lowercase().starts_with(prefix_lc) {
        1
    } else {
        return;
    };
    best.entry(candidate.to_string())
        .and_modify(|r| {
            if rank < *r {
                *r = rank;
            }
        })
        .or_insert(rank);
}

fn split_glued_unit_prefix(token: &str) -> Option<(&str, &str)> {
    // Exclude radix literals like 0xff, -0xff, 0b101, 0o755.
    let unsigned = token
        .strip_prefix('-')
        .or_else(|| token.strip_prefix('+'))
        .unwrap_or(token);
    if unsigned.starts_with("0x")
        || unsigned.starts_with("0X")
        || unsigned.starts_with("0b")
        || unsigned.starts_with("0B")
        || unsigned.starts_with("0o")
        || unsigned.starts_with("0O")
    {
        return None;
    }

    let bytes = token.as_bytes();
    let mut i = 0;
    if bytes.first() == Some(&b'-') || bytes.first() == Some(&b'+') {
        i += 1;
    }
    let mut saw_digit = false;
    let mut saw_dot = false;
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_digit() || b == b'_' {
            saw_digit = true;
            i += 1;
        } else if b == b'.' && !saw_dot {
            saw_dot = true;
            i += 1;
        } else {
            break;
        }
    }

    if !saw_digit || i >= bytes.len() {
        return None;
    }

    // Optional scientific exponent (`e`/`E` + optional sign + >=1 digit) before unit suffix.
    if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        let mut j = i + 1;
        if j < bytes.len() && (bytes[j] == b'+' || bytes[j] == b'-') {
            j += 1;
        }
        let mut exp_digits = false;
        while j < bytes.len() && (bytes[j].is_ascii_digit() || bytes[j] == b'_') {
            if bytes[j].is_ascii_digit() {
                exp_digits = true;
            }
            j += 1;
        }
        if exp_digits {
            i = j;
        }
    }

    if i >= bytes.len() {
        return None;
    }

    let unit_part = &token[i..];
    let mut chars = unit_part.chars();
    let first = chars.next()?;
    if first.is_ascii_alphabetic() && chars.all(|c| c.is_ascii_alphanumeric()) {
        Some((&token[..i], unit_part))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completes_commands_units_and_vars() {
        let sim = complete_prefix("sim", &[]);
        assert_eq!(sim.first().map(String::as_str), Some("simplify"));

        let cels = complete_prefix("cels", &[]);
        assert!(cels.contains(&"celsius".to_string()));

        let with_var = complete_prefix("ta", &["tax_rate"]);
        assert!(with_var.contains(&"tax_rate".to_string()));
        assert!(with_var.contains(&"tan".to_string()));
    }

    #[test]
    fn completes_quoted_vars_and_glued_units() {
        let quoted = complete_prefix("'ta", &["tax", "total"]);
        assert_eq!(quoted, vec!["'tax".to_string()]);

        let all_quoted = complete_prefix("'", &["b", "a"]);
        assert_eq!(all_quoted, vec!["'a".to_string(), "'b".to_string()]);

        let glued = complete_prefix("300cels", &[]);
        assert_eq!(glued, vec!["300celsius".to_string()]);

        assert!(complete_prefix("0xff", &[]).is_empty());
    }
}
