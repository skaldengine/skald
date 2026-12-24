-- Who sits at this screen: one person with everything that is plugged in, or up to four, each with a device of their
-- own. All look at the same picture. Over the network each of them is a player like any other.
local net = require("skald/net")
local DEVICES = { "keys", "keys2", "pad1", "pad2", "pad3", "pad4" }
local COLORS = { { 0.45, 0.85, 1, 1 }, { 1, 0.78, 0.25, 1 }, { 0.6, 1, 0.45, 1 }, { 1, 0.5, 0.85, 1 } }
local M = { list = { { n = 1, input = input, color = COLORS[1] } } } -- { n, device, input, color }

local function set(p, device)
    p.device = device
    p.input = if device then input:device(device) else input
    net.person(p.n, { device = device, view = 1 })
end
-- Who is the player of this person? nil as long as a server has not given them a place
function M.who(p) return if p.n == 1 then net.me else net.person(p.n) end

-- A pad of the first person, if they have used one. Otherwise they keep the keyboard
local function of_the_first(other)
    if input.pad then
        for _, d in DEVICES do
            if d:sub(1, 3) == "pad" and d ~= other and input:device(d).connected then return d end
        end
    end
    return "keys"
end
local function join(device)
    if #M.list >= 4 then return "Four people are the most" end
    if #M.list == 1 then set(M.list[1], of_the_first(device)) end
    local n = 2
    for _, p in M.list do
        if p.n == n then n += 1 end
    end
    local p = { n = n, color = COLORS[n] }
    local ok, why = pcall(set, p, device)
    if not ok then return tostring(why):match("[^:]+$") end
    table.insert(M.list, n, p)
    return nil
end
-- Alone again: everything that is plugged in counts
local function gone(p)
    table.remove(M.list, table.find(M.list, p))
    if #M.list == 1 then set(M.list[1], nil) end
end
-- Looks who presses `join`. Returns a line to show if somebody could not
function M.tick()
    for _, d in DEVICES do
        local i = input:device(d)
        if not i.connected or not i:pressed("join") then continue end
        local mine = nil
        for _, p in M.list do
            if p.device == d then mine = p end
        end
        if not mine then return join(d) end
        if mine.n > 1 then
            net.person_leaves(mine.n)
            gone(mine)
        end
        return nil
    end
    return nil
end
-- Which of them pressed this?
function M.pressed(action)
    for _, p in M.list do
        if p.input:pressed(action) then return p end
    end
    return nil
end
net.on("denied", function(n, why)
    for _, p in M.list do
        if p.n == n and n > 1 then
            gone(p)
            break
        end
    end
    require("skald/board").note(why, 3)
end)
-- Who sat here before the scene began again
for n, h in net.hands() do
    if n == 1 then
        if h.device then set(M.list[1], h.device) end
    elseif h.device then
        table.insert(M.list, { n = n, device = h.device, input = input:device(h.device), color = COLORS[n] })
    end
end
table.sort(M.list, function(a, b) return a.n < b.n end)

return M
