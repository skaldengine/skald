local logic = require("skald/logic")
local ai = require("skald/ai")
local law = require("skald/ai/law")
local who = require("skald/who")

local function player(at)
    local p = who.near(at or v3())
    return p and p.e
end
local WORDS = {}
function WORDS.opinion(name)
    local e = world:find(name)
    local p = e and player(e.pos)
    return if p then ai.opinion(e, p) else 0
end
function WORDS.standing(team)
    local p = player()
    return if p then ai.standing(p, team) else 0
end
function WORDS.wanted()
    local p = player()
    return p ~= nil and law.wanted[p.id] ~= nil
end
function WORDS.fine_of(team)
    local p = player()
    return if p then ai.fine(p, team) else 0
end
function WORDS.settle(team)
    local p = player()
    return if p then ai.settle(p, team) else 0
end
for name, f in WORDS do
    if not facts:has(name) then logic.add(name, f) end
end

return WORDS
