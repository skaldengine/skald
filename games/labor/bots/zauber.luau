-- scene: zauber
-- time: 130
-- Bot for `skald test`: every group of the showcase runs once, nothing is refused, and it never gets out of hand.
local PARTS = { "blades", "blows", "force", "worn", "spells", "magic", "muzzles", "blasts", "whirls", "party" }
local most, busy, seen = 0, "", {}

return function(dt)
    local n = fx:count()
    if n ~= n or n > 6000 then fail(`{n} particles in the part {store.part}`) end
    if n > most then
        most, busy = n, store.part
    end
    seen[store.part] = true
    if store.rounds >= 1 then
        for _, part in PARTS do
            if not seen[part] then fail(`the part {part} was left out`) end
        end
        if store.played ~= 51 then fail(`{store.played} effects were played instead of 51`) end
        if most < 600 then fail(`never more than {most} particles`) end
        pass(`{store.played} effects, at most {most} particles at once, in {busy}`)
    end
    if time.now > 125 then fail(`after 125 s still in the part {store.part}`) end
    return {}
end
