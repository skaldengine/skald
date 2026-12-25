-- scene: gesichter
-- time: 60
-- Bot for `skald test`: the monk has to tell his three sentences, and his face has to do what a face does meanwhile.
-- Then he says a line like conversations do, without a recording: the lips have to follow the text.
local voice = require("skald/voice")
local monk = world:find("monk")
local jaw, blinks, shut, brow = 0, 0, false, 0
local lips = { 0, 0 } -- how much the lips spread and pucker
local opened, seen = 0, {}
local line = nil -- the line without a recording

local function must(ok, text)
    if not ok then fail(text) end
end

local LINE = "With this knee? I got as far as the first bend. Then I lay there."
local function silent(dt, open)
    line.t += dt
    if monk.speaking then line.last = line.t end
    line.jaw = math.max(line.jaw, open)
    line.frown = math.max(line.frown, monk:shape("browDownLeft"))
    if line.t < 4 then return {} end
    must(line.jaw > 0.25, `without a recording the jaw hardly moves: {line.jaw}`)
    must(line.last > 2 and line.last < 3.2, `the lips move for {line.last} s in a line of 3 s`)
    must(line.frown > 0.4, `he is not angry: {line.frown}`)
    world:find("floor"):say("camp/nobody_recorded_this", { text = LINE })
    voice.feel(monk, {})
    pass(`three sentences and a line, {blinks} blinks, jaw up to {math.floor(jaw * 100)} %`)
    return {}
end

return function(dt)
    local open = monk:shape("jawOpen")
    if line then return silent(dt, open) end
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
    line = { t = 0, jaw = 0, frown = 0, last = 0 }
    must(#voice.feel(monk, { "angry", "close" }) == 1, "the mood of the line is not known")
    must(voice.say(monk, "camp/nobody_recorded_this", LINE, 3) == nil, "a recording nobody made")
    return {}
end
