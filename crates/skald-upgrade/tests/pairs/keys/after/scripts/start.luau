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
for _, n in { "spikes1", "spikes2" } do
    local s = world:find(n):get("hurt")
    if s.on or s.time % 2.7 > 1.7 then print(s.home, s.object.pos) end
end
local s = { t = 1 }
print(s.t, world:find("gate"):get("door").open)
local own = loot[string.match(e.path, "^[^/]+")] or ev.who.path:match("([^/]+)$") or e.name:split("_")
if own or e.path == "west/chest" or own.name == "west" then print(e.name, "a/b") end
