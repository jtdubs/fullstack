<div class="fs-hero">
  <img src="assets/fullstack.svg" alt="fullstack logo" width="84" height="84" />
  <div>
    <h1>fullstack</h1>
    <p><strong>A minimal, command-driven RPN calculator with first-class dimensional units — GUI and CLI.</strong></p>
  </div>
</div>

<img class="fs-screenshot" src="assets/screenshot.png" alt="fullstack GTK4 RPN calculator showing unit conversions and multi-word postfix input" />

`fullstack` is a keyboard-first Reverse Polish Notation (RPN) calculator built for speed, precision, and dimensional safety. There is no touchscreen button pad: just a compact status bar, a bottom-aligned value stack, and a single-line command entry.

Under that minimal surface sits a pure, 7-type stack language (`Scalar`, `Complex`, `Quantity`, `Unit`, `Ident`, `Block`, `List`) backed by exact rational arithmetic, 256-bit floating-point transcendentals, dimensional analysis, user-defined macros, 1D lists with broadcasting, numerical calculus, and financial TVM functions.

<div class="callout callout-tip">
<strong>Verified examples:</strong> Every <code>fscalc</code> snippet in this book is executed automatically in CI against the real <code>fullstack-core</code> engine, so every result you see is guaranteed to match the current release.
</div>

## Where to Start

- **New to `fullstack`?** Read [Why fullstack?](getting-started/why-fullstack.md), follow [Installation](getting-started/installation.md), and take a 2-minute tour in [First Session](getting-started/first-session.md).
- **Want to learn the language step by step?** Start with [Chapter 1: Stack & Multi-Word RPN](tutorial/01-rpn-and-stack.md) and work through units, variables, `{ ... }` blocks, `[ ... ]` lists, complex/calculus, and finance.
- **Using `fullstack` in scripts or the terminal?** Jump to [Scripting & Pipes with fscalc](guides/fscalc-cli.md).
- **Looking up a command, unit, or keybinding?** Use the search bar (<kbd>S</kbd>) or browse the [Reference](reference/commands.md).
