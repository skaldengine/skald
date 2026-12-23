-- Stapel von Karten: nachziehen, ausspielen, ablegen. Ist der Stapel leer, wird die Ablage neu gemischt.
--   local d = require("skald/deck").new({ "strike", "strike", "guard" })
--   d:draw(5)                                -- d.hand[1].what == "guard"
--   d:drop(d.hand[1])
-- Jede Karte ist { what, n }: `what` gehört dem Spiel (Name oder Tabelle), `n` ist ihre Nummer in diesem Deck.
local M = {}
local Deck = {}
Deck.__index = Deck
local PILES = { "pile", "hand", "dropped", "out" }

function M.shuffle(list)
    for i = #list, 2, -1 do
        local j = math.random(1, i)
        list[i], list[j] = list[j], list[i]
    end
    return list
end
-- So viele verschiedene aus der Liste, zufällig, die Liste bleibt wie sie ist
function M.pick(list, n)
    local out = M.shuffle(table.clone(list))
    while #out > n do
        table.remove(out)
    end
    return out
end
function M.new(list)
    local d = setmetatable({ pile = {}, hand = {}, dropped = {}, out = {}, made = 0 }, Deck)
    for _, what in list or {} do
        d:add(what)
    end
    M.shuffle(d.pile)
    return d
end
local function pile(d, name)
    if not table.find(PILES, name) then error(`a deck has no pile '{name}'. Piles: {table.concat(PILES, ", ")}`, 3) end
    return d[name]
end
-- Neue Karte, oben auf diesen Stapel
function Deck:add(what, where)
    self.made += 1
    local c = { what = what, n = self.made }
    table.insert(pile(self, where or "pile"), c)
    return c
end
-- Zieht bis zu n Karten, aber nie mehr, als auf die Hand passen (`most`). Liefert die gezogenen und ob gemischt wurde
function Deck:draw(n, most)
    local got, mixed = {}, false
    for _ = 1, n or 1 do
        if #self.hand >= (most or math.huge) then break end
        if #self.pile == 0 and #self.dropped > 0 then
            self.pile, self.dropped = M.shuffle(self.dropped), {}
            mixed = true
        end
        local c = table.remove(self.pile)
        if not c then break end
        table.insert(self.hand, c)
        table.insert(got, c)
    end
    return got, mixed
end
-- Von dort, wo sie liegt, weg: für eine Karte, die gerade wirkt. Danach drop oder away
function Deck:take(card)
    for _, name in PILES do
        local i = table.find(self[name], card)
        if i then return table.remove(self[name], i) end
    end
    return card
end
local function move(d, card, where)
    d:take(card)
    table.insert(d[where], card)
end
function Deck:drop(card) move(self, card, "dropped") end
function Deck:drop_all()
    for _, c in table.clone(self.hand) do
        self:drop(c)
    end
end
-- Aus dem Spiel, bis zum nächsten deck.new
function Deck:away(card) move(self, card, "out") end
-- Alles wieder auf einen gemischten Stapel
function Deck:gather()
    for _, name in PILES do
        if name == "pile" then continue end
        table.move(self[name], 1, #self[name], #self.pile + 1, self.pile)
        self[name] = {}
    end
    M.shuffle(self.pile)
end

return M
