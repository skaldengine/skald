-- Belongs to scenes/video.toml: first the film, then what would be the menu.
function draw()
    if store.menu then
        ui:text(ui.width / 2, 560, "The menu", { size = 60, align = 0.5 })
        return
    end
    local film = ui:video("sunrise", 0, 0, ui.width, 1080)
    ui:label(ui.width - 60, 980, "<key:skip> Skip", { size = 26, align = 1, alpha = 0.8 })
    if input:pressed("skip") then film:stop(0.6) end
    store.seen, store.why = film.time, film.failed
    store.menu = film.ended
end
