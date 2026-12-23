-- Wie eine Waffe klingt: nah und fern, unter freiem Himmel und unter einem Dach, was am Ohr vorbeigeht, abprallt
-- und auf den Boden fällt. Raum, Hindernisse und der Weg des Schalls kommen von der Engine.
-- `sky`: so weit nach oben reicht ein Dach, `ear`: so nah pfeift ein Schuss, `floor`: so weit hört man Hülsen, in m
local N = { sky = 14, ear = 2.6, floor = 14 }
-- Wie gern eine Oberfläche einen Schuss abweist, und worauf eine Hülse kaum klingt
local HARD = { stone = 0.5, brick = 0.3, metal = 0.9 }
local SOFT = { earth = 0.25, grass = 0.15, gravel = 0.4, leaves = 0.15, snow = 0.08, cloth = 0.15, water = 0.2 }

function N.play(s, name, o)
    if name == "" then return end
    o = o or {}
    if s.first then
        o.vol = (o.vol or 1) * 0.9
    end
    o.pos = o.pos or s:eye()
    audio:play(name, o)
end
-- Abstand zum nächsten Bild dieses Rechners
local function near(pos)
    local d = math.huge
    for n = 1, cam.views do
        d = math.min(d, vector.magnitude(cam:view(n).pos - pos))
    end
    return d
end
-- Ist ein Dach darüber? Höchstens zwei Strahlen je Sekunde und Schütze
local function roofed(s)
    local t = time.now
    if not s.asked_sky or t - s.asked_sky > 0.5 or t < s.asked_sky then
        s.asked_sky = t
        s.roofed = world:ray(s:eye(), UP, N.sky, s.ride and s.ride.e or nil) ~= nil
    end
    return s.roofed
end

-- Knall: von weit her geht der nahe in den fernen über, dahinter der Nachhall des Orts
function N.shot(s, w, from, at)
    local x = w.sound
    local t = 0
    if x.far ~= "" then t = clamp((near(from) - x.blend[1]) / (x.blend[2] - x.blend[1]), 0, 1) end
    local pitch = rand(0.97, 1.03)
    if t < 1 then N.play(s, x.fire, { pitch = pitch, pos = at, vol = math.cos(t * math.pi / 2) }) end
    if t > 0 then N.play(s, x.far, { pitch = pitch, pos = at, vol = math.sin(t * math.pi / 2) }) end
    if x.room ~= "" or x.tail ~= "" then
        N.play(s, if roofed(s) then x.room else x.tail, { pitch = pitch, pos = at })
    end
end
-- Ein Schuss, der dicht am Ohr vorbeigeht, ist vor seinem Knall da
function N.pass(s, w, ev)
    if w.sound.pass == "" or s.seat then return end
    for i = 1, math.min(#ev.dirs, 2) do
        local dir, hits = ev.dirs[i], ev.hits[i]
        local last = hits and hits[#hits]
        local way = if last then vector.magnitude(last.pos - ev.from) else w.range
        for n = 1, cam.views do
            local ear = cam:view(n).pos
            local along = vector.dot(ear - ev.from, dir)
            if along < 3 or along > way then continue end
            local p = ev.from + dir * along
            local off = vector.magnitude(p - ear) / N.ear
            if off < 1 then
                audio:play(w.sound.pass, { pos = p, vol = 1 - 0.7 * off, pitch = rand(0.9, 1.12) })
                return
            end
        end
    end
end
-- Abpraller: je flacher er auftrifft und je härter die Fläche, desto öfter. Was durchgeht, prallt nicht ab
function N.glance(h, dir, w)
    local k = HARD[h.surface]
    if w.sound.glance == "" or not k or h.zone or h.out then return end
    local flat = 1 + vector.dot(dir, h.normal)
    if rand(0, 1) < k * flat * flat then
        audio:play(w.sound.glance, { pos = h.pos + h.normal * 0.1, delay = 0.02, pitch = rand(0.88, 1.15) })
    end
end
-- Eine Hülse fällt aus `at`. Sie steigt erst noch gut zehn Zentimeter
function N.case(w, at)
    if w.sound.shell == "" or near(at) > N.floor then return end
    local h = world:ray(at, -UP, 5)
    if not h then return end
    audio:play(w.sound.shell, {
        pos = h.pos, delay = 0.16 + math.sqrt((h.dist + 0.13) * 2 / 9.8), pitch = rand(0.92, 1.08),
        vol = SOFT[audio:surface(h.entity or h.pos)] or 1,
    })
end

-- Geräusche unterwegs: `cues` beim Nachladen nach Anteil, `after` nach dem Schuss in Sekunden
function N.cues(s, w, l)
    local a = s.arms
    local t = if a.reload > 0 and a.whole > 0 then 1 - a.reload / a.whole else -1
    if t >= 0 then
        local last = if (l.cue or -1) > t then -1 else l.cue or -1
        for _, c in w.sound.cues do
            if c[1] > last and c[1] <= t then N.play(s, c[2], { vol = 0.8 }) end
        end
    end
    l.cue = t
    local since = a.since
    local last = if (l.shot or 0) > since then -1 else l.shot or 0
    for _, c in w.sound.after do
        if since < 5 and c[1] > last and c[1] <= since then N.play(s, c[2], { vol = 0.8 }) end
    end
    l.shot = since
end

return N
