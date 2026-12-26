# Luau and the engine

What a script pays for, and why the way from Luau into Rust looks the way it does. What makes interpreter and machine code agree to the last bit is in [determinism.md](determinism.md).

## Fields of an entity

`e.pos` used to pass through a function in Luau that mlua generates, a table of getters, the frame that mlua puts around every call into Rust (room for an error, a net for panics), a search for the world and one for the entity. Hardly any of that is needed for a number that can be read. `script/quick.rs` puts itself in front of it for the fields that games use most:

- Luau keeps a small number next to every string (its *atom*). `atom` gives one to the names of the quick fields, so the name is not compared again.
- The handle of an entity stays in one place in memory for as long as the script lives, because the table `Handles` holds it. That place leads to the number of the entity. Anything else, such as an `Ent` made without `handle`, is not in the list and takes the long way.
- Whatever is not simple takes the long way too: another name, a value of the wrong kind, an entity that is gone, a world that is in use. So there is only one place where the errors come from.

The quick way must read and write exactly what the long one does. The test `the_short_way_reads_and_writes_like_the_long_one` tries every quick field with values of every kind on both. A new quick field needs a name in `number_of`, a line in `read` and, if it can be written, one in `write`, and its name in the test.

No borrow of the world may be alive while Luau can raise an error: an error leaves the function without running what Rust would do at its end, and the world would stay locked.
