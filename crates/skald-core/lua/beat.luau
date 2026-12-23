-- Alles im Takt: eine Uhr, die in Schlägen zählt, Noten aus Text, Töne genau zur Zeit und das Urteil über Tasten.
--   local beat = require("skald/beat")
--   local song = beat.new({ bpm = 108, notes = beat.read("1E5 . 2E5 . 3F5 . 4G5 .", 0.5) })
--   song:add(beat.read("C3 G2", 2), function(ev, delay) audio:play("bass", { delay = delay }) end)
--   local note, how = song:hit(2)                -- how: 1 genau, 2 gut, 3 knapp, nil = da war nichts
-- Meldet "beat" { n, bar, song }, "missed" { note, song } und "song_over" { song }. Läuft in Spielzeit.
local M = {}
local Song = {}
Song.__index = Song
local AHEAD = 0.12 -- so viele Sekunden vorher werden Töne bestellt, dann sitzen sie auf die Tausendstel
local TONES = { C = -9, D = -7, E = -5, F = -4, G = -2, A = 0, B = 2 }
local KEYS = { bpm = 120, beats = 4, lead = 4, tail = 4, late = 0 }

-- Halbtöne über A4: "C5" ist 3, "F#4" ist -3, "Bb3" ist -11
local function height(name)
    local tone, sign, octave = name:match("^([A-G])([#b]?)(%d)$")
    if not tone then error(`'{name}' is not a note, write it like C4, F#4 or Bb3`, 3) end
    return TONES[tone] + (if sign == "#" then 1 elseif sign == "b" then -1 else 0) + (tonumber(octave) - 4) * 12
end
-- `pitch` für audio:play, wenn die Aufnahme den Ton `base` hat
function M.pitch(name, base) return 2 ^ ((height(name) - height(base or "A4")) / 12) end
-- Text zu Ereignissen { at, word, lanes }: jedes Wort dauert `step` Schläge, ein Punkt ist eine Pause.
-- Ziffern am Anfang sind Bahnen: "14C5" liegt auf 1 und 4. Striche und Zeilen trennen nur für das Auge
function M.read(text, step)
    local out, at = {}, 0
    for w in text:gmatch("%S+") do
        if w == "|" then continue end
        if w ~= "." then
            local digits, word = w:match("^(%d*)(.*)$")
            local lanes = {}
            for d in digits:gmatch("%d") do
                table.insert(lanes, tonumber(d))
            end
            table.insert(out, { at = at, word = word, lanes = lanes })
        end
        at += step or 1
    end
    return out, at
end

function M.new(o)
    for k in o do
        if KEYS[k] ~= nil or k == "notes" or k == "windows" or k == "length" then continue end
        error(`beat.new has no key '{k}'. Keys: bpm, beats, notes, length, lead, tail, windows, late`, 2)
    end
    local s = setmetatable({ o = setmetatable(table.clone(o), { __index = KEYS }), notes = {}, tracks = {} }, Song)
    s.windows = o.windows or { 0.05, 0.1, 0.15 }
    -- Was auf mehreren Bahnen liegt, wird je Bahn beurteilt
    local last = 0
    for _, ev in o.notes or {} do
        for _, lane in ev.lanes do
            table.insert(s.notes, { at = ev.at, lane = lane, word = ev.word })
        end
        last = math.max(last, ev.at)
    end
    table.sort(s.notes, function(a, b) return if a.at == b.at then a.lane < b.lane else a.at < b.at end)
    -- Schläge bis zum Ende. Ohne Noten und ohne Länge schlägt die Uhr, bis man sie anhält
    s.length = o.length or (if #s.notes > 0 then last + s.o.tail else math.huge)
    s.spb = 60 / s.o.bpm
    s:start()
    s.off = on_tick(function(dt) s:step(dt) end, -40)
    return s
end
-- Von vorn, mit `lead` Schlägen Vorlauf
function Song:start()
    self.beat, self.first, self.over, self.stopped = -self.o.lead, 1, false, false
    self.last = -self.o.lead - 1
    for _, n in self.notes do
        n.hit, n.gone = nil, nil
    end
    for _, t in self.tracks do
        t.i, t.round = 1, 0
    end
end
function Song:stop() self.stopped = true end
-- Endgültig: danach läuft nichts mehr mit
function Song:close()
    self:stop()
    self.off()
end
-- f(ev, delay) für jedes Ereignis, kurz bevor es dran ist. `every`: nach so vielen Schlägen wieder von vorn
function Song:add(events, f, every)
    -- Bei 0 finge er in jedem Bild endlos von vorn an
    if every and every <= 0 then error("song:add: every has to be more than 0 beats, or left out", 2) end
    table.insert(self.tracks, { events = events, f = f, every = every, i = 1, round = 0 })
end
-- Sekunden, bis dieser Schlag kommt, danach negativ. `late` gleicht aus, dass man den Ton später hört
function Song:secs(at) return (at - self.beat) * self.spb + self.o.late end

local function order(s, t)
    while #t.events > 0 do
        local ev = t.events[t.i]
        if not ev then
            if not t.every then return end
            t.i, t.round = 1, t.round + 1
            continue
        end
        local at = ev.at + t.round * (t.every or 0)
        local delay = (at - s.beat) * s.spb
        if delay > AHEAD or at >= s.length then return end
        t.i += 1
        t.f(ev, math.max(delay, 0))
    end
end
function Song:step(dt)
    if self.stopped or self.over then return end
    self.beat += dt / self.spb
    for _, t in self.tracks do
        order(self, t)
    end
    local n = math.floor(self.beat + 1e-6)
    if n > self.last then
        self.last = n
        emit("beat", { n = n, bar = n % self.o.beats == 0, song = self })
    end
    local most = self.windows[#self.windows]
    while self.notes[self.first] do
        local note = self.notes[self.first]
        if self:secs(note.at) > -most then break end
        self.first += 1
        note.gone = true
        if not note.hit then emit("missed", { note = note, song = self }) end
    end
    if self.beat >= self.length then
        self.over = true
        emit("song_over", { song = self })
    end
end
-- Taste auf dieser Bahn: die früheste offene Note, wenn sie nah genug ist. Dazu, wie gut es war, und Sekunden daneben
function Song:hit(lane)
    local most = self.windows[#self.windows]
    for i = self.first, #self.notes do
        local n = self.notes[i]
        local off = self:secs(n.at)
        if off > most then return nil end
        if n.lane ~= lane or n.hit or off < -most then continue end
        for k, w in self.windows do
            if math.abs(off) <= w then
                n.hit = k
                return n, k, -off
            end
        end
    end
    return nil
end
-- Offene Noten der nächsten `beats` Schläge, zum Zeichnen
function Song:ahead(beats)
    local out = {}
    for i = self.first, #self.notes do
        local n = self.notes[i]
        if n.at > self.beat + beats then break end
        if not n.hit then table.insert(out, n) end
    end
    return out
end

return M
