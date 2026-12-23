-- Wie ein Schütze von außen aussieht: Waffe in der Hand, Haltungen des Oberkörpers, Mündung, Einschläge, Fallen.
-- Ohne Bild (`shooter.quiet`) entfällt alles davon, das Spiel ist dasselbe.
local arms = require("skald/arms")
local impact = require("skald/shooter/impact")
local V = { impact = impact, seen = {} }
local shooter

function V.setup(m) shooter = m end

-- Hat die Figur diese Animation? Gemerkt je Modell
local known = {}
local function has(e, clip)
    local k = known[e.model]
    if not k then
        k = {}
        known[e.model] = k
    end
    if k[clip] == nil then k[clip] = (pcall(function() return e:events(clip) end)) end
    return k[clip]
end
local function sound(s, name, o)
    if name == "" then return end
    o = o or {}
    if s == shooter.player and s.first then
        o.vol = (o.vol or 1) * 0.9
    end
    o.pos = o.pos or s:eye()
    audio:play(name, o)
end

-- Waffe in die Hand -------------------------------------------------------
local function arm(s)
    local l, w = s.look, arms.now(s.arms)
    if l.gun then l.gun:remove() end
    l.gun, l.name, l.w = nil, w and w.name, w
    if not w or w.hold.model == "" then return end
    local h = w.hold
    l.gun = world:spawn({ model = h.model, scale = h.scale, pos = s.e.pos })
    l.gun:attach(s.e, "hand", v3(table.unpack(h.pos)), v3(table.unpack(h.rot)))
    l.gun.unseen = s.e.unseen
    s.e:grip(if h.left then v3(table.unpack(h.left)) else nil)
end
function V.new(s)
    s.look = { up = 0, back = 0, lay = {} }
    arm(s)
end
function V.remove(s)
    if s.look and s.look.gun then s.look.gun:remove() end
    s.look = nil
end
function V.changed(s)
    if s.look then arm(s) end
end
-- Mündung in der Welt. In der Ich-Ansicht dort, wo man sie sieht
function V.muzzle(s)
    if s.hands and s.hands.gun then return s.hands:muzzle() end
    local l = s.look
    if l and l.gun then return l.gun:spot(v3(table.unpack(l.w.hold.muzzle))) end
    return s:eye() + s:aim() * 0.5
end

-- Geräusche unterwegs: `cues` beim Nachladen nach Anteil, `after` nach dem Schuss in Sekunden
local function cues(s, w, l)
    local a = s.arms
    local t = if a.reload > 0 and a.whole > 0 then 1 - a.reload / a.whole else -1
    if t >= 0 then
        local last = if (l.cue or -1) > t then -1 else l.cue or -1
        for _, c in w.sound.cues do
            if c[1] > last and c[1] <= t then sound(s, c[2], { vol = 0.8 }) end
        end
    end
    l.cue = t
    local since = a.since
    local last = if (l.shot or 0) > since then -1 else l.shot or 0
    for _, c in w.sound.after do
        if since < 5 and c[1] > last and c[1] <= since then sound(s, c[2], { vol = 0.8 }) end
    end
    l.shot = since
end

-- Oberkörper: halten, zielen, neigen --------------------------------------
local function lay(s, slot, clip, weight, o)
    local l = s.look.lay
    local had = l[slot]
    if not clip or not has(s.e, clip) then
        if had then s.e:overlay(slot, nil, { fade = 0.12 }) end
        l[slot] = nil
        return
    end
    -- Nur neu anlegen, wenn sich etwas geändert hat
    if had and had.clip == clip and math.abs(had.weight - weight) < 0.02 then return end
    s.e:overlay(slot, clip, { fade = if had and had.clip == clip then 0.03 else (o or 0.14), weight = weight })
    l[slot] = { clip = clip, weight = weight }
end
local function pose(s, dt)
    local a, w, l = s.arms, s.look.w, s.look
    -- Geduckt: `low` in den Bewegungen der Figur, falls es dort steht
    local low = if s.s.duck > 0.4 then 1 else 0
    if l.low ~= low and not l.stiff then
        l.low = low
        l.stiff = not pcall(function() s.e:param("low", low) end)
    end
    if not w then return end
    local p = w.hold.pose
    local up = a.aim > 0.05 or a.since < 1.1 or (s.command and s.alert)
    if s.s.runs then up = a.since < 0.35 end
    l.up = clamp(l.up + (if up then dt / 0.16 else -dt / 0.3), 0, 1)
    if a.reload > 0 and has(s.e, `{p}_reload`) then
        if not l.loads then
            l.loads = true
            s.e:grip(nil)
            s.e:overlay("act", `{p}_reload`, { fade = 0.15 })
        end
    elseif l.loads then
        l.loads = false
        s.e:overlay("act", nil, { fade = 0.15 })
        if w.hold.left then s.e:grip(v3(table.unpack(w.hold.left))) end
    end
    lay(s, "gun", if l.up > 0.5 then `{p}_aim` else `{p}_hold`, 1)
    local tilt = s.s.pitch / 60
    local k = clamp(math.abs(tilt), 0, 1) * l.up
    lay(s, "tilt", if k < 0.03 then nil elseif tilt > 0 then `{p}_up` else `{p}_down`, k, 0.05)
end

function V.tick(s, dt)
    impact.last = impact.last or -1
    if impact.last ~= time.now then
        impact.last = time.now
        impact.step(dt)
    end
    local l = s.look
    if not l then return end
    local w = arms.now(s.arms)
    if (w and w.name) ~= l.name then arm(s) end
    if s:dead() then return end
    pose(s, dt)
    if l.w then cues(s, l.w, l) end
    if l.gun then
        -- Rückstoß schiebt die Waffe in der Hand
        l.back = l.back * math.exp(-16 * dt)
        local h = l.w.hold
        local p = v3(table.unpack(h.pos))
        if l.back > 0.001 or l.moved then
            l.gun:attach(s.e, "hand", p - v3(l.back, 0, 0), v3(table.unpack(h.rot)))
            l.moved = l.back > 0.001
        end
    end
end

-- Ereignisse --------------------------------------------------------------
local shots = 0
local function tracers(s, w, ev, at)
    shots += 1
    if w.flash.tracer <= 0 or shots % w.flash.tracer ~= 0 then return end
    for i, dir in ev.dirs do
        local hits = ev.hits[i]
        local last = hits and hits[#hits]
        local to = if last then last.pos else ev.from + dir * math.min(w.range, 120)
        if dist(at, to) > 3 then
            local thin = #ev.dirs > 1
            fx:tracer({ from = at, to = to, width = if thin then 0.006 else 0.011, len = if thin then 2 else 5 })
        end
    end
end
function V.fire(s, ev)
    if shooter.quiet then return end
    local w = ev.weapon
    local mine = s == shooter.player and s.first
    if s.look then s.look.back = 0.035 * clamp(w.damage * w.pellets / 25, 0.6, 2.4) end
    if s.hands then s.hands:kick(w, ev) end
    if w.kind == "blade" then
        local clips = w.blade.clips
        if #clips > 0 and s.look then
            s.look.cut = (s.look.cut or 0) % #clips + 1
            s.e:overlay("act", clips[s.look.cut], { fade = 0.05 })
        end
        sound(s, w.sound.fire, { pitch = rand(0.95, 1.05) })
        return
    end
    local at = V.muzzle(s)
    local dir = ev.dirs[1]
    impact.flash(at, dir, w.flash, mine)
    local right = vector.normalize(vector.cross(dir, UP))
    local h = w.hold.eject
    if h and s.look and s.look.gun and not mine then
        impact.shell(s.look.gun:spot(v3(table.unpack(h))), right, w.flash)
    elseif mine and s.hands then
        impact.shell(s.hands:port(), right, w.flash)
    end
    tracers(s, w, ev, at)
    local far = dist(cam.pos, ev.from)
    local name = if far > 45 and w.sound.far ~= "" then w.sound.far else w.sound.fire
    sound(s, name, { pitch = rand(0.97, 1.03), pos = at })
    -- Bei Schrot reicht es, wenn man ein paar davon hört
    for i, hits in ev.hits do
        for _, x in hits do
            impact.hit(x, ev.dirs[i], clamp(w.damage / 30, 0.4, 2))
            if i <= 3 then impact.sound(x, ev.dirs[i], w) end
        end
    end
    V.note(s, ev, at)
end
-- Für die Aufzeichnung merken, was man von einem Schuss sah
function V.note(s, ev, at)
    if not tape.on then return end
    local ends = {}
    for i, dir in ev.dirs do
        local hits = ev.hits[i]
        local h = hits and hits[#hits]
        local p = if h then h.pos else ev.from + dir * 60
        ends[i] = { p.x, p.y, p.z, if h then h.surface else "" }
    end
    tape:note("fire", { at = { at.x, at.y, at.z }, to = ends, size = ev.weapon.flash.size })
end
on("tape", function(n)
    if n.name ~= "fire" then return end
    tape:into(function()
        local d = n.data
        local at = v3(d.at[1], d.at[2], d.at[3])
        for _, p in d.to do
            local to = v3(p[1], p[2], p[3])
            local way = to - at
            if vector.magnitude(way) < 0.2 then continue end
            local dir = vector.normalize(way)
            fx:tracer({ from = at, to = to })
            local look = impact.look[p[4]]
            if look then
                fx:burst({
                    kind = "staub", pos = to, count = 5, vel = -dir, spread = 0.8, size = 0.05, grow = 5, life = 0.7,
                    color = look.dust, drag = 3,
                })
            end
            fx:burst({
                kind = "flamme", pos = at, count = math.ceil(4 * d.size), vel = dir * 3.5, spread = 0.7, size = 0.05,
                grow = 0.4, life = 0.05, color = { 14, 8, 3.4, 1 },
            })
        end
    end)
end)

function V.event(s, ev)
    if shooter.quiet then return end
    local w = ev.weapon
    if ev.kind == "reload" then
        sound(s, w.sound.reload)
        if s.hands then s.hands:reload(ev.secs) end
    elseif ev.kind == "equip" then
        sound(s, w.sound.equip)
        if s.hands then s.hands:draw() end
        if s.look then arm(s) end
    elseif ev.kind == "empty" then
        sound(s, w.sound.empty)
    end
end
function V.land(s, w, dir, h)
    if not shooter.quiet then impact.hit(h, dir, 1) end
end
function V.bounce(x, h, speed)
    if shooter.quiet then return end
    audio:hit("grenade", h.surface, clamp(speed / 8, 0.1, 1), { pos = x.pos })
end
function V.blast(pos, b)
    if shooter.quiet then return end
    impact.blast(pos, b)
    if tape.on then tape:note("blast", { at = { pos.x, pos.y, pos.z }, radius = b.radius }) end
end
function V.slash(s, w, hit, wall)
    if shooter.quiet then return end
    if hit then
        sound(s, w.sound.hit, { pitch = rand(0.94, 1.06) })
    elseif wall then
        impact.hit(wall, wall.dir, 0.6)
        audio:hit("blade", wall.surface, 0.5, { pos = wall.pos })
    end
    if s.hands then s.hands:struck(hit or wall ~= nil) end
end

-- Fallen und wiederkommen --------------------------------------------------
V.falls = { "die", "death", "sterben" }
function V.fallen(s, dir, o)
    local e, l = s.e, s.look
    e.solid, e.hurtable = false, false
    if not l then return end
    for _, slot in { "gun", "tilt", "act" } do
        e:overlay(slot, nil, { fade = 0.1 })
        l[slot] = nil
    end
    l.loads = false
    e:grip(nil)
    for _, c in V.falls do
        if has(e, c) then
            e:play(c, { fade = 0.08, hold = true })
            break
        end
    end
    -- Die Waffe fällt aus der Hand
    if l.gun then
        l.gun:detach()
        l.gun:remove()
        l.gun = nil
        l.name = nil
    end
end
function V.risen(s)
    if not s.look then return end
    s.look.up, s.look.back = 0, 0
    arm(s)
    if s.hands then s.hands:draw() end
end

return V
