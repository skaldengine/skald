-- scene: koepfe_begleiter
-- time: 150
-- Bot for `skald test`: nobody plays. The companions have to wait when they are told to, keep up with the wanderer,
-- help each other up and win against the raiders.
return function()
    local m = store.mates
    if (m.lost or 0) > 0 then fail("one of them died, although [down] lets somebody help") end
    if m.behind > 8 then fail(`a companion was more than 9 m behind for {math.floor(m.behind)} s`) end
    if time.now > 27 and (m.waited or 0) < 2 then fail(`only {m.waited or 0} of 2 waited`) end
    if time.now > 80 and m.up == 0 then fail(`nobody helped up who fell {m.down} times`) end
    if m.fallen >= 2 and m.up > 0 then
        pass(`all of it after {math.floor(time.now)} s, stepped aside {m.aside} times, {m.up} times helped up`)
    end
    if time.now > 145 then fail(`only {m.fallen} of 2 raiders beaten, {m.down} times down, {m.up} times up`) end
    return {}
end
