# 4. Variables

When a calculation has recurring parameters—an interest rate, a beam length, a resistor value—you can bind any stack value to a named variable.

## Storing Values (`'name` + `store`)

Prefix a name with a single quote (`'`) to push an **`Ident`** onto the stack, then run `store` (alias `sto`):

```fscalc
9.81m/s^2 'grav store
75kg grav * simplify
# => 735.75 N
```

Variables can hold **any** stack type: a `Scalar`, `Complex`, `Quantity`, `Unit`, `List`, or `{ ... }` `Block`.

```fscalc
0.0725 'tax store
49.99 1 tax + * 2 fix
# => 53.61
```

## Recalling Values: Bare Name vs. `load`

Once a variable is stored:

- Typing its **bare name** (`g`, `tax`) recalls its value directly onto the stack.
- Typing `'name load` (alias `ld`) explicitly loads the stored value without executing it (this distinction matters for `{ ... }` blocks in the next chapter).

```fscalc
42 'answer sto
answer 8 +
# => 50

'answer ld
# => 42
```

<div class="callout">
<strong>Name resolution:</strong> Built-in commands, units, and constants take precedence over bare variable lookup only when unambiguous; if you store a variable with a name like <code>g</code> or <code>m</code>, avoid shadowing units you actively use (or use descriptive names like <code>grav</code>, <code>mass</code>, <code>rate</code>).
</div>

## Inspecting and Deleting Variables

- **`vars`** pushes a summary / opens the variable list (in the GUI, you can also click the **Vars** pill in the top mode bar to inspect, recall, or delete variables).
- **`'name del`** deletes a variable from the session.

```fscalc
100 'budget sto
budget 25 -
# => 75
'budget del
budget
# !> unknown
```

## Persistence & Undo

- Variables are **part of the undo/redo stack**: if you accidentally overwrite or delete a variable, `undo` (<kbd>Ctrl</kbd>+<kbd>Z</kbd>) restores it.
- In the GTK4 app, variables are automatically persisted across restarts in `$XDG_STATE_HOME/fullstack/state.json` (unless `session { persist false }` is set in `config.kdl`).

Next up: storing **behavior** instead of just data in [Chapter 5: Blocks & Macros](05-blocks-and-macros.md).
