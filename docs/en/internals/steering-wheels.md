# Steering wheels

`crates/skald-wheel/` knows wheels, `crates/skald-ui/src/steering/` connects one with settings and input, `crates/skald-cli/src/keys/` adds it to the keys of the window, `crates/skald-ui/src/input/steer.rs` turns it into actions. For players and scripts: [Steering wheels](../settings.md#steering-wheels).

Written without a device. Everything about hardware below was read from sources and documentation, nothing was measured.

## Why DirectInput

| | Reads | Force |
|---|---|---|
| gilrs 0.11 | `RawGameController` of Windows.Gaming.Input. A wheel arrives as a gamepad by the number of its axes: axis 0 is the left stick, 3 and 4 the triggers. Buttons from 15 on are `Unknown` | Only for real gamepads, `SetVibration` |
| `RacingWheel` of Windows.Gaming.Input | Only what the maker entered into the registry of Windows | Yes, for those |
| DirectInput 8 | Every game controller, old ones through the driver of the maker, new ones through HID | Yes, both |

So DirectInput reads wheels, and gilrs keeps the gamepads, unchanged. The crate `windows` was part of the program before, through gilrs and cpal.

- **`dinput8.dll` is loaded while running**, from the folder of Windows, once and for good. Skald starts without it and then reads no wheels. Never call `hid::DirectInput8Create`, that makes the whole program need the file, and `scripts/imports.py` refuses to pack it.
- **Nothing is read twice.** What DirectInput has taken, `Pads` leaves out by maker and model. That is known as soon as it was read for the first time.
- **A gamepad is never taken.** `claim` refuses what calls itself a gamepad, by kind, by usage or by name, unless maker and model are in the list of wheels. Joysticks are left alone as well. `kind.rs`
- The list of wheels is the one of SDL.

## Axes

DirectInput puts the usages of the automobile page at fixed places: steering X, accelerator Y, brake Rz. If an axis says which one it is, that counts. Otherwise the order of the table in `kind.rs`. For Thrustmaster it is from the descriptor of the T300 in the driver `hid-tmff2` for Linux, where brake and throttle are exchanged. For the others no official table was found.

Pedals rest at one end, some at 0 and some at the other. `Rest` takes the end at which an axis was seen first. Some devices say 0 or the middle until they move for the first time: a jump from there to the far end means that the pedal rests there.

## Force

- DirectInput names the direction a force comes *from*. To push right, its number is negative. Wine says so in its source, no page of Microsoft was found that does. Nobody could try it, so the program finds it out, see below.
- Everything that protects hands is in `guard.rs`, which knows no device, and is tested with the made-up wheel. What a game asks for goes through it in any case.
- There are three watches, each for the one before it: an order older than 0.1 s, or 0.3 s while calibrating, no longer counts, so a hanging game lets go. Effects end after 0.2 s, so a hanging thread lets go. The device is opened for the window in front, so Windows takes it away from a window that is not.
- Each effect is started again every 50 ms. In between only its strength is changed, because some drivers interrupt the force for a moment at each start.
- The spring of the driver is switched off with the first force, not before. Whoever plays without force keeps the wheel as it was.

## Which way it pulls

`pilot.rs` stands between the order of the game and `guard.rs`. It counts in degrees of the axis, not of the steering, so *invert* and a wheel whose axis falls to the right change nothing about what was found out.

- **Why not simply look at force and movement.** "The car wants back to the middle, and the wheel moves away from it" is true for a wheel that is the wrong way round, and for every player who turns into a corner. Which of the two it is cannot be seen from outside. So `watch.rs` only doubts, and `probe.rs` asks: a push to and fro, four times. A motor follows each time, a hand does not do so by accident.
- It compares speeds, not places. A light wheel keeps rolling when the push ends, a heavy one stops, and the speed changes in the direction of the push in both cases.
- The first push ends early when the wheel has moved 6 degrees, the other three last as long as the first. So a strong wheel does not swing far.
- Small wheels with gears may need more than 15 % to move at all, so calibrating goes up to 25 %, in steps of 5. Only there the player was asked to let go. A wheel that moved by half a degree or more gets no higher step, also if that was too little for an answer. After six pushes without one it is given up.
- A push ends at once when the wheel gets faster by 400 degrees per second or swings 30 degrees: then it broke loose, or a hand did it.
- In doubt the first push goes to where a wheel that is right would move outwards. One that is wrong is slowed down by it.
- A push without an answer makes the watch wait, 5 seconds, then 10, up to 60. Otherwise each slow corner would cost a third of a second of force.
- The thresholds come from a simulation of wheels with 2 to 20 Nm, a delay of 4 to 40 ms and a coarse axis, not from a device. The cases of the tests in `pilot_tests.rs` are the same ones.
- Left over: a strong wheel with a wrong direction chosen by hand and a delay of more than 20 ms runs to its stop, and the watch may not notice.
- **A full machine.** Measured on Windows with a real clock, a computer with four cores: with one busy thread for each core the wheel is read every 12 ms, at most 35 ms. With three for each core it is every 77 ms, always, not now and then. So nothing may wait for an even clock. Every position counts with its real time, a speed goes back to the last position before its window, and one that was read more than 10 ms before it could be used is left out.
- A push with a hole of more than 40 ms in it does not count as a try, unless the wheel stood still. The answer of such pushes only counts when it comes twice in a row. In a simulation with holes and late positions a single one confirmed the wrong direction once in 750 drives, twice in a row never.
- The thread gets a priority one step above normal while a wheel with force is there, but not while it looks for devices. It only reads and writes a few numbers and then sleeps. With that it is read every 4 ms also with three busy threads for each core, and two steps are no better.
- A Skald that was started with a low priority keeps it for this thread too. Windows lifts a starved thread for a moment, and setting its priority takes that away: with twelve busy programs on four cores the thread then never got a turn.
- Calibrating ends after 30 seconds in any case. A wheel that is never let go would otherwise keep it waiting.
- The tests do not wait for a real clock. `Wheels::by_hand` is the same thread with a time that the test tells.

## The thread

Looking for devices can take a tenth of a second, so it happens in a thread of its own, every 3 seconds. It reads every 4 ms. Buttons that went down between two frames are kept for the next one.

## Who steers

`Rig::see` decides with the numbers in [the reference](../settings.md#what-a-script-sees). Only a pedal that *goes* down counts, not one that is held: otherwise the wheel would take over at the end of each key that steers. The force stops with the hand-over, otherwise it would turn the wheel and the wheel would take over by itself.

## Whose force

A force nobody expects can hurt, so `cars/hands.rs` gives it only from the car the person at this wheel steers:

- **The value proves it.** A car counts as steered by this wheel when a script sets it to exactly what the wheel says, in two steps in a row. One step is not enough: the steering of a driver or a script that sweeps past the wheel meets it now and then. 0 and full lock do not count as a proof, any script sets those, but they keep what was proven before.
- **There is no time that it lasts longer.** A step in which nobody set the value ends it. Until 0.3.21 the force stayed for half a second, and every car that any script steered got it as long as a wheel was in use: as the host of a game one could feel the car of somebody else. After the last order `steering/` needs up to 0.1 seconds to notice, because a picture may come without a step.
- **With a network the player decides before the value does.** The figure of a player, and everything in `net.move`, only follows the wheel of that player, and only a player at this computer is asked for force. `rims` in `script/net/player.rs`. With `model = "rollback"` the wheel of this computer is no candidate at all: each computer would decide otherwise whether a car steers directly, and the worlds would part.
- **A car that is smoothed gets no force.** It cannot be told from one that a script steers.

## Menus and calibrating

- **`input.x` carries the wheel, menus must not.** A game that knows no wheel is steered through `input.x`, so the value stays there. Whatever chooses something asks `stick()` in `ui/focus.luau`, which takes the actions of the menu while a wheel steers.
- **What was heard stays deaf until it is let go**, not for one frame: the next one saw the same button as a new press, and *Select* went off in the menu. On a gamepad the whole stick is deaf with one of its directions. `input/deaf.rs`
- *Invert* is applied once, in `Part::turn`, which steering, degrees and `SteerLeft` all go through. It was applied a second time in `Tune::steer` and cancelled itself there, so only the degrees and the force were turned round.
- Measuring left and right ends *invert*. A value that equals the default is not stored, so one that was saved for all devices would show through again: `steering/measured.rs` then writes it into the device.
- **The wheel of a bot goes the same way**, from `Wheels::by_hand` with a made-up device through `Steering`, so a step that works for a bot works for a player. `steering/bot.rs`. A new device is seen once at rest before the bot presses anything, otherwise a pressed pedal would count as its resting end. `Desk::invented` keeps the real wheel of the window out as long as the bot has one: both would write into the same step of calibrating.
- A bot and its wheel live in `Script`, which is new in every scene, so `Game::enter` hands the wheel over.
- `skald-ui` also runs in a browser, where the clock of `std` stops the game: `steering/` takes `Instant` of `skald_work`. In `hub.rs` only `start` reads a clock and begins a thread, and only a real device calls it.

## Network

`Press` of `skald-net` carries `steer` in 32,000 steps and the degrees in tenths. That raised the number of the protocol to 10. Without a wheel a step is as long as before, and 2 bits longer when a trigger moves. A script sets `car.steer` to the value of the wheel, and a car compares the two to know that it is steered directly. While the server repeats a step of a player, the wheel of that player counts, not its own: `rims` in `script/net/player.rs`.
