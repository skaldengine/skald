-- Winterwacht, Anfang am Lagerfeuer: Titelbild, Aufstehen, der Weg zu den Ruinen.
local G = require("winterwacht/stand")
local camera, story = require("skald/camera"), require("skald/story")
local held = G.held

local function lager()
    G.mode = "titel"
    held:base("sitzen")
    held:teleport(v3(3.25, world:ground(3.25, 37.75), 37.75), 8)
    held.solid = false
    play_music("musik_ruhe", 0.6, 4)
    world.fade = 0
    go(function()
        wait_real(0.4)
        fade_to(1, 2.5)
    end)
    G.title = 0
    go(function()
        while G.mode == "titel" do
            camera.shot({
                from = v3(5.9, -0.15, 39.6),
                to = v3(4.5, -0.45, 39.9),
                look = v3(2.9, -0.55, 36.2),
                look_to = v3(2.7, -0.35, 35.2),
                fov = 38,
                fov_to = 34,
                time = 16,
                aperture = 0.5,
                cut = false,
            })
        end
    end)
    wait_for(function() return G.mode ~= "titel" end)
    camera.skip = true
    wait_real(0)
    wait_real(0)
    camera.skip = false
    G.mode = "szene"
    story.hook("aufstehen", function()
        held:base("stand")
        held:play("aufstehen", { fade = 0.3 })
    end)
    story.play("intro")
    held:base("stand")
    held.solid = true
    camera.yaw, camera.pitch, camera.smooth = 10, 10, nil
    camera.take_over(1.6)
    G.mode = "lager"
    story.quest("pfad", "Folge dem Pfad zu den Ruinen")
    wait_for(function() return held.pos.z < 27 end)
    story.say("Wanderer", "Kein Wind mehr. Als hielte der Wald den Atem an.")
    wait_for(function() return held.pos.z < 17.4 end)
    story.finish("pfad")
    if G.mode == "lager" then
        story.quest("schwert", "Zieh das Schwert aus dem Altar")
        audio:play("quest", { vol = 0.6 })
        story.say("Wanderer", "Die Winterwacht. So viele Klingen … und keine kam zurück.")
    end
end

return lager
