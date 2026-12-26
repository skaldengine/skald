-- Belongs to scenes/burning.toml. Lights the first crate. E: a bucket of water, heavy attack: new crates and a new fire
store.lit, store.burnt = "", 0
on("ignite", function(ev) store.lit ..= ev.who.name .. " " end)
on("burnt", function() store.burnt += 1 end)

local function light()
    wait(1)
    world:find("first"):ignite()
end
function start()
    go(light)
end
function tick()
    if input:pressed("use") then world:quench(v3(-1, 0.5, 0), 2.5, 1) end
    if input:pressed("heavy") then
        for _, e in world:all("fuel") do
            e:extinguish()
            e.burnt = 0
        end
        go(light)
    end
end
