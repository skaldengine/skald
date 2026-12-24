-- scene: koepfe_trupp
-- time: 170
-- Bot for `skald test`: nobody plays. The squad has to move up one after the other, strike only when the flank is in
-- place, search in different places, and cover each other when it falls back.
local ai = require("skald/ai")
local WANTED = {
    "press", "flank", "advance", "cover", "withdraw", "cover me", "covering", "in place", "now", "man down",
    "spread out", "clear", "fall back", "three areas", "cover and withdraw",
}
local seen = {}

-- Der erste Hieb darf erst fallen, wenn es losging. Pfeile zählen nicht
on("hurt", function(ev)
    if ev.kind == "melee" and not store.troop.said.now then
        fail(`{ev.by and ev.by.name} struck before the flank was in place`)
    end
end)

return function()
    local t = store.troop
    for what in t.said do
        seen[what] = true
    end
    local running, areas, roles = {}, {}, {}
    local n = 0
    for _, me in ai.list do
        if me.role then
            seen[me.role], roles[me.role] = true, true
        end
        if me.role == "advance" then table.insert(running, me.e.name) end
        if me.area then
            if areas[me.area] then fail(`{me.e.name} and {areas[me.area]} search the same area`) end
            areas[me.area] = me.e.name
            n += 1
        end
    end
    if #running > 1 then fail(`{table.concat(running, " and ")} move up at the same time`) end
    if n >= 3 then seen["three areas"] = true end
    if t.act == "withdraw" and roles.cover and roles.withdraw then seen["cover and withdraw"] = true end
    if t.act == "done" or time.now > 160 then
        local missing = {}
        for _, what in WANTED do
            if not seen[what] then table.insert(missing, what) end
        end
        if #missing > 0 then fail(`never seen until {t.act}: {table.concat(missing, ", ")}`) end
        if t.broken ~= 1 then fail(`the squad fell back {t.broken} times, not once`) end
        pass(`moved up, struck together, searched and fell back in {math.floor(time.now)} s`)
    end
    return {}
end
