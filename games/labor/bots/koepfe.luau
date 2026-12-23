-- scene: koepfe
-- time: 200
-- Bot for `skald test`: nobody plays. The minds from minds/koepfe_*.toml have to do what their files say: the trader
-- greets, the squad divides its tasks, the archers use cover, the wolves close a ring.
-- Never more than two strike at once.
local ai = require("skald/ai")
local seen, wolves, fallen = {}, false, 0
local WANTED = { "greets", "press", "flank", "use cover", "tend" }

local function missing(list)
    local out = {}
    for _, n in list do
        if not seen[n] then table.insert(out, n) end
    end
    return out
end

on("death", function() fallen += 1 end)

return function()
    if store.greeted then seen["greets"] = true end
    local strikes = {}
    for _, me in ai.list do
        if me.role then seen[me.role] = true end
        for _, p in me.path do
            seen[p.o.name] = true
        end
        if me.token == "melee" and me.f and me.f.state == "angriff" and me.foe then
            local id = me.foe.who.id
            strikes[id] = (strikes[id] or 0) + 1
            if strikes[id] > 2 then fail(`{strikes[id]} strike {me.foe.who.name} at once, only two may`) end
        end
    end
    local left = missing(WANTED)
    if not wolves and (#left == 0 or time.now > 90) then
        if #left > 0 then fail(`after 90 s nobody did: {table.concat(left, ", ")}`) end
        if fallen == 0 and time.now < 60 then return {} end
        wolves = true
        emit("wolves")
    end
    if wolves and seen["surround"] and seen["strike"] and fallen > 0 then
        pass(`trader, squads, cover and pack at {math.floor(time.now)} s, {fallen} fell`)
    end
    if time.now > 180 then fail(`the wolves never closed a ring, {fallen} fell`) end
    return {}
end
