-- scene: gesichter
-- time: 60
-- Bot for `skald test`: the monk has to tell his three sentences, and his face has to do what a face does meanwhile.
local monk = world:find("monk")
local jaw, blinks, shut, brow = 0, 0, false, 0
local lips = { 0, 0 } -- how much the lips spread and pucker
local opened, seen = 0, {}

local function must(ok, text)
    if not ok then fail(text) end
end

return function(dt)
    local open = monk:shape("jawOpen")
    if monk.speaking then
        seen[monk.speaking] = true
        jaw = math.max(jaw, open)
        if open > 0.12 then opened += dt end
        lips[1] = math.max(lips[1], monk:shape("mouthStretchLeft"))
        lips[2] = math.max(lips[2], monk:shape("mouthPucker"))
    end
    brow = math.max(brow, monk:shape("browInnerUp"))
    local closed = monk:shape("eyeBlinkLeft") > 0.8
    if closed and not shut then blinks += 1 end
    shut = closed
    if (store.told or 0) < 3 then return {} end
    must(seen.gesichter_1 and seen.gesichter_2 and seen.gesichter_3, "not all three sentences were spoken")
    must(jaw > 0.25 and opened > 2, `the jaw hardly moves: {jaw} at most, open for {opened} s`)
    must(lips[1] > 0.1 and lips[2] > 0.2, `the lips do not form sounds: {lips[1]} wide, {lips[2]} round`)
    must(blinks >= 2 and blinks < 40, `{blinks} blinks in {time.now} s`)
    must(brow > 0.4, `no grief in the brows: {brow}`)
    must(monk.speaking == nil and open < 0.15, "the mouth stays open after the last word")
    pass(`three sentences, {blinks} blinks, jaw up to {math.floor(jaw * 100)} %`)
    return {}
end
