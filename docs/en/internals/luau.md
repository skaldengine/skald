# Luau and the engine

What a script pays for, and why the way from Luau into Rust looks the way it does. What makes interpreter and machine code agree to the last bit is in [determinism.md](determinism.md).

## Vectors in machine code

Luau turns `a - b` into one instruction for vectors only if it knows while compiling that both are vectors. It knows that for results of `vector.*` and for what is annotated (`local at: vector = m.at`, `function pull(a: vector, b: vector)`). For a field of a table, a parameter or a field of an entity it expects numbers and calls a slow function each time, which costs more than the interpreter does. Luau alone, x86, ns per turn of a loop (run 51868329431):

| | Interpreter | Machine code |
|---|---|---|
| vectors from tables | 15.7 | 18.7 |
| the same, annotated | 15.6 | 5.0 |
| numbers from tables | 23.8 | 7.9 |
| fields of tables | 15.1 | 5.5 |
| `math.sin`, `clamp`, `max` | 40.3 | 16.6 |

An annotation changes no result: if something else arrives, the function goes on in the interpreter. Luau also has a way to find the types out while running (`LuauCodegenRuntimeFeedback`). It gives the same 5 to 6 ns without annotations, but it is switched off in Luau itself and can only be reached from C++, so the engine does not use it.

## Which functions become machine code

`script/hot.rs` counts which function runs whenever the watch knocks, once per millisecond of script. Ten knocks within 64 steps make a function machine code, and it stays that in the next scene. The first rule was three knocks at any time. That chose many short functions within the first seconds, and all 22 starter games were slower with machine code than without, by 5 % of the whole step on average and by up to 11 % (run 51869012551). The slowest step was twice as long because of the compiling. The likely reason: machine code is much larger than bytecode and every function lies on pages of its own, so a function that runs once per step has to be fetched from memory each time. Loops gain, everything else loses.

With the new rule all 22 starter games are faster than before, 190 instead of 210 µs per step on average, and the slowest step is 0.52 instead of 1.02 ms (run 51873898749, together with the short way to fields). What machine code gives in the engine itself (run 51884162325, ns per turn or ms per step):

| | Without | With |
|---|---|---|
| loop over numbers in tables | 50 | 34 |
| loop over vectors in tables, one of two annotated and the other cast with `::` | 25 | 25 |
| small AI that reads and writes entities | 433 | 447 |
| 40 modules of mixed work, ms | 1.74 | 1.72 |
| one module of mixed work, ms | 0.92 | 0.97 |

So the way into the engine and lookups in tables decide how fast a script is, not machine code.

## Fields of an entity

`e.pos` used to pass through a function in Luau that mlua generates, a table of getters, the frame that mlua puts around every call into Rust (room for an error, a net for panics), a search for the world and one for the entity. Hardly any of that is needed for a number that can be read. `script/quick/` puts itself in front of it for the fields that games use most, and for `time`. Before, `e.pos` cost 125 ns and `time.dt` 100 ns, while a turn of the loop around them cost 6 ns:

- Luau keeps a small number next to every string (its *atom*). `atom` gives one to the names of the quick fields, so the name is not compared again.
- The place of a handle in memory leads to the number of the entity. `Handles` holds the handles only weakly, so one may be gone and something else may lie in its place. Therefore the quick way also asks `Handles` whether this very handle belongs to the number, and takes the long way if not. The list of places forgets the gone ones when it has doubled.
- Whatever is not simple takes the long way too: another name, a value of the wrong kind, an entity that is gone, a world that is in use. So there is only one place where the errors come from.

The quick way must read and write exactly what the long one does. The test `the_short_way_reads_and_writes_like_the_long_one` tries every quick field with values of every kind on both, for an object on its own and for one that hangs below another. A new quick field needs a name in `number_of`, a line in `read` and, if it can be written, one in `write` (all in `quick/fields.rs`), and its name in the test.

No borrow of the world may be alive while Luau can raise an error: an error leaves the function without running what Rust would do at its end, and the world would stay locked.

## Drawing calls

Most of a step in a small game is its display: in 19 of the 22 starter games `events and draw()` is the largest part (run 51900077715). There is no single peak left either. The slowest step that comes back in every run of the same game costs a third more than a normal one, and garbage collection, machine code and the helping threads change little about it. What a call costs (run 51905092871, x86, ns, the text has 13 characters):

| | Letters in a hash table | Letters in a list |
|---|---|---|
| `ui:text` with `{ size =, color =, spacing = }` | 1340 | 1130 |
| `ui:text` without options | 570 | 330 |
| `ui:measure` | 300 | 160 |

The built-in font therefore keeps the first 128 characters in a list (`latin` in `skald-ui/src/ui.rs`). On average over all starter games a normal step takes 0.121 instead of 0.128 ms and the slowest one that comes back 0.167 instead of 0.175 ms. A game with fonts of its own is not affected, its texts are laid out once and kept.

Tried and taken out again: reading the options without mlua's own reader, which keeps a list against loops for every table. On a slower machine (run 51902534353) it saved 200 to 260 of 2080 ns for a text with options and 2 to 4 % of a step, for 230 lines that must give the same result as mlua in every case. What remains is one reference into Luau for every key and value. Only reading the table through the C interface of Luau would avoid that.
