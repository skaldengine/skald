-- Eine Waffe in der Hand: Magazin, Streuung, Rückstoß, Nachladen. Der Zustand ist eine flache Tabelle aus Zahlen und
-- ändert sich nur in `step`. Zufall kommt aus der Nummer des Schusses, also rechnen Server und Schütze dasselbe.
local desc = require("skald/arms/desc")
local kick = require("skald/arms/kick")
local G = {}

local luck = kick.luck
G.luck = luck

-- names: Waffen in der Hand, seed: eigene Nummer für den Zufall
function G.hold(names, seed)
    local a = {
        list = table.clone(names), at = 1, mags = {}, stock = {}, seed = seed or 1, shots = 0, wait = 0, equip = 0,
        reload = 0, whole = 0, loaded = false, since = 9, held = false, left = 0, aim = 0, want = 0,
    }
    kick.rest(a)
    for i, n in names do
        local w = desc.load(n)
        a.mags[i], a.stock[i] = w.magazine, w.reserve
    end
    if names[1] then a.equip = desc.load(names[1]).equip end
    return a
end
function G.now(a) return a.list[a.at] and desc.load(a.list[a.at]) end

-- Eine Waffe dazu. Gleiche geben nur Munition
function G.give(a, name)
    local w = desc.load(name)
    local i = table.find(a.list, name)
    if i then
        if w.reserve >= 0 then a.stock[i] = math.min(a.stock[i] + w.magazine, w.reserve * 2) end
        return i
    end
    table.insert(a.list, name)
    i = #a.list
    a.mags[i], a.stock[i] = w.magazine, w.reserve
    return i
end
function G.drop(a, name)
    local i = table.find(a.list, name)
    if not i then return end
    for _, t in { a.list, a.mags, a.stock } do
        table.remove(t, i)
    end
    if a.at >= i then a.at = math.max(1, a.at - 1) end
    a.reload, a.left = 0, 0
    local w = G.now(a)
    a.equip = if w then w.equip else 0
end
-- Alles voll, nichts läuft mehr
function G.fill(a)
    for i, n in a.list do
        local w = desc.load(n)
        a.mags[i], a.stock[i] = w.magazine, w.reserve
    end
    a.reload, a.left, a.aim, a.wait, a.since = 0, 0, 0, 0, 9
    kick.rest(a)
end

-- Streuung gerade jetzt in Grad. b = { speed, grounded, crouch, runs } wie bei `step`
function G.spread(a, b)
    local w = G.now(a)
    return if w then kick.spread(a, w, b or a.body or {}) else 0
end

local function rest(a) return if a.stock[a.at] < 0 then 1e9 else a.stock[a.at] end

local function start_reload(a, w, out)
    if a.reload > 0 or w.magazine <= 0 or a.mags[a.at] >= w.magazine or rest(a) <= 0 then return end
    a.whole = if a.mags[a.at] <= 0 and not w.reload.each then w.reload.empty else w.reload.secs
    a.reload, a.loaded, a.left = a.whole, false, 0
    table.insert(out, { kind = "reload", secs = a.whole })
end
-- Was in das Magazin passt, kommt aus dem Vorrat
local function load(a, w)
    local n = math.min(if w.reload.each then 1 else w.magazine - a.mags[a.at], rest(a))
    a.mags[a.at] += n
    if a.stock[a.at] >= 0 then a.stock[a.at] -= n end
end
local function reloading(a, w, c, dt, out)
    if a.reload <= 0 then return end
    a.reload = math.max(0, a.reload - dt)
    local done = 1 - a.reload / a.whole
    if not a.loaded and done >= (if w.reload.each then 1 else w.reload.at) - 1e-6 then
        a.loaded = true
        load(a, w)
        table.insert(out, { kind = "loaded", mag = a.mags[a.at] })
    end
    if a.reload > 0 then return end
    if w.reload.each and a.mags[a.at] < w.magazine and rest(a) > 0 and not c.fire then
        a.reload, a.whole, a.loaded = w.reload.secs, w.reload.secs, false
    end
end
local function switch(a, c, out)
    local to = c.slot and c.slot > 0 and c.slot
    if not to then return end
    -- Mehrere auf derselben Taste folgen aufeinander
    local n, pick = #a.list, nil
    for k = 1, n do
        local i = (a.at - 1 + k) % n + 1
        if desc.load(a.list[i]).slot == to then
            pick = i
            break
        end
    end
    if not pick or pick == a.at then return end
    a.at, a.equip = pick, desc.load(a.list[pick]).equip
    a.reload, a.left, a.bloom, a.n, a.aim, a.wait = 0, 0, 0, 0, 0, 0
    table.insert(out, { kind = "equip", weapon = a.list[pick] })
end

local function ahead(yaw, pitch)
    local y, p = math.rad(yaw), math.rad(pitch)
    return v3(-math.sin(y) * math.cos(p), math.sin(p), -math.cos(y) * math.cos(p))
end
-- Richtungen eines Schusses um die Blickachse
local function rays(a, w, yaw, pitch, cone)
    local y, mid = math.rad(yaw), ahead(yaw, pitch)
    local right = v3(math.cos(y), 0, -math.sin(y))
    local up = vector.cross(right, mid)
    local out, r = {}, math.tan(math.rad(cone))
    for k = 1, w.pellets do
        local x, z
        local fixed = w.spread.pattern[(k - 1) % math.max(#w.spread.pattern, 1) + 1]
        if fixed then
            x, z = fixed[1], fixed[2]
        else
            -- Mitte öfter als der Rand
            local d, t = luck(a.seed, a.shots, k * 2) ^ 0.7, luck(a.seed, a.shots, k * 2 + 1) * math.pi * 2
            x, z = d * math.cos(t), d * math.sin(t)
        end
        out[k] = vector.normalize(mid + right * (x * r) + up * (z * r))
    end
    return out
end
G.rays = rays
local function fire(a, w, c, b, out)
    a.shots += 1
    kick.whole(a)
    local cone = G.spread(a, b)
    table.insert(out, {
        kind = "fire",
        n = a.shots,
        dirs = rays(a, w, c.yaw + a.rx, c.pitch + a.ry, cone),
        ahead = ahead(c.yaw + a.rx, c.pitch + a.ry),
        spread = cone,
    })
    if w.magazine > 0 then a.mags[a.at] = math.max(0, a.mags[a.at] - w.cost) end
    kick.shot(a, w, b)
    a.wait += 60 / w.rate
    a.since = 0
end

-- Einen Schritt weiter. c: Befehl, b: { speed, grounded, crouch, runs, busy }. Gibt zurück, was geschah
function G.step(a, c, dt, b)
    local out = {}
    a.body = b
    switch(a, c, out)
    local w = G.now(a)
    if not w then return out end
    a.equip = math.max(0, a.equip - dt)
    a.wait = math.max(if c.fire then -dt else 0, a.wait - dt)
    a.since += dt
    reloading(a, w, c, dt, out)
    local ready = a.equip <= 0 and not b.busy
    local aims = c.aim and ready and a.reload <= 0
    a.aim = clamp(a.aim + (if aims then dt else -dt) / math.max(w.aim.secs, 0.01), 0, 1)
    kick.body(a, w, b, dt)
    kick.settle(a, w, c.pull, dt)
    local fresh = c.fire and not a.held
    a.held = c.fire or false
    -- Ein wenig zu früh gedrückt zählt auch
    if fresh and a.wait <= 0.09 and a.left <= 0 then a.left = if w.mode == "burst" then w.burst else 1 end
    local wants = if w.mode == "auto" then c.fire else a.left > 0
    if not ready or w.kind == "none" then
        a.left = 0
        return out
    end
    if c.reload then start_reload(a, w, out) end
    if wants and a.reload > 0 and w.reload.each and a.mags[a.at] > 0 then a.reload = 0 end
    if not wants or a.reload > 0 then return out end
    if w.magazine > 0 and a.mags[a.at] < w.cost then
        a.left = 0
        if fresh then table.insert(out, { kind = "empty" }) end
        if w.reload.auto then start_reload(a, w, out) end
        return out
    end
    -- Bei hoher Feuerrate auch zwei in einem Bild
    while a.wait <= 0 and (w.magazine <= 0 or a.mags[a.at] >= w.cost) do
        fire(a, w, c, b, out)
        a.left -= 1
        if w.mode ~= "auto" and a.left <= 0 then
            a.left = 0
            break
        end
    end
    if w.magazine > 0 and a.mags[a.at] < w.cost and w.reload.auto and w.mode ~= "auto" then
        start_reload(a, w, out)
    end
    return out
end

-- Anteil des Schadens auf diese Entfernung
function G.fall(w, d)
    local f = w.falloff
    if #f == 0 or d <= f[1][1] then return if #f > 0 then f[1][2] else 1 end
    for i = 2, #f do
        if d <= f[i][1] then
            return lerp(f[i - 1][2], f[i][2], (d - f[i - 1][1]) / (f[i][1] - f[i - 1][1]))
        end
    end
    return f[#f][2]
end
-- Schaden eines Treffers und wie viel davon die Rüstung nimmt
function G.damage(w, d, zone, armour, left)
    local n = w.damage * G.fall(w, d) * (w.zones[zone or "body"] or 1) * (left or 1)
    local a = math.min(armour or 0, n * (1 - w.armour))
    return n - a, a
end
-- Sekunden vom ersten bis zum letzten nötigen Schuss, wenn der Anteil `share` trifft. inf = nie
function G.kill_time(w, d, o)
    o = o or {}
    local hp, armour, share = o.hp or 100, o.armour or 0, clamp(o.share or 1, 0.01, 1)
    local hits = 0
    while hp > 0 and hits < 500 do
        local n = if w.kind == "shot" and w.shot.blast then w.shot.blast.damage else nil
        for _ = 1, w.pellets do
            local h, a
            if n then
                h, a = n, 0
            else
                h, a = G.damage(w, d, o.zone, armour)
            end
            hp -= h
            armour -= a
        end
        hits += 1
    end
    if hits >= 500 or d > (if w.kind == "blade" then w.blade.reach else w.range) then return math.huge end
    local shots = math.ceil(hits / share)
    local t = (shots - 1) * 60 / w.rate
    if w.magazine > 0 then
        local per = w.reload.empty * (if w.reload.each then w.magazine else 1)
        t += (math.ceil(shots * w.cost / w.magazine) - 1) * per
    end
    return t, hits
end

return G
