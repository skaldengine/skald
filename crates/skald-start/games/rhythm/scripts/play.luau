-- One song: the notes on their way, what your keys do, and what one hears. scripts/start.luau says when.
local beat = require("skald/beat")
local board = require("skald/board")
local SPEED = 7 -- metres per second
local FAR = 18.5 -- where they appear
local WORTH = { 100, 60, 30 } -- exact, good, just so. See `windows` in skald/beat
local WORDS = { "Exact", "Good", "Just so" }
local COLORS = { { 1, 0.45, 0.55, 1 }, { 1, 0.76, 0.35, 1 }, { 0.45, 1, 0.65, 1 }, { 0.5, 0.75, 1, 1 } }
local DRUMS = { k = { "kick", 0.65 }, s = { "snare", 0.40 }, h = { "hat", 0.32 } }
-- Everybody may look in here
local M = { song = nil, points = 0, row = 0, best_row = 0, spirit = 0.6, counts = { 0, 0, 0, 0 } }
local pucks, pads, lamps = {}, {}, {} -- note → thing; lane → ring; what pulses

function M.place(lane, z) return v3(lane - 2.5, 0.01, z or 0) end
function M.setup()
    for lane = 1, 4 do
        pads[lane] = world:spawn({ model = "mark", paint = { lit = `lit_{lane}` }, pos = M.place(lane), scale = 0.66,
            glow = 0.25, rt = false })
    end
    lamps = world:all("lamp")
    table.insert(lamps, world:find("track"))
end
local function sound(name, words, base, vol, delay)
    for _, w in string.split(words, "+") do
        audio:play(name, { pitch = beat.pitch(w, base), vol = vol, delay = delay })
    end
end
function M.begin(d, late)
    M.close()
    M.points, M.row, M.best_row, M.spirit, M.counts = 0, 0, 0, 0.6, { 0, 0, 0, 0 }
    local s = beat.new({ bpm = d.bpm, notes = beat.read(d.play, 0.5), late = late })
    s:add(beat.read(d.bass, 2), function(ev, delay) sound("bass", ev.word, "A2", 0.55, delay) end)
    s:add(beat.read(d.chords, 1), function(ev, delay) sound("chime", ev.word, "A4", 0.13, delay) end)
    local bar, long = beat.read(d.drums, 0.5)
    s:add(bar, function(ev, delay)
        for _, w in string.split(ev.word, "+") do
            audio:play(DRUMS[w][1], { vol = DRUMS[w][2], delay = delay })
        end
    end, long)
    M.song = s
end
function M.close()
    if M.song then M.song:close() end
    M.song = nil
    for _, e in pucks do
        e:remove()
    end
    pucks = {}
end
-- 0 to 1: how much of what was possible so far
function M.share()
    local sum, n = 0, 0
    for k, count in M.counts do
        sum += count * (WORTH[k] or 0)
        n += count
    end
    return if n == 0 then 1 else sum / (n * WORTH[1])
end

on("beat", function(ev)
    if ev.song ~= M.song then return end
    -- Counting in
    if ev.n < 0 then audio:play("click", { vol = 0.6, pitch = if ev.n == -4 then 1.3 else 1 }) end
    local fits = 0.5 / ev.song.spb
    local move = if M.row >= 20 and ev.bar then "clap" elseif ev.n % 2 == 0 then "left" else "right"
    world:find("dancer"):play(move, { speed = fits, again = true })
    if ev.bar then world.env.aurora = 0.7 + math.min(M.row / 40, 1) * 1.6 end
end)
on("missed", function(ev)
    if ev.song ~= M.song then return end
    M.counts[4] += 1
    M.row = 0
    M.spirit = math.max(M.spirit - 0.055, 0)
    board.pop(M.place(ev.note.lane), "Missed", { color = { 1, 1, 1, 0.55 }, size = 24, secs = 0.7 })
end)
local function press(lane)
    local pad = pads[lane]
    pad.glow = 2.2
    local note, how = M.song:hit(lane)
    if not note then
        audio:play("click", { vol = 0.35, pitch = 0.7 })
        M.spirit = math.max(M.spirit - 0.01, 0)
        return
    end
    sound("chime", note.word, "A4", 0.8)
    M.row += 1
    M.best_row = math.max(M.best_row, M.row)
    M.counts[how] += 1
    M.points += WORTH[how] * (1 + math.min(M.row // 10, 3))
    M.spirit = math.min(M.spirit + 0.03 / how, 1)
    pad.glow = 8 / how
    local c, at = COLORS[lane], M.place(lane)
    board.pop(at, WORDS[how], { color = c, size = if how == 1 then 30 else 24, secs = 0.6 })
    local bright = { c[1] * 6, c[2] * 6, c[3] * 6, 1 }
    fx:ring({ pos = at + UP * 0.05, from = 0.3, to = 0.9, width = 0.08, life = 0.3, color = bright })
    fx:burst({ kind = "sparks", pos = at + UP * 0.1, count = 26 // how, vel = UP * 3, spread = 1.6, size = 0.016,
        life = 0.5, gravity = 7, color = bright })
    if pucks[note] then
        pucks[note]:remove()
        pucks[note] = nil
    end
end
-- `playing`: keys count
function M.tick(dt, playing)
    for _, pad in pads do
        pad.glow = damp(pad.glow, 0.25, 9, dt)
    end
    local s = M.song
    if not s then return end
    if playing then
        for lane = 1, 4 do
            if input:pressed(`lane{lane}`) then press(lane) end
        end
    end
    for _, n in s:ahead(FAR / SPEED / s.spb) do
        pucks[n] = pucks[n] or world:spawn({ model = "puck", paint = { lit = `lit_{n.lane}` }, rt = false })
    end
    for n, e in pucks do
        local z = -s:secs(n.at) * SPEED
        if z > 2.2 then
            e:remove()
            pucks[n] = nil
            continue
        end
        e.pos = M.place(n.lane, z)
        -- Missed ones go out
        e.glow = if n.gone then 0.1 else clamp((z + FAR) / 3, 0, 1)
    end
    -- Everything around breathes with the beat
    local k = math.exp(-(s.beat % 1) * 3.5)
    for _, e in lamps do
        e.glow = 0.5 + 1.3 * k
    end
end
return M
