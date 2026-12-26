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
for _, n in { "spikes1", "spikes2" } do
    local s = parts.of(n, "hurt")
    if s.on or s.t % 2.7 > 1.7 then print(s.home, s.e.pos) end
end
local s = { t = 1 }
print(s.t, parts.of("gate", "door").on)
local own = loot[string.match(e.name, "^[^/]+")] or ev.who.name:match("([^/]+)$") or e.name:split("_")
if own or e.name == "west/chest" or own.name == "west" then print(e.name, "a/b") end
on("gate_moves", function() parts.of(world:find("gate"), "door"):open() end)
for _, d in parts.all("door") do
    if d.locked or d.o.near > 0 then d:close() else d:touch(d.e) end
end
local gates = parts.all("door")
gates[1]:open()
for _, gate in gates do
    if gate.on then gate:toggle() end
end
local file = { on = 1 }
file:open()
print(file.on)
