-- Karten auf dem Bildschirm: als Fächer in der Hand oder nebeneinander zur Wahl. Ordnet sich selbst, hebt die Karte
-- heraus, auf die man zeigt, und lässt jede vom Stapel kommen und dorthin gehen, wo sie abgelegt wird.
--   local mine = hand.new({ face = function(card, w, h, k) ui:rect(0, 0, w, h, { 0.1, 0.1, 0.12, 1 }, 10) end })
--   function tick(dt) local card = mine:tick(d.hand, dt) end      -- die gewählte Karte, sonst nil
--   function draw() mine:draw(d.hand) end
-- Wählen: Maus und pointer.key, oder links und rechts und die Taste `use`.
local motion = require("skald/motion")
local pointer = require("skald/pointer")
local M = {}
local Hand = {}
Hand.__index = Hand
local BASE = {
    y = 1130, -- Unterkante, wenn keiner auf sie zeigt
    w = 196,
    h = 272,
    room = 1180, -- so breit darf die ganze Hand werden
    gap = -16,
    turn = 3.2, -- Grad von Karte zu Karte
    big = 1.3, -- Größe der herausgehobenen
    use = "use",
}
local MORE = { "x", "face", "from", "to" }
local made = 0

function M.new(o)
    for k in o do
        if BASE[k] ~= nil or table.find(MORE, k) then continue end
        error(`a hand has no key '{k}'. Keys: face, x, y, w, h, room, gap, turn, big, use, from, to`, 2)
    end
    if type(o.face) ~= "function" then error("hand.new needs face = function(card, w, h, k)", 2) end
    made += 1
    return setmetatable({
        o = setmetatable(table.clone(o), { __index = BASE }),
        nr = made,
        last = v3(),
        pause = 0,
        shown = {},
        gone = {},
        names = setmetatable({}, { __mode = "k" }),
        count = 0,
    }, Hand)
end
-- Platz der i-ten von n Karten: Mitte und Unterkante, Neigung. Alle liegen auf einem Kreis
local function rest(h, n, i)
    local o = h.o
    local step = math.min(o.w + o.gap, (o.room - o.w) / math.max(n - 1, 1))
    local k = i - (n + 1) / 2
    -- Auch eine volle Hand neigt sich außen höchstens 14 Grad
    local turn = k * math.min(o.turn, 28 / math.max(n - 1, 1))
    return (o.x or ui.width / 2) + k * step, o.y + k * step * math.tan(math.rad(turn / 2)), turn
end
-- Unterkante der herausgehobenen: ganz im Bild
local function lifted(y) return math.min(y, 1068) end
-- Sie liegen übereinander: Es zählt die, deren Mitte am nächsten ist
local function over(h, list)
    local o, best, far = h.o, nil, h.o.w / 2
    for i, card in list do
        local x, y = rest(h, #list, i)
        local top = if card == h.aim then lifted(y) - o.h * o.big else y - o.h
        local d = math.abs(pointer.x - x)
        if d <= far and pointer.y >= top and pointer.y <= y then
            best, far = card, d
        end
    end
    return best
end
-- Wo man zeigen muss, um diese Karte zu treffen, für Testspieler
function Hand:where(list, card)
    local i = table.find(list, card)
    if not i then return nil end
    local x, y = rest(self, #list, i)
    return x, math.min(y, 1080) - self.o.h * 0.35
end
function Hand:tick(list, dt)
    local p = v3(pointer.x, pointer.y)
    self.pause -= dt
    if p ~= self.last or pointer.click then
        self.last, self.keys = p, false
    elseif math.abs(input.x) < 0.5 then
        self.pause = 0
    elseif self.pause <= 0 then
        self.pause, self.keys = 0.2, true
        local at = self.aim and table.find(list, self.aim)
        self.aim = list[if at then clamp(at + math.sign(input.x), 1, #list) else (#list + 1) // 2]
    end
    if not self.keys then
        self.aim = over(self, list)
    elseif not (self.aim and table.find(list, self.aim)) then
        -- Gerade gespielt: die Nächste an derselben Stelle
        self.aim = list[math.max(math.min(self.at or 1, #list), 1)]
    end
    self.at = self.aim and table.find(list, self.aim)
    return if pointer.click or input:pressed(self.o.use) then self.aim else nil
end

-- Zeichnen -------------------------------------------------------------------
local PARTS = { "x", "y", "turn", "scale", "k" }
local function name(h, card)
    if not h.names[card] then
        h.count += 1
        h.names[card] = `hand{h.nr} {h.count} `
    end
    return h.names[card]
end
local function paint(h, card, s, alpha)
    local o = h.o
    ui:push({
        x = s.x - o.w / 2,
        y = s.y - o.h,
        pivot = { o.w / 2, o.h },
        scale = s.scale,
        turn = s.turn,
        alpha = alpha,
    })
    o.face(card, o.w, o.h, s.k)
    ui:pop()
end
local function moved(h, list, i, at)
    local o, key = h.o, name(h, list[i])
    local from = o.from or { 60, 1160 }
    local x, y, turn = rest(h, #list, i)
    local up = i == at
    if up then
        y, turn = lifted(y), 0
    elseif at then
        -- Die Nachbarn machen Platz
        x += o.w * (o.big - 1) * 0.6 / (i - at)
    end
    return {
        x = motion.spring(key .. "x", x, 16, from[1]),
        y = motion.spring(key .. "y", y, 16, from[2]),
        turn = motion.spring(key .. "turn", turn, 16, 0),
        scale = motion.spring(key .. "scale", if up then o.big else 1, 18, 0.4),
        k = motion.spring(key .. "k", if up then 1 else 0, 18, 0),
    }
end
-- Was seit dem letzten Bild fehlt, fliegt auf die Ablage
local function leave(h, list)
    for _, c in h.shown do
        if table.find(list, c.card) then continue end
        for _, k in PARTS do
            motion.forget(name(h, c.card) .. k)
        end
        c.t = 0
        table.insert(h.gone, c)
    end
    local to = h.o.to or { ui.width - 60, 1160 }
    for i = #h.gone, 1, -1 do
        local c = h.gone[i]
        c.t += motion.dt
        local k = c.t / 0.36
        if k >= 1 or table.find(list, c.card) then
            table.remove(h.gone, i)
            continue
        end
        local e, s = smooth(k), c.s
        paint(h, c.card, {
            x = lerp(s.x, to[1], e),
            y = lerp(s.y, to[2], e) - 120 * math.sin(k * math.pi),
            turn = lerp(s.turn, 40, e),
            scale = lerp(s.scale, 0.3, e),
            k = 0,
        }, 1 - k ^ 3)
    end
end
function Hand:draw(list)
    leave(self, list)
    local at, now = self.aim and table.find(list, self.aim), {}
    for i, card in list do
        table.insert(now, { card = card, s = moved(self, list, i, at) })
    end
    self.shown = now
    for i, c in now do
        if i ~= at then paint(self, c.card, c.s, 1) end
    end
    if at then paint(self, now[at].card, now[at].s, 1) end
end

return M
