-- scene: koepfe_boss
-- time: 180
-- Bot for `skald test`: nobody plays. The boss from minds/koepfe_waechter.toml has to announce every blow long enough,
-- change its phase, and answer the stranger who drinks and the one who runs away.
local function missing(b)
    local out = {}
    local seen = { fury = b.phase == "fury", heal = b.heal, flee = b.flee, slam = b.blows.slam, back = b.blows.back }
    for _, what in { "back", "flee", "fury", "heal", "slam" } do
        local there = seen[what]
        if not there then table.insert(out, what) end
    end
    return table.concat(out, ", ")
end

return function()
    local b = store.boss
    if b.tells > 0 and b.short < 0.39 then fail(`a blow could be seen coming for only {b.short} s`) end
    local left = missing(b)
    if left == "" then pass(`all of it after {math.floor(time.now)} s, {b.tells} blows, {b.drinks or 0} drinks`) end
    if time.now > 170 then
        fail(`never seen: {left}. {b.tells} blows, {b.drinks or 0} drinks, phase {b.phase or "calm"}`)
    end
    return {}
end
