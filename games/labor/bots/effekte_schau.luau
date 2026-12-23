-- scene: effekte_schau
-- time: 75
-- Bot for `skald test`: guns, blasts and tyres all run, every shot hits something, and in the end little is left.
local most, seen = 0, {}

return function(dt)
    local n = fx:count()
    if n ~= n or n > 60000 then fail(`{n} particles`) end
    most = math.max(most, n)
    if store.part then seen[store.part] = true end
    if time.now > 70 then fail(`after 70 s only {store.shots} shots and {store.marks} passes of the car`) end
    if store.marks >= 2 then
        if not (seen.guns and seen.blasts and seen.tyre) then fail("a part was left out") end
        if store.shots ~= 70 then fail(`{store.shots} of 70 shots hit something`) end
        if most < 1500 then fail(`never more than {most} particles`) end
        pass(`{store.shots} shots, at most {most} particles`)
    end
    return {}
end
