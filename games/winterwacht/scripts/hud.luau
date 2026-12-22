-- Oberfläche: Leben, Ausdauer, Boss-Balken, Aufgaben, Hinweise, Titel, Tod, Ende.
local story = require("skald/story")
local H = { hurt_t = 0, tired_t = 0, show = 0, boss_a = 0, p = 0 }
local G
local GOLD, WEISS = { 0.93, 0.76, 0.46 }, { 0.95, 0.96, 0.98 }
local function c(k, a) return { k[1], k[2], k[3], a } end

function H.init(g) G = g end
function H.hurt() H.hurt_t = 1 end
function H.tired() H.tired_t = 0.5 end

function H.flash(t)
    H.msg, H.msg_t = t, 0
end

function H.boss(name, sub)
    if name then
        H.name, H.sub, H.name_t = name, sub, 0
    end
    H.boss_on = name ~= nil
end

function H.update(dt)
    H.hurt_t = math.max(0, H.hurt_t - dt * 1.8)
    H.tired_t = math.max(0, H.tired_t - dt)
    H.show = damp(H.show, if G.mode == "kampf" then 1 else 0, 4, dt)
    H.boss_a = damp(H.boss_a, if H.boss_on and G.mode == "kampf" then 1 else 0, 3, dt)
    if H.name_t then
        H.name_t += dt
        if H.name_t > 5 then H.name_t = nil end
    end
    if H.msg_t then
        H.msg_t += dt
        if H.msg_t > 1.4 then H.msg_t = nil end
    end
    H.p = damp(H.p, if G.prompt then 1 else 0, 12, dt)
    if G.prompt then H.p_text = G.prompt end
    if G.F and G.F.hp < 30 and G.mode == "kampf" then
        H.beat = (H.beat or 0) - dt
        if H.beat <= 0 then
            H.beat = 0.95
            audio:play("herz", { vol = 0.5 })
        end
    end
end

-- Balken mit dunklem Grund, nachlaufendem Verlust und feinem Rand
local function bar(x, y, w, h, k, late, col, a)
    ui:rect(x - 3, y - 3, w + 6, h + 6, { 0.02, 0.025, 0.035, 0.62 * a }, 3)
    ui:rect(x - 3, y - 3, w + 6, 1.5, { 0.75, 0.66, 0.48, 0.55 * a })
    ui:rect(x - 3, y + h + 1.5, w + 6, 1.5, { 0.75, 0.66, 0.48, 0.35 * a })
    if late and late > k then ui:rect(x + w * k, y, w * (late - k), h, { 0.95, 0.80, 0.52, 0.75 * a }, 1) end
    if k > 0 then
        ui:gradient(
            x,
            y,
            w * k,
            h,
            { col[1] * 1.25, col[2] * 1.25, col[3] * 1.25, a },
            { col[1] * 0.62, col[2] * 0.62, col[3] * 0.62, a },
            true
        )
    end
end

local function titel(W)
    local t = G.title or 0
    local a = smooth((t - 0.8) / 2)
    ui:gradient(0, 0, W * 0.62, 1080, { 0, 0, 0, 0.55 * a }, { 0, 0, 0, 0 }, false)
    ui:text(130, 470, "WINTERWACHT", { size = 104, spacing = 16, color = c(WEISS, a), shadow = 1 })
    ui:rect(134, 505, 620 * smooth((t - 1.2) / 1.6), 2, c(GOLD, 0.8 * a))
    ui:text(
        134,
        552,
        "Eine Klinge. Ein Kreis aus Stein. Und das, was darunter schläft.",
        { size = 24, spacing = 1, color = { 0.80, 0.84, 0.90, a }, shadow = 1 }
    )
    local p = smooth(t - 2.4) * (0.62 + 0.38 * math.sin(t * 2.6))
    ui:text(
        134,
        900,
        if input.pad then "A   Beginnen" else "Leertaste   Beginnen",
        { size = 24, spacing = 3, color = c(GOLD, p), shadow = 1 }
    )
end

local function ende(W)
    local a = smooth((G.end_t - 0.4) / 1.5) * (1 - smooth((G.end_t - 7.6) / 1.2))
    ui:rect(0, 0, W, 1080, { 0, 0, 0, 0.45 * a })
    ui:text(
        W / 2,
        520,
        "Die Wacht ist zu Ende",
        { size = 72, align = 0.5, spacing = 8, color = c(WEISS, a), shadow = 1 }
    )
    ui:rect(W / 2 - 210, 552, 420, 2, c(GOLD, 0.8 * a))
    ui:text(
        W / 2,
        604,
        "Winterwacht, gebaut mit Skald",
        { size = 22, align = 0.5, spacing = 3, color = c(GOLD, a), shadow = 1 }
    )
end

-- Verletzung und wenig Leben: der Rand wird rot
local function schmerz(W)
    local low = if G.F and G.mode == "kampf"
        then clamp((35 - G.F.hp) / 35, 0, 1) * (0.33 + 0.12 * math.sin(time.now * 6))
        else 0
    local r = math.max(H.hurt_t * 0.55, low)
    if r < 0.01 then return end
    local a, b = { 0.45, 0.01, 0.01, r }, { 0.45, 0.01, 0.01, 0 }
    ui:gradient(0, 0, W, 210, a, b, true)
    ui:gradient(0, 870, W, 210, b, a, true)
    ui:gradient(0, 0, 260, 1080, a, b, false)
    ui:gradient(W - 260, 0, 260, 1080, b, a, false)
end

local function werte(s)
    local x, y = 74, 968
    bar(x, y, 430, 17, G.F.hp / G.F.max_hp, G.F.shown / G.F.max_hp, { 0.72, 0.10, 0.08 }, s)
    local rot = H.tired_t > 0 and math.sin(H.tired_t * 40) > 0
    bar(
        x,
        y + 32,
        330,
        8,
        clamp(G.stamina / 100, 0, 1),
        nil,
        if rot then { 0.8, 0.2, 0.1 } else { 0.42, 0.68, 0.36 },
        s
    )
    for i = 1, 3 do
        ui:ring(x + 14 + (i - 1) * 40, y - 32, 13, 3, 1, { 0.75, 0.66, 0.48, 0.7 * s })
        if i <= G.heals then ui:rect(x + 6 + (i - 1) * 40, y - 40, 16, 16, { 1.0, 0.62, 0.20, 0.95 * s }, 8) end
    end
    ui:text(x + 132, y - 25, if input.pad then "Y" else "R", { size = 15, color = { 0.8, 0.8, 0.8, 0.7 * s } })
    if (G.focus or 0) > 0 then
        ui:text(
            x + 172,
            y - 25,
            "Kraft gesammelt",
            { size = 16, spacing = 1, color = { 0.55, 0.82, 1, s }, shadow = 1 }
        )
    end
end

local function pause(W)
    ui:rect(0, 0, W, 1080, { 0, 0, 0, 0.66 })
    ui:text(W / 2, 330, "PAUSE", { size = 66, align = 0.5, spacing = 14, color = c(WEISS, 1) })
    ui:rect(W / 2 - 120, 356, 240, 2, c(GOLD, 0.8))
    local z = {
        { "Bewegen", "W A S D" },
        { "Umsehen", "Maus" },
        { "Hieb", "linke Maustaste" },
        { "Schwerer Hieb", "rechte Maustaste" },
        { "Ausweichen", "Leertaste" },
        { "Rennen", "Umschalt" },
        { "Heilen", "R" },
        { "Ziel erfassen", "Q" },
    }
    for i, l in z do
        ui:text(W / 2 - 30, 390 + i * 42, l[1], { size = 23, align = 1, color = { 0.78, 0.82, 0.88, 1 } })
        ui:text(W / 2 + 30, 390 + i * 42, l[2], { size = 23, color = c(GOLD, 1) })
    end
    ui:text(
        W / 2,
        850,
        "E   Weiter          rechte Maustaste   Spiel beenden",
        { size = 22, align = 0.5, spacing = 1, color = c(WEISS, 0.9) }
    )
end

function H.draw()
    local W = ui.width
    if G.mode == "titel" then
        titel(W)
        return
    end
    if G.mode == "ende" then
        if G.end_t > 0 then ende(W) end
        return
    end
    schmerz(W)
    if H.show > 0.01 and G.F then werte(H.show) end
    if H.boss_a > 0.01 and G.B then
        local w = 900
        local x, y, a = W / 2 - w / 2, 120, H.boss_a
        ui:text(x, y - 16, H.name or "", { size = 25, spacing = 3, color = c(WEISS, a), shadow = 1 })
        bar(x, y, w, 13, G.B.hp / G.B.max_hp, G.B.shown / G.B.max_hp, { 0.30, 0.56, 0.86 }, a)
        bar(x, y + 24, w * 0.5, 4, 1 - math.max(G.B.poise, 0) / G.B.max_poise, nil, { 0.92, 0.72, 0.36 }, a * 0.85)
    end
    if H.name_t then
        local a = smooth(H.name_t / 0.8) * (1 - smooth((H.name_t - 3.6) / 1.2))
        ui:text(W / 2, 800, H.name, { size = 64, align = 0.5, spacing = 10, color = c(WEISS, a), shadow = 1 })
        ui:text(W / 2, 846, H.sub, { size = 23, align = 0.5, spacing = 4, color = c(GOLD, a), shadow = 1 })
    end
    if H.msg_t then
        local a = smooth(H.msg_t / 0.12) * (1 - smooth((H.msg_t - 0.8) / 0.5))
        ui:text(W / 2, 690, H.msg, { size = 26, align = 0.5, spacing = 4, color = { 0.62, 0.86, 1, a }, shadow = 1 })
    end
    if G.lock and G.mode == "kampf" then
        local x, y, ok = ui:project(G.lock:bone("chest"))
        if ok then
            ui:ring(x, y, 9, 2.5, 1, { 0.95, 0.96, 1, 0.75 })
            ui:rect(x - 2, y - 2, 4, 4, { 1, 1, 1, 0.9 }, 2)
        end
    end
    -- Aufgabe oben links
    local q = story.current
    if q and not story.active then
        local a = smooth(q.t / 0.8) * (if G.mode == "kampf" then 1 - smooth(q.t - 5) else 1)
        if a > 0.01 then
            ui:rect(70, 70, 3, 44, c(GOLD, a))
            ui:text(88, 87, "AUFGABE", { size = 14, spacing = 4, color = c(GOLD, a), shadow = 1 })
            ui:text(88, 113, q.text, { size = 23, color = c(WEISS, a), shadow = 1 })
        end
    end
    if H.p > 0.01 and H.p_text then
        local w = ui:measure(H.p_text, 25) + 92
        local x, y = W / 2 - w / 2, 838 + 14 * (1 - H.p)
        ui:rect(x, y, w, 52, { 0.02, 0.03, 0.045, 0.72 * H.p }, 6)
        ui:rect(x + 11, y + 10, 32, 32, { 0.9, 0.9, 0.92, 0.95 * H.p }, 5)
        ui:text(
            x + 27,
            y + 34,
            if input.pad then "X" else "E",
            { size = 22, align = 0.5, color = { 0.05, 0.06, 0.08, H.p } }
        )
        ui:text(x + 60, y + 35, H.p_text, { size = 25, color = c(WEISS, H.p) })
    end
    if G.dead_t then
        local a = smooth(G.dead_t / 1.2)
        ui:rect(0, 430, W, 200, { 0, 0, 0, 0.6 * a }, 0, 60)
        ui:text(
            W / 2,
            560,
            "DU BIST GEFALLEN",
            { size = 84, align = 0.5, spacing = 14 + 6 * G.dead_t, color = { 0.72, 0.10, 0.08, a }, shadow = 1 }
        )
    end
    if G.menu then pause(W) end
end

return H
