world:spawn({ model = "lift", pos = pos, mover = { path = way, begin = 2 } })
local desc = { model = "gate", pos = pos }
desc.clip = { file = "clips/house", mode = "once" }
world:spawn(desc):add("mover", { path = way, ["begin"] = 1 })
local how = { clip = "wave", mode = "loop" }
how.begin = 3
hero:add("clip", how)
hero:add("clip", made(2))
hero:get("clip"):play("wave")
hero:get("clip").mode = "once"
local lift = world:find("lift"):get("mover")
print(lift.begin, lift.speed, lift.on)
show(lift.o)
self.clip = { clip = "wave", start = 2 }
hero:play("wave", { start = 0.2 })
