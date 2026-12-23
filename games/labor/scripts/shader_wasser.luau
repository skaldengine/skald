-- Belongs to scenes/shader_wasser.toml: the lava cools down and heats up again.
local function breathe()
    local lava = world:pool("lava")
    while true do
        wait(6)
        tween(2, function(k)
            lava:shade{ heat = 1 - k }
        end)
        wait(1)
        tween(2, function(k)
            lava:shade{ heat = k }
        end)
    end
end

function start()
    go(breathe)
end
