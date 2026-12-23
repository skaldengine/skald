-- What one sees: the face of a card, the two sides with everything that is on them, energy, piles, the button.
local board = require("skald/board")
local glyphs = require("skald/glyphs")
local hand = require("skald/hand")
local health = require("skald/health")
local pointer = require("skald/pointer")
local fight = require("fight")
local CARDS = data("cards")
local HERO = data("foes").hero
local WHITE, DIM, GOLD = board.style.color, board.style.dim, board.style.accent
local RED, BLUE, VENOM = { 0.86, 0.33, 0.24, 1 }, { 0.36, 0.62, 0.92, 1 }, { 0.62, 0.84, 0.30, 1 }
local M = {}

local function tone(c) return if c.damage then RED elseif c.block then BLUE elseif c.poison then VENOM else GOLD end
local function dark(c, k) return { c[1] * k, c[2] * k, c[3] * k, 1 } end

-- What a card does, line by line. A hit is shown with power and weakness, golden if it is not the printed number
function M.words(c)
    local out = {}
    local function add(s) table.insert(out, s) end
    if c.block then add(`Guard {c.block}`) end
    if c.heal then add(`Heal {c.heal}`) end
    if c.power then add(`Power {c.power}: every hit does {c.power} more`) end
    if c.weak then add(`Weak {c.weak}: the foe hits a quarter less hard`) end
    if c.poison then add(`Poison {c.poison}`) end
    if c.damage then
        local n = if fight.hero then fight.force(fight.hero, c.damage) else c.damage
        local s = if n ~= c.damage then `<gold>{n}</gold>` else `{n}`
        add(if c.times then `Hit for {s}, {c.times} times` else `Hit for {s}`)
    end
    if c.energy then add(`{c.energy} energy`) end
    if c.draw then add(if c.draw == 1 then "Draw a card" else `Draw {c.draw} cards`) end
    if c.once then add("<dim>Once per fight</dim>") end
    return out
end
-- Draws into a box of w by h, see skald/hand. `can`: is there energy for it
function M.card(card, w, h, k, can)
    local c = CARDS[card.what]
    local t = tone(c)
    ui:box(-8, -4, w + 16, h + 16, { fill = { 0, 0, 0, 0.45 }, radius = 18, soft = 14 })
    ui:box(0, 0, w, h, {
        fill = { 0.075, 0.078, 0.092, 1 },
        radius = 12,
        edge = 2 + k,
        line = if can then { t[1], t[2], t[3], 0.55 + 0.45 * k } else { 1, 1, 1, 0.12 },
    })
    ui:gradient(10, 44, w - 20, 84, dark(t, 0.42), dark(t, 0.13), true)
    ui:icon(c.art, w / 2 - 30, 56, 60, { 1, 1, 1, 0.92 }, 0.8)
    ui:label(w / 2, 15, c.name, { size = 19, align = 0.5, color = WHITE })
    ui:label(w / 2, 142, table.concat(M.words(c), "\n"), {
        size = 15, align = 0.5, max = w - 26, even = true, line = 1.5, color = WHITE, shadow = 0,
    })
    ui:box(-10, -10, 40, 40, { fill = dark(if can then GOLD else { 0.4, 0.4, 0.4 }, 0.85), radius = 20 })
    ui:text(10, 18, tostring(c.cost), { size = 25, align = 0.5, color = { 0.06, 0.05, 0.03, 1 }, shadow = 0 })
    if not can then ui:rect(0, 0, w, h, { 0.02, 0.02, 0.03, 0.45 }, 12) end
end

-- The cards in the hand, and those one may choose from after a fight
M.mine = hand.new({ face = function(card, w, h, k) M.card(card, w, h, k, fight.can(card)) end })
M.prize = hand.new({ y = 760, gap = 40, turn = 0, big = 1.12, face = function(card, w, h, k)
    M.card(card, w, h, k, true)
end })
M.offer = {}

-- Health with guard, and what lasts
local function under(s)
    local h = health.of(s.e)
    if h.dead then return end
    local x, y = ui:project(s.e.pos)
    local w = 250
    x, y = x - w / 2, y + 26
    ui:text(x, y - 9, s.name, { size = 20, color = WHITE })
    ui:text(x + w, y - 9, `{h.hp} / {h.max}`, { size = 18, align = 1, color = DIM })
    ui:rect(x - 3, y - 3, w + 6, 16, { 0, 0, 0, 0.65 }, 8)
    if h.k > 0 then ui:rect(x, y, math.max(w * h.k, 10), 10, if h.shield > 0 then BLUE else RED, 5) end
    if h.shield > 0 then
        ui:icon("shield", x - 44, y - 14, 38, BLUE, 0.8)
        ui:text(x - 25, y + 11, tostring(h.shield), { size = 19, align = 0.5, color = WHITE })
    end
    for _, l in { { s.power, "flame", GOLD }, { s.weak, "eye", VENOM }, { s.poison, "drop", VENOM } } do
        if l[1] == 0 then continue end
        ui:icon(l[2], x, y + 20, 24, l[3], 0.7)
        ui:text(x + 27, y + 39, tostring(l[1]), { size = 19, color = WHITE })
        x += 60
    end
end
-- What the foe will do next
local function plan(s)
    if health.of(s.e).dead then return end
    local m, bits = fight.next_move(), {}
    if m.damage then
        local n = fight.force(s, m.damage)
        table.insert(bits, { "blade", RED, if m.times then `{n} x {m.times}` else `{n}` })
    end
    if m.block then table.insert(bits, { "shield", BLUE, "" }) end
    if m.power then table.insert(bits, { "flame", GOLD, "" }) end
    if m.weak then table.insert(bits, { "eye", VENOM, "" }) end
    local wide = 0
    for _, b in bits do
        wide += 44 + (if b[3] == "" then 0 else ui:measure(b[3], 28) + 12)
    end
    local x, y = ui:project(s.e.pos + UP * 2.2 * s.e.scale)
    x, y = x - wide / 2, y - 34 + 4 * math.sin(time.now * 2.4)
    ui:rect(x - 14, y - 26, wide + 24, 52, board.style.back, 26, 3)
    for _, b in bits do
        ui:icon(b[1], x, y - 19, 38, b[2], 0.8)
        ui:text(x + 46, y + 10, b[3], { size = 28, color = WHITE })
        x += 44 + (if b[3] == "" then 0 else ui:measure(b[3], 28) + 12)
    end
end
function M.sides(mine)
    under(fight.hero)
    under(fight.foe)
    if mine then plan(fight.foe) end
end
-- Energy, the piles, how to end the turn
function M.table(mine)
    local n, x, y = fight.energy, 118, 850
    ui:ring(x, y, 50, 7, 1, { 0, 0, 0, 0.6 })
    if n > 0 then ui:ring(x, y, 50, 7, math.min(n / HERO.energy, 1), GOLD) end
    ui:text(x, y + 14, tostring(n), { size = 42, align = 0.5, color = if n > 0 then WHITE else DIM })
    ui:text(x, y + 84, "energy", { size = 17, align = 0.5, color = DIM })
    ui:text(46, 1040, `{#fight.deck.pile} to draw`, { size = 19, color = DIM })
    ui:text(ui.width - 46, 1040, `{#fight.deck.dropped} played`, { size = 19, align = 1, color = DIM })
    if mine then M.button("End turn") end
end

-- One button at the right edge. The key end_turn does the same
local W, H = 236, 58
local function corner() return ui.width - W - 46, 850 - H / 2 end
function M.on_button()
    local x, y = corner()
    return pointer.x >= x and pointer.x <= x + W and pointer.y >= y and pointer.y <= y + H
end
function M.button(text)
    local x, y = corner()
    local on = M.on_button()
    ui:box(x, y, W, H, {
        fill = if on then { 0.92, 0.74, 0.42, 0.28 } else { 0.03, 0.032, 0.038, 0.75 },
        radius = 10,
        edge = 1.5,
        line = { 0.95, 0.78, 0.46, if on then 1 else 0.45 },
    })
    glyphs.hint("end_turn", text, x + 24, y + H / 2, 32, 1)
end
-- For bots: where to point
function M.button_at()
    local x, y = corner()
    return x + W / 2, y + H / 2
end
return M
