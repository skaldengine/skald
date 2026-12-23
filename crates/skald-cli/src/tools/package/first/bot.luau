-- scene: demo
-- time: 20
-- Bot for `skald package check`: every lantern has to come on once, and go out again
local seen, out = {}, {}
return function()
    local n = 0
    for _, k in { "a/lantern", "b/lantern", "c/lantern" } do
        local e = world:find(k)
        if e.power > 30 then seen[k] = true end
        if seen[k] and e.power < 4 then out[k] = true end
        if out[k] then n += 1 end
    end
    if n == 3 then pass("all lanterns came on and went out again") end
    if time.now > 18 then fail(`only {n} of 3 lanterns came on and went out again`) end
    return {}
end
