# Networking and worlds

`crates/skald-net` (knows neither world nor scripts), `crates/skald-core/src/net`, `crates/skald-server`. For games: [Playing together](../networking.md) and [Worlds](../worlds.md).

## Rules of `skald-net`

- It never waits and never reads a clock. Whoever uses it says what time it is. That is why its tests run faster than time and the same every time. `line/mod.rs`
- `Line` is all that the layers above know: real UDP or a computed bad line. `line/`
- A packet that cannot be sent counts as lost. Everything above can deal with that. `line/udp.rs`
- **Windows reports on `recv_from` that an earlier packet reached nobody.** That is no error of this socket, go on reading. `line/udp.rs`
- The own address in the local network comes from a socket that is connected to 192.0.2.1 and sends nothing: the system only looks for the way out. 192.0.2.0/24 is reserved for examples. `line/mod.rs`

## Who prepares a scene keeps the line

A first start can prepare a scene for minutes, and the world does not run meanwhile. `Net::rest` then keeps the line alive in every frame: letters stay in order for later, states are forgotten, because they would be old and there would be thousands, and a guest asks for everything once it goes on (`Follow.missed`). Hosts who play do the same for their guests. `net/rest.rs`

Not with `rollback`. If the line stayed alive there, all others would stand still until the last one is ready, and that one would have to compute the missed minutes afterwards. So the line falls silent, the others go on after 5 seconds, and after `grace` the place is lost.

## Speed of sending

The rate follows loss and growing delay, like the congestion control of WebRTC: below 2 % loss it goes up, above 10 % down. Single lost packets do not brake, or no wireless network would be playable. What a line loses even with little traffic does not get better by braking. The measured delay has an upper limit, so that nobody makes packets pile up by holding back confirmations. `conn/pace.rs`

## What strangers can do

| Attack | Answer | Where |
|---|---|---|
| Somebody uses the server to flood a third computer | Questions are padded: no answer without a cookie is longer than the question | `relay/post.rs`, `directory/mod.rs` |
| Somebody pretends to be the directory | A number of the question comes back in every answer | `directory/mod.rs` |
| Forged packets lock a player out | Only real packets count for the limit per second | `door/seat.rs` |
| Signing others off under a foreign address | The answer has to name the own address | `relay/post.rs` |
| Trying codes of rooms | Each try costs some milliseconds on purpose | `relay/code.rs` |
| The relay reads along | The secret of the code is part of the handshake. The relay only knows a value made from it | `relay/code.rs` |
| Two servers compare who plays on both | A player shows each server another number, made from the own key and the key of that server | `door/folk.rs` |
| Addresses on the disk of a server | Only a number that needs the secret key of the server | `door/folk.rs` |
| A changed program sends orders | Only what is allowed and not too often counts, and nobody is thrown out for a single mistake | `crates/skald-core/src/net/serve/post.rs` |
| Slow questions block the list of games | The number of open connections is limited | `crates/skald-server` |

A wish to come in is only used up when somebody has a place. Who stood in front of a full server may try again with it. `door/host/knock.rs`

The same person on another computer gets the old place, and the program on the first one stops looking for it. Otherwise both would take it from each other in turns. `door/host/knock.rs`

## State on the way

- **Every packet with inputs contains all that the server has not confirmed yet.** A lost one costs nothing.
- **A confirmed packet that could not be used is asked for as a whole again.** What is missing now would never come otherwise. `net/follow/mod.rs`
- **Things in zones are named by their zone and their place in its file.** Their numbers in the world differ between players. `net/stage/zones.rs`
- **What was hidden forgets its last motion**, or it looks at its return as if it had moved slowly all the time.
- **The replay after a death does not show opponents the victim could not see.** The whole team would know where they are. `lua/match/replay.luau`

## Saving a world

The world and its people belong together: who took something out of a chest must not have it twice after a crash, and it must not be gone. Each file carries the number of the save. People are written first, the world last. A file with a higher number than the world was not finished, and the version before it counts. `net/lasting/disk.rs`

- How long a save takes says the disk, not the engine. Each file is flushed to the disk, so on a busy one three small files took 0.8 s on Windows and not one save failed. A test that sleeps for a while and then crashes the server finds the save before the one it means: ask `next_save()` and wait for `is_safe()`. `tests/net/stays.rs`
- A damaged `store` is an error. If it counted as empty, everything would be gone after the first write.
- When a script gives a wrong value, the last good one stays. One mistake must not leave the whole world unsaved. `script/net/lasting.rs`
- Each running program locks the file with its places on servers. An unlocked one belongs to nobody any more, so a program finds its way back after a crash. `net/memory.rs`

## The server program

`skald-server` needs neither window (`winit`) nor sound (`cpal`) nor gamepads (`gilrs`), so it runs on Linux with the C and C++ library alone. Nothing below it may bring one of them in. It is built on Ubuntu 22.04, because a program runs with the C library it was made with and all later ones. Scripts it brings along must not have line ends of Windows.
