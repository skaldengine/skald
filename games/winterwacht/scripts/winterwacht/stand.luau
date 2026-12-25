-- Winterwacht, gemeinsamer Stand: Abschnitt, Kräfte des Helden und die Figuren und Dinge der Szene.
-- mode = "start" | "titel" | "los" | "scene" | "lager" | "kampf" | "dead" | "ende", F = Kämpfer Held, B = Kämpfer
-- Wächter, lock = worauf der Held zielt, prompt = Text am Knopf, phase = 2 in der zweiten Hälfte

return {
    mode = "start",
    stamina = 100,
    heals = 3,
    armed = false,
    combo = 0,
    held = world:find("held"),
    boss = world:find("boss"),
    schwert = world:find("schwert"),
    altar = world:find("altar"),
    bann = world:find("bann"),
}
