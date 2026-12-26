# Components and Luau

`crates/skald-core/src/script`, `crates/skald-core/lua`. What a game may write is in [Objects](../objects.md).

## Calling back into Luau from Rust

A component may do anything in `disable`, also switch off or move another object. So a function of `Ent` that ends in Luau code can be called while the same function is still running. `mlua` 0.12 forbids that in two places:

- `add_method` holds a borrow of the userdata during the call. Everything that may run a component is an `add_function` with `Ent` as its first argument.
- `add_field_method_set` and `add_field_function_set` take an `FnMut` and refuse a second call from inside with *mutable callback called recursively*. `e.active = …` and `e.parent = …` are therefore set in `__newindex` (`nested` in `script/object/fields.rs`), which `mlua` asks for every name that has no setter. `NESTED` tells `skald types` that both can be written.

## Numbers from Luau

`mlua` hands over `8` and `4 / 2` as `Value::Integer`, and `as_f32` and `as_f64` answer `None` for these. `nav:seek` read `range = { foe, 8, 16 }` as 0 to 10 because of that. Whoever takes a `Value` apart asks `amount` in `script/access.rs`.

## Objects as keys

`script/entity.rs` keeps one handle per object in a table with weak values, so `a == b` and `t[e]` work. The table has to stay weak: a strong one kept every object that ever existed. A test asks `count` for it.

## The order of a removal

`e:remove()` calls `disable` and `removed` first and takes the object away afterwards, so both still see it whole. What the engine removes by itself is found by `sweep` once per step, there the object is gone already. `script/component/mod.rs`, `lua/component.luau`

## The types for the editor

`skald types` runs `add_fields` and `add_methods` of every kind with a recorder in place of `mlua` (`script/types/members.rs`), so a new function is in the file by itself. `lua/types/members/` holds better words and the help, a test asks for both, see [Completion of scripts](completion.md). Several forms of a function are several lines: written as one type with `&`, the editor answers that it is too complex.
