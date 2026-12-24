-- scene: haar
-- time: 20
-- Bot for `skald test`: three figures wear materials with groom, the camera visits them, and the hair can be taken off.
local step = 0
local function expect(ok, what)
    if not ok then fail(what) end
end
local steps = {
    function() return { use = true } end,
    function()
        expect(haar.view == 2, `the camera should look at the monk, it is at view {haar.view}`)
        return { attack = true }
    end,
    function()
        expect(not haar.grown, "attack should take the hair off")
        return { attack = true }
    end,
    function()
        expect(haar.grown, "attack should let the hair grow again")
        -- A wrong name is an error, not a bald horse
        local ok = pcall(function() world:find("pony"):paint({ vierbeiner_pferd_fell = "nothing" }) end)
        expect(not ok, "a missing material was accepted")
        return {}
    end,
}
return function(dt)
    if time.now < step * 0.5 + 1 then return {} end
    step += 1
    if steps[step] then return steps[step]() end
    if time.now > 9 then
        pass("hair grows, comes off and comes back, through a gust and a neigh")
    end
    return {}
end
