from .bausteine import by


def trittfelsen(ding):
    for model, x, z, oben, hoch, yaw, k in (
        ("rock_moss_set_02_rock07", -4.75, 31.1, 0.30, 0.74, 80, 1.0),
        ("rock_moss_set_02_rock12", -5.05, 29.95, 0.60, 0.74, 200, 1.15),
        ("rock_moss_set_02_rock13", -5.25, 28.45, 0.92, 1.26, 75, 1.35),
    ):
        ding(
            model,
            (x, by(x, z) + oben - hoch * k, z),
            yaw,
            k,
            tags='["block", "tritt"]',
            collider='{ shape = "mesh" }',
        )
