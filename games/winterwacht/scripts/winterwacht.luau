-- Winterwacht: am Feuer erwachen, dem Pfad folgen, das Schwert ziehen, den Frostwächter besiegen.
local camera = require("skald/camera")
local combat = require("skald/combat")
local story = require("skald/story")
local hud = require("hud")
local waechter = require("waechter")

local held, boss = world:find("held"), world:find("boss")
local schwert, altar, bann = world:find("schwert"), world:find("altar"), world:find("bann")
local F, B                      -- Kämpfer: Held und Wächter
local G = { mode = "start", stamina = 100, heals = 3, armed = false, lock = nil, combo = 0, prompt = nil }

-- ---------------------------------------------------------------- Stimmung
local function env_to(goal, secs)
    local from = {}
    for k in goal do from[k] = world.env[k] end
    go(function()
        tween(secs, function(q)
            for k, v in goal do
                local a = from[k]
                world.env[k] = if type(v) == "table" then { lerp(a[1], v[1], q), lerp(a[2], v[2], q), lerp(a[3], v[3], q) } else lerp(a, v, q)
            end
        end)
    end)
end
local function glow_to(e, v, secs) go(function() local a = e.glow; tween(secs, function(q) if e.alive then e.glow = lerp(a, v, q) end end) end) end
local function runen(v, secs)
    glow_to(bann, v, secs)
    for _, m in world:all("rune") do glow_to(m, v * 0.4, secs) end
end
local function feuer_farbe(tint, power)
    for i, s in world:all("schale") do
        go(function()
            wait(i * 0.12)
            local a = s.fire
            tween(0.35, function(q) s.fire = lerp(a, 0.4, q) end)
            s.fire_tint = tint
            fx:burst({ kind = "glut", pos = s.pos + UP * 1.4, count = 60, vel = UP * 3, spread = 1.6, size = 0.012, life = 1.6, color = { tint.x * 3, tint.y * 3, tint.z * 3, 1 } })
            tween(0.8, function(q) s.fire = lerp(0.4, power, q) end)
        end)
    end
end
function G.schnee_stoss(pos, n, kraft)
    fx:burst({ kind = "staub", pos = pos + UP * 0.1, count = n, area = v3(0.6, 0.05, 0.6), vel = UP * 1.6 * kraft, spread = 2.4 * kraft, size = 0.16, grow = 4, life = 1.5, gravity = 1.6, drag = 2.2, color = { 0.80, 0.88, 1.0, 0.34 } })
    fx:burst({ kind = "brocken", pos = pos + UP * 0.1, count = math.floor(n * 0.5), vel = UP * 3.4 * kraft, spread = 2.6 * kraft, size = 0.022, life = 1.4, gravity = 9.8, color = { 0.85, 0.92, 1.0, 1 } })
end
local schnee_stoss = G.schnee_stoss

-- ---------------------------------------------------------------- Bewaffnen und Eis brechen
local function bewaffnen()
    G.armed = true
    schwert:attach(held, "weapon")
    schwert.glow = 1.0
    held:base("kampf")
end
local function eis_weg()
    for _, e in world:all("bannEis") do e:remove() end
end
local function eis_bricht()
    audio:play("eis_bricht", { pos = boss.pos, vol = 1 })
    cam:shake(0.8)
    for _, e in world:all("bannEis") do
        fx:burst({ kind = "brocken", pos = e.pos + UP * 0.8, count = 46, area = v3(0.3, 0.7, 0.3), vel = UP * 2.2 + vector.normalize(flat(e.pos - boss.pos) + v3(0.01, 0, 0)) * 3.5, spread = 2.8, size = 0.045, life = 2.4, gravity = 9.8, color = { 0.45, 0.72, 1.0, 1 } })
    end
    eis_weg()
    schnee_stoss(boss.pos, 90, 1.3)
end
local function altar_unten()
    altar:collider(false)
    altar.pos = v3(0, -1.36, 0)
end
local function altar_versinkt()
    altar:collider(false)
    go(function()
        audio:play("eis_knirscht", { pos = altar.pos, vol = 0.9 })
        for i = 1, 14 do go(function() wait(i * 0.12); schnee_stoss(v3(rand(-1, 1), 0, rand(-1, 1)), 12, 0.5) end) end
        tween(1.9, function(q) altar.pos = v3(0, -0.02 - 1.34 * q, 0) end)
    end)
end

-- ---------------------------------------------------------------- Kampf beginnen
local function kampf_beginnt(schnell)
    G.mode = "kampf"
    store.checkpoint = "arena"
    held.solid, held.frozen = true, false
    F = combat.fighter(held, { hp = 100, poise = 16, poise_regen = 12, team = "held" })
    B = combat.fighter(boss, { hp = 900, poise = 95, poise_regen = 5, team = "frost" })
    G.F, G.B, G.lock = F, B, boss
    boss.solid = true
    waechter.start(boss, B, held, F, G)
    hud.boss("Frostwächter", "Hüter der Winterwacht")
    audio:play("boss_name", { vol = 0.8 })
    story.quest("boss", "Besiege den Frostwächter")
    play_music("musik_kampf1", 0.75, if schnell then 0.5 else 2)
end

local function schwert_ziehen()
    G.mode, G.prompt = "szene", nil
    story.finish("schwert")
    held.vel = v3()
    held:look(nil)
    -- weich an die richtige Stelle treten
    local p0, y0 = held.pos, held.yaw
    held.solid = false
    tween(0.5, function(q) held:teleport(v3(lerp(p0.x, 0, q), p0.y, lerp(p0.z, 0.80, q)), y0 + wrap(0 - y0) * q) end)
    play_music(nil, 0, 3)
    story.hook("greifen", function() held:play("ziehen", { fade = 0.35, hold = true }) end)
    story.hook("bricht", function()
        runen(3, 1.6)
        altar_versinkt()
        env_to({ sky = 0.6, fog = 0.014, aurora = 2.6 }, 4)
    end)
    story.hook("wacht_auf", function()
        play_music("musik_erwachen", 0.8, 0.5)
        boss:play("erwachen", { fade = 0.4 })
        held:base("kampf")
        held:stop(0.4)
        held:look(boss)
        held:teleport(v3(0, held.pos.y, 3.4), 0)
    end)
    story.play("erwachen")
    -- Nach dem Überspringen muss alles am richtigen Platz sein
    if not G.armed then bewaffnen() end
    eis_weg()
    altar_unten()
    boss:base("stand")
    boss:stop(0.3)
    boss.glow, bann.glow = 0.7, 3
    held:base("kampf")
    held:stop(0.2)
    held:look(boss)
    held:teleport(v3(0, held.pos.y, 3.4), 0)
    camera.yaw, camera.pitch, camera.smooth = 0, 10, nil
    camera.take_over(1.0)
    kampf_beginnt()
end

on("anim", function(ev)
    if ev.who == held then
        if ev.name == "greifen" then
            schwert.glow = 1.2; audio:play("ziehen", { vol = 0.9 })
            -- Bis die Klinge frei ist, folgt sie den Händen aus dem Stein
            local p0, h0 = schwert.pos, held:bone("hand_r")
            go(function() while not G.armed do schwert.pos = p0 + (held:bone("hand_r") - h0); wait(0) end end)
        elseif ev.name == "brechen" then
            bewaffnen()
            cam:shake(0.35)
            fx:burst({ kind = "funke", pos = v3(0, 1.2, 0), count = 70, vel = UP * 1.6, spread = 1.6, size = 0.004, life = 0.8, gravity = 5, color = { 0.8, 2.4, 6, 1 } })
        end
    elseif ev.who == boss then
        if ev.name == "augen" then glow_to(boss, 0.7, 0.8); audio:play("boss_atem", { pos = boss.pos, vol = 1 })
        elseif ev.name == "eisbruch" then eis_bricht()
        elseif ev.name == "aufstampfen" then audio:play("stampfer", { pos = boss.pos }); cam:shake(0.7); schnee_stoss(boss.pos, 70, 1.0)
        elseif ev.name == "schrei" then audio:play("bruellen", { pos = boss.pos, vol = 1 }); cam:shake(1.0); waechter.schrei(boss) end
    end
end)

-- ---------------------------------------------------------------- Anfang am Lagerfeuer
local function lager()
    G.mode = "titel"
    held:base("sitzen")
    held:teleport(v3(3.25, world:ground(3.25, 37.75), 37.75), 8)
    held.solid = false
    play_music("musik_ruhe", 0.6, 4)
    world.fade = 0
    go(function() wait_real(0.4); fade_to(1, 2.5) end)
    G.title = 0
    go(function()
        while G.mode == "titel" do
            camera.shot({ from = v3(5.9, -0.15, 39.6), to = v3(4.5, -0.45, 39.9), look = v3(2.9, -0.55, 36.2), look_to = v3(2.7, -0.35, 35.2), fov = 38, fov_to = 34, time = 16, aperture = 0.5, cut = false })
        end
    end)
    wait_for(function() return G.mode ~= "titel" end)
    camera.skip = true
    wait_real(0)
    wait_real(0)
    camera.skip = false
    G.mode = "szene"
    story.hook("aufstehen", function() held:base("stand"); held:play("aufstehen", { fade = 0.3 }) end)
    story.play("intro")
    held:base("stand")
    held.solid = true
    camera.yaw, camera.pitch, camera.smooth = 10, 10, nil
    camera.take_over(1.6)
    G.mode = "lager"
    story.quest("pfad", "Folge dem Pfad zu den Ruinen")
    wait_for(function() return held.pos.z < 27 end)
    story.say("Wanderer", "Kein Wind mehr. Als hielte der Wald den Atem an.")
    wait_for(function() return held.pos.z < 17.4 end)
    story.finish("pfad")
    if G.mode == "lager" then
        story.quest("schwert", "Zieh das Schwert aus dem Altar")
        audio:play("quest", { vol = 0.6 })
        story.say("Wanderer", "Die Winterwacht. So viele Klingen … und keine kam zurück.")
    end
end

function start()
    audio:loop("wind", "wind", 0.45, 2)
    audio:loop("lagerfeuer", "feuer", 0.9, 1, { pos = v3(3, world:ground(3, 36) + 0.3, 36), range = 14 })
    for i, s in world:all("schale") do audio:loop("schale" .. i, "feuer", 0.5, 1, { pos = s.pos + UP * 1.2, range = 9 }) end
    boss:base("knien")
    boss.glow = 0.12
    hud.init(G)
    if store.checkpoint == "arena" then
        bewaffnen()
        altar_unten()
        eis_weg()
        bann.glow = 3
        for _, m in world:all("rune") do m.glow = 1.1 end
        boss:base("stand")
        boss.glow = 0.7
        held:teleport(v3(0, world:ground(0, 7.5), 7.5), 0)
        camera.yaw, camera.pitch = 0, 10
        world.fade = 0
        cam:cut()
        go(function() fade_to(1, 1.2) end)
        kampf_beginnt(true)
        return
    end
    lager()
end

-- ---------------------------------------------------------------- Kampfregeln
local function sieg()
    G.mode, G.lock = "szene", nil
    waechter.stop()
    F:reset()
    held.vel = v3()
    story.finish("boss")
    hud.boss(nil)
    store.checkpoint = nil
    play_music(nil, 0, 1.5)
    audio:loop("sturm", "sturm", 0, 6)
    go(function() time.scale = 0.22; wait_real(1.6); tween_real(0.6, function(q) time.scale = lerp(0.22, 1, q) end) end)
    boss:play("tod", { fade = 0.12, hold = true })
    boss.solid = false
    audio:play("boss_schmerz", { pos = boss.pos, vol = 1, pitch = 0.7 })
    held:look(boss)
    local d = vector.normalize(flat(held.pos - boss.pos) + v3(0, 0, 0.001))
    go(function()
        wait(1.0)
        runen(0, 5)
        glow_to(boss, 0, 5)
        feuer_farbe(v3(1, 1, 1), 11)
        env_to({ snowfall = 0.15, wind = 0.5, fog = 0.007, sky = 1.5, horizon = { 0.62, 0.34, 0.20 }, zenith = { 0.05, 0.075, 0.16 }, sun_color = { 1.0, 0.70, 0.45 }, sun_strength = 2.6, aurora = 0.2, exposure = 1.25 }, 12)
        wait(4.4)
        audio:play("zerfall", { pos = boss.pos, vol = 1 })
        for i = 1, 24 do go(function() wait(i * 0.13); fx:burst({ kind = "glut", pos = boss.pos + UP * rand(0.3, 2.4), count = 14, area = v3(0.5, 0.4, 0.5), vel = UP * 1.1, spread = 0.7, size = 0.014, life = 3, wind = 1, color = { 0.8, 2.4, 5, 1 } }) end) end
        tween(4.2, function(q) boss.dissolve = q end)
        boss.visible = false
    end)
    go(function()
        wait_real(1.8)
        play_music("musik_ende", 0.8, 2)
        story.hook("abgang", function() held:base("stand"); held:stop(0.8) end)
        local side, m = v3(-d.z, 0, d.x), boss.pos
        story.letterbox(true)
        camera.shot({ from = m + d * 5.2 + side * 2.4 + UP * 1.0, to = m + d * 4.4 + side * 3.0 + UP * 1.5, look = m + UP * 1.3, look_to = m + UP * 1.0, fov = 40, fov_to = 34, time = 6.5, cut = true, aperture = 0.3, clear = true })
        story.play("sieg")
        store.gewonnen = true
        G.mode, G.end_t = "ende", 0
    end)
end

on("stagger", function(ev)
    if ev.f == F then
        F:action("taumeln", "treffer", { fade = 0.06 })
        held.yaw = yaw_to(held.pos, ev.by.e.pos)
    else waechter.taumeln() end
end)
on("damage", function(ev)
    audio:play(if ev.f == B then "treffer_eis" else "treffer_held", { pos = ev.pos, vol = 1, pitch = rand(0.92, 1.08) })
    if ev.f == B then
        fx:burst({ kind = "brocken", pos = ev.pos, count = 26, vel = ev.dir * 3 + UP * 1.6, spread = 2.4, size = 0.022, life = 1.0, gravity = 9.8, color = { 0.5, 0.78, 1.0, 1 } })
        fx:burst({ kind = "funke", pos = ev.pos, count = 34, vel = ev.dir * 4 + UP, spread = 3.4, size = 0.008, life = 0.4, gravity = 7, color = { 2.0, 4.0, 8.0, 1 } })
        if rand() < 0.35 then audio:play("boss_schmerz", { pos = ev.pos, vol = 0.7 }) end
    else
        fx:burst({ kind = "staub", pos = ev.pos, count = 16, vel = ev.dir * 2, spread = 1.2, size = 0.05, grow = 3, life = 0.6, color = { 0.45, 0.04, 0.03, 0.55 } })
        audio:play("held_schmerz", { pos = held.pos, vol = 0.8 })
        hud.hurt()
    end
end)
on("dodged", function(ev)
    if ev.f ~= F or (G.perfect_cd and G.perfect_cd > time.now) then return end
    -- Im letzten Moment ausgewichen: kurze Zeitlupe, der nächste Treffer sitzt härter
    G.perfect_cd = time.now + 1
    G.focus = 4
    audio:play("perfekt", { vol = 0.8 })
    hud.flash("Perfekt ausgewichen")
    G.stamina = math.min(100, G.stamina + 25)
    go(function() time.scale = 0.28; wait_real(0.42); tween_real(0.25, function(q) time.scale = lerp(0.28, 1, q) end) end)
end)
on("death", function(ev)
    if G.mode ~= "kampf" then return end
    if ev.f ~= F then sieg(); return end
    G.mode = "tot"
    held.vel = v3()
    held:play("tod", { fade = 0.1, hold = true })
    waechter.stop()
    play_music(nil, 0, 2)
    go(function()
        time.scale = 0.35; wait_real(1.2); time.scale = 1
        wait_real(1.0)
        G.dead_t = 0
        wait_real(2.6)
        fade_to(0, 1.0)
        world:load("winterwacht")
    end)
end)

-- Phase 2: Sturm zieht auf, die Feuer werden blau
local function phase2()
    G.phase = 2
    play_music("musik_kampf2", 0.8, 1.5)
    audio:loop("sturm", "sturm", 0.5, 3)
    feuer_farbe(v3(0.10, 0.45, 1.0), 15)
    env_to({ snowfall = 1.6, wind = 2.6, fog = 0.021, sky = 0.55, sun_strength = 1.7, aurora = 3.2 }, 3.5)
    runen(5, 2)
    glow_to(boss, 1.6, 2)
end

-- ---------------------------------------------------------------- Steuerung
local KETTE = {
    { clip = "hieb1", damage = 17, poise = 9, stop = 0.055, shake = 0.22, turn = 540 },
    { clip = "hieb2", damage = 18, poise = 9, stop = 0.055, shake = 0.22, turn = 540 },
    { clip = "hieb3", damage = 30, poise = 18, stop = 0.095, shake = 0.45, turn = 360 },
}
local SCHWER = { clip = "schwer", damage = 46, poise = 34, stop = 0.13, shake = 0.6, turn = 420, swing = "hieb_schwer" }
local function bezahlt(n)
    if G.stamina <= 1 then hud.tired(); return false end
    G.stamina -= n
    G.rest = 0.75
    return true
end
local function angriff(a)
    a = table.clone(a)
    if (G.focus or 0) > 0 then a.damage *= 1.6; a.poise *= 1.8; G.focus = 0 end
    F:attack(a)
end
local function heilen()
    G.heals -= 1
    F.state, F.free = "heilen", false
    held:play("heilen", { fade = 0.2 })
    go(function()
        wait(0.7)
        if F.state ~= "heilen" then return end
        audio:play("heilen", { vol = 0.8 })
        glow_to(schwert, 2.2, 0.2)
        fx:burst({ kind = "glut", pos = held.pos + UP, count = 50, area = v3(0.3, 0.6, 0.3), vel = UP * 0.8, spread = 0.4, size = 0.010, life = 1.4, color = { 4, 2.2, 0.6, 1 } })
        local n = 0
        while n < 48 and not F:dead() do local s = 90 * wait(0); F:heal(s); n += s end
        glow_to(schwert, 1, 0.6)
    end)
end
local function steuern(dt)
    local fwd = dir_of(camera.yaw)
    local right = v3(-fwd.z, 0, fwd.x)
    local m = fwd * input.y + right * input.x
    local len = math.min(vector.magnitude(m), 1)
    if len > 0.05 then m = vector.normalize(m) end
    G.rest = math.max(0, (G.rest or 0) - dt)
    if G.rest <= 0 then G.stamina = math.min(100, G.stamina + 34 * dt) end
    if G.focus then G.focus = math.max(0, G.focus - dt) end
    -- Tasten kurz merken, damit eine etwas zu frühe Eingabe zählt
    for _, k in { "attack", "heavy", "dodge", "heal" } do if input:pressed(k) then G.buffer, G.buffer_t = k, 0.32 end end
    G.buffer_t = (G.buffer_t or 0) - dt
    if G.buffer_t <= 0 then G.buffer = nil end
    if input:pressed("lock") then
        G.lock = if G.lock then nil elseif B and not B:dead() and dist(held.pos, boss.pos) < 26 then boss else nil
    end
    if F and F:ready() and G.buffer then
        local k = G.buffer
        G.buffer = nil
        if k == "dodge" and bezahlt(20) then
            held.yaw = if len > 0.05 then yaw_to(v3(), m) else held.yaw + 180
            G.combo = 0
            F:action("ausweichen", "ausweichen", { fade = 0.05, invuln = { 0.03, 0.42 }, speed = 1.05 })
            audio:play("ausweichen", { pos = held.pos, vol = 0.7 })
            schnee_stoss(held.pos, 12, 0.45)
            return
        elseif k == "attack" and bezahlt(13) then
            if G.combo_t and time.now - G.combo_t > 1.15 then G.combo = 0 end
            G.combo = G.combo % #KETTE + 1
            G.combo_t = time.now
            if len > 0.05 and not G.lock then held.yaw = yaw_to(v3(), m) end
            angriff(KETTE[G.combo])
            return
        elseif k == "heavy" and bezahlt(28) then
            G.combo = 0
            angriff(SCHWER)
            audio:play("held_laut", { pos = held.pos, vol = 0.6 })
            return
        elseif k == "heal" and G.heals > 0 and F.hp < F.max_hp then heilen() end
    end
    if F and not F:ready() and F.state ~= "heilen" then return end
    local sprint = input:down("sprint") and len > 0.3 and G.stamina > 2
    if sprint and F then G.stamina -= 13 * dt; G.rest = 0.3 end
    local v = if F and F.state == "heilen" then 1.3 elseif sprint then 5.9 elseif input:down("walk") then 1.6 else 3.7
    held.vel = m * v * len
    if len > 0.05 or G.lock then
        local yaw = if G.lock and not sprint then yaw_to(held.pos, G.lock.pos) else yaw_to(v3(), m)
        turn(held, yaw, 620, dt)
    end
end
on("clip:aufschlag", function(ev)
    if ev.f ~= F then waechter.aufschlag(); return end
    local _, tip = held:blade()
    schnee_stoss(v3(tip.x, world:ground(tip.x, tip.z), tip.z), 26, 0.7)
    fx:burst({ kind = "funke", pos = tip, count = 40, vel = UP * 2, spread = 3, size = 0.008, life = 0.5, gravity = 9, color = { 9, 4, 1, 1 } })
    audio:play("klirren", { pos = tip, vol = 0.6 })
end)
on("step", function(ev)
    if ev.who == boss then
        audio:play("boss_schritt", { pos = ev.pos, vol = 0.9, pitch = rand(0.9, 1.1) })
        cam:shake(0.10 * clamp(1.6 - dist(ev.pos, held.pos) / 9, 0, 1))
        schnee_stoss(ev.pos, 9, 0.45)
    else
        audio:play("schritt", { pos = ev.pos, vol = 0.30 + 0.2 * (ev.force or 0.5), pitch = rand(0.92, 1.08) })
        fx:burst({ kind = "staub", pos = ev.pos + UP * 0.04, count = 3, vel = UP * 0.4, spread = 0.35, size = 0.04, grow = 3, life = 0.6, color = { 0.85, 0.92, 1, 0.22 } })
    end
end)

-- ---------------------------------------------------------------- Jedes Bild
function tick(dt)
    local real = time.real_dt
    story.update(real)
    hud.update(real)
    if G.menu then
        if input:pressed("pause") or input:pressed("use") then G.menu = false; time.scale = 1 end
        if input:pressed("heavy") then world:quit() end
        return
    end
    if G.mode == "titel" then
        G.title = (G.title or 0) + real
        if G.title > 1.5 and (input:pressed("use") or input:pressed("attack") or input:pressed("skip") or input:pressed("dodge")) then
            audio:play("ui_auswahl", { vol = 0.6 })
            G.mode = "los"
        end
        return
    end
    if G.mode == "ende" then
        G.end_t += real
        if G.end_t > 9 and not G.over then G.over = true; go(function() fade_to(0, 1.6); store.gewonnen = nil; world:load("winterwacht") end) end
        return
    end
    if G.dead_t then G.dead_t += real end
    if G.mode ~= "lager" and G.mode ~= "kampf" then return end
    if input:pressed("pause") then G.menu = true; time.scale = 0; return end
    if F then F:update(dt, G.lock) end
    if B then B:update(dt, held) end
    steuern(dt)
    if G.mode == "kampf" then
        waechter.update(dt)
        -- Unsichtbare Grenze: der Bann hält beide im Kreis
        for _, e in { held, boss } do
            local r = vector.magnitude(flat(e.pos))
            if r > 12.4 then e:teleport(v3(e.pos.x * 12.4 / r, e.pos.y, e.pos.z * 12.4 / r), e.yaw) end
        end
        if not G.phase and B.hp < B.max_hp * 0.5 and waechter.can_rage() then waechter.wut(); phase2() end
    end
    G.prompt = nil
    if G.mode == "lager" and dist(held.pos, altar.pos) < 1.75 then
        G.prompt = "Schwert ziehen"
        if input:pressed("use") then go(schwert_ziehen); return end
    end
    camera.follow(held, G.lock, real)
end

function draw()
    hud.draw()
    story.draw()
end
