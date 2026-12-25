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
function Deck:add(what, where)
    self.made += 1
    local c = { what = what, n = self.made }
    table.insert(pile(self, where or "pile"), c)
    return c
end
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
function Deck:away(card) move(self, card, "out") end
function Deck:gather()
    for _, name in PILES do
        if name == "pile" then continue end
        table.move(self[name], 1, #self[name], #self.pile + 1, self.pile)
        self[name] = {}
    end
    M.shuffle(self.pile)
end

return M
