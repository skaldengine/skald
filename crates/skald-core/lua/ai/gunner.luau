-- Testspieler für Schießspiele. Er sieht und hört mit Sinnen, kennt nur, was er wahrgenommen hat, und antwortet mit
-- demselben Befehl wie ein Mensch an der Tastatur. Beschreibung in docs/en/weapons.md#bots
local shooter = require("skald/shooter")
local aim = require("skald/ai/gunner/aim")
local cover = require("skald/ai/gunner/cover")
local legs = require("skald/ai/gunner/legs")
local wheels = require("skald/ai/gunner/ride")
local wits = require("skald/ai/gunner/wits")
local M = { list = {}, aim = aim, legs = legs, wits = wits, frozen = false }
local by_id = {}

-- react: Sekunden bis zur ersten Antwort. error: Grad daneben beim ersten Blick. settle: wie schnell es besser wird.
-- shake: Grad Zittern. recoil: Anteil des Rückstoßes, den er ausgleicht. head: wie oft er auf den Kopf zielt.
-- turn: Grad je Sekunde. care: wie gern er sich versteckt. cover: wie gern er aus einer Deckung heraus kämpft.
-- dance: wie gern er im Kampf ausweicht. tricks: wie gern er Fähigkeiten benutzt
M.levels = {
    easy = {
        react = 0.55, error = 6.0, settle = 1.6, shake = 1.5, recoil = 0.2, head = 0.0, turn = 260, care = 0.2,
        dance = 0.35, cover = 0.1, tricks = 0.25, slack = 1.6, hear = 0.6, fov = 100,
    },
    normal = {
        react = 0.35, error = 3.5, settle = 2.6, shake = 0.85, recoil = 0.5, head = 0.12, turn = 420, care = 0.5,
        dance = 0.6, cover = 0.35, tricks = 0.5, slack = 1.3, hear = 0.85, fov = 110,
    },
    hard = {
        react = 0.24, error = 2.0, settle = 4.2, shake = 0.45, recoil = 0.8, head = 0.35, turn = 620, care = 0.8,
        dance = 0.85, cover = 0.6, tricks = 0.8, slack = 1.1, hear = 1.0, fov = 120,
    },
    master = {
        react = 0.17, error = 1.1, settle = 7.0, shake = 0.2, recoil = 0.95, head = 0.6, turn = 900, care = 0.95,
        dance = 1.0, cover = 0.75, tricks = 1.0, slack = 1.0, hear = 1.2, fov = 130,
    },
}
-- Wohin: goal(bot) → { pos, radius, why, hold, use, urgent, run }. Spiele mit Zielen setzen das. urgent: Er geht hin,
-- auch wenn er jemanden sieht, und schießt im Gehen. run: Er rennt nur und wehrt sich erst, wenn ihm einer im Weg steht
M.goal = nil

local function level(l)
    if type(l) == "table" then
        local out = table.clone(M.levels[l.base or "normal"])
        for k, v in l do
            if k ~= "base" and out[k] == nil then error(`gunner: unknown key '{k}' in level`, 0) end
            out[k] = v
        end
        out.base = nil
        return out
    end
    local v = M.levels[l or "normal"]
    if not v then error(`gunner: level "{l}" does not exist. Allowed: easy, normal, hard, master, or a table`, 0) end
    return v
end

-- Sinne einschalten, auch nach einer Auferstehung. Ohne Mannschaft ist jeder allein
local function wake(b)
    local s = b.s
    local team = if s.team == "" then `solo{s.e.id}` else s.team
    s.e:profile({ team = team })
    s.e:senses({ team = team, fov = b.l.fov, range = 70, close = 2.2, hear = b.l.hear, quick = 3, memory = 8 })
end
-- Auch der Mensch muss gesehen werden können. Hat jemand die Mannschaft gewechselt, gilt es für einen Testspieler
-- ebenso, und wer eben noch Gegner war, ist es nicht mehr
function M.notice(s)
    local b = s.bot
    if not b then return s.e:profile({ team = if s.team == "" then `solo{s.e.id}` else s.team }) end
    b.foe, b.sees, b.think = nil, false, 0
    s.e:forget()
    wake(b)
end

-- o: { level, role }
function M.new(s, o)
    o = o or {}
    local b = {
        s = s, e = s.e, l = level(o.level), level = o.level or "normal", role = o.role or "any", yaw = s.s.yaw,
        pitch = 0, think = rand(0, 0.2), mode = "goal", why = "", path = {}, at = 1, stuck = 0,
        side = if rand() < 0.5 then 1 else -1, turn = 0, seen = 0, off = v3(), drift = rand(0, 100),
        calm = 9, jump = 0, trick = rand(2, 5), pick = 0,
    }
    s.bot = b
    s.alert = true
    s.command = function(_, dt) return M.command(b, dt) end
    by_id[s.e.id] = b
    table.insert(M.list, b)
    wake(b)
    -- Jetzt und nicht mitten im Gefecht nachsehen, wo Deckung ist
    if nav.ready then nav:cover() end
    return b
end
function M.of(e) return e and by_id[e.id] end
function M.remove(b)
    by_id[b.e.id] = nil
    local i = table.find(M.list, b)
    if i then table.remove(M.list, i) end
    b.s.command, b.s.bot = nil, nil
    if b.e.alive then b.e:senses(nil) end
end

-- Ein Schritt eines Testspielers: denken (selten), dann zielen, gehen, schießen (immer)
function M.command(b, dt)
    local s = b.s
    if s:dead() then
        b.foe, b.dead, b.path, b.post = nil, true, {}, nil
        wheels.forget(b)
        return shooter.NOTHING
    end
    if b.dead then
        b.dead, b.yaw, b.pitch, b.mode, b.calm, b.off, b.seen = false, s.s.yaw, 0, "goal", 9, v3(), 0
        s.e:forget()
        wake(b)
    end
    local c = { x = 0, y = 0, yaw = b.yaw, pitch = b.pitch }
    -- Sein Gegner hat das Spiel verlassen
    if b.foe and not b.foe.e.alive then b.foe, b.sees, b.think = nil, false, 0 end
    if M.frozen or s.held then return c end
    b.think -= dt
    if b.think <= 0 then
        -- Sind es viele, denkt seltener, wer schon länger niemanden sah. Sonst kosteten 32 auf einer großen Karte so viel
        -- wie 32 im Gefecht
        local rest = if #M.list > 16 and b.calm > 4 and not b.foe then 2 else 1
        b.think = (0.12 + rand(0, 0.08)) * rest
        wits.think(b, M)
    end
    b.bolts = legs.bolts(b)
    aim.step(b, c, dt)
    if s.ride then wheels.step(b, c) else legs.step(b, c, dt) end
    if not s.ride or not s.course then wits.act(b, c, dt) end
    cover.step(b, c, dt)
    return c
end

-- Wer getroffen wird, weiß ungefähr, woher
on("hurt", function(ev)
    local b = ev.s and by_id[ev.s.e.id]
    if not b or not ev.by or ev.by == ev.s or not b.e.alive then return end
    b.hit = time.now
    -- Seine Granate kann ihn überleben, wenn er das Spiel verlässt
    if not ev.by.e.alive then return end
    local p = ev.by.e.pos
    local d = dist(p, b.e.pos) * 0.12
    b.e:tell(ev.by.e, p + v3(rand(-d, d), 0, rand(-d, d)), 0.7)
    if not b.foe or not b.sees then b.think = math.min(b.think, b.l.react * 0.5) end
end)
-- Von Gefallenen weiß niemand mehr etwas Nützliches
on("down", function(ev)
    if not ev.s then return end
    for _, b in M.list do
        b.e:forget(ev.s.e)
        if b.foe == ev.s then b.foe, b.sees = nil, false end
    end
end)

-- Eine Zeile je Testspieler, für `skald state` und zum Nachsehen
function M.explain()
    local out = {}
    for _, b in M.list do
        table.insert(out, {
            name = b.s.name, mode = b.mode, why = b.why, foe = b.foe and b.foe.name, sees = b.sees or false,
            hp = b.s.f.hp, weapon = b.s.arms.list[b.s.arms.at],
        })
    end
    return out
end

return M
