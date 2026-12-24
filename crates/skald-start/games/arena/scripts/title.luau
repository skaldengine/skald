-- The title: play, host a game, join one, split screen. scripts/start.luau says what `play` and `together` do.
local net = require("skald/net")
local menu = require("skald/menu")
local PORT = ":7461" -- the usual one, nobody has to know it. `port` in net.toml changes it
local T = {}
local from -- what `open` was called with, to come back here

-- A slow look over the yard
function T.look()
    local a = time.now * 0.06
    cam.pos = v3(-9.5 + math.sin(a) * 1.6, 3.3, 5.8 + math.sin(a * 0.7))
    cam.target = v3(2 + math.sin(a * 0.8), 1.4, -1)
end

-- What others type to join, nil if this is not a host. `net.invite()` has a key in addition, for people elsewhere
function T.address()
    if net.room then return net.room end -- in a room everybody may pass on the code
    if not net.online or not net.server then return nil end
    local at = string.match(net.invite(), "^[^#]+") or ""
    return if string.sub(at, -#PORT) == PORT then string.sub(at, 1, -#PORT - 1) else at
end

local function trouble(why)
    local line = string.gsub(string.match(tostring(why), "[^\n]+") or "", "^runtime error: ", "")
    menu.ask({ title = "That did not work", text = line, choices = { { "OK" } } })
end

local function open(room)
    local ok, why = pcall(net.host, { name = "TITLE", room = room })
    if not ok then return trouble(why) end
    from.play()
end
-- A room needs a relay, `relay` in net.toml. Without one there is nothing to ask
local function host()
    if not net.relay then return open(false) end
    menu.ask({
        title = "Where are the others?", text = "Over the internet they join with a code. The waiting room shows it.",
        choices = {
            { "In this network", function() open(false) end },
            { "Elsewhere", function() open(true) end },
        },
    })
end

-- Once we are in, the server's scene begins here and the script with it. If not, `closed` in scripts/start.luau
local function connect(address)
    local ok, why = pcall(net.join, address)
    if not ok then return trouble(why) end
    local shown = string.match(address, "^[^#]+") -- the rest is the key of that game
    menu.ask({ title = "Joining …", text = shown, choices = { { "Cancel", net.leave } }, back = net.leave })
end
local function enter()
    menu.enter({
        title = "Code or address of the host", text = "It is in the waiting room and in the pause menu of the host",
        value = store.address or "",
        done = function(address)
            store.address = address
            connect(address)
        end,
    })
end
-- Games in this network. The list grows while one looks at it
local function join()
    local list = { { value = "", label = "Type a code or an address …" } }
    local ok, why = pcall(net.find, function(games)
        while #list > 1 do
            table.remove(list)
        end
        for _, g in games do
            table.insert(list, {
                value = g.address, label = `{g.name}   {g.players} of {g.most} people`,
                missing = if not g.fits then "another version" elseif g.locked then "has a password"
                    elseif g.players >= g.most then "full" else nil,
            })
        end
    end)
    if not ok then print(`no search in this network: {why}`) end
    menu.pick({
        title = "Join a game", values = list, value = "",
        closed = function() net.find(nil) end,
        pick = function(at)
            if at == "" then enter() else connect(at) end
        end,
    })
end

-- o: { play = f, together = f, trouble = text? }
function T.open(o)
    from = o
    menu.close()
    menu.title({
        title = "TITLE", sub = "Red against blue",
        items = {
            { "Play", o.play },
            { "Host a game", host, stay = true },
            { "Join a game", join, stay = true },
            { "Split screen", o.together },
            { "Settings", "settings" },
            { "Quit", "quit" },
        },
    })
    if o.trouble then trouble(o.trouble) end
end

return T
