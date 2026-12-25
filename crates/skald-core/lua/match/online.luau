local net = require("skald/net")
local shooter = require("skald/shooter")
local match = require("skald/match")
local server = require("skald/match/server")
local client = require("skald/match/client")
local lobby = require("skald/match/lobby")
local watch = require("skald/match/watch")
require("skald/match/honours")
local O = {}
local function close(g)
    for _, p in table.clone(g.players) do
        g:leave(p)
    end
    require("skald/match/loot").clear(g)
    require("skald/match/thing").clear(g)
end
local KNOWN = {
    team = true, loadout = true, name = true, level = true, view = true, fov = true, bots = true, replay = true,
    make = true, device = true, ranks = true, balance = true, lobby = true, watch = true,
    fair = true,
}
local seats = {}

function O.new(what, o)
    o = table.clone(o or {})
    for k in o do
        if not KNOWN[k] then error(`online.new: unknown option '{k}'`, 0) end
    end
    if O.game then
        close(O.game)
        O.game = nil
    end
    local list = if type(what) == "table" and #what > 0 then what else { what }
    O.list, O.at = list, 1
    local go = store.match_next
    store.match_next = nil
    local chosen = go ~= nil and go.scene == world.scene
    if chosen and go.match then O.at = table.find(list, go.match) or 1 end
    local g = match.new(list[O.at], { make = o.make })
    O.game, O.opts, seats = g, o, {}
    require("skald/match/crew").balance(o.balance)
    g.turns = list
    shooter.decides = net.server
    if O.fair then O.fair.stop() end
    O.fair = if o.fair and net.server then require("skald/match/fair") else nil
    if O.fair then O.fair.start(g, if type(o.fair) == "table" then o.fair else nil) end
    function o.mine(q)
        shooter.play(q.s, { view = o.view, fov = o.fov })
        if seats[1] then
            seats[1].p = q
            O.share()
        end
        if o.replay ~= false then require("skald/match/replay").start(g) end
        emit("match:me", { p = q })
    end
    if net.server then
        if o.ranks then require("skald/match/ranks").start(g, if type(o.ranks) == "table" then o.ranks else nil) end
        if o.lobby then lobby.setup(g, o.lobby, list, O.play) end
        if o.lobby and not chosen then lobby.open(O.at) else g:begin() end
        server.start(g, o)
    else
        client.start(g, o)
    end
    return g
end
local function share()
    local n = #seats
    cam:split(math.max(n, 1), { gap = 4 })
    input:apart(true)
    for i, x in seats do
        x.p.s.led = if n == 1 and x.p.net then true else nil
        if x.p.s.seat then x.p.s.seat.sit(i, if n > 1 then x.input else nil) end
    end
end
O.share = share
function O.join(device, o)
    local g = O.game
    if not g or not g.me then return nil, "the match has not begun" end
    if net.online then return nil, "a split screen works only without a connection" end
    if #seats == 0 then
        seats[1] = { p = g.me, device = O.opts.device or (if device == "keys" then "pad1" else "keys") }
        seats[1].input = input:device(seats[1].device)
    end
    if #seats >= 4 then return nil, "four people are the most" end
    for _, x in seats do
        if x.device == device then return nil, `{device} is taken` end
    end
    o = o or {}
    local at, i = #seats + 1, input:device(device)
    local p = g:join({
        key = `s{g.count + 1}`, name = o.name or `Player {at}`, player = true, team = o.team or g.me.team,
        loadout = o.loadout,
    })
    cam:split(at, { gap = 4 })
    shooter.play(p.s, { view = o.view or O.opts.view, fov = O.opts.fov, pane = at, input = i })
    table.insert(seats, { p = p, device = device, input = i })
    share()
    emit("match:me", { p = p })
    return p
end
local function clear(i)
    table.remove(seats, i)
    share()
    if #seats == 1 then seats = {} end
end
on("match:leave", function(ev)
    for i, x in seats do
        if x.p == ev.p and i > 1 then return clear(i) end
    end
end)
function O.leave(device)
    for i, x in seats do
        if x.device ~= device or i == 1 then continue end
        O.game:leave(x.p)
        return true
    end
    return false
end
function O.watch(on)
    local g = O.game
    if not g or not net.server or #seats > 0 then return false end
    O.opts.watch = on ~= false
    if O.opts.watch and g.me then g:leave(g.me) end
    return true
end
function O.play(i)
    if not O.game or not net.server then return end
    if i ~= O.at then
        O.at = i
        O.game:change(O.list[i])
    end
    O.game:begin()
end
function O.next() O.play(O.at % #O.list + 1) end
function O.update(dt)
    local g = O.game
    if not g then return end
    if net.server then
        g:prune()
        shooter.update(dt)
        g:update(dt)
        if O.fair then O.fair.step(g, dt) end
        if g.s.phase == "over" and g.s.clock <= 0 then
            if O.opts.lobby then lobby.open(O.at % #O.list + 1) else O.next() end
        end
        lobby.hands(g)
        lobby.step()
        if dt > 0 then server.flush(dt) end
    else
        client.before(dt)
        shooter.update(dt)
        client.after(dt)
        lobby.hands(g)
    end
    local only = if net.server then O.opts.watch else net.me ~= nil and net.me.watcher
    if only and #g.locals == 0 then watch.update(g, dt) else watch.stop(g) end
end
net.on("closed", function(why)
    print(`match: the connection ended: {why}`)
    if O.game then
        O.game = nil
        world:load(world.scene)
    end
end)

return O
