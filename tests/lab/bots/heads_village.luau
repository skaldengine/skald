-- scene: heads_village
-- time: 220
-- Bot for `skald test`: nobody plays. A day in a village has to go by: work, food, a shower, a theft, a night.
return function()
    local v = store.village
    if v.work and v.work < 10 then fail(`only {v.work} of {v.people} work in the morning`) end
    if v.eat and v.eat < 6 then fail(`only {v.eat} of {v.people} eat at noon`) end
    if v.dry and v.dry < v.people * 0.6 then fail(`only {v.dry} of {v.people} went under a roof in the rain`) end
    if v.hurt == false then fail("the watch did not touch the thief") end
    if v.sleep and v.sleep < v.people * 0.6 then fail(`only {v.sleep} of {v.people} sleep at night`) end
    if v.done then
        if v.crimes == 0 then fail("nobody saw the theft") end
        if v.pardons == 0 then fail("the thief is still wanted") end
        if v.talks < 4 then fail(`they said only {v.talks} things to each other`) end
        pass(`{v.work} worked, {v.eat} ate, {v.dry} stayed dry, {v.sleep} slept, {v.talks} things said`)
    end
    if time.now > 210 then fail("the day did not end") end
    return {}
end
