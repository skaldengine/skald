local parts = require("skald/parts")

world:spawn({ model = "lift", pos = pos, parts = { mover = { path = way, start = 2 } } })
local desc = { model = "gate", pos = pos, parts = {} }
desc.parts.clip = { file = "clips/house", play = "once" }
parts.add(world:spawn(desc), "mover", { path = way, ["start"] = 1 })
local how = { clip = "wave", play = "loop" }
how.start = 3
parts.add(hero, "clip", how)
parts.add(hero, "clip", made(2))
parts.of(hero, "clip"):play("wave")
parts.of(hero, "clip").o.play = "once"
local lift = parts.of(world:find("lift"), "mover")
print(lift.o.start, lift.o.speed, lift.on)
show(lift.o)
self.clip = { clip = "wave", start = 2 }
hero:play("wave", { start = 0.2 })
