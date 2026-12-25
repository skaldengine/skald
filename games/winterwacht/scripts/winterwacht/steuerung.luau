-- Winterwacht, Steuerung des Helden: laufen, Kette, schwerer Hieb, ausweichen, heilen, Ausdauer.
local G = require("winterwacht/stand")
local camera = require("skald/camera")
local hud = require("hud")
local held, boss, schwert = G.held, G.boss, G.schwert
local S = require("winterwacht/stimmung")

local KETTE = {
    { clip = "hieb1", damage = 17, poise = 9, stop = 0.055, shake = 0.22, turn = 540 },
    { clip = "hieb2", damage = 18, poise = 9, stop = 0.055, shake = 0.22, turn = 540 },
    { clip = "hieb3", damage = 30, poise = 18, stop = 0.095, shake = 0.45, turn = 360 },
}

local SCHWER = { clip = "schwer", damage = 46, poise = 34, stop = 0.13, shake = 0.6, turn = 420, swing = "hieb_schwer" }

local function bezahlt(n)
    if G.stamina <= 1 then
        hud.tired()
        return false
    end
    G.stamina -= n
    G.rest = 0.75
    return true
end

local function angriff(a)
    a = table.clone(a)
    if (G.focus or 0) > 0 then
        a.damage *= 1.6
        a.poise *= 1.8
        G.focus = 0
    end
    G.F:attack(a)
end

local function heilen()
    G.heals -= 1
    G.F.state, G.F.free = "heilen", false
    held:play("heilen", { fade = 0.2 })
    go(function()
        wait(0.7)
        if G.F.state ~= "heilen" then return end
        audio:play("heilen", { vol = 0.8 })
        S.glow_to(schwert, 2.2, 0.2)
        fx:burst({
            kind = "cinders",
            pos = held.pos + UP,
            count = 50,
            area = v3(0.3, 0.6, 0.3),
            vel = UP * 0.8,
            spread = 0.4,
            size = 0.010,
            life = 1.4,
            color = { 4, 2.2, 0.6, 1 },
        })
        local n = 0
        while n < 48 and not G.F:dead() do
            local s = 90 * wait(0)
            G.F:heal(s)
            n += s
        end
        S.glow_to(schwert, 1, 0.6)
    end)
end

local function steuern(dt)
    local F = G.F
    local fwd = dir_of(camera.yaw)
    local right = v3(-fwd.z, 0, fwd.x)
    local m = fwd * input.y + right * input.x
    local len = math.min(vector.magnitude(m), 1)
    if len > 0.05 then m = vector.normalize(m) end
    G.rest = math.max(0, (G.rest or 0) - dt)
    if G.rest <= 0 then G.stamina = math.min(100, G.stamina + 34 * dt) end
    if G.focus then G.focus = math.max(0, G.focus - dt) end
    -- Tasten kurz merken, damit eine etwas zu frühe Eingabe zählt
    for _, k in { "attack", "heavy", "dodge", "heal" } do
        if input:pressed(k) then
            G.buffer, G.buffer_t = k, 0.32
        end
    end
    G.buffer_t = (G.buffer_t or 0) - dt
    if G.buffer_t <= 0 then G.buffer = nil end
    if input:pressed("lock") then
        G.lock = if G.lock then nil elseif G.B and not G.B:dead() and dist(held.pos, boss.pos) < 26 then boss else nil
    end
    if F and F:ready() and G.buffer then
        local k = G.buffer
        G.buffer = nil
        if k == "dodge" and bezahlt(20) then
            held.yaw = if len > 0.05 then yaw_to(v3(), m) else held.yaw + 180
            G.combo = 0
            F:action("ausweichen", "ausweichen", { fade = 0.05, invuln = { 0.03, 0.42 }, speed = 1.05 })
            audio:play("ausweichen", { pos = held.pos, vol = 0.7 })
            S.schnee_stoss(held.pos, 12, 0.45)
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
        elseif k == "heal" and G.heals > 0 and F.hp < F.max_hp then
            heilen()
        end
    end
    if F and not F:ready() and F.state ~= "heilen" then return end
    local sprint = input:down("sprint") and len > 0.3 and G.stamina > 2
    if sprint and F then
        G.stamina -= 13 * dt
        G.rest = 0.3
    end
    local v = if F and F.state == "heilen" then 1.3 elseif sprint then 5.9 elseif input:down("walk") then 1.6 else 3.7
    held.vel = m * v * len
    if len > 0.05 or G.lock then
        local yaw = if G.lock and not sprint then yaw_to(held.pos, G.lock.pos) else yaw_to(v3(), m)
        turn(held, yaw, 620, dt)
    end
end

return steuern
