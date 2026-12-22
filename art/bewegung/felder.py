"""Die Werte einer Pose: Grundstellung, Nachlauf und wie genau sie geschrieben werden"""

V4 = ["foot_l", "foot_r"]
NEUTRAL = dict(
    hips=[0, 0, 0],
    hips_rot=[0, 0, 0],
    spine=[0, 0, 0],
    chest=[0, 0, 0],
    head=[0, 0, 0],
    hand_l=[-0.26, -0.56, -0.04],
    hand_r=[0.26, -0.56, -0.04],
    blade=[0, 0, -1],
    blade_l=[0, 0, -1],
    knees=[0, 0],
    grip=[0.35, 0.35],
    move=[0, 0],
    foot_l=[-0.11, 0, 0, 8],
    foot_r=[0.11, 0, 0, -8],
    roll=0,
    elbow_l=0,
    elbow_r=0,
    two=0,
    zwei=0,
    yaw=0,
    hoch=0,
)
# Wer führt, wer kommt nach (Sekunden bei lag = 1)
LAG = dict(
    hips=-0.022,
    hips_rot=-0.026,
    spine=-0.010,
    chest=0.004,
    head=-0.012,
    hand_r=0.012,
    hand_l=0.014,
    blade=0.026,
    blade_l=0.026,
    elbow_l=0.006,
    elbow_r=0.006,
)

# Reihenfolge in der Datei
AUS = [
    "hips",
    "hips_rot",
    "spine",
    "chest",
    "head",
    "hand_l",
    "hand_r",
    "elbow_l",
    "elbow_r",
    "blade",
    "blade_l",
    "roll",
    "two",
    "grip",
    "foot_l",
    "foot_r",
    "knees",
    "move",
]
# erlaubte Abweichung beim Ausdünnen
TOL = dict(
    hips=0.0022,
    hips_rot=0.45,
    spine=0.45,
    chest=0.45,
    head=0.7,
    hand_l=0.0045,
    hand_r=0.0035,
    elbow_l=2,
    elbow_r=2,
    blade=0.012,
    blade_l=0.03,
    roll=2,
    two=0.03,
    grip=0.06,
    foot_l=0.006,
    foot_r=0.006,
    knees=2,
    move=0.006,
)
# Nachkommastellen, sonst eine
ST = dict(hips=4, hand_l=3, hand_r=3, blade=3, blade_l=2, move=3, foot_l=3, foot_r=3, two=2, grip=2)
