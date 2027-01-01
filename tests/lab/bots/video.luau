-- scene: video
-- time: 8
-- Bot for `skald test`: the film runs for its four seconds, and only then the menu comes.
return function()
    if store.why then fail("the film cannot be played: " .. store.why) end
    if not store.menu then return end
    if math.abs(time.now - 4) < 0.15 and store.seen > 3.99 then
        pass("the film ran to its end")
    else
        fail(`the film ended after {time.now} seconds, at {store.seen}`)
    end
end
