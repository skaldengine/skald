-- Zuschauen: Wer gefallen ist, sieht aus der Aufzeichnung noch einmal, wie es kam, danach den anderen zu. Am Ende einer
-- Partie sehen alle den letzten Treffer. Die Aufzeichnung zeigt die ganze Welt von damals, auf einem geteilten
-- Bildschirm also in jedem Bild: Dort gibt es nur den letzten Treffer, nicht den eigenen Tod.
-- Beim eigenen Tod fehlen alle, von denen er sonst nichts wüsste: Zu sehen sind nur der Schütze und die eigenen Leute.
-- `p.eyes` ist der Stand jedes Spielers hier: { busy, film, label, sub, who, close, last, death }
local shooter = require("skald/shooter")
local past = require("skald/shooter/past")
local aims = require("skald/match/aims")
-- `view`: "eyes", "shoulder" oder "off" für alle, sonst entscheidet jeder in den Einstellungen
local R = { keep = 10, secs = 4.2, wait = 1.3, on = true, final = true, view = nil }
local g_now
-- Was gerade läuft { d, who }, der letzte Treffer der Partie, und ob er noch gezeigt wird { t, phase, shown }
local reel, last, ending

local function eyes(p)
    p.eyes = p.eyes or {}
    return p.eyes
end
-- Einschalten: die letzten Sekunden behalten
function R.start(g, o)
    o = o or {}
    if reel then R.stop() end
    g.eyes, g_now = R, g
    reel, last, ending = nil, nil, nil
    for _, p in g.locals do
        p.eyes = nil
    end
    if o.film ~= false then tape:keep(R.keep) end
end
local function close_up(p, on)
    -- Wer inzwischen ging, hat keinen Platz mehr, sein Bild aber gibt es noch
    local e, seat = eyes(p), p.s.seat
    if e.last and e.last.alive then e.cam:hide(e.last, false) end
    e.last, e.cam = on, seat and seat.cam
    if on then e.cam:hide(on, true) end
end
local function others(g, p)
    local out = {}
    for _, q in g.players do
        if q ~= p and q.alive and q.e.alive and (p.team == "" or q.team == p.team) then table.insert(out, q) end
    end
    return out
end

local function view() return R.view or settings:get("display.death_cam") or "eyes" end
-- Wen das Opfer in seiner Wiederholung nicht sehen darf: Gegner, die anderswo waren. Sonst wüsste nachher seine ganze
-- Mannschaft, wo sie stehen
local function secret(g, d)
    local out, ids = {}, {}
    for _, q in g.players do
        if q == d.p or q == d.by or d.p.team ~= "" and q.team == d.p.team or not q.e.alive then continue end
        table.insert(out, q.e)
        ids[q.e.id] = true
    end
    return out, ids
end
-- Ein Treffer noch einmal, mit den Augen dessen, der geschossen hat, oder über seine Schulter. Am Ende langsamer
-- `secs` davon, der Treffer kommt 0,6 Sekunden vor dem Schluss. `o`: { eyes, hide, ids, slow }
local function film(d, who, secs, label, sub, o)
    -- Nicht weiter zurück, als hier bekannt war, wo die beiden standen
    secs = math.min(secs, d.t - d.unseen + 0.5)
    if secs < 1.4 then return false end
    local ago = time.now - d.t + secs - 0.6
    if ago > R.keep then return false end
    local slow = o.slow or 0.35
    local ok = pcall(function()
        tape:play({
            ago = ago, secs = secs, hide = o.hide,
            speed = { { 0, 1 }, { secs - 1.3, 1 }, { secs - 0.8, slow } },
        })
    end)
    if not ok then return false end
    past.hide = o.ids or {}
    reel = { d = d, who = who, eyes = o.eyes and not d.ride }
    for _, p in who do
        local e = eyes(p)
        close_up(p, nil)
        e.film, e.busy, e.label, e.sub, e.death = true, true, label, sub, nil
        p.s.seat.rest(true)
        p.s.seat.cam:cut()
    end
    return true
end
local function stop()
    if tape.time then tape:stop() end
    past.hide = {}
    for _, p in reel.who do
        local e = eyes(p)
        close_up(p, nil)
        e.film, e.label, e.sub = false, nil, nil
    end
    reel = nil
end
R.stop = stop
local function show_film()
    local d, ago = reel.d, tape.time
    local over = ago == nil
    for _, p in reel.who do
        local i = p.s.seat and p.s.seat.input
        over = over or not i or i:pressed("skip") or i:pressed("jump")
        if i and i:pressed("use") and not d.ride then
            reel.eyes, reel.eye, reel.look = not reel.eyes, nil, nil
            for _, q in reel.who do
                if q.s.seat then q.s.seat.cam:cut() end
            end
        end
    end
    if over then return stop() end
    -- Mit seinen Augen, solange bekannt ist, wohin er schaute
    local at, toward, zoom
    if reel.eyes then
        at, toward, zoom = aims.read(d.by, ago)
    end
    for _, p in reel.who do
        local e, see = eyes(p), if at and d.by.e.alive then d.by.e else nil
        if e.last ~= see then close_up(p, see) end
    end
    if at then
        for _, p in reel.who do
            local c = p.s.seat.cam
            c.pos, c.target, c.roll, c.fov = at, at + toward * 5, 0, 52 / zoom
        end
        return
    end
    local a, b = tape:pose(d.by.e, ago), tape:pose(d.p.e, ago)
    if not a or not b then return end
    local from, to = a.pos + v3(0, 1.62, 0), b.pos + v3(0, 1.15, 0)
    local way = to - from
    local dir = if vector.magnitude(way) > 0.5 then vector.normalize(way) else dir_of(a.yaw)
    local right = vector.normalize(vector.cross(dir, UP))
    -- Aus einem Fahrzeug heraus über dessen Dach, sonst über die Schulter
    if d.ride then from += UP * 0.9 end
    local eye = from - dir * (if d.ride then 5 else 1.5) + right * 0.42 + UP * 0.12
    local wall = world:ray(from, eye - from, vector.magnitude(eye - from) + 0.15)
    if wall then eye = from + vector.normalize(eye - from) * math.max(wall.dist - 0.15, 0.1) end
    reel.eye = if reel.eye then damp(reel.eye, eye, 14, time.real_dt) else eye
    reel.look = if reel.look then damp(reel.look, to, 16, time.real_dt) else to
    for _, p in reel.who do
        local c = p.s.seat.cam
        c.pos, c.target, c.roll = reel.eye, reel.look, 0
        c.fov = damp(c.fov, if vector.magnitude(way) > 18 then 30 else 44, 4, time.real_dt)
    end
end

-- Bei jemandem zusehen: durch seine Augen oder von hinten
local function follow(g, p)
    local e, seat = eyes(p), p.s.seat
    local c, i = seat.cam, seat.input
    local q, all = e.who, others(g, p)
    if not q or not q.alive or not q.e.alive then
        q = all[1]
        c:cut()
    end
    local step = (if i:pressed("attack") then 1 else 0) - (if i:pressed("heavy") then 1 else 0)
    if step ~= 0 and #all > 0 then
        q = all[((table.find(all, q) or 1) - 1 + step) % #all + 1]
        c:cut()
    end
    if e.who ~= q or e.told ~= q then
        -- Erst wenn der Server davon weiß, kommt hier an, was der andere sieht
        if g.ask and q then g.ask("watch", q.net) end
        e.told = q
    end
    e.who = q
    if not q then
        e.busy, e.label, e.sub = false, nil, nil
        return
    end
    if i:pressed("use") then
        e.close = not e.close
        c:cut()
    end
    e.busy, e.label, e.sub = true, q.name, `{ui:key("attack")} next   {ui:key("use")} view`
    local s = q.s
    local dir = s:aim()
    local eye = s:eye()
    if not e.close then
        local far = if s.ride then s.ride.d.view[1] else 2.6
        local back = eye - dir * far + s.e.right * 0.45 + UP * (if s.ride then s.ride.d.view[3] else 0.2)
        local h = world:ray(eye, back - eye, far + 0.3, s.ride and s.ride.e)
        if h then back = eye + vector.normalize(back - eye) * math.max(0.4, h.dist - 0.25) end
        eye = back
    end
    local see = if e.close then s.e else nil
    if e.last ~= see then close_up(p, see) end
    c.pos, c.target, c.roll, c.fov = eye, eye + dir * 5, 0, 52
end
function R.watch(g, p)
    g.eyes = R
    if g.me then eyes(g.me).who, eyes(g.me).busy = p, true end
end

local function one(g, p)
    local e = eyes(p)
    if not p.e.alive then return end
    if p.alive then
        if e.busy then
            close_up(p, nil)
            e.busy, e.film, e.label, e.sub, e.who = false, false, nil, nil, nil
            p.s.seat.rest(false)
        end
        e.death = nil
        return
    end
    local d = e.death
    -- Wer gleich zurückkommt, sieht es früher, kürzer und weniger verlangsamt, damit der Treffer noch drankommt
    local quick = p.back < 5
    if d and not d.shown and R.on and tape.on and d.by and time.now - d.t > (if quick then 0.8 else R.wait) then
        d.shown = true
        local how, secs = view(), math.min(R.secs, p.back - (if quick then 0.7 else 1.8))
        if #g.locals == 1 and how ~= "off" and g.cfg.death_cam and secs > 1.4 then
            local hide, ids = secret(g, d)
            local o = { eyes = how == "eyes", hide = hide, ids = ids, slow = if quick then 0.6 else nil }
            local keys = `{ui:key("use")} view   {ui:key("jump")} skip`
            if film(d, { p }, secs, d.by.name, if d.what == "" then keys else `{d.what}   {keys}`, o) then return end
        end
    end
    if (not d or d.shown or not R.on) and p.back > 30 then follow(g, p) end
end
function R.update(g, dt)
    if tape.on then aims.note(g.players) end
    -- Das Ende einer Partie unterbricht den eigenen Tod, der Anfang der nächsten den letzten Treffer
    if ending and g.s.phase ~= ending.phase then
        if reel and reel.d == last then stop() end
        ending, last = nil, nil
    end
    if ending and not ending.shown and time.now - ending.t > 1 then
        ending.shown = true
        local who = {}
        for _, p in g.locals do
            if p.s.seat then table.insert(who, p) end
        end
        -- Er soll fertig sein, bevor es weitergeht
        local secs = math.min(R.secs, g.s.clock - 2)
        if last and tape.on and #who > 0 and secs > 1.8 then
            if reel then stop() end
            film(last, who, secs, `Final kill: {last.by.name}`, last.what, {})
        end
    end
    if reel then return show_film() end
    for _, p in g.locals do
        if p.s.seat then one(g, p) end
    end
end
on("match:kill", function(ev)
    local g = g_now
    if not g then return end
    local by = ev.by and ev.by ~= ev.p and ev.by or nil
    local what = ""
    if ev.weapon and ev.weapon ~= "" then
        local ok, w = pcall(shooter.arms.load, ev.weapon)
        if not ok then
            ok, w = pcall(shooter.ability.load, ev.weapon)
        end
        what = if ok then w.title else ev.weapon
        if ev.dist and by then what ..= `, {math.floor(ev.dist)} m` end
    end
    local d = { t = time.now, by = by, p = ev.p, what = what, ride = by ~= nil and by.s.ride ~= nil }
    d.unseen = math.max(by and by.unseen or -1e9, ev.p.unseen or -1e9)
    if by and g.s.phase ~= "warmup" then last = d end
    for _, p in g.locals do
        if p == ev.p then eyes(p).death = table.clone(d) end
    end
end)
on("match:phase", function(ev)
    if not g_now or not R.final then return end
    if ev.phase == "over" then ending = { t = time.now, phase = "over" } end
end)

return R
